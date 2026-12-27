//! SpoilerMode: everything you send goes out behind a spoiler.
//!
//! No Vencord original in its official list; Lunacord's own plugin, written for 2.4.23. While it
//! is armed, `POST /channels/{id}/messages` is changed on its way to Discord:
//! - `content` is wrapped in `||…||`, unless it is empty, already has a `||` spoiler, or would
//!   pass Discord's limit, 2000 characters or 4000 with Nitro (then it is sent as it is, and a
//!   notification says so);
//! - every `attachments[]` entry gets the `SPOILER_` prefix on its `filename`, which is how
//!   Discord marks a spoilered file. It runs after AnonymiseFileNames, so both can be on.
//!
//! Edits are left alone. Files sent as a multipart body keep their names (the proxy never
//! rewrites multipart bodies); the client's cloud upload sends the names in the JSON above.
//!
//! Switching it on:
//! - `[plugins.spoiler_mode] always = true`: every message, always. A plain `enabled = true`
//!   alone only turns the plugin on (`setting("enabled")` is every plugin's own master switch,
//!   always true once it is running, so it cannot double as this one too; follow-up of PR #295,
//!   ruling 2026-12-05); `always` is the separate key for "every message".
//! - `/lunacord-phoenix spoiler [on|off]` (no argument flips it): the toggle the original's chat bar
//!   button is. It lives in memory and starts off.
//!
//! The chat bar button (2.3.15, entry [`BUTTON`] in `MenuKind::ChatBar`) flips the same flag; the
//! loader draws it accent while it is on ([`shared_armed`]).

