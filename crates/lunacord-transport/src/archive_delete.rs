//! Permanent removal of local archive records, serialized with every archive append.
//! Only message IDs survive in the suppression file. No backup of removed content is made.
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

fn beside(path: &Path, suffix: &str) -> Result<PathBuf, String> {
    let mut name = path
        .file_name()
        .ok_or("archive has no file name")?
        .to_os_string();
    name.push(suffix);
    Ok(path.with_file_name(name))
}

struct Guard(File);
impl Drop for Guard {
    fn drop(&mut self) {
        let _ = fs2::FileExt::unlock(&self.0);
    }
}

/// The persistent lock file is shared by the proxy, native client and media worker. Never
/// unlink it: a second process must not obtain a different lock while a writer owns this one.
pub(crate) fn locked<T>(path: &Path, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::fs::create_dir_all(path.parent().ok_or("archive has no directory")?)
        .map_err(|e| e.to_string())?;
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(beside(path, ".lock")?)
        .map_err(|e| e.to_string())?;
    fs2::FileExt::lock_exclusive(&lock).map_err(|e| e.to_string())?;
    let _guard = Guard(lock);
    f()
}

pub(crate) fn ids(path: &Path) -> Result<BTreeSet<u64>, String> {
    match std::fs::read(beside(path, ".purged.json")?) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| {
            "archive suppression file is damaged; refusing to restore removed data".into()
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(BTreeSet::new()),
        Err(e) => Err(e.to_string()),
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Id {
    Text(String),
    Number(u64),
}
#[derive(Deserialize)]
struct Header {
    id: Option<Id>,
}

/// Deserialize only the root ID. Image strings and other ignored JSON fields are skipped by
/// serde without constructing their Value trees.
pub(crate) fn record_id(bytes: &[u8]) -> Result<Option<u64>, String> {
    let header: Header = serde_json::from_slice(bytes).map_err(|_| {
        "archive contains a malformed record; removal was not completed".to_string()
    })?;
    match header.id {
        Some(Id::Text(id)) => id
            .parse()
            .map(Some)
            .map_err(|_| "invalid archive message ID".into()),
        Some(Id::Number(id)) => Ok(Some(id)),
        None => Ok(None),
    }
}

pub(crate) fn permits(path: &Path, bytes: &[u8]) -> Result<bool, String> {
    let removed = ids(path)?;
    if removed.is_empty() {
        return Ok(true);
    }
    Ok(record_id(bytes)?.is_none_or(|id| !removed.contains(&id)))
}

/// Saved in-chat history is a second managed copy of these records. Every KV write applies
/// this filter too, so another client's older memory cache cannot restore purged contents.
pub(crate) fn prune_history(
    values: &mut serde_json::Map<String, serde_json::Value>,
    removed: &BTreeSet<u64>,
) {
    for (key, value) in values {
        if key.starts_with("history:")
            && let Some(rows) = value.as_array_mut()
        {
            rows.retain(|row| {
                let id = row["id"]
                    .as_u64()
                    .or_else(|| row["id"].as_str()?.parse().ok());
                id.is_none_or(|id| !removed.contains(&id))
            });
        }
    }
}

/// Suppress late queued writes first, then stream into a sibling temporary file and replace
/// the original only after a complete, synced rewrite. On failure no partial archive replaces
/// the original; the ID remains suppressed so an in-flight image download cannot resurrect it.
pub(crate) fn purge(path: &Path, remove: &[u64]) -> Result<usize, String> {
    if remove.is_empty() || remove.len() > 128 || remove.contains(&0) {
        return Err("invalid permanent-removal request".into());
    }
    locked(path, || {
        let mut removed = ids(path)?;
        removed.extend(remove);
        let bytes = serde_json::to_vec(&removed).map_err(|e| e.to_string())?;
        lunacord_core::atomic::write(&beside(path, ".purged.json")?, &bytes)
            .map_err(|e| e.to_string())?;
        let source = match File::open(path) {
            Ok(file) => file,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
            Err(e) => return Err(e.to_string()),
        };
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let temp = beside(
            path,
            &format!(
                ".purge-{}-{}.tmp",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ),
        )?;
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temp)
            .map_err(|e| e.to_string())?;
        let rewrite: Result<usize, String> = (|| {
            let mut output = BufWriter::new(file);
            let mut input = BufReader::new(source);
            let mut line = Vec::new();
            let mut count = 0;
            loop {
                line.clear();
                if input
                    .read_until(b'\n', &mut line)
                    .map_err(|e| e.to_string())?
                    == 0
                {
                    break;
                }
                if line.iter().all(u8::is_ascii_whitespace) {
                    output.write_all(&line).map_err(|e| e.to_string())?;
                    continue;
                }
                if !line.ends_with(b"\n") {
                    return Err(
                        "archive has an incomplete record; removal was not completed".into(),
                    );
                }
                if record_id(&line)?.is_some_and(|id| removed.contains(&id)) {
                    count += 1;
                } else {
                    output.write_all(&line).map_err(|e| e.to_string())?;
                }
            }
            output.flush().map_err(|e| e.to_string())?;
            output.get_ref().sync_all().map_err(|e| e.to_string())?;
            drop(output);
            drop(input);
            std::fs::rename(&temp, path).map_err(|e| e.to_string())?;
            Ok(count)
        })();
        if rewrite.is_err() {
            let _ = std::fs::remove_file(&temp);
        }
        rewrite
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removal_erases_every_version_and_media_copy_without_a_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        let keep = b"{\"id\":\"2\",\"content\":\"keep exactly\"}\n";
        let rows = [
            b"{\"id\":\"1\",\"kind\":\"deleted\",\"content\":\"remove\"}\n".as_slice(),
            keep,
            b"{\"id\":1,\"kind\":\"edited\",\"was\":\"remove\"}\n",
            b"{\"id\":\"1\",\"kind\":\"media-cache\",\"attachments\":[{\"archived_data\":\"remove\"}]}\n",
        ].concat();
        std::fs::write(&path, rows).unwrap();
        assert_eq!(purge(&path, &[1]).unwrap(), 3);
        assert_eq!(std::fs::read(&path).unwrap(), keep);
        assert!(!permits(&path, br#"{"id":"1","kind":"media-cache"}"#).unwrap());
        assert!(permits(&path, br#"{"id":"2"}"#).unwrap());
        assert_eq!(ids(&path).unwrap(), BTreeSet::from([1]));
        let names: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|p| p.unwrap().file_name())
            .collect();
        assert_eq!(
            names.len(),
            3,
            "archive, ID-only suppression and lock; no content backup"
        );
    }

    #[test]
    fn a_bad_or_partial_record_never_replaces_the_original_with_partial_output() {
        for tail in [b"not-json\n".as_slice(), b"{\"id\":\"3\"}"] {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("messages.jsonl");
            let original = [b"{\"id\":\"1\",\"content\":\"old\"}\n".as_slice(), tail].concat();
            std::fs::write(&path, &original).unwrap();
            assert!(purge(&path, &[1]).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), original);
            assert!(!permits(&path, br#"{"id":"1"}"#).unwrap());
            assert!(
                std::fs::read_dir(dir.path()).unwrap().all(|p| !p
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".tmp"))
            );
        }
    }

    #[test]
    fn concurrent_removals_merge_their_ids_without_losing_unrelated_records() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        std::fs::write(&path, b"{\"id\":1}\n{\"id\":2}\n{\"id\":3}\n").unwrap();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let threads: Vec<_> = [1, 2]
            .into_iter()
            .map(|id| {
                let (path, barrier) = (path.clone(), barrier.clone());
                std::thread::spawn(move || {
                    barrier.wait();
                    purge(&path, &[id]).unwrap();
                })
            })
            .collect();
        for thread in threads {
            thread.join().unwrap();
        }
        assert_eq!(ids(&path).unwrap(), BTreeSet::from([1, 2]));
        assert_eq!(std::fs::read(&path).unwrap(), b"{\"id\":3}\n");
    }
}
