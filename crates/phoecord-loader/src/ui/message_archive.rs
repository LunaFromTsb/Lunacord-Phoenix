//! MessageLogger's persistent archive, displayed by the client's existing modal surface.
use crate::ui::modal::Outgoing;
use phoecord_core::{ButtonTone, Modal, ModalButton};
use phoecord_transport::modal::ModalSink;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const OWNER: &str = "lunacord_message_archive";
pub const ID: &str = "message_archive";
pub const TITLE: &str = "Lunacord Phoenix — Message Logs";
pub const TABS: [&str; 3] = ["Deleted", "Edited", "Ghost Pinged"];
/// Image preview clicks share the modal route, above the regular modal sequence range and below
/// the title bar toolbox route.
pub const IMAGE_CLICK_OFFSET: usize = 7 << 20;
/// Archived author clicks open that user's Discord profile.
pub const PROFILE_CLICK_OFFSET: usize = 6 << 20;
/// URLs in saved message text share the modal's routed click base.
pub const LINK_CLICK_OFFSET: usize = 5 << 20;
/// Building client elements for thousands of archived messages on every keystroke/render can
/// freeze Discord. Keep the UI tree bounded; the archive on disk remains complete.
const VISIBLE_LIMIT: usize = 100;

struct Archive {
    rows: Vec<Value>,
    offset: u64,
    tab: usize,
    oldest: bool,
    page: usize,
    cached: Option<(usize, usize, bool, usize, String, Vec<Value>)>,
    busy: bool,
    checked: Option<Instant>,
    error: Option<String>,
}

fn state() -> &'static Mutex<Archive> {
    static STATE: OnceLock<Mutex<Archive>> = OnceLock::new();
    STATE.get_or_init(|| {
        Mutex::new(Archive {
            rows: Vec::new(),
            offset: 0,
            tab: 0,
            oldest: false,
            page: 0,
            cached: None,
            busy: false,
            checked: None,
            error: None,
        })
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ImageTarget {
    pub url: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Default)]
struct ImageLinks {
    next: usize,
    by_target: HashMap<ImageTarget, usize>,
    by_id: HashMap<usize, ImageTarget>,
}

fn image_links() -> &'static Mutex<ImageLinks> {
    static LINKS: OnceLock<Mutex<ImageLinks>> = OnceLock::new();
    LINKS.get_or_init(|| Mutex::new(ImageLinks::default()))
}

#[derive(Default)]
struct ProfileLinks {
    next: usize,
    by_id: HashMap<usize, String>,
}

fn profile_links() -> &'static Mutex<ProfileLinks> {
    static LINKS: OnceLock<Mutex<ProfileLinks>> = OnceLock::new();
    LINKS.get_or_init(|| Mutex::new(ProfileLinks::default()))
}

#[derive(Default)]
struct LinkTargets {
    next: usize,
    by_url: HashMap<String, usize>,
    by_id: HashMap<usize, String>,
}

fn link_targets() -> &'static Mutex<LinkTargets> {
    static LINKS: OnceLock<Mutex<LinkTargets>> = OnceLock::new();
    LINKS.get_or_init(|| Mutex::new(LinkTargets::default()))
}

pub fn register_link(url: &str) -> Option<usize> {
    if !crate::shell::may_open(url) {
        return None;
    }
    let mut links = link_targets().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(id) = links.by_url.get(url) {
        return Some(*id);
    }
    links.next = links.next.wrapping_add(1).max(1);
    let id = links.next;
    links.by_url.insert(url.to_owned(), id);
    links.by_id.insert(id, url.to_owned());
    Some(id)
}

pub fn link_for_click(id: usize) -> Option<String> {
    link_targets()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .by_id
        .get(&id)
        .cloned()
}

/// Registers an archived author's Discord user id and returns its click id.
pub fn register_profile(user_id: &str) -> Option<usize> {
    if user_id.is_empty() || !user_id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let mut links = profile_links().lock().unwrap_or_else(|e| e.into_inner());
    if let Some((id, _)) = links
        .by_id
        .iter()
        .find(|(_, saved)| saved.as_str() == user_id)
    {
        return Some(*id);
    }
    links.next = links.next.wrapping_add(1).max(1);
    let id = links.next;
    links.by_id.insert(id, user_id.to_owned());
    Some(id)
}

