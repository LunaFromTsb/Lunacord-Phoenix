//! A local, one-use typed confirmation, not an account authenticator or Discord 2FA.
use super::*;
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::sync::atomic::AtomicU64;
use std::time::{Duration, Instant};

pub(crate) const MODAL: &str = ARCHIVE_PURGE_MODAL;
pub(crate) const REQUEST: &str = ARCHIVE_PURGE_REQUEST;
pub(super) struct Pending {
    id: u64,
    account: Option<u64>,
    code: String,
    typed: String,
    expires: Instant,
}

fn code(id: u64) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    const ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
    let mut hash = RandomState::new().build_hasher();
    hash.write_u64(id);
    hash.write_u64(NEXT.fetch_add(1, Ordering::Relaxed));
    let mut bits = hash.finish();
    (0..8)
        .map(|_| {
            let c = ALPHABET[(bits % ALPHABET.len() as u64) as usize] as char;
            bits /= ALPHABET.len() as u64;
            c
        })
        .collect()
}

impl MessageLogger {
    pub(super) fn load_purged(&self, host: &mut dyn Host, st: &mut State) -> bool {
        if st.purges_loaded {
            return true;
        }
        match host.purged_data(LOG_FILE) {
            Ok(ids) => {
                st.purged.extend(ids);
                st.purges_loaded = true;
                true
            }
            Err(error) => {
                if !st.purge_error_said {
                    st.purge_error_said = true;
                    host.notify(
                        "MessageLogger",
                        &host.t("purge-unavailable", &[("why", &error)]),
                    );
                }
                false
            }
        }
    }

    fn ask_permanent(&self, host: &mut dyn Host, st: &mut State, id: u64, error: Option<&str>) {
        if id == 0 {
            return;
        }
        let pending = Pending {
            id,
            account: host.self_id(),
            code: code(id),
            typed: String::new(),
            expires: Instant::now() + Duration::from_secs(300),
        };
        let mut modal = Modal::new(MODAL, host.t("purge-title", &[]))
            .with(ModalItem::Text(host.t("purge-body", &[])))
            .with(ModalItem::Text(
                host.t("purge-message-id", &[("id", &id.to_string())]),
            ))
            .with(ModalItem::Text(
                host.t("purge-code", &[("code", &pending.code)]),
            ))
            .field("code", host.t("purge-field", &[]))
            .button(
                ModalButton::new("confirm", host.t("purge-confirm", &[]))
                    .tone(ButtonTone::Danger)
                    .keep_open(),
            )
            .button(ModalButton::new("cancel", host.t("confirm-cancel", &[])));
        if let Some(error) = error {
            modal = modal.with(ModalItem::Text(error.into()));
        }
        st.pending_purge = Some(pending);
        if let Err(error) = host.open_modal(modal) {
            st.pending_purge = None;
            host.notify(
                "MessageLogger",
                &host.t("purge-unavailable", &[("why", &error)]),
            );
        }
    }

