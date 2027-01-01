//! Bounded local copies of the media and original avatar carried by an archived message.
use crate::host::Network;
use base64::Engine as _;
use serde_json::{Value, json};

const IMAGE_LIMIT: usize = 16 * 1024 * 1024;
const ROW_LIMIT: usize = 64 * 1024 * 1024;
const HOSTS: [&str; 2] = ["cdn.discordapp.com", "media.discordapp.net"];

fn mime(bytes: &[u8], hint: &str) -> Option<&'static str> {
    if bytes.starts_with(b"BM") {
        return Some("image/bmp");
    }
    if bytes.get(4..8) == Some(b"ftyp")
        && bytes[..bytes.len().min(32)]
            .windows(4)
            .any(|b| b == b"avif" || b == b"avis")
    {
        return Some("image/avif");
    }
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("image/png");
    }
    if bytes.starts_with(b"\xff\xd8\xff") {
        return Some("image/jpeg");
    }
    if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        return Some("image/gif");
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        return Some("image/webp");
    }
    match hint.split(';').next().unwrap_or("").trim() {
        "image/png" => Some("image/png"),
        "image/jpeg" => Some("image/jpeg"),
        "image/gif" => Some("image/gif"),
        "image/webp" => Some("image/webp"),
        "image/avif" => Some("image/avif"),
        "image/bmp" => Some("image/bmp"),
        _ => None,
    }
}

fn image_item(item: &Value) -> bool {
    item["content_type"]
        .as_str()
        .is_some_and(|m| m.starts_with("image/"))
        || ["filename", "url", "proxy_url"].iter().any(|key| {
            let path = item[*key]
                .as_str()
                .unwrap_or("")
                .split('?')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();
            [".png", ".jpg", ".jpeg", ".gif", ".webp", ".avif", ".bmp"]
                .iter()
                .any(|ext| path.ends_with(ext))
        })
}

fn download(
    net: &dyn Network,
    item: &Value,
    upstream: Option<&str>,
    budget: &mut usize,
    limit: usize,
) -> Option<String> {
    let allowed: Vec<String> = HOSTS.iter().map(|s| (*s).into()).collect();
    let mut seen = Vec::new();
    for key in ["url", "proxy_url"] {
        let Some(url) = item[key].as_str() else {
            continue;
        };
        if seen.contains(&url) || crate::net_rules::fetch_target(&allowed, url).is_err() {
            continue;
        }
        seen.push(url);
        // A transient CDN error gets one retry, on this worker, never on the UI thread.
        for attempt in 0..2 {
            let response = match net.fetch(&allowed, "GET", url, None, upstream) {
                Ok(r) => r,
                Err(_) if attempt == 0 => continue,
                Err(_) => break,
            };
            if !(200..300).contains(&response.status) {
                if attempt == 0 && (response.status == 429 || response.status >= 500) {
                    continue;
                }
                break;
            }
            let Some(bytes) = response
                .bytes
                .filter(|b| !b.is_empty() && b.len() <= limit && b.len() <= *budget)
            else {
                break;
            };
            let hint = response
                .headers
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
                .map(|(_, v)| v.as_str())
                .unwrap_or("");
            let Some(mime) = mime(&bytes, hint)
                .or_else(|| mime(&bytes, item["content_type"].as_str().unwrap_or("")))
            else {
                break;
            };
            *budget -= bytes.len();
            return Some(format!(
                "data:{mime};base64,{}",
                base64::engine::general_purpose::STANDARD.encode(bytes)
            ));
        }
    }
    None
}

