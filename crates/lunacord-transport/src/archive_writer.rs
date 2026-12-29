//! Message archives reach disk and fetch image copies away from the plugin/gateway locks.
use crate::host::Network;
use base64::Engine as _;
use serde_json::Value;
use std::{
    io::Write,
    path::PathBuf,
    sync::{
        Arc, Mutex, OnceLock,
        mpsc::{SyncSender, sync_channel},
    },
};
struct Job {
    path: PathBuf,
    line: String,
    net: Arc<dyn Network>,
    upstream: Option<String>,
}
fn append(path: &std::path::Path, line: &str) -> Result<bool, String> {
    static WRITE: Mutex<()> = Mutex::new(());
    let _guard = WRITE.lock().unwrap_or_else(|e| e.into_inner());
    crate::archive_delete::locked(path, || {
        if !crate::archive_delete::permits(path, line.as_bytes())? {
            return Ok(false);
        }
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| e.to_string())?;
        file.write_all(format!("{line}\n").as_bytes())
            .and_then(|_| file.sync_data())
            .map_err(|e| e.to_string())?;
        Ok(true)
    })
}
pub(crate) fn enqueue(
    path: PathBuf,
    line: &str,
    net: Arc<dyn Network>,
    upstream: Option<String>,
) -> Result<(), String> {
    static WRITER: OnceLock<SyncSender<Job>> = OnceLock::new();
    let writer = WRITER.get_or_init(|| {
        let (tx, rx) = sync_channel::<Job>(128);
        let (media_tx, media_rx) = sync_channel::<Job>(64);
        std::thread::Builder::new()
            .name("lunacord-archive-media".into())
            .spawn(move || {
                while let Ok(job) = media_rx.recv() {
                    if let Some(patch) = archive_images(&job)
                        && let Err(error) = append(&job.path, &patch.to_string())
                    {
                        tracing::warn!("message archive media write: {error}");
                    }
                }
            })
            .expect("start archive media worker");
        std::thread::Builder::new()
            .name("lunacord-archive-writer".into())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    match append(&job.path, &job.line) {
                        Ok(true) => {}
                        Ok(false) => continue,
                        Err(error) => {
                            tracing::warn!("message archive write: {error}");
                            continue;
                        }
                    }
                    if media_tx.try_send(job).is_err() {
                        tracing::warn!("archive media queue full; message text is saved");
                    }
                }
            })
            .expect("start message archive worker");
        tx
    });
    let job = Job {
        path,
        line: line.to_owned(),
        net,
        upstream,
    };
    match writer.try_send(job) {
        Ok(()) => Ok(()),
        // Preserve the text if the background queue is full; never block on a download.
        Err(
            std::sync::mpsc::TrySendError::Full(job)
            | std::sync::mpsc::TrySendError::Disconnected(job),
        ) => append(&job.path, &job.line).map(|_| ()),
    }
}
fn archive_images(job: &Job) -> Option<Value> {
    if !crate::archive_delete::permits(&job.path, job.line.as_bytes()).ok()? {
        return None;
    }
    let mut row: Value = serde_json::from_str(&job.line).ok()?;
    if row["kind"] != "deleted" {
        return None;
    }
    let items = row["message"]["attachments"].as_array_mut()?;
    let hosts = vec!["cdn.discordapp.com".into(), "media.discordapp.net".into()];
    let mut saved = 0;
    for item in items.iter_mut() {
        if saved >= 4 {
            break;
        }
        if item["archived_data"].is_string() {
            continue;
        }
        let mime = item["content_type"].as_str().unwrap_or("");
        let name = item["filename"].as_str().unwrap_or("").to_ascii_lowercase();
        if !mime.starts_with("image/")
            && ![".png", ".jpg", ".jpeg", ".gif", ".webp", ".avif", ".bmp"]
                .iter()
                .any(|ext| name.ends_with(ext))
        {
            continue;
        }
        let Some(url) = item["url"].as_str() else {
            continue;
        };
        let Ok(response) = job
            .net
            .fetch(&hosts, "GET", url, None, job.upstream.as_deref())
        else {
            continue;
        };
        if !(200..300).contains(&response.status) {
            continue;
        }
        let Some(bytes) = response
            .bytes
            .filter(|bytes| !bytes.is_empty() && bytes.len() <= 5 * 1024 * 1024)
        else {
            continue;
        };
        let mime = response
            .headers
            .iter()
            .find(|(name, _)| name.eq_ignore_ascii_case("content-type"))
            .map(|(_, value)| value.split(';').next().unwrap_or(value).trim())
            .filter(|value| value.starts_with("image/"))
            .unwrap_or(mime);
        if !matches!(
            mime,
            "image/png" | "image/jpeg" | "image/gif" | "image/webp" | "image/avif" | "image/bmp"
        ) {
            continue;
        }
        item["archived_data"] = format!(
            "data:{mime};base64,{}",
            base64::engine::general_purpose::STANDARD.encode(bytes)
        )
        .into();
        saved += 1;
    }
    if saved == 0 {
        return None;
    }
    Some(
        serde_json::json!({"kind":"media-cache","id":row["id"],"attachments":row["message"]["attachments"]}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::NoNetwork;
    use lunacord_core::{FilePart, HostResponse, Val};
    use std::sync::mpsc;
    use std::time::{Duration, Instant};
    struct SlowImage {
        entered: mpsc::Sender<()>,
        release: Mutex<mpsc::Receiver<()>>,
    }
    impl Network for SlowImage {
        fn signed_in(&self) -> bool {
            false
        }
        fn rest(
            &self,
            _: Option<u64>,
            _: &str,
            _: &str,
            _: Option<&Val>,
            _: Option<&str>,
        ) -> Result<HostResponse, String> {
            Err("no REST".into())
        }
        fn rest_files(
            &self,
            _: Option<u64>,
            _: &str,
            _: &str,
            _: Option<&Val>,
            _: &[FilePart],
            _: Option<&str>,
        ) -> Result<HostResponse, String> {
            Err("no REST".into())
        }
        fn fetch(
            &self,
            _: &[String],
            _: &str,
            _: &str,
            _: Option<&Val>,
            _: Option<&str>,
        ) -> Result<HostResponse, String> {
            self.entered.send(()).unwrap();
            self.release
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(5))
                .map_err(|e| e.to_string())?;
            let mut response = HostResponse::new(200);
            response.bytes = Some(vec![1, 2, 3]);
            response.headers = vec![("content-type".into(), "application/octet-stream".into())];
            Ok(response)
        }
        fn fetch_with(
            &self,
            allowed: &[String],
            method: &str,
            url: &str,
            _: &[(&str, &str)],
            body: Option<&Val>,
            upstream: Option<&str>,
        ) -> Result<HostResponse, String> {
            self.fetch(allowed, method, url, body, upstream)
        }
    }
    #[test]
    fn a_purged_message_cannot_return_from_queued_text_or_a_late_image_download() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        let (entered, started) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let net = Arc::new(SlowImage {
            entered,
            release: Mutex::new(gate),
        });
        let first = r#"{"kind":"deleted","id":"1","message":{"attachments":[{"url":"https://cdn.discordapp.com/1.png","content_type":"image/png"}]}}"#;
        enqueue(path.clone(), first, net, None).unwrap();
        started.recv_timeout(Duration::from_secs(3)).unwrap();
        crate::archive_delete::purge(&path, &[1]).unwrap();
        enqueue(path.clone(), first, Arc::new(NoNetwork), None).unwrap();
        let (entered_next, next_started) = mpsc::channel();
        let (release_next, next_gate) = mpsc::channel();
        let next = Arc::new(SlowImage {
            entered: entered_next,
            release: Mutex::new(next_gate),
        });
        let second = first.replace("\"id\":\"1\"", "\"id\":\"2\"");
        enqueue(path.clone(), &second, next, None).unwrap();
        release.send(()).unwrap();
        // The media worker has finished the first download/append attempt before fetching
        // the second message. This is a completion barrier, not a timing-based assertion.
        next_started.recv_timeout(Duration::from_secs(3)).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        assert!(
            saved
                .lines()
                .all(|line| crate::archive_delete::record_id(line.as_bytes()).unwrap() != Some(1))
        );
        release_next.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let saved = std::fs::read_to_string(&path).unwrap();
            if saved.contains("media-cache") {
                assert!(saved.lines().all(|line| {
                    crate::archive_delete::record_id(line.as_bytes()).unwrap() == Some(2)
                }));
                break;
            }
            assert!(Instant::now() < deadline, "second media job did not finish");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    #[test]
    fn blocked_image_download_does_not_block_text_archiving() {
        let directory = std::env::temp_dir().join(format!(
            "lunacord-writer-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = directory.join("messages.jsonl");
        let (entered, started) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let net = Arc::new(SlowImage {
            entered,
            release: Mutex::new(gate),
        });
        let first = serde_json::json!({"kind":"deleted","id":"1","author":"sender","message":{"attachments":[{"url":"https://cdn.discordapp.com/1.png","content_type":"image/png"}]}});
        let mut first = first;
        let items = first["message"]["attachments"].as_array_mut().unwrap();
        for index in 0..4 {
            items.insert(0,serde_json::json!({"url":format!("https://cdn.discordapp.com/{index}.pdf"),"content_type":"application/pdf","filename":"document.pdf"}));
        }
        enqueue(path.clone(), &first.to_string(), net, None).unwrap();
        started
            .recv_timeout(Duration::from_secs(3))
            .expect("download started");
        enqueue(
            path.clone(),
            r#"{"kind":"deleted","id":"2","content":"text remains responsive"}"#,
            Arc::new(NoNetwork),
            None,
        )
        .unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        while !std::fs::read_to_string(&path)
            .unwrap_or_default()
            .contains("text remains responsive")
        {
            assert!(
                Instant::now() < deadline,
                "text archive waited for the blocked download"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        release.send(()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(3);
        loop {
            let saved = std::fs::read_to_string(&path).unwrap_or_default();
            if saved.contains("media-cache") {
                let rows: Vec<Value> = saved
                    .lines()
                    .map(|line| serde_json::from_str(line).unwrap())
                    .collect();
                assert_eq!(rows.len(), 3);
                assert_eq!(rows[0]["author"], "sender");
                let patch = rows
                    .iter()
                    .find(|row| row["kind"] == "media-cache")
                    .unwrap();
                assert_eq!(patch["id"], "1");
                assert_eq!(
                    patch["attachments"][4]["archived_data"],
                    "data:image/png;base64,AQID"
                );
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
        let _ = std::fs::remove_dir_all(directory);
    }
}