use crate::character_counter::{Tiers, count, limit_for, real_tier};
use crate::commands::{Args, CommandOption, Subcommand};
use crate::state::dispatch_data;
use lunacord_core::{
    Event, EventKind, Host, Manifest, MenuEntry, MenuKind, Plugin, UiEvent, Val, Verdict,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

const PLUGIN_ID: &str = "spoiler_mode";
const PREFIX: &str = "SPOILER_";

/// The chat bar button's entry id.
pub const BUTTON: &str = "toggle";

/// The switch of the built-in plugin, which the chat bar's button in the same process also
/// flips.
pub fn shared_armed() -> Arc<AtomicBool> {
    static SHARED: OnceLock<Arc<AtomicBool>> = OnceLock::new();
    SHARED.get_or_init(Arc::default).clone()
}

pub struct SpoilerMode {
    manifest: Manifest,
    armed: Arc<AtomicBool>,
    /// Each account's Nitro, for the length of its messages.
    tiers: Tiers,
}

impl SpoilerMode {
    pub fn new() -> SpoilerMode {
        SpoilerMode::with_armed(Arc::default())
    }

    /// A plugin whose switch is `armed`.
    pub fn with_armed(armed: Arc<AtomicBool>) -> SpoilerMode {
        SpoilerMode {
            manifest: {
                let mut m = Manifest::new(
                    PLUGIN_ID,
                    "SpoilerMode",
                    env!("CARGO_PKG_VERSION"),
                    "Send your messages and files behind a spoiler",
                );
                m.layers = vec![lunacord_core::Layer::Network, lunacord_core::Layer::Ui];
                m.authors = vec!["LunaRBX".into()];
                m.menu = vec![
                    MenuEntry::new(BUTTON, "chat-bar-spoiler")
                        .with_icon("EyeSlash")
                        .in_menu(MenuKind::ChatBar),
                ];
                m
            },
            armed,
            tiers: Tiers::default(),
        }
    }

    /// `/lunacord-phoenix spoiler`, sharing this plugin's toggle. Register it with `Commands::with`.
    pub fn command(&self) -> Box<dyn Subcommand> {
        Box::new(SpoilerCmd {
            armed: self.armed.clone(),
        })
    }
}

impl Default for SpoilerMode {
    fn default() -> Self {
        Self::new()
    }
}

/// `POST /channels/{id}/messages`.
fn is_send(method: &str, route: &str) -> bool {
    let seg: Vec<&str> = route.trim_matches('/').split('/').collect();
    method == "POST" && matches!(seg.as_slice(), ["channels", _, "messages"])
}

/// What happened to the text.
#[derive(Debug, PartialEq, Eq)]
enum Text {
    Wrapped(String),
    Kept,
    TooLong,
}

/// `split`: SplitLargeMessages is on and cuts a text that gets too long, a spoiler per message.
fn wrap(text: &str, limit: usize, split: bool) -> Text {
    if text.trim().is_empty() || text.contains("||") {
        Text::Kept
    } else if !split && count(text) + 4 > limit {
        Text::TooLong
    } else {
        Text::Wrapped(format!("||{text}||"))
    }
}

/// Wraps the message; `true` when anything changed.
fn spoilerize(host: &mut dyn Host, body: &mut Val, limit: usize) -> bool {
    let mut changed = false;
    if let Some(text) = body.str_at(&["content"]) {
        let split = host.plugin_enabled(crate::split_large_messages::PLUGIN_ID) == Some(true);
        match wrap(text, limit, split) {
            Text::Wrapped(w) => {
                body.set("content", Val::Str(w));
                changed = true;
            }
            Text::TooLong => {
                let title = host.t("spoiler_mode-title", &[]);
                let text = host.t("spoiler_mode-too-long", &[]);
                host.notify(&title, &text);
            }
            Text::Kept => {}
        }
    }
    if let Some(list) = body.get_mut("attachments").and_then(Val::as_list_mut) {
        for a in list {
            if let Some(name) = a.str_at(&["filename"])
                && !name.starts_with(PREFIX)
            {
                let new = format!("{PREFIX}{name}");
                a.set("filename", Val::Str(new));
                changed = true;
            }
        }
    }
    changed
}

impl Plugin for SpoilerMode {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    fn wants(&self, event: &EventKind) -> bool {
        match event {
            EventKind::RestRequest { method, route } => is_send(method, route),
            EventKind::Ui { name } => *name == "chat_bar_action",
            EventKind::Dispatch { name } => matches!(*name, "READY" | "USER_UPDATE"),
            _ => false,
        }
    }

    fn wants_gateway(&self) -> bool {
        true
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        if let Event::Ui(UiEvent::ChatBarAction { entry }) = event {
            if entry == BUTTON {
                self.armed.fetch_xor(true, Ordering::Relaxed);
            }
            return Verdict::Pass;
        }
        if let Event::Dispatch { name, payload, .. } = &event {
            self.tiers.observe(host, name, dispatch_data(payload));
        }
        let Event::RestRequest {
            method,
            route,
            body: Some(body),
        } = event
        else {
            return Verdict::Pass;
        };
        let always = host.setting("always").and_then(|v| v.as_bool()) == Some(true);
        if !is_send(method, route) || !(always || self.armed.load(Ordering::Relaxed)) {
            return Verdict::Pass;
        }
        let tier = host.self_id().and_then(|me| real_tier(&self.tiers, me));
        if spoilerize(host, body, limit_for(tier)) {
            Verdict::Changed
        } else {
            Verdict::Pass
        }
    }
}

/// `/lunacord-phoenix spoiler [state]`.
struct SpoilerCmd {
    armed: Arc<AtomicBool>,
}

impl Subcommand for SpoilerCmd {
    fn name(&self) -> &str {
        "spoiler"
    }
    fn description(&self) -> &str {
        "Send your messages and files behind a spoiler"
    }
    fn options(&self) -> Vec<CommandOption> {
        vec![CommandOption {
            name: "state",
            description: "on or off; leave empty to flip",
            required: false,
        }]
    }
    fn run(&self, host: &mut dyn Host, args: &Args) -> String {
        if host.plugin_enabled(PLUGIN_ID) == Some(false) {
            return format!(
                "The `{PLUGIN_ID}` plugin is off. Switch it on with `/lunacord-phoenix toggle {PLUGIN_ID}`."
            );
        }
        let now = self.armed.load(Ordering::Relaxed);
        let want = match args
            .get("state")
            .map(|s| s.trim().to_ascii_lowercase())
            .as_deref()
        {
            None | Some("") => !now,
            Some("on" | "true" | "1" | "yes") => true,
            Some("off" | "false" | "0" | "no") => false,
            Some(other) => return host.t("spoiler_mode-bad-state", &[("state", other)]),
        };
        self.armed.store(want, Ordering::Relaxed);
        host.t(
            if want {
                "spoiler_mode-on"
            } else {
                "spoiler_mode-off"
            },
            &[],
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::{Rec, j};
    use lunacord_plugin_runtime::{Chain, Outcome};

    fn args(state: Option<&str>) -> Args {
        Args {
            options: state
                .map(|s| vec![("state".to_string(), s.to_string())])
                .unwrap_or_default(),
        }
    }

    #[test]
    fn wrap_rules() {
        assert_eq!(wrap("hi", 2000, false), Text::Wrapped("||hi||".into()));
        assert_eq!(wrap("  ", 2000, false), Text::Kept);
        assert_eq!(wrap("a ||b|| c", 2000, false), Text::Kept);
        assert_eq!(
            wrap(&"ы".repeat(1996), 2000, false),
            Text::Wrapped(format!("||{}||", "ы".repeat(1996)))
        );
        let long = "x".repeat(1997);
        assert_eq!(wrap(&long, 2000, false), Text::TooLong);
        assert_eq!(
            wrap(&long, 2000, true),
            Text::Wrapped(format!("||{long}||"))
        );
        assert_eq!(
            wrap(&long, 4000, false),
            Text::Wrapped(format!("||{long}||"))
        );
        // Discord counts an emoji as two.
        assert_eq!(wrap(&"😀".repeat(999), 2000, false), Text::TooLong);
    }

    #[test]
    fn the_command_arms_it_and_files_get_the_prefix() {
        let plugin = SpoilerMode::new();
        let cmd = plugin.command();
        let chain = Chain::new(vec![Box::new(plugin)]);
        let mut h = Rec::default();
        let json = r#"{"content":"hi","attachments":[{"id":"0","filename":"a.png","uploaded_filename":"x/a.png"},{"id":"1","filename":"SPOILER_b.png"}]}"#;
        let mut body = j(json);
        let out = chain.rest_request(&mut h, "POST", "/channels/9/messages", Some(&mut body));
        assert_eq!(out, Outcome::Untouched, "off until armed");
        assert!(cmd.run(&mut h, &args(None)).contains("on"));
        let out = chain.rest_request(&mut h, "POST", "/channels/9/messages", Some(&mut body));
        assert_eq!(out, Outcome::Changed);
        assert_eq!(body.str_at(&["content"]), Some("||hi||"));
        let files = body.get("attachments").unwrap().as_list();
        assert_eq!(files[0].str_at(&["filename"]), Some("SPOILER_a.png"));
        assert_eq!(files[0].str_at(&["uploaded_filename"]), Some("x/a.png"));
        assert_eq!(files[1].str_at(&["filename"]), Some("SPOILER_b.png"));
        // Edits are left alone.
        let mut edit = j(r#"{"content":"x"}"#);
        let out = chain.rest_request(&mut h, "PATCH", "/channels/9/messages/1", Some(&mut edit));
        assert_eq!(out, Outcome::Untouched);
        assert!(cmd.run(&mut h, &args(Some("off"))).contains("off"));
        assert!(cmd.run(&mut h, &args(Some("maybe"))).contains("maybe"));
        let mut body = j(r#"{"content":"hi"}"#);
        let out = chain.rest_request(&mut h, "POST", "/channels/9/messages", Some(&mut body));
        assert_eq!(out, Outcome::Untouched);
    }

    #[test]
    fn always_on_and_too_long() {
        let chain = Chain::new(vec![Box::new(SpoilerMode::new())]);
        let mut h = Rec::default().with("always", Val::Bool(true));
        let mut body = j(&format!(r#"{{"content":"{}"}}"#, "x".repeat(1999)));
        let out = chain.rest_request(&mut h, "POST", "/channels/9/messages", Some(&mut body));
        assert_eq!(out, Outcome::Untouched);
        assert_eq!(h.notes.len(), 1);
        let mut body = j(r#"{"content":"ok"}"#);
        chain.rest_request(&mut h, "POST", "/channels/9/messages", Some(&mut body));
        assert_eq!(body.str_at(&["content"]), Some("||ok||"));
    }

    #[test]
    fn nitro_has_room_for_a_longer_spoiler() {
        let chain = Chain::new(vec![Box::new(SpoilerMode::new())]);
        let mut h = Rec {
            self_id: Some(7),
            ..Rec::default().with("always", Val::Bool(true))
        };
        let mut ready = j(r#"{"op":0,"t":"READY","d":{"user":{"id":"7","premium_type":2}}}"#);
        chain.dispatch(&mut h, "READY", &mut ready, &mut Vec::new());
        let text = "x".repeat(3000);
        let mut body = j(&format!(r#"{{"content":"{text}"}}"#));
        let out = chain.rest_request(&mut h, "POST", "/channels/9/messages", Some(&mut body));
        assert_eq!(out, Outcome::Changed);
        assert_eq!(body.str_at(&["content"]), Some(&*format!("||{text}||")));
        assert!(h.notes.is_empty());
    }

    /// Follow-up of PR #295 (ruling 2026-12-05): `enabled = true` (the plugin's own on-switch,
    /// always true in a real host once it is running at all) must not itself force "always"
    /// mode — only a separate `always = true` does, and the toggle command still works either
    /// way.
    #[test]
    fn plain_enabled_does_not_force_always_mode() {
        let chain = Chain::new(vec![Box::new(SpoilerMode::new())]);
        let mut h = Rec::default().with("enabled", Val::Bool(true));
        let mut body = j(r#"{"content":"ok"}"#);
        let out = chain.rest_request(&mut h, "POST", "/channels/9/messages", Some(&mut body));
        assert_eq!(out, Outcome::Untouched);
        assert_eq!(body.str_at(&["content"]), Some("ok"));
    }

    #[test]
    fn command_refuses_while_the_plugin_is_off() {
        let cmd = SpoilerMode::new().command();
        let mut h = Rec::default();
        h.plugins.insert(PLUGIN_ID.into(), false);
        assert!(cmd.run(&mut h, &args(None)).contains("is off"));
    }
}
