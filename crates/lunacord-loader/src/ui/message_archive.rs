//! MessageLogger's persistent archive, displayed by the client's existing modal surface.
use super::archive_store::{Span, Store};
use crate::ui::modal::{Outgoing, SharedSink};
use base64::Engine as _;
use lunacord_core::{ButtonTone, Modal, ModalButton};
use lunacord_transport::modal::ModalSink;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const OWNER: &str = "lunacord_message_archive";
pub const ID: &str = "message_archive";
pub const TITLE: &str = "Lunacord Phoenix — Message Logs";
pub const TABS: [&str; 3] = ["Deleted", "Edited", "Ghost Pinged"];
/// Image preview clicks share the modal route, above the regular modal sequence range and below
/// the title bar toolbox route.
pub const IMAGE_CLICK_OFFSET: usize = 64 << 20;
/// Archived author clicks open that user's Discord profile.
pub const PROFILE_CLICK_OFFSET: usize = 65 << 20;
/// URLs in saved message text share the modal's routed click base.
pub const LINK_CLICK_OFFSET: usize = 66 << 20;
/// Building client elements for thousands of archived messages on every keystroke/render can
/// freeze Discord. Keep the UI tree bounded; the archive on disk remains complete.
const VISIBLE_LIMIT: usize = 100;
const IMAGE_PAGE_LIMIT: usize = 12;
const PREVIEW_CONCURRENCY: usize = 4;

fn page_size(file_type: usize) -> usize {
    if file_type == 1 {
        IMAGE_PAGE_LIMIT
    } else {
        VISIBLE_LIMIT
    }
}

#[cfg(test)]
fn query_page_size(filter: &str) -> usize {
    let kind = filter
        .lines()
        .find_map(|line| {
            line.strip_prefix("type:")?
                .split_whitespace()
                .next()?
                .parse::<usize>()
                .ok()
        })
        .unwrap_or(0);
    page_size(kind)
}

struct PreviewPermit<'a>(&'a std::sync::atomic::AtomicUsize);
impl Drop for PreviewPermit<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    }
}
fn reserve_preview(active: &std::sync::atomic::AtomicUsize) -> Option<PreviewPermit<'_>> {
    let mut count = active.load(std::sync::atomic::Ordering::Acquire);
    loop {
        if count >= PREVIEW_CONCURRENCY {
            return None;
        }
        match active.compare_exchange_weak(
            count,
            count + 1,
            std::sync::atomic::Ordering::AcqRel,
            std::sync::atomic::Ordering::Acquire,
        ) {
            Ok(_) => return Some(PreviewPermit(active)),
            Err(current) => count = current,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct PageKey {
    tab: usize,
    oldest: bool,
    page: usize,
    filter: String,
    epoch: u64,
}

#[derive(Default)]
struct Archive {
    snapshot_len: Option<usize>,
    matched_total: usize,
    tab: usize,
    oldest: bool,
    page: usize,
    scroll_epoch: u64,
    data_epoch: u64,
    force_reindex: bool,
    start_at_bottom: bool,
    filters_open: bool,
    file_type: usize,
    messages_only: bool,
    cached: Option<(PageKey, Arc<[Value]>)>,
    desired: Option<PageKey>,
    cached_sources: Vec<(Span, Option<Span>)>,
    cached_epoch: u64,
    open: bool,
    busy: bool,
    checked: Option<Instant>,
    error: Option<String>,
}

impl Archive {
    fn request_epoch(&self) -> u64 {
        self.scroll_epoch.wrapping_add(self.data_epoch)
    }

    fn invalidate_page(&mut self) {
        // Cancel a worker that read the pre-deletion file, even if the next request uses
        // exactly the same filter/page. Keep the independent native scroll identity.
        self.data_epoch = self.data_epoch.wrapping_add(1);
        self.snapshot_len = None;
    }

    fn reopen(&mut self) {
        // The page payload is released on close, but the lightweight view state and native
        // scroll handle survive. Reuse their identity so loading the page does not re-anchor it.
        // Refresh the source window so messages logged while closed remain accessible.
        self.invalidate_page();
        self.open = true;
        self.checked = None;
    }

    fn navigate(&mut self, older: bool) {
        self.start_at_bottom = !older;
        self.page = if older {
            self.page.saturating_add(1)
        } else {
            self.page.saturating_sub(1)
        };
        self.scroll_epoch = self.scroll_epoch.wrapping_add(1);
    }
}

fn state() -> &'static Mutex<Archive> {
    static STATE: OnceLock<Mutex<Archive>> = OnceLock::new();
    STATE.get_or_init(|| Mutex::new(Archive::default()))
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
    by_id: HashMap<usize, ImageTarget>,
    by_source: HashMap<usize, (usize, usize, u32, u32)>,
    page: Option<Arc<[Value]>>,
}

fn image_links() -> &'static Mutex<ImageLinks> {
    static LINKS: OnceLock<Mutex<ImageLinks>> = OnceLock::new();
    LINKS.get_or_init(|| Mutex::new(ImageLinks::default()))
}

#[derive(Default)]
struct ProfileLinks {
    next: usize,
    saved: HashMap<usize, Value>,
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

/// The archive renders at most 100 rows. Reuse click slots instead of allocating a callback
/// for every historical URL ever viewed; every occurrence gets its own element identity.
pub fn begin_frame(page: &Arc<[Value]>) {
    #[cfg(all(native_hooks, feature = "dll"))]
    super::archive_actions::begin(page);
    let mut images = image_links().lock().unwrap_or_else(|e| e.into_inner());
    if !images
        .page
        .as_ref()
        .is_some_and(|old| Arc::ptr_eq(old, page))
    {
        *images = ImageLinks::default();
        images.page = Some(page.clone());
    }
    images.next = 0;
    drop(images);
    *profile_links().lock().unwrap_or_else(|e| e.into_inner()) = ProfileLinks::default();
    *link_targets().lock().unwrap_or_else(|e| e.into_inner()) = LinkTargets::default();
}

pub fn register_link(url: &str) -> Option<usize> {
    if !crate::shell::may_open(url) {
        return None;
    }
    let mut links = link_targets().lock().unwrap_or_else(|e| e.into_inner());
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
    links.next = links.next.wrapping_add(1).max(1);
    let id = links.next;
    links.by_id.insert(id, user_id.to_owned());
    Some(id)
}

pub fn register_archived_profile(row: &Value) -> usize {
    let author = author_identity(row);
    let mut links = profile_links().lock().unwrap_or_else(|e| e.into_inner());
    links.next += 1;
    let id = links.next;
    if let Some(user_id) = author["id"].as_str() {
        links.by_id.insert(id, user_id.to_owned());
    }
    links.saved.insert(id, author);
    id
}

pub fn open_profile_click(id: usize) {
    let (user, saved) = {
        let links = profile_links().lock().unwrap_or_else(|e| e.into_inner());
        (links.by_id.get(&id).cloned(), links.saved.get(&id).cloned())
    };
    if let Some(user) = user {
        open_profile(
            &user,
            saved.unwrap_or_else(|| serde_json::json!({"id":user})),
        );
    } else if let Some(author) = saved {
        show_profile(&author, None);
    }
}

#[derive(Default)]
struct AuthorCache {
    by_id: HashMap<String, Value>,
    by_username: HashMap<String, Option<String>>,
    by_alias: HashMap<String, Option<String>>,
}

fn author_cache() -> &'static Mutex<AuthorCache> {
    static AUTHORS: OnceLock<Mutex<AuthorCache>> = OnceLock::new();
    AUTHORS.get_or_init(Mutex::default)
}

fn raw_author(row: &Value) -> Value {
    let mut author = row["message"]["author"]
        .as_object()
        .cloned()
        .unwrap_or_default();
    if author.get("id").is_none_or(Value::is_null) {
        let id = row["author_id"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| row["author_id"].as_u64().map(|id| id.to_string()));
        if let Some(id) = id {
            author.insert("id".into(), id.into());
        }
    } else if let Some(id) = author["id"].as_u64() {
        author.insert("id".into(), id.to_string().into());
    }
    for key in ["username", "avatar"] {
        if !author.contains_key(key) && row[key].is_string() {
            author.insert(key.into(), row[key].clone());
        }
    }
    if !author.contains_key("global_name") && row["author"].is_string() {
        author.insert("global_name".into(), row["author"].clone());
    }
    Value::Object(author)
}