/// Resolves an archived author click to a Discord user id.
pub fn profile_for_click(id: usize) -> Option<String> {
    profile_links()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .by_id
        .get(&id)
        .cloned()
}

/// Registers a full-resolution image target and returns its stable click id.
pub fn register_image(url: &str, width: u32, height: u32) -> usize {
    let (width, height) = image_dimensions(width, height, 640);
    let target = ImageTarget {
        url: full_resolution_url(url),
        width: width.clamp(1, 2048),
        height: height.clamp(1, 2048),
    };
    let mut links = image_links().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(id) = links.by_target.get(&target) {
        return *id;
    }
    links.next = links.next.wrapping_add(1).max(1);
    let id = links.next;
    links.by_target.insert(target.clone(), id);
    links.by_id.insert(id, target);
    id
}

/// Small Discord emoji previews are often only 48 px; keep their shape but render a useful
/// thumbnail and request enough pixels for the expanded preview.
pub fn image_dimensions(width: u32, height: u32, small_max: u32) -> (u32, u32) {
    let (width, height) = (width.max(1), height.max(1));
    if width.max(height) >= 128 {
        return (width, height);
    }
    let scale = small_max as f32 / width.max(height) as f32;
    (
        (width as f32 * scale).round().max(1.0) as u32,
        (height as f32 * scale).round().max(1.0) as u32,
    )
}

/// Resolves an image click from the reserved key range.
pub fn image_for_click(id: usize) -> Option<ImageTarget> {
    image_links()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .by_id
        .get(&id)
        .cloned()
}

/// Remove Discord's thumbnail sizing and format hints while retaining CDN expiry/signature data.
pub fn full_resolution_url(url: &str) -> String {
    let Some((base, query)) = url.split_once('?') else {
        return url.to_owned();
    };
    let media_proxy = base.contains("media.discordapp.net/");
    let discord_assets = base.contains("cdn.discordapp.com/");
    if !media_proxy && !discord_assets {
        return url.to_owned();
    }
    let query = query
        .split('&')
        .filter(|part| {
            let key = part.split_once('=').map_or(*part, |(key, _)| key);
            !(key == "size" || (media_proxy && matches!(key, "width" | "height" | "format")))
        })
        .collect::<Vec<_>>()
        .join("&");
    if query.is_empty() {
        base.to_owned()
    } else {
        format!("{base}?{query}")
    }
}

/// Opens an image in the client's own image-capable modal surface, over the persistent log.
pub fn open_image(target: ImageTarget) {
    let scale = (2048.0 / target.width as f32)
        .min(2048.0 / target.height as f32)
        .min(1.0);
    let width = (target.width as f32 * scale).round().max(1.0) as u32;
    let height = (target.height as f32 * scale).round().max(1.0) as u32;
    *image_preview_url()
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = Some(target.url.clone());
    let modal = Modal::new("message_archive_image", "Image Preview")
        .image(target.url, width, height)
        .button(ModalButton::new("image-browser", "Open in Browser"))
        .button(ModalButton::new("close", "Close"));
    if let Err(error) = crate::ui::modal::SharedSink.open(OWNER, modal) {
        crate::log::Logger::from_env().log(&format!("message archive: image preview: {error}"));
    }
}

fn image_preview_url() -> &'static Mutex<Option<String>> {
    static URL: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    URL.get_or_init(|| Mutex::new(None))
}

pub fn open() {
    let modal = Modal::new(ID, TITLE)
        .field("filter", "Filter Messages")
        .button(ModalButton::new("deleted", TABS[0]).keep_open())
        .button(ModalButton::new("edited", TABS[1]).keep_open())
        .button(ModalButton::new("ghost", TABS[2]).keep_open())
        .button(ModalButton::new("sort", "Sort Oldest First").keep_open())
        .button(ModalButton::new("close", "Close").tone(ButtonTone::Corner))
        .button(ModalButton::new("newer", "Load newer 100").keep_open())
        .button(ModalButton::new("older", "Load older 100").keep_open());
    if let Err(error) = crate::ui::modal::SharedSink.open(OWNER, modal) {
        crate::log::Logger::from_env().log(&format!("message archive: {error}"));
    }
    refresh();
}

