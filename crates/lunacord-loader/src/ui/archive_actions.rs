//! Compact, generation-tagged targets for the archive's right-click actions. No message or
//! image payload is copied into this registry; stale callbacks from another page are ignored.
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, Weak};

pub const CLICK_OFFSET: usize = 67 << 20;
const ROWS: usize = 100;
const GENERATIONS: usize = 256;

#[derive(Default)]
struct Targets {
    page: Option<Weak<[Value]>>,
    generation: usize,
    ids: HashMap<usize, u64>,
}
impl Targets {
    fn begin(&mut self, page: &Arc<[Value]>) {
        let page = Arc::downgrade(page);
        if self.page.as_ref().is_none_or(|old| !old.ptr_eq(&page)) {
            self.clear();
            self.page = Some(page);
        }
    }
    fn clear(&mut self) {
        self.ids.clear();
        self.page = None;
        self.generation = (self.generation + 1) % GENERATIONS;
    }
    fn register(&mut self, row: usize, id: u64) -> Option<usize> {
        if row >= ROWS || id == 0 {
            return None;
        }
        let key = self.generation * ROWS + row;
        self.ids.insert(key, id);
        Some(key)
    }
}
fn targets() -> &'static Mutex<Targets> {
    static TARGETS: OnceLock<Mutex<Targets>> = OnceLock::new();
    TARGETS.get_or_init(Mutex::default)
}
pub fn begin(page: &Arc<[Value]>) {
    targets()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .begin(page);
}
pub fn clear() {
    targets().lock().unwrap_or_else(|e| e.into_inner()).clear();
}
pub fn register(index: usize, row: &Value) -> Option<usize> {
    let id = row["id"]
        .as_u64()
        .or_else(|| row["id"].as_str()?.parse().ok())?;
    targets()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .register(index, id)
}
pub fn open(key: usize) {
    let id = targets()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .ids
        .get(&key)
        .copied();
    let Some(id) = id else {
        return;
    };
    let active = super::modal::shared()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .top_matches(super::message_archive::OWNER, super::message_archive::ID);
    if !active {
        return;
    }
    crate::worker::builtin_modal_action(
        lunacord_plugins::message_logger::PLUGIN_ID,
        lunacord_plugins::message_logger::ARCHIVE_PURGE_REQUEST,
        format!("menu:{id}"),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_replacement_and_close_reject_old_targets_without_retaining_media() {
        let mut links = Targets::default();
        let first: Arc<[Value]> = vec![serde_json::json!({"id":"1"})].into();
        links.begin(&first);
        let old = links.register(0, 1).unwrap();
        links.begin(&first);
        assert_eq!(links.ids.get(&old), Some(&1));
        let next: Arc<[Value]> = vec![serde_json::json!({"id":"2"})].into();
        links.begin(&next);
        let current = links.register(0, 2).unwrap();
        assert_ne!(old, current);
        assert!(!links.ids.contains_key(&old));
        assert_eq!(Arc::strong_count(&first), 1);
        assert_eq!(Arc::strong_count(&next), 1);
        links.clear();
        assert!(links.ids.is_empty());
        assert!(links.register(100, 3).is_none());
    }
}