fn author_identity(row: &Value) -> Value {
    let mut own = raw_author(row);
    let cache = author_cache().lock().unwrap_or_else(|e| e.into_inner());
    let id = own["id"]
        .as_str()
        .map(str::to_owned)
        .or_else(|| {
            let username = own["username"].as_str()?.to_ascii_lowercase();
            cache.by_username.get(&username)?.clone()
        })
        .or_else(|| {
            let alias = own["global_name"].as_str()?.to_lowercase();
            cache.by_alias.get(&alias)?.clone()
        });
    if let Some(cached) = id.and_then(|id| cache.by_id.get(&id)) {
        for (key, value) in cached.as_object().into_iter().flatten() {
            if own.get(key).is_none_or(Value::is_null) {
                own[key] = value.clone();
            }
        }
    }
    own
}

fn remember_authors(rows: &[Value]) {
    let mut cache = author_cache().lock().unwrap_or_else(|e| e.into_inner());
    for row in rows {
        let author = raw_author(row);
        if let Some(id) = author["id"].as_str() {
            if let Some(username) = author["username"].as_str() {
                cache
                    .by_username
                    .entry(username.to_ascii_lowercase())
                    .and_modify(|saved| {
                        if saved.as_deref() != Some(id) {
                            *saved = None;
                        }
                    })
                    .or_insert_with(|| Some(id.to_owned()));
            }
            for alias in [author["global_name"].as_str(), author["username"].as_str()]
                .into_iter()
                .flatten()
            {
                cache
                    .by_alias
                    .entry(alias.to_lowercase())
                    .and_modify(|saved| {
                        if saved.as_deref() != Some(id) {
                            *saved = None;
                        }
                    })
                    .or_insert_with(|| Some(id.to_owned()));
            }
            let cached = cache
                .by_id
                .entry(id.to_owned())
                .or_insert_with(|| serde_json::json!({}));
            for (key, value) in author.as_object().into_iter().flatten() {
                if !value.is_null() {
                    cached[key] = value.clone();
                }
            }
        }
    }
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

/// Shows the archived user inside Phoenix, without delegating to Windows URI handlers.
fn open_profile(user_id: &str, saved: Value) {
    let user_id = user_id.to_owned();
    show_profile(&saved, None);
    let opened_seq = crate::ui::modal::with_shared(|modals| modals.top().map(|top| top.seq));
    let _ = std::thread::Builder::new()
        .name("lunacord-archive-profile".into())
        .spawn(move || {
            let Some(user) = user_id.parse::<u64>().ok() else {
                return;
            };
            let Ok(pipe) = crate::pipe::current_pipe_name() else {
                return;
            };
            if let Ok(crate::ipc::Msg::ProfileData {
                body: Some(body), ..
            }) = crate::pipe::request(&pipe, &crate::ipc::Msg::ProfileGet { id: 1, user })
                && let Ok(profile) = serde_json::from_str::<Value>(&body)
            {
                let user = merged_profile_user(&saved, &profile["user"]);
                if crate::ui::modal::with_shared(|modals| modals.top().map(|top| top.seq))
                    == opened_seq
                {
                    show_profile(&user, Some(&profile));
                }
            }
        });
}

fn merged_profile_user(saved: &Value, fetched: &Value) -> Value {
    let mut user = saved.as_object().cloned().unwrap_or_default();
    for (key, value) in fetched.as_object().into_iter().flatten() {
        if !value.is_null() && value.as_str().is_none_or(|s| !s.is_empty()) {
            user.insert(key.clone(), value.clone());
        }
    }
    Value::Object(user)
}

fn show_profile(user: &Value, profile: Option<&Value>) {
    let name = user["global_name"]
        .as_str()
        .or_else(|| user["username"].as_str())
        .unwrap_or("User profile");
    let mut modal = Modal::new("archive_profile", name);
    modal = modal.image(avatar_for_author(user, 256), 128, 128);
    if let Some(username) = user["username"].as_str() {
        modal = modal.text(username);
    }
    if let Some(profile) = profile {
        for key in ["pronouns", "bio"] {
            if let Some(text) = profile["user_profile"][key]
                .as_str()
                .or_else(|| user[key].as_str())
                .filter(|text| !text.is_empty())
            {
                modal = modal.text(text);
            }
        }
        if let Some(friends) = profile["mutual_friends"].as_array() {
            modal = modal.text(format!("{} mutual friends", friends.len()));
        }
        if let Some(guilds) = profile["mutual_guilds"].as_array() {
            modal = modal.text(format!("{} mutual servers", guilds.len()));
        }
    } else if user["id"].as_str().is_none() {
        modal = modal.text(
            "This saved entry did not record a user ID. Current profile details are unavailable.",
        );
    } else {
        modal = modal.text("Saved profile details.");
    }
    let _ = SharedSink.open(OWNER, modal.button(ModalButton::new("close", "Close")));
}

/// Registers a full-resolution image target and returns its stable click id.
pub fn register_image(url: &str, width: u32, height: u32) -> usize {
    let (width, height) = image_dimensions(width, height, 640);
    let mut links = image_links().lock().unwrap_or_else(|e| e.into_inner());
    links.next = links.next.wrapping_add(1).max(1);
    let id = links.next;
    let source = (url.as_ptr() as usize, url.len(), width, height);
    if url.starts_with("data:image/") && links.by_source.get(&id) == Some(&source) {
        return id;
    }
    let target = ImageTarget {
        url: full_resolution_url(url),
        width: width.clamp(1, 2048),
        height: height.clamp(1, 2048),
    };
    links.by_source.insert(id, source);
    links.by_id.insert(id, target);
    id
}

/// Check previews off the UI thread so failed/expired requests show a useful state.
pub fn preview_status(url: &str) -> Option<bool> {
    if url.is_empty() {
        return Some(false);
    }
    if url.starts_with("data:image/") {
        return Some(true);
    }
    static STATUS: OnceLock<Mutex<HashMap<String, Option<bool>>>> = OnceLock::new();
    let statuses = STATUS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut status = statuses.lock().unwrap_or_else(|e| e.into_inner());
    if status.len() >= 512 {
        status.retain(|_, ready| ready.is_none());
    }
    if let Some(status) = status.get(url) {
        return *status;
    }
    static ACTIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let permit = reserve_preview(&ACTIVE)?;
    status.insert(url.to_owned(), None);
    drop(status);
    let url = url.to_owned();
    let failed_url = url.clone();
    let spawned = std::thread::Builder::new()
        .name("lunacord-image-check".into())
        .spawn(move || {
            let _permit = permit;
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(10)))
                .proxy(None)
                .build()
                .into();
            let ready = match agent.head(&url).call() {
                Ok(_) => true,
                Err(ureq::Error::StatusCode(405)) => true,
                Err(_) => false,
            };
            statuses
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(url, Some(ready));
        });
    if spawned.is_err() {
        statuses
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&failed_url);
    }
    None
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
    if !target.url.starts_with(LOCAL_IMAGE) {
        show_image(target);
        return;
    }
    static ACTIVE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    if ACTIVE
        .compare_exchange(
            0,
            1,
            std::sync::atomic::Ordering::AcqRel,
            std::sync::atomic::Ordering::Acquire,
        )
        .is_err()
    {
        return;
    }
    let permit = PreviewPermit(&ACTIVE);
    let _ = std::thread::Builder::new()
        .name("lunacord-archive-image".into())
        .spawn(move || {
            let _permit = permit;
            match read_saved_image(&archive_path(), &target.url) {
                Ok(url) => {
                    if state().lock().unwrap_or_else(|e| e.into_inner()).open {
                        show_image(ImageTarget { url, ..target });
                    }
                }
                Err(error) => crate::log::Logger::from_env()
                    .log(&format!("message archive: saved image: {error}")),
            }
        });
}

fn read_saved_image(path: &std::path::Path, reference: &str) -> Result<String, String> {
    let parts: Vec<_> = reference
        .strip_prefix(LOCAL_IMAGE)
        .ok_or("invalid saved image reference")?
        .split(':')
        .collect();
    if parts.len() != 4 {
        return Err("invalid saved image reference".into());
    }
    let number = |at: usize| {
        parts[at]
            .parse::<u64>()
            .map_err(|_| "invalid saved image reference".to_owned())
    };
    let span = Span {
        offset: number(0)?,
        bytes: number(1)?,
    };
    let kind = number(2)?;
    let slot = usize::try_from(number(3)?).map_err(|_| "invalid image slot")?;
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let row = super::archive_store::read(&mut file, span)?;
    if kind == 3 {
        let key = if slot % 2 == 0 { "image" } else { "thumbnail" };
        return row["embeds"][slot / 2][key]["archived_data"]
            .as_str()
            .filter(|url| url.starts_with("data:image/"))
            .map(str::to_owned)
            .ok_or_else(|| "saved embed image is unavailable".into());
    }
    if kind == 2 {
        return row["attachments"][slot]
            .as_str()
            .filter(|url| url.starts_with("data:image/"))
            .map(str::to_owned)
            .ok_or_else(|| "saved image is unavailable".into());
    }
    let item = if kind == 1 {
        &row["attachments"][slot]
    } else {
        &row["message"]["attachments"][slot]
    };
    item["archived_data"]
        .as_str()
        .or_else(|| item["url"].as_str())
        .filter(|url| url.starts_with("data:image/"))
        .map(str::to_owned)
        .ok_or_else(|| "saved image is unavailable".into())
}