/// Consume this local surface's actions instead of sending them to a network plugin.
pub fn consume(event: &Outgoing) -> bool {
    match event {
        Outgoing::Action { plugin, action, .. } if plugin == OWNER => {
            if action == "image-browser" {
                if let Some(url) = image_preview_url()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .as_deref()
                {
                    crate::shell::open_url(url);
                }
                return true;
            }
            let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
            match action.as_str() {
                "deleted" => archive.tab = 0,
                "edited" => archive.tab = 1,
                "ghost" => archive.tab = 2,
                "sort" => archive.oldest = !archive.oldest,
                "newer" => archive.page = archive.page.saturating_sub(1),
                "older" => archive.page = archive.page.saturating_add(1),
                _ => {}
            }
            if matches!(action.as_str(), "deleted" | "edited" | "ghost" | "sort") {
                archive.page = 0;
            }
            true
        }
        Outgoing::Field { plugin, .. } | Outgoing::Closed { plugin, .. } => plugin == OWNER,
        _ => false,
    }
}

/// Read new complete entries off the render thread. The viewer never rewrites the archive.
fn refresh() {
    let offset = {
        let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
        if archive.busy
            || archive
                .checked
                .is_some_and(|last| last.elapsed() < Duration::from_secs(1))
        {
            return;
        }
        archive.busy = true;
        archive.checked = Some(Instant::now());
        archive.offset
    };
    let spawned = std::thread::Builder::new()
        .name("lunacord-archive-reader".into())
        .spawn(move || {
            let path = phoecord_transport::config::Paths::resolve()
                .plugin_dir("message_logger")
                .join("messages.jsonl");
            let result = read_tail(&path, offset);
            let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
            archive.busy = false;
            match result {
                Ok((offset, rows)) => {
                    archive.offset = offset;
                    archive.rows.extend(rows);
                    archive.error = None;
                }
                Err(error) => archive.error = Some(error),
            }
        });
    if let Err(error) = spawned {
        let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
        archive.busy = false;
        archive.error = Some(error.to_string());
    }
}

fn read_tail(path: &std::path::Path, mut offset: u64) -> Result<(u64, Vec<Value>), String> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok((offset, Vec::new()));
        }
        Err(error) => return Err(error.to_string()),
    };
    let mut reader = BufReader::new(file);
    reader
        .seek(SeekFrom::Start(offset))
        .map_err(|e| e.to_string())?;
    let mut rows = Vec::new();
    for _ in 0..2048 {
        let mut line = String::new();
        let bytes = reader.read_line(&mut line).map_err(|e| e.to_string())?;
        if bytes == 0 || !line.ends_with('\n') {
            break;
        }
        offset += bytes as u64;
        if let Ok(row) = serde_json::from_str(&line) {
            rows.push(row);
        }
    }
    Ok((offset, rows))
}

pub struct Snapshot {
    pub rows: Vec<Value>,
    pub first: usize,
    pub total: usize,
    pub can_newer: bool,
    pub can_older: bool,
    pub tab: usize,
    pub sort_label: &'static str,
    pub error: Option<String>,
}

pub fn snapshot(filter: &str) -> Snapshot {
    refresh();
    let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
    let filter = filter.trim().to_lowercase();
    let cache_is_current = archive.cached.as_ref().is_some_and(
        |(count, tab, oldest, cached_page, cached_filter, _)| {
            *count == archive.rows.len()
                && *tab == archive.tab
                && *oldest == archive.oldest
                && *cached_page == archive.page
                && *cached_filter == filter
        },
    );
    if !cache_is_current {
        let total = count_matches(&archive.rows, archive.tab, &filter);
        let pages = total.div_ceil(VISIBLE_LIMIT).max(1);
        archive.page = archive.page.min(pages - 1);
        let rows = select(
            &archive.rows,
            archive.tab,
            archive.oldest,
            &filter,
            archive.page,
        );
        archive.cached = Some((
            archive.rows.len(),
            archive.tab,
            archive.oldest,
            archive.page,
            filter.clone(),
            rows,
        ));
    }
    let rows = archive
        .cached
        .as_ref()
        .map(|cache| cache.5.clone())
        .unwrap_or_default();
    let total = count_matches(&archive.rows, archive.tab, &filter);
    let first = if total == 0 {
        0
    } else {
        archive.page * VISIBLE_LIMIT + 1
    };
    Snapshot {
        first,
        total,
        can_newer: archive.page > 0,
        can_older: first.saturating_add(rows.len()).saturating_sub(1) < total,
        rows,
        tab: archive.tab,
        sort_label: if archive.oldest {
            "Sort Newest First"
        } else {
            "Sort Oldest First"
        },
        error: archive.error.clone(),
    }
}