    /// Called by the modal delivery worker, never the native render thread. No missing modal,
    /// empty field, stale account, expired code or dismissed confirmation may erase a record.
    pub(super) fn permanent_event(
        &self,
        host: &mut dyn Host,
        s: &Settings,
        st: &mut State,
        event: &UiEvent<'_>,
    ) -> bool {
        match event {
            UiEvent::ModalAction {
                modal: REQUEST,
                action,
            } => {
                if let Some(id) = action
                    .strip_prefix("menu:")
                    .and_then(|id| id.parse::<u64>().ok())
                    .filter(|id| *id != 0)
                {
                    let modal = Modal::new(REQUEST, host.t("purge-menu-title", &[]))
                        .with(ModalItem::Muted(
                            host.t("purge-message-id", &[("id", &id.to_string())]),
                        ))
                        .button(
                            ModalButton::new(format!("request:{id}"), host.t("purge-confirm", &[]))
                                .tone(ButtonTone::Danger),
                        )
                        .button(ModalButton::new("cancel", host.t("confirm-cancel", &[])));
                    if let Err(error) = host.open_modal(modal) {
                        host.notify(
                            "MessageLogger",
                            &host.t("purge-unavailable", &[("why", &error)]),
                        );
                    }
                } else if let Some(id) = action
                    .strip_prefix("request:")
                    .and_then(|id| id.parse::<u64>().ok())
                {
                    self.ask_permanent(host, st, id, None);
                }
            }
            UiEvent::ModalField {
                modal: MODAL,
                field: "code",
                value,
            } => {
                if let Some(pending) = &mut st.pending_purge {
                    pending.typed = value.chars().take(32).collect();
                }
            }
            UiEvent::ModalAction {
                modal: MODAL,
                action: "confirm",
            } => {
                let Some(mut pending) = st.pending_purge.take() else {
                    return true;
                };
                if pending.expires <= Instant::now() || pending.account != host.self_id() {
                    host.close_modal(MODAL);
                    host.notify("MessageLogger", &host.t("purge-expired", &[]));
                    return true;
                }
                if std::mem::take(&mut pending.typed).trim() != pending.code {
                    let id = pending.id;
                    let error = host.t("purge-wrong", &[]);
                    self.ask_permanent(host, st, id, Some(&error));
                    return true;
                }
                let result = host.purge_data(LOG_FILE, &[pending.id]);
                // A partial I/O failure may already have durably suppressed the ID. Honor
                // that suppression in memory while offering a fresh-code retry for cleanup.
                if let Ok(ids) = host.purged_data(LOG_FILE) {
                    st.purged.extend(ids);
                }
                if result.is_ok() || st.purged.contains(&pending.id) {
                    st.purged.insert(pending.id);
                    self.forget(host, s, st, pending.id);
                    self.marks.forget(pending.id);
                    st.cache.pop(pending.id);
                    st.dropped.retain(|id| *id != pending.id);
                    st.redraw
                        .retain(|row| row.id_at(&["id"]) != Some(pending.id));
                    self.lined
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .remove(&pending.id);
                }
                match result {
                    Ok(_) => {
                        host.close_modal(MODAL);
                        host.notify("MessageLogger", &host.t("purge-complete", &[]));
                    }
                    Err(error) => {
                        let error = host.t("purge-failed", &[("why", &error)]);
                        self.ask_permanent(host, st, pending.id, Some(&error));
                    }
                }
            }
            UiEvent::ModalAction {
                modal: MODAL,
                action: "cancel",
            } => {
                st.pending_purge = None;
                host.close_modal(MODAL);
            }
            UiEvent::ModalClosed {
                modal: MODAL,
                reason,
            } => {
                if *reason != lunacord_core::CloseReason::Replaced {
                    st.pending_purge = None;
                }
            }
            _ => return false,
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct H {
        account: Option<u64>,
        unavailable: bool,
        fail: bool,
        modals: Vec<Modal>,
        calls: Vec<u64>,
        removed: Vec<u64>,
        closed: Vec<String>,
        notes: Vec<String>,
    }
    impl Host for H {
        fn setting(&self, _: &str) -> Option<Val> {
            None
        }
        fn kv_get(&self, _: &str) -> Option<Val> {
            None
        }
        fn kv_set(&mut self, _: &str, _: Val) {}
        fn log(&mut self, _: &str) {}
        fn emit_send(&mut self, _: i64, _: Val) {}
        fn guild_emojis(&self, _: u64) -> Vec<u64> {
            Vec::new()
        }
        fn channel_guild(&self, _: u64) -> Option<u64> {
            None
        }
        fn self_id(&self) -> Option<u64> {
            self.account
        }
        fn open_modal(&mut self, modal: Modal) -> Result<(), String> {
            if self.unavailable {
                return Err("no UI".into());
            }
            modal.check().map_err(|e| e.to_string())?;
            self.modals.push(modal);
            Ok(())
        }
        fn close_modal(&mut self, id: &str) {
            self.closed.push(id.into());
        }
        fn notify(&mut self, _: &str, body: &str) {
            self.notes.push(body.into());
        }
        fn purge_data(&mut self, file: &str, ids: &[u64]) -> Result<usize, String> {
            assert_eq!(file, LOG_FILE);
            self.calls.extend_from_slice(ids);
            if self.fail {
                return Err("disk failure".into());
            }
            self.removed.extend_from_slice(ids);
            Ok(ids.len())
        }
        fn purged_data(&self, _: &str) -> Result<Vec<u64>, String> {
            Ok(self.removed.clone())
        }
        fn t(&self, key: &str, args: &[(&str, &str)]) -> String {
            crate::testutil::tr("", key, args)
        }
    }
    fn event(p: &MessageLogger, h: &mut H, st: &mut State, event: UiEvent<'_>) {
        let settings = Settings::read(h);
        assert!(p.permanent_event(h, &settings, st, &event));
    }
    fn request(p: &MessageLogger, h: &mut H, st: &mut State) {
        event(
            p,
            h,
            st,
            UiEvent::ModalAction {
                modal: REQUEST,
                action: "request:11",
            },
        );
    }
    fn type_code(p: &MessageLogger, h: &mut H, st: &mut State) {
        let code = st.pending_purge.as_ref().unwrap().code.clone();
        event(
            p,
            h,
            st,
            UiEvent::ModalField {
                modal: MODAL,
                field: "code",
                value: &code,
            },
        );
    }
    fn confirm(p: &MessageLogger, h: &mut H, st: &mut State) {
        event(
            p,
            h,
            st,
            UiEvent::ModalAction {
                modal: MODAL,
                action: "confirm",
            },
        );
    }
    #[test]
    fn only_the_correct_one_use_code_can_remove_the_bound_message() {
        let (p, mut h, mut st) = (MessageLogger::new(), H::default(), State::default());
        request(&p, &mut h, &mut st);
        assert_eq!(st.pending_purge.as_ref().unwrap().code.len(), 8);
        confirm(&p, &mut h, &mut st);
        assert!(h.calls.is_empty(), "a blank confirmation must not delete");
        event(
            &p,
            &mut h,
            &mut st,
            UiEvent::ModalField {
                modal: MODAL,
                field: "code",
                value: "WRONG",
            },
        );
        confirm(&p, &mut h, &mut st);
        assert!(h.calls.is_empty());
        type_code(&p, &mut h, &mut st);
        confirm(&p, &mut h, &mut st);
        assert_eq!(h.removed, [11]);
        assert!(st.purged.contains(&11));
        assert!(st.pending_purge.is_none());
        confirm(&p, &mut h, &mut st);
        assert_eq!(h.calls, [11], "replaying the action cannot delete again");
    }
    #[test]
    fn cancellation_expiry_and_an_account_switch_never_delete() {
        for mode in 0..3 {
            let (p, mut h, mut st) = (MessageLogger::new(), H::default(), State::default());
            request(&p, &mut h, &mut st);
            type_code(&p, &mut h, &mut st);
            match mode {
                0 => event(
                    &p,
                    &mut h,
                    &mut st,
                    UiEvent::ModalClosed {
                        modal: MODAL,
                        reason: lunacord_core::CloseReason::Escape,
                    },
                ),
                1 => {
                    st.pending_purge.as_mut().unwrap().expires =
                        Instant::now() - Duration::from_secs(1)
                }
                _ => h.account = Some(2),
            }
            confirm(&p, &mut h, &mut st);
            assert!(h.calls.is_empty());
            assert!(st.pending_purge.is_none());
        }
    }
    #[test]
    fn a_missing_confirmation_surface_fails_closed() {
        let (p, mut st) = (MessageLogger::new(), State::default());
        let mut h = H {
            unavailable: true,
            ..H::default()
        };
        request(&p, &mut h, &mut st);
        confirm(&p, &mut h, &mut st);
        assert!(h.calls.is_empty());
        assert!(st.pending_purge.is_none());
    }
    #[test]
    fn an_io_failure_offers_a_fresh_confirmation_and_never_reports_success() {
        let (p, mut st) = (MessageLogger::new(), State::default());
        let mut h = H {
            fail: true,
            ..H::default()
        };
        request(&p, &mut h, &mut st);
        type_code(&p, &mut h, &mut st);
        confirm(&p, &mut h, &mut st);
        assert!(h.removed.is_empty());
        assert!(h.closed.is_empty());
        assert!(st.pending_purge.is_some());
        assert!(h.notes.is_empty());
        h.fail = false;
        type_code(&p, &mut h, &mut st);
        confirm(&p, &mut h, &mut st);
        assert_eq!(h.removed, [11]);
    }
}