fn show_image(target: ImageTarget) {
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
        .button(ModalButton::new("image-browser", "Open in Browser").keep_open())
        .button(ModalButton::new("image-download", "Download").keep_open())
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
    {
        let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
        archive.reopen();
    }
    let modal = Modal::new(ID, TITLE)
        .field("filter", "Filter Messages")
        .field("username", "Username (account username, not display name)")
        .button(ModalButton::new("deleted", TABS[0]).keep_open())
        .button(ModalButton::new("edited", TABS[1]).keep_open())
        .button(ModalButton::new("ghost", TABS[2]).keep_open())
        .button(ModalButton::new("sort", "Sort Oldest First").keep_open())
        .button(ModalButton::new("close", "Close").tone(ButtonTone::Corner))
        .button(ModalButton::new("newer", "Load newer 100").keep_open())
        .button(ModalButton::new("older", "Load older 100").keep_open())
        .button(ModalButton::new("filters", "Filters").keep_open())
        .button(ModalButton::new("type-0", "Any").keep_open())
        .button(ModalButton::new("type-1", "Image").keep_open())
        .button(ModalButton::new("type-2", "Video").keep_open())
        .button(ModalButton::new("type-3", "Audio").keep_open())
        .button(ModalButton::new("type-4", "Document").keep_open())
        .button(ModalButton::new("type-5", "Other file").keep_open())
        .button(ModalButton::new("messages-only", "Messages only").keep_open());
    if let Err(error) = crate::ui::modal::SharedSink.open(OWNER, modal) {
        crate::log::Logger::from_env().log(&format!("message archive: {error}"));
    }
}

/// Consume this local surface's actions instead of sending them to a network plugin.
pub fn consume(event: &Outgoing) -> bool {
    match event {
        Outgoing::Action { plugin, action, .. } if plugin == OWNER => {
            if matches!(action.as_str(), "image-browser" | "image-download") {
                if let Some(url) = image_preview_url()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .as_deref()
                {
                    if action == "image-download" {
                        let name = url
                            .split('?')
                            .next()
                            .unwrap_or(url)
                            .rsplit('/')
                            .next()
                            .unwrap_or("image.png");
                        if let Some((mime, encoded)) = url
                            .strip_prefix("data:image/")
                            .and_then(|data| data.split_once(","))
                        {
                            let mime = mime.split(';').next().unwrap_or("");
                            let extension = match mime {
                                "png" => "png",
                                "jpeg" => "jpg",
                                "gif" => "gif",
                                "webp" => "webp",
                                "avif" => "avif",
                                "bmp" => "bmp",
                                _ => "png",
                            };
                            if let Ok(bytes) =
                                base64::engine::general_purpose::STANDARD.decode(encoded)
                            {
                                #[cfg(windows)]
                                crate::download::save_bytes_as(
                                    bytes,
                                    &format!("archived-image.{extension}"),
                                );
                            }
                            return true;
                        }
                        let name = crate::download::file_name(name);
                        #[cfg(windows)]
                        crate::download::save_as(url, &name);
                        #[cfg(not(windows))]
                        crate::download::start(url, &name);
                    } else {
                        crate::shell::open_url(url);
                    }
                }
                return true;
            }
            let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
            if matches!(
                action.as_str(),
                "deleted" | "edited" | "ghost" | "sort" | "messages-only"
            ) || action.starts_with("type-")
            {
                archive.scroll_epoch = archive.scroll_epoch.wrapping_add(1);
            }
            match action.as_str() {
                "filters" => archive.filters_open = !archive.filters_open,
                action if action.starts_with("type-") => {
                    archive.file_type = action[5..].parse::<usize>().unwrap_or(0).min(5);
                    archive.page = 0;
                    archive.start_at_bottom = false;
                    archive.scroll_epoch = archive.scroll_epoch.wrapping_add(1);
                    archive.cached = None;
                }
                "messages-only" => {
                    archive.messages_only = !archive.messages_only;
                    archive.page = 0;
                    archive.start_at_bottom = false;
                    archive.scroll_epoch = archive.scroll_epoch.wrapping_add(1);
                    archive.cached = None;
                }
                "deleted" => archive.tab = 0,
                "edited" => archive.tab = 1,
                "ghost" => archive.tab = 2,
                "sort" => archive.oldest = !archive.oldest,
                "newer" => archive.navigate(false),
                "older" => archive.navigate(true),
                _ => {}
            }
            if matches!(action.as_str(), "deleted" | "edited" | "ghost" | "sort") {
                archive.page = 0;
                archive.start_at_bottom = false;
            }
            true
        }
        Outgoing::Closed {
            plugin,
            modal,
            reason,
        } if plugin == OWNER => {
            if modal == ID {
                release_page();
            } else if modal == "message_archive_image"
                && *reason != lunacord_core::CloseReason::Replaced
            {
                *image_preview_url()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) = None;
            }
            true
        }
        Outgoing::Field { plugin, .. } => plugin == OWNER,
        _ => false,
    }
}

fn archive_path() -> std::path::PathBuf {
    lunacord_transport::config::Paths::resolve()
        .plugin_dir("message_logger")
        .join("messages.jsonl")
}

/// Small filter fields only: no JSON trees, embeds, image bytes or thumbnails in this index.
struct EntryMeta {
    kind: u8,
    ghost: bool,
    bot: bool,
    visible: bool,
    text_only: bool,
    files: u8,
    author_id: Option<Box<str>>,
    alias: Box<str>,
    username: Box<str>,
    fields: Box<[Box<str>]>,
}

impl EntryMeta {
    fn new(row: &Value) -> Self {
        let author = raw_author(row);
        let mut fields: Vec<Box<str>> =
            ["author", "content", "was", "time", "channel", "guild", "id"]
                .iter()
                .filter_map(|key| row[key].as_str())
                .map(|s| s.to_lowercase().into_boxed_str())
                .collect();
        if let Some(items) = row["attachments"].as_array() {
            fields.extend(
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .filter(|s| !s.starts_with("data:"))
                    .map(|s| s.to_lowercase().into_boxed_str()),
            );
        }
        Self {
            kind: match row["kind"].as_str() {
                Some("deleted") => 0,
                Some("edited") => 1,
                _ => 3,
            },
            ghost: row["ghost_pinged"].as_bool() == Some(true),
            bot: author["bot"].as_bool() == Some(true)
                || row["author_bot"].as_bool() == Some(true)
                || row["message"]["webhook_id"].is_string(),
            visible: has_visible_content(row),
            text_only: has_text_only_content(row),
            files: (1..=5).fold(0, |bits, kind| {
                bits | if has_file_type(row, kind) {
                    1 << kind
                } else {
                    0
                }
            }),
            author_id: author["id"].as_str().map(Into::into),
            alias: author["global_name"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .into_boxed_str(),
            username: row["message"]["author"]["username"]
                .as_str()
                .or_else(|| row["username"].as_str())
                .unwrap_or("")
                .to_ascii_lowercase()
                .into_boxed_str(),
            fields: fields.into_boxed_slice(),
        }
    }

    fn matches(&self, tab: usize, query: &Query, authors: &AuthorCache) -> bool {
        let id = self
            .author_id
            .as_deref()
            .or_else(|| authors.by_alias.get(self.alias.as_ref())?.as_deref());
        let bot = self.bot
            || id
                .and_then(|id| authors.by_id.get(id))
                .is_some_and(|a| a["bot"].as_bool() == Some(true));
        !bot && self.visible
            && (if tab == 2 {
                self.kind == 0 && self.ghost
            } else {
                self.kind as usize == tab
            })
            && (query.username.is_empty() || self.username.as_ref() == query.username)
            && (query.kind == 0 || (query.kind <= 5 && self.files & (1 << query.kind) != 0))
            && (!query.messages_only || self.text_only)
            && (query.needle.is_empty()
                || self
                    .fields
                    .iter()
                    .any(|field| field.contains(&query.needle)))
    }
}

struct Query {
    username: String,
    kind: usize,
    messages_only: bool,
    needle: String,
}

impl Query {
    fn parse(filter: &str) -> Self {
        let normalized = filter.trim().to_lowercase();
        let (username, remaining) = if let Some(query) = normalized.strip_prefix("username:") {
            query.split_once('\n').unwrap_or((query, ""))
        } else {
            ("", normalized.as_str())
        };
        let mut kind = 0;
        let mut messages_only = false;
        let mut terms = Vec::new();
        let mut metadata = true;
        let mut read_type = false;
        for line in remaining.lines() {
            if metadata
                && !read_type
                && let Some(value) = line.strip_prefix("type:")
            {
                read_type = true;
                let (value, text) = value.split_once(' ').unwrap_or((value, ""));
                kind = value.parse().unwrap_or(0);
                if !text.is_empty() {
                    terms.push(text);
                }
            } else if metadata
                && read_type
                && let Some(value) = line.strip_prefix("messages-only:")
            {
                messages_only = value == "true";
                metadata = false;
            } else {
                metadata = false;
                if !line.is_empty() {
                    terms.push(line);
                }
            }
        }
        Self {
            username: username.to_owned(),
            kind,
            messages_only,
            needle: terms.join(" "),
        }
    }
}

fn store() -> &'static Mutex<Store<EntryMeta>> {
    static STORE: OnceLock<Mutex<Store<EntryMeta>>> = OnceLock::new();
    STORE.get_or_init(Mutex::default)
}