fn count_matches(rows: &[Value], tab: usize, filter: &str) -> usize {
    rows.iter()
        .filter(|row| {
            let selected = match tab {
                0 => row["kind"] == "deleted",
                1 => row["kind"] == "edited",
                _ => row["ghost_pinged"].as_bool() == Some(true),
            };
            selected && (filter.is_empty() || matches_filter(row, filter))
        })
        .count()
}

fn select(rows: &[Value], tab: usize, oldest: bool, filter: &str, page: usize) -> Vec<Value> {
    let filter = filter.trim().to_lowercase();
    let iter: Box<dyn Iterator<Item = &Value>> = if oldest {
        Box::new(rows.iter())
    } else {
        Box::new(rows.iter().rev())
    };
    iter.filter(|row| {
        let selected = match tab {
            0 => row["kind"] == "deleted",
            1 => row["kind"] == "edited",
            _ => row["ghost_pinged"].as_bool() == Some(true),
        };
        selected && (filter.is_empty() || matches_filter(row, &filter))
    })
    .skip(page * VISIBLE_LIMIT)
    .take(VISIBLE_LIMIT)
    .cloned()
    .collect()
}

fn matches_filter(row: &Value, needle: &str) -> bool {
    let contains =
        |value: Option<&str>| value.is_some_and(|value| value.to_lowercase().contains(needle));
    ["author", "content", "was", "time", "channel", "guild", "id"]
        .iter()
        .any(|key| contains(row[key].as_str()))
        || row["attachments"]
            .as_array()
            .is_some_and(|items| items.iter().any(|item| contains(item.as_str())))
}

pub fn author(row: &Value) -> String {
    row["message"]["author"]["global_name"]
        .as_str()
        .or_else(|| row["author"].as_str())
        .or_else(|| row["message"]["author"]["username"].as_str())
        .unwrap_or("Unknown user")
        .to_owned()
}

pub fn avatar(row: &Value) -> String {
    let user = &row["message"]["author"];
    match (user["id"].as_str(), user["avatar"].as_str()) {
        (Some(id), Some(hash))
            if id.bytes().all(|b| b.is_ascii_digit())
                && hash.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') =>
        {
            format!("https://cdn.discordapp.com/avatars/{id}/{hash}.png?size=64")
        }
        _ => "https://cdn.discordapp.com/embed/avatars/0.png".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tabs_filter_and_sort_the_persistent_entries() {
        let rows = vec![
            serde_json::json!({"kind":"deleted","content":"old","time":"2026-01-01"}),
            serde_json::json!({"kind":"deleted","content":"new","time":"2026-01-02","ghost_pinged":true}),
            serde_json::json!({"kind":"edited","content":"changed","time":"2026-01-03"}),
        ];
        assert_eq!(select(&rows, 0, false, "", 0)[0]["content"], "new");
        assert_eq!(select(&rows, 0, true, "", 0)[0]["content"], "old");
        assert_eq!(select(&rows, 1, true, "", 0).len(), 1);
        assert_eq!(select(&rows, 2, true, "", 0).len(), 1);
        assert_eq!(select(&rows, 0, true, "NEW", 0).len(), 1);
        assert_eq!(rows.len(), 3);
    }
    #[test]
    fn incomplete_entries_are_retried_without_duplicates() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        std::fs::write(&path, "{\"kind\":\"deleted\"}\n{\"kind\":").unwrap();
        let (offset, rows) = read_tail(&path, 0).unwrap();
        assert_eq!(rows.len(), 1);
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        writeln!(file, "\"edited\"}}").unwrap();
        let (end, next) = read_tail(&path, offset).unwrap();
        assert_eq!(next.len(), 1);
        assert!(read_tail(&path, end).unwrap().1.is_empty());
    }
}