pub(crate) fn archive(line: &str, net: &dyn Network, upstream: Option<&str>) -> Option<Value> {
    let row: Value = serde_json::from_str(line).ok()?;
    if !matches!(row["kind"].as_str(), Some("deleted" | "edited")) {
        return None;
    }
    let mut budget = ROW_LIMIT;
    let mut changed = false;
    let author = &row["message"]["author"];
    let avatar = author["id"].as_str().zip(author["avatar"].as_str()).and_then(|(id, hash)| {
        if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) || hash.is_empty()
            || !hash.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') { return None; }
        download(net, &json!({"url":format!("https://cdn.discordapp.com/avatars/{id}/{hash}.png?size=64"), "content_type":"image/png"}), upstream, &mut budget, 256 * 1024)
    });
    let mut attachments = row["message"]["attachments"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if attachments.is_empty() {
        attachments = row["attachments"].as_array().into_iter().flatten().filter_map(|url| {
            let url = url.as_str()?;
            Some(json!({"url":url, "filename":url.split('?').next().unwrap_or("").rsplit('/').next().unwrap_or("")}))
        }).take(10).collect();
    }
    for item in attachments.iter_mut().take(10) {
        if !image_item(item) || item["archived_data"].is_string() {
            continue;
        }
        if let Some(data) = download(net, item, upstream, &mut budget, IMAGE_LIMIT) {
            item["archived_data"] = data.into();
            changed = true;
        }
    }
    let mut embeds = row["message"]["embeds"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    for embed in embeds.iter_mut().take(10) {
        for key in ["image", "thumbnail"] {
            let item = &mut embed[key];
            if !item.is_object() || item["archived_data"].is_string() {
                continue;
            }
            if let Some(data) = download(net, item, upstream, &mut budget, IMAGE_LIMIT) {
                item["archived_data"] = data.into();
                changed = true;
            }
        }
    }
    if !changed && avatar.is_none() {
        return None;
    }
    let mut patch =
        json!({"kind":"media-cache", "id":row["id"], "attachments":attachments, "embeds":embeds});
    if let Some(avatar) = avatar {
        patch["archived_avatar"] = avatar.into();
    }
    Some(patch)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lunacord_core::{FilePart, HostResponse, Val};
    use std::sync::Mutex;

    #[derive(Default)]
    struct MediaNet(Mutex<Vec<String>>);
    impl Network for MediaNet {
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
            url: &str,
            _: Option<&Val>,
            _: Option<&str>,
        ) -> Result<HostResponse, String> {
            self.0.lock().unwrap().push(url.into());
            let mut r = HostResponse::new(if url.contains("expired") { 404 } else { 200 });
            r.headers = vec![("content-type".into(), "application/octet-stream".into())];
            r.bytes = Some(b"\x89PNG\r\n\x1a\nfixture".to_vec());
            Ok(r)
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
    fn keeps_original_avatar_and_all_ten_attachments_and_embed_via_proxy() {
        let net = MediaNet::default();
        let row = json!({"id":"1", "kind":"deleted", "message": {
            "author":{"id":"123", "avatar":"original_hash"},
            "attachments":(0..10).map(|i| json!({"url":format!("https://cdn.discordapp.com/{i}.png"),"filename":"picture.png"})).collect::<Vec<_>>(),
            "embeds":[{"image":{"url":"https://example.com/expired.png", "proxy_url":"https://media.discordapp.net/proxy/image"}}]
        }});
        let patch = archive(&row.to_string(), &net, None).unwrap();
        assert!(
            patch["archived_avatar"]
                .as_str()
                .unwrap()
                .starts_with("data:image/png;base64,")
        );
        assert!(
            patch["attachments"]
                .as_array()
                .unwrap()
                .iter()
                .all(|a| a["archived_data"].is_string())
        );
        assert!(patch["embeds"][0]["image"]["archived_data"].is_string());
        let calls = net.0.lock().unwrap();
        assert!(calls[0].contains("/avatars/123/original_hash.png"));
        assert!(
            calls
                .iter()
                .any(|url| url.contains("/avatars/123/original_hash.png"))
        );
        assert!(calls.iter().all(|url| !url.contains("example.com")));
    }

    #[test]
    fn expired_original_falls_back_without_losing_text_and_non_images_are_not_downloaded() {
        let net = MediaNet::default();
        let row = json!({"id":"2", "kind":"deleted", "content":"keep text", "message":{"attachments":[
            {"url":"https://cdn.discordapp.com/expired.png", "proxy_url":"https://media.discordapp.net/still-present.png", "filename":"a.png"},
            {"url":"https://cdn.discordapp.com/file.pdf", "filename":"file.pdf"}
        ]}});
        let patch = archive(&row.to_string(), &net, None).unwrap();
        assert!(patch["attachments"][0]["archived_data"].is_string());
        assert!(patch["attachments"][1]["archived_data"].is_null());
        assert!(
            net.0
                .lock()
                .unwrap()
                .iter()
                .all(|url| !url.ends_with(".pdf"))
        );
        assert!(archive(r#"{"kind":"media-cache","id":"2"}"#, &net, None).is_none());
    }
}