fn release_page() {
    let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
    archive.open = false;
    drop(archive);
    clear_page_payload();
}

/// A completed permanent removal invalidates the disk-backed page without changing the
/// native scroll identity. The worker will reindex the replacement file off the UI thread.
pub fn invalidate() {
    let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
    archive.invalidate_page();
    archive.force_reindex = true;
    drop(archive);
    clear_page_payload();
    crate::ui::modal::request_redraw();
}

fn clear_page_payload() {
    let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
    archive.desired = None;
    archive.cached = None;
    archive.cached_sources.clear();
    archive.checked = None;
    drop(archive);
    #[cfg(all(native_hooks, feature = "dll"))]
    super::archive_actions::clear();
    *image_links().lock().unwrap_or_else(|e| e.into_inner()) = ImageLinks::default();
    *profile_links().lock().unwrap_or_else(|e| e.into_inner()) = ProfileLinks::default();
    *link_targets().lock().unwrap_or_else(|e| e.into_inner()) = LinkTargets::default();
    *image_preview_url()
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
}

/// Only compact metadata is retained between pages; all disk I/O, filtering and image decoding
/// happen on this worker. A new request supersedes an old page without blocking Discord.
fn refresh(key: PageKey) {
    let (frozen, force_reindex) = {
        let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
        let changed = archive.desired.as_ref() != Some(&key);
        archive.desired = Some(key.clone());
        if !archive.open
            || archive.busy
            || (!changed
                && archive
                    .checked
                    .is_some_and(|last| last.elapsed() < Duration::from_secs(1)))
        {
            return;
        }
        archive.busy = true;
        archive.checked = Some(Instant::now());
        (
            archive.snapshot_len,
            std::mem::take(&mut archive.force_reindex),
        )
    };
    let spawned = std::thread::Builder::new()
        .name("lunacord-archive-reader".into())
        .spawn(move || {
            let result = (|| {
                let path = archive_path();
                let mut store = store().lock().unwrap_or_else(|e| e.into_inner());
                if force_reindex {
                    store.invalidate();
                }
                store.refresh(&path, |row| {
                    remember_authors(std::slice::from_ref(row));
                    EntryMeta::new(row)
                })?;
                let epoch = store.epoch;
                let frozen = if state()
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .cached_epoch
                    == epoch
                {
                    frozen
                } else {
                    None
                };
                let visible = frozen
                    .unwrap_or(store.records.len())
                    .min(store.records.len());
                let query = Query::parse(&key.filter);
                let authors = author_cache().lock().unwrap_or_else(|e| e.into_inner());
                let matches: Vec<usize> = store.records[..visible]
                    .iter()
                    .enumerate()
                    .filter_map(|(index, row)| {
                        row.meta.matches(key.tab, &query, &authors).then_some(index)
                    })
                    .collect();
                drop(authors);
                let limit = page_size(query.kind);
                let page = key.page.min(matches.len().div_ceil(limit).max(1) - 1);
                let current = {
                    let archive = state().lock().unwrap_or_else(|e| e.into_inner());
                    archive.open && archive.desired.as_ref() == Some(&key)
                };
                if !current {
                    return Ok((visible, matches.len(), page, Vec::new(), epoch, None));
                }
                let chosen: Vec<_> = if key.oldest {
                    matches
                        .iter()
                        .skip(page * limit)
                        .take(limit)
                        .copied()
                        .collect()
                } else {
                    matches
                        .iter()
                        .rev()
                        .skip(page * limit)
                        .take(limit)
                        .copied()
                        .collect()
                };
                let sources: Vec<_> = chosen
                    .iter()
                    .map(|&index| {
                        let row = &store.records[index];
                        (row.source, row.patch)
                    })
                    .collect();
                let already_cached = {
                    let archive = state().lock().unwrap_or_else(|e| e.into_inner());
                    archive
                        .cached
                        .as_ref()
                        .is_some_and(|(saved, _)| saved == &key)
                        && archive.cached_sources == sources
                        && archive.cached_epoch == epoch
                };
                if already_cached {
                    return Ok((visible, matches.len(), page, sources, epoch, None));
                }
                let mut rows = Vec::new();
                let mut budget = PAGE_PREVIEW_BYTES;
                if !matches.is_empty() {
                    let mut file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
                    for index in chosen {
                        let current = state().lock().unwrap_or_else(|e| e.into_inner());
                        if !current.open || current.desired.as_ref() != Some(&key) {
                            return Ok((visible, matches.len(), page, Vec::new(), epoch, None));
                        }
                        drop(current);
                        let (mut row, source, patched) = store.row(&mut file, index)?;
                        prepare_page_media(&mut row, source, patched, &mut budget);
                        rows.push(row);
                    }
                }
                Ok::<_, String>((
                    visible,
                    matches.len(),
                    page,
                    sources,
                    epoch,
                    Some(Arc::<[Value]>::from(rows)),
                ))
            })();
            let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
            archive.busy = false;
            if archive.open && archive.desired.as_ref() == Some(&key) {
                match result {
                    Ok((visible, total, page, sources, epoch, rows)) => {
                        archive.snapshot_len = Some(visible);
                        archive.matched_total = total;
                        archive.page = page;
                        if let Some(rows) = rows {
                            let mut saved = key;
                            saved.page = page;
                            archive.desired = Some(saved.clone());
                            archive.cached_sources = sources;
                            archive.cached_epoch = epoch;
                            archive.cached = Some((saved, rows));
                        }
                        archive.error = None;
                    }
                    Err(error) => archive.error = Some(error),
                }
            } else {
                archive.checked = None;
            }
            drop(archive);
            crate::ui::modal::request_redraw();
        });
    if let Err(error) = spawned {
        let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
        archive.busy = false;
        archive.force_reindex |= force_reindex;
        archive.error = Some(error.to_string());
    }
}

/// Page snapshots keep thumbnails, not embedded originals. Clicks carry a small disk reference.
const PAGE_PREVIEW_BYTES: usize = 16 * 1024 * 1024;
const LOCAL_IMAGE: &str = "lunacord-archive-image:";

fn prepare_page_media(row: &mut Value, source: Span, patched: bool, budget: &mut usize) {
    let reference = |slot, kind| {
        format!(
            "{LOCAL_IMAGE}{}:{}:{kind}:{slot}",
            source.offset, source.bytes
        )
    };
    if let Some(items) = row["message"]["attachments"].as_array_mut() {
        for item in items {
            if item["archived_data"].is_null()
                && let Some(url) = item["url"]
                    .as_str()
                    .filter(|url| url.starts_with("data:image/"))
            {
                item["archived_data"] = url.to_owned().into();
            }
        }
    }
    prepare_media(row);
    if let Some(items) = row["message"]["attachments"].as_array_mut() {
        for (index, item) in items.iter_mut().enumerate() {
            if item["archived_data"].is_string() {
                let saved = reference(index, u8::from(patched));
                if item["url"]
                    .as_str()
                    .is_some_and(|url| url.starts_with("data:"))
                {
                    item["url"] = saved.clone().into();
                }
                item["archive_original"] = saved.into();
                item.as_object_mut().unwrap().remove("archived_data");
            }
            if let Some(preview) = item["archive_preview"].as_str() {
                if preview.len() <= *budget {
                    *budget -= preview.len();
                } else {
                    item.as_object_mut().unwrap().remove("archive_preview");
                }
            }
        }
    }
    if let Some(embeds) = row["message"]["embeds"].as_array_mut() {
        for (index, embed) in embeds.iter_mut().enumerate() {
            for (offset, key) in ["image", "thumbnail"].iter().enumerate() {
                let item = &mut embed[*key];
                if let Some(data) = item["archived_data"].as_str() {
                    if let Some(preview) = thumbnail(data).filter(|p| p.len() <= *budget) {
                        *budget -= preview.len();
                        item["archive_preview"] = preview.into();
                    }
                    item["archive_original"] = reference(index * 2 + offset, 3).into();
                    item.as_object_mut().unwrap().remove("archived_data");
                }
            }
        }
    }
    // Older archives sometimes put an inline image directly in the top-level URL list.
    // Normalize it into the same bounded preview + original-on-disk representation.
    if row["message"]["attachments"]
        .as_array()
        .is_none_or(Vec::is_empty)
    {
        let mut items = Vec::new();
        if let Some(urls) = row["attachments"].as_array_mut() {
            for (slot, url) in urls.iter_mut().enumerate() {
                if let Some(original) = url.as_str().filter(|url| url.starts_with("data:image/")) {
                    let preview = thumbnail(original).filter(|preview| preview.len() <= *budget);
                    let saved = reference(slot, 2);
                    let mut item = serde_json::json!({"url":saved, "archive_original":saved,
                        "filename":"archived-image.png", "content_type":"image/png"});
                    if let Some(preview) = preview {
                        *budget -= preview.len();
                        item["archive_preview"] = preview.into();
                    }
                    *url = saved.into();
                    items.push(item);
                }
            }
        }
        if !items.is_empty() {
            row["message"]["attachments"] = items.into();
        }
    } else {
        let links: Vec<_> = row["message"]["attachments"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|item| item["url"].as_str().map(|url| Value::String(url.into())))
            .collect();
        if !links.is_empty() {
            row["attachments"] = links.into();
        }
    }
}

/// Generate thumbnails only for the requested page, with a bounded per-image decode.
fn thumbnail(url: &str) -> Option<String> {
    let (_, encoded) = url.split_once(',')?;
    if encoded.len() > 24 * 1024 * 1024 {
        return None;
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .ok()?;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let image = reader.decode().ok()?.thumbnail(380, 280);
    let mut png = std::io::Cursor::new(Vec::new());
    image.write_to(&mut png, image::ImageFormat::Png).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png.into_inner())
    ))
}

fn prepare_media(row: &mut Value) {
    let patch = row["kind"] == "media-cache";
    let attachments = if patch {
        &mut row["attachments"]
    } else {
        &mut row["message"]["attachments"]
    };
    if let Some(items) = attachments.as_array_mut() {
        for item in items {
            if let Some(preview) = item["archived_data"].as_str().and_then(thumbnail) {
                item["archive_preview"] = preview.into();
            }
        }
    }
    if !patch && let Some(items) = row["message"]["attachments"].as_array() {
        let links: Vec<Value> = items
            .iter()
            .filter_map(|item| item["url"].as_str().map(|url| Value::String(url.into())))
            .collect();
        if !links.is_empty() {
            row["attachments"] = links.into();
        }
    }
}

pub struct Snapshot {
    pub page_size: usize,
    pub scroll_epoch: u64,
    pub loading: bool,
    pub start_at_bottom: bool,
    pub filters_open: bool,
    pub file_type: usize,
    pub messages_only: bool,
    pub rows: Arc<[Value]>,
    pub first: usize,
    pub total: usize,
    pub can_newer: bool,
    pub can_older: bool,
    pub tab: usize,
    pub sort_label: &'static str,
    pub error: Option<String>,
}

pub fn snapshot(filter: &str, username: &str) -> Snapshot {
    let key = {
        let mut archive = state().lock().unwrap_or_else(|e| e.into_inner());
        let filter = format!(
            "username:{}\ntype:{}\nmessages-only:{}\n{}",
            username.trim().trim_start_matches('@').to_ascii_lowercase(),
            archive.file_type,
            archive.messages_only,
            filter.trim().to_lowercase()
        );
        if archive
            .desired
            .as_ref()
            .is_some_and(|saved| saved.filter != filter)
        {
            archive.page = 0;
            archive.start_at_bottom = false;
            archive.scroll_epoch = archive.scroll_epoch.wrapping_add(1);
        }
        PageKey {
            tab: archive.tab,
            oldest: archive.oldest,
            page: archive.page,
            filter,
            epoch: archive.request_epoch(),
        }
    };
    refresh(key.clone());
    let archive = state().lock().unwrap_or_else(|e| e.into_inner());
    let rows = archive
        .cached
        .as_ref()
        .filter(|(saved, _)| saved == &key)
        .map(|(_, rows)| rows.clone())
        .unwrap_or_default();
    let loading = archive
        .cached
        .as_ref()
        .is_none_or(|(saved, _)| saved != &key);
    let total = if loading { 0 } else { archive.matched_total };
    let page_size = page_size(archive.file_type);
    let first = if total == 0 {
        0
    } else {
        archive.page * page_size + 1
    };
    Snapshot {
        page_size,
        scroll_epoch: archive.scroll_epoch,
        loading,
        start_at_bottom: archive.start_at_bottom,
        filters_open: archive.filters_open,
        file_type: archive.file_type,
        messages_only: archive.messages_only,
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

#[cfg(test)]
fn count_matches(rows: &[Value], tab: usize, filter: &str) -> usize {
    let authors = author_cache().lock().unwrap_or_else(|e| e.into_inner());
    rows.iter()
        .filter(|row| {
            if bot_author(row, &authors) || !has_visible_content(row) {
                return false;
            }
            let selected = match tab {
                0 => row["kind"] == "deleted",
                1 => row["kind"] == "edited",
                _ => row["kind"] == "deleted" && row["ghost_pinged"].as_bool() == Some(true),
            };
            selected && (filter.is_empty() || matches_filter(row, filter))
        })
        .count()
}

#[cfg(test)]
fn select(rows: &[Value], tab: usize, oldest: bool, filter: &str, page: usize) -> Vec<Value> {
    let authors = author_cache().lock().unwrap_or_else(|e| e.into_inner());
    let filter = filter.trim().to_lowercase();
    let limit = query_page_size(&filter);
    let iter: Box<dyn Iterator<Item = &Value>> = if oldest {
        Box::new(rows.iter())
    } else {
        Box::new(rows.iter().rev())
    };
    iter.filter(|row| {
        if bot_author(row, &authors) || !has_visible_content(row) {
            return false;
        }
        let selected = match tab {
            0 => row["kind"] == "deleted",
            1 => row["kind"] == "edited",
            _ => row["kind"] == "deleted" && row["ghost_pinged"].as_bool() == Some(true),
        };
        selected && (filter.is_empty() || matches_filter(row, &filter))
    })
    .skip(page * limit)
    .take(limit)
    .cloned()
    .collect()
}

/// Filter only the viewer. The append-only file and deleted messages kept in DMs stay intact.
/// Older sparse records can inherit a bot flag from another saved entry with the same ID.
#[cfg(test)]
fn bot_author(row: &Value, authors: &AuthorCache) -> bool {
    let author = raw_author(row);
    let id = author["id"].as_str().map(str::to_owned).or_else(|| {
        let alias = author["global_name"].as_str()?.to_lowercase();
        authors.by_alias.get(&alias)?.clone()
    });
    author["bot"].as_bool() == Some(true)
        || row["author_bot"].as_bool() == Some(true)
        || row["message"]["webhook_id"].is_string()
        || id
            .and_then(|id| authors.by_id.get(&id))
            .is_some_and(|a| a["bot"].as_bool() == Some(true))
}

fn has_visible_content(row: &Value) -> bool {
    [
        row["content"].as_str(),
        row["was"].as_str(),
        row["message"]["content"].as_str(),
    ]
    .into_iter()
    .flatten()
    .any(|text| !text.trim().is_empty())
        || [
            &row["attachments"],
            &row["message"]["attachments"],
            &row["message"]["embeds"],
            &row["message"]["sticker_items"],
        ]
        .into_iter()
        .any(|items| items.as_array().is_some_and(|a| !a.is_empty()))
}

#[cfg(test)]
fn matches_filter(row: &Value, needle: &str) -> bool {
    let (username, remaining) = if let Some(query) = needle.strip_prefix("username:") {
        let (username, remaining) = query.split_once('\n').unwrap_or((query, ""));
        (Some(username), remaining)
    } else {
        (None, needle)
    };
    if username.is_some_and(|username| {
        !username.is_empty()
            && !row["message"]["author"]["username"]
                .as_str()
                .or_else(|| row["username"].as_str())
                .is_some_and(|actual| actual.eq_ignore_ascii_case(username))
    }) {
        return false;
    }

    let mut kind = 0;
    let mut messages_only = false;
    let mut terms = Vec::new();
    let mut reading_metadata = true;
    let mut read_type = false;
    for line in remaining.lines() {
        if reading_metadata
            && !read_type
            && let Some(value) = line.strip_prefix("type:")
        {
            read_type = true;
            let (value, text) = value.split_once(' ').unwrap_or((value, ""));
            kind = value.parse::<usize>().unwrap_or(0);
            if !text.is_empty() {
                terms.push(text);
            }
        } else if reading_metadata
            && read_type
            && let Some(value) = line.strip_prefix("messages-only:")
        {
            messages_only = value == "true";
            reading_metadata = false;
        } else {
            reading_metadata = false;
            if !line.is_empty() {
                terms.push(line);
            }
        }
    }
    let needle = terms.join(" ");
    if kind != 0 && !has_file_type(row, kind) {
        return false;
    }
    if messages_only && !has_text_only_content(row) {
        return false;
    }
    if needle.is_empty() {
        return true;
    }

    let contains =
        |value: Option<&str>| value.is_some_and(|value| value.to_lowercase().contains(&needle));
    ["author", "content", "was", "time", "channel", "guild", "id"]
        .iter()
        .any(|key| contains(row[key].as_str()))
        || row["attachments"]
            .as_array()
            .is_some_and(|items| items.iter().any(|item| contains(item.as_str())))
}

/// Keep entries with text and without attachments, embeds, or stickers so media does not crowd
/// the Messages only view.
fn has_text_only_content(row: &Value) -> bool {
    let message = &row["message"];
    let has_text = [
        row["content"].as_str(),
        row["was"].as_str(),
        message["content"].as_str(),
    ]
    .into_iter()
    .flatten()
    .any(|text| !text.trim().is_empty());
    if !has_text {
        return false;
    }
    let has_media = [
        &row["attachments"],
        &message["attachments"],
        &message["embeds"],
        &message["sticker_items"],
    ]
    .into_iter()
    .any(|items| items.as_array().is_some_and(|items| !items.is_empty()));
    !has_media
}

pub fn has_file_type(row: &Value, kind: usize) -> bool {
    fn classify(name: &str, mime: &str) -> usize {
        // Large inline archived images must be classified from their short MIME header,
        // never lowercased or scanned as multi-megabyte filenames on the render thread.
        if let Some(data) = name.strip_prefix("data:") {
            let mime = data.split(';').next().unwrap_or("");
            return if mime.starts_with("image/") {
                1
            } else if mime.starts_with("video/") {
                2
            } else if mime.starts_with("audio/") {
                3
            } else {
                5
            };
        }
        let name = name.split('?').next().unwrap_or(name).to_lowercase();
        let ext = name.rsplit('.').next().unwrap_or("");
        if mime.starts_with("image/")
            || matches!(
                ext,
                "png" | "jpg" | "jpeg" | "gif" | "webp" | "avif" | "bmp"
            )
        {
            1
        } else if mime.starts_with("video/") || matches!(ext, "mp4" | "webm" | "mov" | "mkv") {
            2
        } else if mime.starts_with("audio/")
            || matches!(ext, "mp3" | "wav" | "ogg" | "flac" | "m4a")
        {
            3
        } else if matches!(
            ext,
            "pdf" | "txt" | "doc" | "docx" | "csv" | "xlsx" | "json"
        ) {
            4
        } else {
            5
        }
    }
    row["message"]["attachments"]
        .as_array()
        .is_some_and(|items| {
            items.iter().any(|item| {
                classify(
                    item["filename"]
                        .as_str()
                        .or_else(|| item["url"].as_str())
                        .unwrap_or(""),
                    item["content_type"].as_str().unwrap_or(""),
                ) == kind
            })
        })
        || row["attachments"].as_array().is_some_and(|items| {
            items
                .iter()
                .any(|item| classify(item.as_str().unwrap_or(""), "") == kind)
        })
        || row["message"]["embeds"].as_array().is_some_and(|items| {
            items.iter().any(|item| match kind {
                1 => {
                    let gif = item["type"].as_str() == Some("gifv");
                    let video = item["video"].is_object() || item["type"].as_str() == Some("video");
                    (gif || !video) && (item["image"].is_object() || item["thumbnail"].is_object())
                }
                2 => item["video"].is_object(),
                _ => false,
            })
        })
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
    row["archived_avatar"]
        .as_str()
        .filter(|url| url.starts_with("data:image/") && url.len() <= 512 * 1024)
        .map(str::to_owned)
        .unwrap_or_else(|| avatar_for_author(&author_identity(row), 64))
}

fn avatar_for_author(user: &Value, size: usize) -> String {
    if let (Some(id), Some(hash)) = (user["id"].as_str(), user["avatar"].as_str())
        && id.bytes().all(|byte| byte.is_ascii_digit())
        && !hash.is_empty()
        && hash
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return format!("https://cdn.discordapp.com/avatars/{id}/{hash}.png?size={size}");
    }
    let index = user["id"]
        .as_str()
        .and_then(|id| id.parse::<u64>().ok())
        .map_or(0, |id| (id >> 22) % 6);
    format!("https://cdn.discordapp.com/embed/avatars/{index}.png")
}

#[cfg(test)]
mod tests {
    #[test]
    fn saved_avatar_and_embed_expand_from_disk_without_a_remote_url() {
        use super::*;
        let mut png = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(2, 2)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        let original = format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png.into_inner())
        );
        let row = serde_json::json!({"id":"88","kind":"deleted","message":{"author":{"id":"123","avatar":"old"},"embeds":[{"image":{"url":"https://cdn.discordapp.com/expired.png"}}]}});
        let patch = serde_json::json!({"id":"88","kind":"media-cache","attachments":[],"embeds":[{"image":{"url":"https://cdn.discordapp.com/expired.png","archived_data":original}}],"archived_avatar":original});
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        std::fs::write(&path, format!("{row}\n{patch}\n")).unwrap();
        let mut store = Store::default();
        store.refresh(&path, |_| ()).unwrap();
        let (mut page, source, patched) = store
            .row(&mut std::fs::File::open(&path).unwrap(), 0)
            .unwrap();
        assert_eq!(avatar(&page), original);
        page["message"]["author"]["avatar"] = "new_profile".into();
        assert_eq!(avatar(&page), original);
        let mut budget = PAGE_PREVIEW_BYTES;
        prepare_page_media(&mut page, source, patched, &mut budget);
        let image = &page["message"]["embeds"][0]["image"];
        assert!(image["archived_data"].is_null());
        assert!(image["archive_preview"].is_string());
        assert_eq!(
            read_saved_image(&path, image["archive_original"].as_str().unwrap()).unwrap(),
            original
        );
    }

    #[test]
    fn invalidating_rejects_an_old_worker_without_resetting_native_scroll() {
        let mut archive = super::Archive {
            scroll_epoch: 17,
            data_epoch: 4,
            snapshot_len: Some(100),
            page: 3,
            ..super::Archive::default()
        };
        let old = archive.request_epoch();
        archive.invalidate_page();
        assert_ne!(old, archive.request_epoch());
        assert_eq!(archive.scroll_epoch, 17);
        assert_eq!(archive.page, 3);
        assert_eq!(archive.snapshot_len, None);
    }

    #[test]
    fn reopening_keeps_the_page_filter_options_and_native_scroll_identity() {
        let mut archive = super::Archive {
            snapshot_len: Some(500),
            tab: 1,
            page: 3,
            oldest: true,
            filters_open: true,
            file_type: 1,
            scroll_epoch: 17,
            ..super::Archive::default()
        };
        archive.reopen();
        assert!(archive.open);
        assert_eq!(archive.snapshot_len, None);
        assert_eq!(
            (archive.tab, archive.page, archive.scroll_epoch),
            (1, 3, 17)
        );
        assert!(archive.oldest && archive.filters_open);
        assert_eq!(archive.file_type, 1);
    }

    #[test]
    fn compact_index_matches_existing_filters_without_retaining_media() {
        use super::*;
        let rows = vec![
            serde_json::json!({"id":"11","kind":"deleted","author":"One","content":"hello world","ghost_pinged":true,"message":{"author":{"id":"1","username":"one"},"attachments":[{"filename":"a.png","archived_data":format!("data:image/png;base64,{}", "A".repeat(1024 * 1024))}]}}),
            serde_json::json!({"id":"12","kind":"edited","author":"Two","content":"second","was":"hello","message":{"author":{"id":"2","username":"two"}}}),
            serde_json::json!({"id":"13","kind":"deleted","content":"bot","message":{"author":{"bot":true}}}),
            serde_json::json!({"id":"14","kind":"deleted","content":"text only"}),
        ];
        let metadata: Vec<_> = rows.iter().map(EntryMeta::new).collect();
        let authors = AuthorCache::default();
        for filter in [
            "",
            "hello",
            "username:one\ntype:1",
            "type:1",
            "type:2",
            "type:0\nmessages-only:true",
            "username:two\ntype:0\nhello",
        ] {
            for tab in 0..3 {
                let query = Query::parse(filter);
                let indices: Vec<_> = metadata
                    .iter()
                    .enumerate()
                    .filter_map(|(at, meta)| meta.matches(tab, &query, &authors).then_some(at))
                    .collect();
                let expected = select(&rows, tab, true, filter, 0);
                assert_eq!(
                    indices
                        .iter()
                        .map(|&at| rows[at].clone())
                        .collect::<Vec<_>>(),
                    expected,
                    "{tab}: {filter}"
                );
            }
        }
        assert!(
            metadata[0]
                .fields
                .iter()
                .map(|field| field.len())
                .sum::<usize>()
                < 100
        );
    }

    #[test]
    fn page_keeps_bounded_previews_and_resolves_full_originals_from_disk() {
        use super::*;
        let image = image::DynamicImage::new_rgb8(400, 300);
        let mut png = std::io::Cursor::new(Vec::new());
        image.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let original = format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png.into_inner())
        );
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        let row = serde_json::json!({"id":"123","kind":"deleted","content":"saved sender","message":{"attachments":[{"url":"https://cdn.discordapp.com/a.png","archived_data":original}]}});
        let bytes = format!("{row}\n");
        std::fs::write(&path, &bytes).unwrap();
        let source = Span {
            offset: 0,
            bytes: bytes.len() as u64,
        };
        let mut page = row.clone();
        let mut budget = PAGE_PREVIEW_BYTES;
        prepare_page_media(&mut page, source, false, &mut budget);
        let item = &page["message"]["attachments"][0];
        assert!(item["archived_data"].is_null());
        assert!(item["archive_preview"].is_string());
        assert_eq!(
            read_saved_image(&path, item["archive_original"].as_str().unwrap()).unwrap(),
            original
        );
        let mut no_budget = row;
        prepare_page_media(&mut no_budget, source, false, &mut 0);
        assert!(no_budget["message"]["attachments"][0]["archive_preview"].is_null());
        assert_eq!(
            read_saved_image(
                &path,
                no_budget["message"]["attachments"][0]["archive_original"]
                    .as_str()
                    .unwrap()
            )
            .unwrap(),
            original
        );
        assert_eq!(
            std::fs::read_to_string(path).unwrap(),
            bytes,
            "opening a page never rewrites saved originals"
        );
    }

    #[test]
    fn patched_originals_and_legacy_inline_images_expand_after_paging() {
        use super::*;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        let original = "data:image/png;base64,AQID";
        let deleted = serde_json::json!({"kind":"deleted","id":"123","author":"sender","message":{"attachments":[{"url":"https://example.com/a.png"}]}});
        let patch = serde_json::json!({"kind":"media-cache","id":"123","attachments":[{"url":"https://example.com/a.png","archived_data":original}]});
        let legacy = serde_json::json!({"kind":"deleted","id":"456","attachments":[original]});
        let bytes = format!("{deleted}\n{patch}\n{legacy}\n");
        std::fs::write(&path, &bytes).unwrap();
        let mut index = Store::default();
        index.refresh(&path, EntryMeta::new).unwrap();
        assert_eq!(index.records.len(), 2);
        let mut file = std::fs::File::open(&path).unwrap();
        for at in 0..2 {
            let (mut row, source, patched) = index.row(&mut file, at).unwrap();
            prepare_page_media(&mut row, source, patched, &mut 0);
            let item = &row["message"]["attachments"][0];
            assert_eq!(
                read_saved_image(&path, item["archive_original"].as_str().unwrap()).unwrap(),
                original
            );
            assert!(!row.to_string().contains(original));
        }
    }

    #[test]
    fn ghost_tab_needs_both_a_deletion_and_a_recorded_ping() {
        let rows = vec![
            serde_json::json!({"kind":"deleted","ghost_pinged":true,"content":"ping"}),
            serde_json::json!({"kind":"edited","ghost_pinged":true,"content":"edit"}),
            serde_json::json!({"kind":"deleted","ghost_pinged":false,"content":"ordinary"}),
        ];
        assert_eq!(super::count_matches(&rows, 2, ""), 1);
        assert_eq!(super::select(&rows, 2, false, "", 0), [rows[0].clone()]);
    }

    #[test]
    fn image_pages_bound_render_work_without_losing_matches() {
        let rows: Vec<_> = (0..35)
            .map(|id| {
                serde_json::json!({
                    "id":id,"kind":"deleted","content":"image",
                    "message":{"attachments":[{"filename":"picture.png"}]}
                })
            })
            .collect();
        let pages: Vec<_> = (0..3)
            .map(|page| super::select(&rows, 0, true, "type:1", page))
            .collect();
        assert_eq!(pages.iter().map(Vec::len).collect::<Vec<_>>(), [12, 12, 11]);
        assert_eq!(pages.into_iter().flatten().collect::<Vec<_>>(), rows);
        assert_eq!(super::select(&rows, 0, true, "type:0", 0).len(), 35);
    }

    #[test]
    fn preview_checks_are_bounded_and_release_capacity() {
        let active = std::sync::atomic::AtomicUsize::new(0);
        let mut permits: Vec<_> = (0..super::PREVIEW_CONCURRENCY)
            .map(|_| super::reserve_preview(&active).unwrap())
            .collect();
        assert!(super::reserve_preview(&active).is_none());
        permits.pop();
        let permit = super::reserve_preview(&active).unwrap();
        drop(permits);
        drop(permit);
        assert_eq!(active.load(std::sync::atomic::Ordering::Acquire), 0);
    }

    #[test]
    fn image_filter_excludes_video_posters_but_keeps_gifs_and_saved_images() {
        let row = serde_json::json!({"message":{"embeds":[{
            "type":"video","video":{"url":"https://example.com/a.mp4"},
            "thumbnail":{"url":"https://example.com/a.jpg"}
        }]}});
        assert!(!super::has_file_type(&row, 1));
        let mut gif = row;
        gif["message"]["embeds"][0]["type"] = serde_json::json!("gifv");
        assert!(super::has_file_type(&gif, 1));
        let image =
            serde_json::json!({"message":{"attachments":[{"url":"data:image/png;base64,AAAA"}]}});
        assert!(super::has_file_type(&image, 1));
    }
    use super::*;
    #[test]
    fn archived_previews_are_small_and_original_bytes_are_retained() {
        let image = image::DynamicImage::new_rgb8(4000, 3000);
        let mut png = std::io::Cursor::new(Vec::new());
        image.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let original = format!(
            "data:image/png;base64,{}",
            base64::engine::general_purpose::STANDARD.encode(png.into_inner())
        );
        let mut row = serde_json::json!({"kind":"deleted","attachments":[original],"message":{"attachments":[{"url":"https://cdn.discordapp.com/original.png","archived_data":original}]}});
        prepare_media(&mut row);
        assert_eq!(
            row["attachments"][0],
            "https://cdn.discordapp.com/original.png"
        );
        let item = &row["message"]["attachments"][0];
        assert_eq!(item["archived_data"], original);
        let preview = item["archive_preview"]
            .as_str()
            .unwrap()
            .split_once(',')
            .unwrap()
            .1;
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(preview)
            .unwrap();
        let image = image::load_from_memory(&bytes).unwrap();
        assert!(image.width() <= 380 && image.height() <= 280);
    }
    #[test]
    fn an_id_only_profile_response_keeps_saved_identity() {
        let saved = serde_json::json!({"id":"123", "username":"actual_username", "global_name":"Display", "avatar":"hash"});
        let merged = merged_profile_user(
            &saved,
            &serde_json::json!({"id":"123", "username":"", "avatar":null}),
        );
        assert_eq!(merged, saved);
        let updated = merged_profile_user(&saved, &serde_json::json!({"username":"new_username"}));
        assert_eq!(updated["username"], "new_username");
        assert_eq!(updated["avatar"], "hash");
    }

    #[test]
    fn closing_a_saved_profile_returns_to_the_same_archive_modal() {
        crate::ui::modal::set_available(true);
        SharedSink.open(OWNER, Modal::new(ID, TITLE)).unwrap();
        let seq = crate::ui::modal::with_shared(|m| m.top().unwrap().seq);
        let click =
            register_archived_profile(&serde_json::json!({"author":"profile overlay regression"}));
        open_profile_click(click);
        assert_eq!(
            crate::ui::modal::with_shared(|m| m.top().unwrap().title.clone()),
            "profile overlay regression"
        );
        SharedSink.close(OWNER, "archive_profile");
        assert_eq!(crate::ui::modal::with_shared(|m| m.top().unwrap().seq), seq);
        SharedSink.close(OWNER, ID);
        crate::ui::modal::set_available(false);
    }

    #[test]
    fn newer_batches_start_at_bottom_and_older_batches_at_top() {
        let mut archive = Archive::default();
        archive.navigate(true);
        assert!(!archive.start_at_bottom);
        archive.navigate(false);
        assert!(archive.start_at_bottom);
    }

    #[test]
    fn legacy_bot_rows_and_empty_entries_are_hidden() {
        remember_authors(&[
            serde_json::json!({"message":{"author":{"id":"legacy-bot-test", "username":"unique_test_bot", "global_name":"Legacy Test Bot", "bot":true, "avatar":"saved-avatar"}}}),
        ]);
        let legacy = serde_json::json!({"kind":"deleted", "author":"Legacy Test Bot", "content":"saved bot text"});
        assert!(select(std::slice::from_ref(&legacy), 0, false, "", 0).is_empty());
        assert_eq!(author_identity(&legacy)["id"], "legacy-bot-test");
        assert_eq!(author_identity(&legacy)["avatar"], "saved-avatar");
        assert!(!has_visible_content(
            &serde_json::json!({"author":"Unknown", "content":"   "})
        ));
        assert!(has_visible_content(
            &serde_json::json!({"message":{"attachments":[{"url":"https://example.com/image.png"}]}})
        ));
    }
    #[test]
    fn bots_stay_saved_but_never_appear_in_viewer_tabs_or_counts() {
        let rows = vec![
            serde_json::json!({"kind":"deleted","content":"bot DM","message":{"author":{"id":"900001","bot":true}}}),
            serde_json::json!({"kind":"edited","ghost_pinged":true,"message":{"author":{"id":"900002","bot":true}}}),
            serde_json::json!({"kind":"deleted","content":"human","message":{"author":{"id":"900003","bot":false}}}),
        ];
        assert_eq!(count_matches(&rows, 0, ""), 1);
        assert_eq!(select(&rows, 0, false, "", 0), vec![rows[2].clone()]);
        assert_eq!(count_matches(&rows, 1, ""), 0);
        assert_eq!(count_matches(&rows, 2, ""), 0);
        assert!(select(&rows, 0, true, "bot DM", 0).is_empty());
        assert_eq!(
            rows[0]["content"], "bot DM",
            "viewer filtering keeps saved DM data"
        );
        let mut authors = AuthorCache::default();
        authors
            .by_id
            .insert("900001".into(), serde_json::json!({"bot":true}));
        assert!(bot_author(
            &serde_json::json!({"author_id":"900001"}),
            &authors
        ));
        assert!(!bot_author(
            &serde_json::json!({"author":"same display name"}),
            &authors
        ));
    }
    #[test]
    fn switching_batches_gets_a_fresh_scroll_identity_even_when_returning() {
        let mut archive = Archive::default();
        let original = archive.scroll_epoch;
        archive.navigate(true);
        assert_eq!(archive.page, 1);
        assert_ne!(archive.scroll_epoch, original);
        let older_scroll = archive.scroll_epoch;
        archive.navigate(false);
        assert_eq!(archive.page, 0);
        assert_ne!(archive.scroll_epoch, older_scroll);
        let returned_scroll = archive.scroll_epoch;
        archive.navigate(false);
        assert_eq!(archive.page, 0);
        assert_ne!(archive.scroll_epoch, returned_scroll);
    }

    #[test]
    fn author_ids_and_avatar_metadata_survive_partial_records() {
        let id = "991234567891234567";
        remember_authors(&[
            serde_json::json!({"message":{"author":{"id":id,"username":"actual_user","avatar":"abc123"}}}),
        ]);
        let partial = serde_json::json!({"author_id":id,"author":"Display alias"});
        let recovered = author_identity(&partial);
        assert_eq!(recovered["id"], id);
        assert_eq!(recovered["username"], "actual_user");
        let only_username = serde_json::json!({"username":"ACTUAL_USER","author":"Alias"});
        assert_eq!(author_identity(&only_username)["id"], id);
        assert!(avatar(&partial).contains("/avatars/991234567891234567/abc123.png"));
        assert_eq!(
            raw_author(&serde_json::json!({"author_id":1234,"message":{"author":{"id":null}}}))["id"],
            "1234"
        );
        let unknown = raw_author(&serde_json::json!({"author":"Dreamy"}));
        assert_eq!(unknown["global_name"], "Dreamy");
        assert!(unknown["id"].is_null());
        assert!(avatar_for_author(&unknown, 64).contains("/embed/avatars/"));
    }
    #[test]
    fn username_filter_matches_only_exact_account_username() {
        let rows = vec![
            serde_json::json!({"kind":"deleted","content":"hello","message":{"author":{"username":"man3400","global_name":"Arbaz"},"attachments":[{"filename":"picture.png"}]}}),
            serde_json::json!({"kind":"deleted","content":"hello","message":{"author":{"username":"anotheruser","global_name":"man3400"}}}),
            serde_json::json!({"kind":"deleted","content":"hello","author":"man3400"}),
        ];
        let query = "username:MAN3400\ntype:1 hello";
        assert_eq!(select(&rows, 0, false, query, 0).len(), 1);
        assert_eq!(count_matches(&rows, 0, query), 1);
        assert!(select(&rows, 0, false, "username:Arbaz\ntype:0", 0).is_empty());
        assert!(select(&rows, 0, false, "username:man34\ntype:0", 0).is_empty());
        assert_eq!(select(&rows, 0, false, "username:\ntype:0", 0).len(), 3);
    }
    #[test]
    fn archive_click_slots_reuse_frame_budget_and_distinguish_duplicate_images() {
        let page: Arc<[Value]> = vec![serde_json::json!({"page":0})].into();
        begin_frame(&page);
        let first = register_image("https://cdn.discordapp.com/test.png", 320, 240);
        let duplicate = register_image("https://cdn.discordapp.com/test.png", 320, 240);
        assert_ne!(first, duplicate);
        let data = format!("data:image/png;base64,{}", "A".repeat(2 * 1024 * 1024));
        let id = register_image(&data, 320, 240);
        let pointer = image_links().lock().unwrap().by_id[&id].url.as_ptr();
        begin_frame(&page);
        register_image("https://cdn.discordapp.com/test.png", 320, 240);
        register_image("https://cdn.discordapp.com/test.png", 320, 240);
        assert_eq!(register_image(&data, 320, 240), id);
        assert_eq!(
            image_links().lock().unwrap().by_id[&id].url.as_ptr(),
            pointer,
            "cached image bytes must not be copied every frame"
        );
        for n in 0..6000 {
            let page: Arc<[Value]> = vec![serde_json::json!({"page":n})].into();
            begin_frame(&page);
            let url = format!("https://cdn.discordapp.com/{n}.png");
            let id = register_image(&url, 320, 240);
            assert_eq!(id, 1);
            assert_eq!(image_for_click(id).unwrap().url, url);
            let link = register_link(&url).unwrap();
            assert_eq!(link_for_click(link).as_deref(), Some(url.as_str()));
            let profile = register_profile("123456789").unwrap();
            assert_eq!(profile_for_click(profile).as_deref(), Some("123456789"));
        }
    }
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
    fn file_type_filters_combine_with_text_and_tabs() {
        let rows = vec![
            serde_json::json!({"kind":"deleted","content":"holiday", "message":{"attachments":[{"filename":"photo.bin", "content_type":"image/jpeg"}]}}),
            serde_json::json!({"kind":"deleted","content":"holiday", "attachments":["https://cdn.discordapp.com/a.mp4?ex=1"]}),
            serde_json::json!({"kind":"edited","content":"holiday", "message":{"embeds":[{"image":{"url":"https://example.com/image"}}]}}),
        ];
        assert_eq!(select(&rows, 0, false, "type:1 holiday", 0).len(), 1);
        assert_eq!(select(&rows, 0, false, "type:2 holiday", 0).len(), 1);
        assert!(select(&rows, 0, false, "type:1 missing", 0).is_empty());
        assert_eq!(select(&rows, 1, false, "type:1 holiday", 0).len(), 1);
        assert_eq!(select(&rows, 0, false, "type:0 ", 0).len(), 2);
    }
    #[test]
    fn incomplete_entries_are_retried_without_duplicates() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("messages.jsonl");
        std::fs::write(&path, "{\"kind\":\"deleted\"}\n{\"kind\":").unwrap();
        let mut index = Store::default();
        index.refresh(&path, EntryMeta::new).unwrap();
        assert_eq!(index.records.len(), 1);
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        writeln!(file, "\"edited\"}}").unwrap();
        assert!(index.refresh(&path, EntryMeta::new).unwrap());
        assert_eq!(index.records.len(), 2);
        assert!(!index.refresh(&path, EntryMeta::new).unwrap());
        assert_eq!(index.records.len(), 2);
    }
}
