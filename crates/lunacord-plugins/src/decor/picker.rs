//! Decor's window: the presets and your own decorations, to pick one or take it off.
//!
//! Ported from Vencord `src/plugins/decor/` (`lib/api.ts`, `lib/stores/AuthorizationStore.tsx`,
//! `ui/modals/ChangeDecorationModal.tsx`; GPL-3.0-or-later, Copyright (c) 2023 Vendicated,
//! FieryFlames and contributors).
//!
//! **Privacy:** Decor is asked nothing of yours until the user clicks "Sign in with Discord", which
//! authorizes Decor's Discord app with the scope `identify` (your id, name and avatar), as
//! Vencord's window does. The token Decor gives back is kept per account in the plugin's `kv.json`
//! and sent to Decor alone (`host::BEARER_GRANTS`); it is never logged.

use super::{API_URL, Decor, picture_url, usable_asset};
use lunacord_core::{
    ButtonTone, Host, HostResponse, Modal, ModalButton, ModalItem, ModalTile, UiEvent, Val,
};
use std::sync::atomic::Ordering;

/// The entry of your own user menu.
pub const MENU: &str = "decor";
const WINDOW: &str = "decor";
/// Vencord's `CLIENT_ID`: Decor's Discord app.
const CLIENT_ID: &str = "1096966363416899624";
/// The account's token: this and its id.
const KV_TOKEN: &str = "token-";
const SIGN_IN: &str = "sign-in";
const LOG_OUT: &str = "log-out";
const APPLY: &str = "apply";
const CLOSE: &str = "close";
const PREVIOUS: &str = "previous";
const NEXT: &str = "next";
/// The tile of no decoration.
const NONE: &str = "none";
/// The tiles of a page: Decor has several hundred, more than a window takes, each a picture the
/// client loads. A preset is never split, so a page of one large preset may hold more.
const PAGE: usize = 96;

#[derive(Clone, Debug, PartialEq)]
struct Decoration {
    hash: String,
    asset: String,
    label: String,
}

impl Decoration {
    fn of(v: &Val) -> Option<Decoration> {
        let hash = v.str_at(&["hash"]).filter(|h| usable_asset(h))?;
        // Vencord's `decorationToAsset`.
        let animated = v.get("animated").and_then(Val::as_bool) == Some(true);
        let label = v.str_at(&["alt"]).unwrap_or_default().trim();
        Some(Decoration {
            hash: hash.to_string(),
            asset: format!("{}{hash}", if animated { "a_" } else { "" }),
            label: if label.is_empty() { hash } else { label }
                .chars()
                .take(100)
                .collect(),
        })
    }

    fn list(v: Option<&Val>) -> Vec<Decoration> {
        let Some(Val::List(items)) = v else {
            return Vec::new();
        };
        let most = lunacord_core::modal::MAX_ROWS;
        items.iter().filter_map(Decoration::of).take(most).collect()
    }
}

struct Preset {
    name: String,
    about: String,
    decorations: Vec<Decoration>,
}

/// What the window shows.
#[derive(Default)]
pub(super) struct Picker {
    presets: Vec<Preset>,
    /// The user's own that are in no preset.
    own: Vec<Decoration>,
    page: usize,
    /// The one worn, and the one tried on in the window.
    worn: Option<Decoration>,
    picked: Option<Decoration>,
}

impl Picker {
    fn find(&self, hash: &str) -> Option<&Decoration> {
        let presets = self.presets.iter().flat_map(|p| &p.decorations);
        self.own.iter().chain(presets).find(|d| d.hash == hash)
    }

    /// The presets of each page. The first page has the user's own as well.
    fn pages(&self) -> Vec<&[Preset]> {
        let mut pages = Vec::new();
        let (mut from, mut held) = (0, self.own.len() + 1);
        for (at, preset) in self.presets.iter().enumerate() {
            if held + preset.decorations.len() > PAGE {
                pages.push(&self.presets[from..at]);
                (from, held) = (at, 0);
            }
            held += preset.decorations.len();
        }
        pages.push(&self.presets[from..]);
        pages
    }

    /// The window, laid out as Vencord's; `avatar` is the user's, for the preview.
    fn window(&self, host: &dyn Host, avatar: String, notice: Option<ModalItem>) -> Modal {
        let tile = |d: &Decoration| ModalTile {
            action: format!("pick:{}", d.hash),
            image: Some(picture_url(&d.asset)),
            label: d.label.clone(),
            selected: self.picked.as_ref().is_some_and(|p| p.hash == d.hash),
        };
        let mut m = Modal::new(WINDOW, host.t("decor-title", &[]));
        m.body.extend(notice);
        if self.page == 0 {
            let none = ModalTile {
                action: NONE.into(),
                image: None,
                label: host.t("decor-none", &[]),
                selected: self.picked.is_none(),
            };
            m = m.with(ModalItem::Tiles {
                title: host.t("decor-yours", &[]),
                note: String::new(),
                tiles: std::iter::once(none)
                    .chain(self.own.iter().map(tile))
                    .collect(),
            });
        }
        let pages = self.pages();
        for preset in pages.get(self.page).copied().unwrap_or_default() {
            m = m.with(ModalItem::Tiles {
                title: preset.name.clone(),
                note: preset.about.clone(),
                tiles: preset.decorations.iter().map(tile).collect(),
            });
        }

        m = m.with_side(ModalItem::Avatar {
            url: avatar,
            decoration: self.picked.as_ref().map(|d| picture_url(&d.asset)),
        });
        if let Some(d) = &self.picked {
            let of = |p: &&Preset| p.decorations.iter().any(|o| o.hash == d.hash);
            if let Some(preset) = self.presets.iter().find(of) {
                let part = host.t("decor-part-of", &[("preset", &preset.name)]);
                m = m.with_side(ModalItem::Text(part));
            }
            m = m.with_side(ModalItem::Muted(d.label.clone()));
        }

        let button = |id: &str, key: &str| ModalButton::new(id, host.t(key, &[]));
        m = m.button(button(LOG_OUT, "decor-log-out").keep_open());
        if self.page > 0 {
            m = m.button(button(PREVIOUS, "decor-previous").keep_open());
        }
        if self.page + 1 < pages.len() {
            m = m.button(button(NEXT, "decor-next").keep_open());
        }
        m = m.button(button(CLOSE, "decor-cancel"));
        if self.picked != self.worn {
            m = m.button(
                button(APPLY, "decor-apply")
                    .tone(ButtonTone::Primary)
                    .keep_open(),
            );
        }
        m
    }
}

/// The avatar of `user`, or Discord's default one.
fn avatar_url(user: u64, hash: Option<&str>) -> String {
    match hash.filter(|h| usable_asset(h)) {
        Some(hash) => format!("https://cdn.discordapp.com/avatars/{user}/{hash}.webp?size=160"),
        None => crate::mention_avatars::default_url(user),
    }
}

/// Why a call to Decor brought nothing.
enum Refused {
    /// The token is no longer good.
    SignedOut,
    Failed(String),
    /// The user closed the window meanwhile.
    Closed,
}

fn ok(answer: Result<HostResponse, String>) -> Result<HostResponse, Refused> {
    match answer {
        Ok(r) if (200..300).contains(&r.status) => Ok(r),
        Ok(r) if r.status == 401 => Err(Refused::SignedOut),
        Ok(r) => Err(Refused::Failed(format!("HTTP {}", r.status))),
        Err(e) => Err(Refused::Failed(e)),
    }
}

fn token_key(host: &dyn Host) -> String {
    format!("{KV_TOKEN}{}", host.self_id().unwrap_or(0))
}

fn token(host: &dyn Host) -> Option<String> {
    let kept = host.kv_get(&token_key(host))?;
    kept.as_str().filter(|t| !t.is_empty()).map(str::to_string)
}

/// `modal` with the way to log out while a token is kept, and to close it.
fn with_way_out(host: &dyn Host, mut modal: Modal) -> Modal {
    if token(host).is_some() {
        let log_out = ModalButton::new(LOG_OUT, host.t("decor-log-out", &[]));
        modal = modal.button(log_out.keep_open());
    }
    modal.button(ModalButton::new(CLOSE, host.t("decor-close", &[])))
}

/// A call as the signed-in user, to `/users/@me/{what}`.
fn mine(
    host: &mut dyn Host,
    method: &str,
    what: &str,
    headers: &[(&str, &str)],
    body: Option<&Val>,
) -> Result<HostResponse, Refused> {
    let bearer = format!("Bearer {}", token(host).ok_or(Refused::SignedOut)?);
    let mut all = vec![("Authorization", bearer.as_str())];
    all.extend(headers);
    let url = format!("{API_URL}/users/@me/{what}");
    ok(host.fetch_with(method, &url, &all, body))
}

/// Vencord's `setUserDecoration`: a form with the hash, `null` to take it off.
fn set(host: &mut dyn Host, hash: Option<&str>) -> Result<(), Refused> {
    let boundary = "lunacord-decor-form";
    let form = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"hash\"\r\n\r\n{}\r\n--{boundary}--\r\n",
        hash.unwrap_or("null")
    );
    let kind = format!("multipart/form-data; boundary={boundary}");
    let body = Val::Bin(form.into_bytes());
    let headers = [("Content-Type", kind.as_str())];
    mine(host, "PUT", "decoration", &headers, Some(&body)).map(drop)
}

/// Authorizes Decor's app for the account and keeps the token Decor gives for it.
fn sign_in(host: &mut dyn Host) -> Result<(), Refused> {
    let route = format!(
        "/oauth2/authorize?client_id={CLIENT_ID}&response_type=code\
         &redirect_uri=https%3A%2F%2Fdecor.fieryflames.dev%2Fapi%2Fauthorize&scope=identify"
    );
    let mut body = Val::map();
    body.set("authorize", Val::Bool(true));
    body.set("permissions", Val::Str("0".into()));
    let answer = match ok(host.rest("POST", &route, Some(&body))) {
        // Discord's own 401 is not Decor's.
        Err(Refused::SignedOut) => return Err(Refused::Failed("HTTP 401".into())),
        answer => answer?,
    };
    let url = answer
        .body
        .as_ref()
        .and_then(|b| b.str_at(&["location"]))
        // The code in it is for Decor and nobody else.
        .filter(|l| l.starts_with(&format!("{API_URL}/authorize?")) && l.contains("code="))
        .map(|l| format!("{l}&client=vencord"))
        .ok_or_else(|| Refused::Failed("Discord gave no code".into()))?;
    let answer = ok(host.fetch_with("GET", &url, &[], None))?;
    let token = answer
        .text
        .or_else(|| Some(answer.body?.as_str()?.to_string()))
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .ok_or_else(|| Refused::Failed("Decor gave no token".into()))?;
    host.kv_set(&token_key(host), Val::Str(token));
    Ok(())
}

impl Decor {
    /// Another window than the one before, or none: what was asked for that one is not shown.
    fn next_window(&self) -> u64 {
        self.window.fetch_add(1, Ordering::AcqRel) + 1
    }

    fn is_open(&self, window: u64) -> bool {
        self.window.load(Ordering::Acquire) == window
    }

    /// Asks Decor for what `window` shows.
    fn load(&self, host: &mut dyn Host, window: u64) -> Result<(), Refused> {
        let worn = mine(host, "GET", "decoration", &[], None)?.body;
        let own = Decoration::list(mine(host, "GET", "decorations", &[], None)?.body.as_ref());
        let url = format!("{API_URL}/decorations/presets");
        let Some(Val::List(presets)) = ok(host.fetch_with("GET", &url, &[], None))?.body else {
            return Err(Refused::Failed("no list of presets".into()));
        };
        let text = |v: &Val, key: &str| -> String {
            let all = v.str_at(&[key]).unwrap_or_default();
            all.chars().take(500).collect()
        };
        let presets = presets.iter().map(|p| Preset {
            name: text(p, "name"),
            about: text(p, "description"),
            decorations: Decoration::list(p.get("decorations")),
        });
        let worn = worn.as_ref().and_then(Decoration::of);
        let presets: Vec<Preset> = presets.filter(|p| !p.decorations.is_empty()).collect();
        let preset = |d: &Decoration| {
            let mut all = presets.iter().flat_map(|p| &p.decorations);
            all.any(|o| o.hash == d.hash)
        };
        let own = own.into_iter().filter(|d| !preset(d)).take(PAGE).collect();
        let mut st = self.picker.lock();
        if !self.is_open(window) {
            return Err(Refused::Closed);
        }
        *st = Picker {
            presets,
            own,
            page: 0,
            picked: worn.clone(),
            worn,
        };
        Ok(())
    }

    fn open(&self, host: &mut dyn Host, modal: Modal) {
        if host.open_modal(modal).is_err() {
            let (title, text) = (host.t("decor-title", &[]), host.t("decor-no-window", &[]));
            host.notify(&title, &text);
        }
    }

    fn redraw(&self, host: &mut dyn Host, notice: Option<ModalItem>) {
        let me = host.self_id().unwrap_or(0);
        let avatar = {
            let st = self.state.lock();
            let hash = st.me.get(&me).and_then(|u| u.str_at(&["avatar"]));
            avatar_url(me, hash)
        };
        let modal = self.picker.lock().window(host, avatar, notice);
        self.open(host, modal);
    }

    /// The window while Decor is asked for what it shows.
    fn wait(&self, host: &mut dyn Host) {
        let modal = Modal::new(WINDOW, host.t("decor-title", &[]))
            .with(ModalItem::Muted(host.t("decor-loading", &[])));
        let modal = with_way_out(host, modal);
        self.open(host, modal);
    }

    /// The window that asks to sign in, with `why` the last try failed.
    fn ask_sign_in(&self, host: &mut dyn Host, why: Option<String>) {
        let mut m = Modal::new(WINDOW, host.t("decor-title", &[]));
        m.body.extend(why.map(ModalItem::Alert));
        let modal = m.text(host.t("decor-sign-in-why", &[])).button(
            ModalButton::new(SIGN_IN, host.t("decor-sign-in", &[]))
                .tone(ButtonTone::Primary)
                .keep_open(),
        );
        let modal = with_way_out(host, modal);
        self.open(host, modal);
    }

    /// What `window` says after `done`: itself again, the reason, or the way to sign in; nothing
    /// when it is closed.
    fn after(&self, host: &mut dyn Host, window: u64, done: Result<(), Refused>, loaded: bool) {
        let failed = |host: &dyn Host, why: String| host.t("decor-failed", &[("error", &why)]);
        if matches!(done, Err(Refused::SignedOut)) {
            host.kv_set(&token_key(host), Val::Null);
        }
        if !self.is_open(window) {
            return;
        }
        match done {
            Ok(()) => self.redraw(host, None),
            Err(Refused::SignedOut) => self.ask_sign_in(host, None),
            Err(Refused::Closed) => {}
            Err(Refused::Failed(why)) if loaded => {
                let notice = ModalItem::Alert(failed(host, why));
                self.redraw(host, Some(notice));
            }
            Err(Refused::Failed(why)) => {
                let why = failed(host, why);
                self.ask_sign_in(host, Some(why));
            }
        }
    }

    pub(super) fn on_ui(&self, host: &mut dyn Host, event: UiEvent<'_>) {
        match event {
            UiEvent::UserMenuAction {
                entry: MENU,
                user_id,
                ..
            } => {
                if host.self_id() == Some(user_id) {
                    let window = self.next_window();
                    if token(host).is_some() {
                        self.wait(host);
                    }
                    let done = self.load(host, window);
                    self.after(host, window, done, false);
                } else if host.self_ids().contains(&user_id) {
                    let title = host.t("decor-title", &[]);
                    let text = host.t("decor-other-account", &[]);
                    host.notify(&title, &text);
                }
            }
            UiEvent::ModalAction {
                modal: WINDOW,
                action,
            } => self.on_action(host, action),
            UiEvent::ModalClosed {
                modal: WINDOW,
                reason,
            } if reason != lunacord_core::CloseReason::Replaced => {
                self.next_window();
                *self.picker.lock() = Picker::default();
            }
            _ => {}
        }
    }

    fn on_action(&self, host: &mut dyn Host, action: &str) {
        let window = self.window.load(Ordering::Acquire);
        match action.split_once(':') {
            Some(("pick", hash)) => {
                {
                    let mut st = self.picker.lock();
                    st.picked = st.find(hash).cloned();
                }
                self.redraw(host, None);
            }
            _ if action == NONE => {
                self.picker.lock().picked = None;
                self.redraw(host, None);
            }
            _ if action == PREVIOUS || action == NEXT => {
                {
                    let mut st = self.picker.lock();
                    st.page = if action == NEXT {
                        (st.page + 1).min(st.pages().len() - 1)
                    } else {
                        st.page.saturating_sub(1)
                    };
                }
                self.redraw(host, None);
            }
            _ if action == LOG_OUT => {
                self.next_window();
                host.kv_set(&token_key(host), Val::Null);
                *self.picker.lock() = Picker::default();
                self.ask_sign_in(host, None);
            }
            _ if action == SIGN_IN => {
                self.wait(host);
                let done = sign_in(host).and_then(|()| self.load(host, window));
                self.after(host, window, done, false);
            }
            _ if action == APPLY => {
                let new = self.picker.lock().picked.clone();
                let done = set(host, new.as_ref().map(|d| d.hash.as_str()));
                if done.is_ok() {
                    // One opened since then is not this one's to close.
                    if self.is_open(window) {
                        host.close_modal(WINDOW);
                        *self.picker.lock() = Picker::default();
                    }
                    self.own_is(host, new.map(|d| d.asset));
                } else {
                    self.after(host, window, done, true);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::picture_overrides::{Picture, PictureOverrides};
    use crate::testutil::{Rec, j};
    use std::sync::Arc;

    fn act(p: &Decor, h: &mut Rec, action: &str) {
        p.on_ui(
            h,
            UiEvent::ModalAction {
                modal: WINDOW,
                action,
            },
        );
    }

    #[test]
    fn signing_in_picking_and_taking_off() {
        let pictures = Arc::new(PictureOverrides::default());
        pictures.mark_hooked(Picture::Decoration);
        let p = Decor::with(pictures.clone(), Arc::new(|| 1));
        let me = j(r#"{"user":{"id":"1","username":"me"}}"#);
        p.note_me("READY", &me, Some(1));
        let location = format!("{API_URL}/authorize?code=abc");
        let authorize = format!(
            "/oauth2/authorize?client_id={CLIENT_ID}&response_type=code\
             &redirect_uri=https%3A%2F%2Fdecor.fieryflames.dev%2Fapi%2Fauthorize&scope=identify"
        );
        let mut token = HostResponse::new(200);
        token.text = Some("tok.en\n".into());
        let mut h = Rec {
            self_id: Some(1),
            draws_modals: true,
            ..Rec::default()
        }
        .answer(
            "POST",
            &authorize,
            200,
            &format!(r#"{{"location":"{location}"}}"#),
        )
        .answer_fetch(
            "GET",
            &format!("{API_URL}/users/@me/decoration"),
            200,
            "null",
        )
        .answer_fetch(
            "GET",
            &format!("{API_URL}/users/@me/decorations"),
            200,
            "[]",
        )
        .answer_fetch(
            "GET",
            &format!("{API_URL}/decorations/presets"),
            200,
            r#"[{"name":"One","description":null,"decorations":[
                {"hash":"ab","animated":true,"alt":"Cat"},{"hash":"../x","animated":false}]}]"#,
        )
        .answer_fetch(
            "PUT",
            &format!("{API_URL}/users/@me/decoration"),
            200,
            r#""ab""#,
        );
        let exchange = format!("GET {location}&client=vencord");
        h.fetch_answers.insert(exchange, token);

        // Nothing is sent anywhere before the click.
        p.on_ui(
            &mut h,
            UiEvent::UserMenuAction {
                entry: MENU,
                user_id: 1,
                guild_id: None,
                channel_id: None,
            },
        );
        assert!(h.fetch_calls.is_empty() && h.rest_calls.is_empty());
        assert_eq!(h.modals.last().unwrap().buttons[0].id, SIGN_IN);

        act(&p, &mut h, SIGN_IN);
        let actions = h.modals.last().unwrap().item_actions();
        assert_eq!(actions, ["none", "pick:ab"]);
        act(&p, &mut h, "pick:ab");
        act(&p, &mut h, APPLY);
        let (call, headers, body) = h.fetch_calls.last().unwrap();
        assert_eq!(call, &format!("PUT {API_URL}/users/@me/decoration"));
        assert_eq!(headers[0].1, "Bearer tok.en");
        let Some(Val::Bin(form)) = body else {
            panic!("a form: {body:?}");
        };
        assert!(String::from_utf8_lossy(form).contains("\r\n\r\nab\r\n"));
        let asset = |h: &Rec| {
            let shown = h.dispatched.last().unwrap();
            let at = ["d", "avatar_decoration_data", "asset"];
            shown.str_at(&at).map(str::to_string)
        };
        assert_eq!(asset(&h).as_deref(), Some("a_ab"));
        assert!(pictures.decoration("a_ab").is_some());

        // It closed the window: open it again.
        assert_eq!(h.closed_modals, [WINDOW]);
        act(&p, &mut h, "pick:ab");
        act(&p, &mut h, NONE);
        assert!(pictures.decoration("a_ab").is_some(), "only tried on");
        act(&p, &mut h, APPLY);
        assert_eq!(asset(&h), None);
        assert_eq!(pictures.decoration("a_ab"), None);
        assert!(!h.logs.iter().any(|l| l.contains("tok.en")));

        act(&p, &mut h, LOG_OUT);
        assert_eq!(super::token(&h), None);
        assert_eq!(h.modals.last().unwrap().buttons[0].id, SIGN_IN);
    }

    /// A `Decor` whose window its owner opens, and a host with a saved token.
    fn signed_in() -> (Decor, Rec) {
        let p = Decor::with(Arc::new(PictureOverrides::default()), Arc::new(|| 1));
        let mut h = Rec {
            self_id: Some(1),
            draws_modals: true,
            ..Rec::default()
        };
        h.kv_set(&token_key(&h), Val::Str("tok.en".into()));
        (p, h)
    }

    const CLICK: UiEvent<'_> = UiEvent::UserMenuAction {
        entry: MENU,
        user_id: 1,
        guild_id: None,
        channel_id: None,
    };

    #[test]
    fn the_window_is_there_at_once_and_keeps_log_out_while_decor_is_down() {
        let (p, mut h) = signed_in();
        for path in ["users/@me/decoration", "users/@me/decorations"] {
            h = h.answer_fetch("GET", &format!("{API_URL}/{path}"), 503, "null");
        }
        p.on_ui(&mut h, CLICK);
        let buttons = |m: &Modal| -> Vec<String> {
            assert_eq!(m.check(), Ok(()));
            m.buttons.iter().map(|b| b.id.clone()).collect()
        };
        let shown: Vec<_> = h.modals.iter().map(buttons).collect();
        assert_eq!(shown, [vec![LOG_OUT, CLOSE], vec![SIGN_IN, LOG_OUT, CLOSE]]);
        act(&p, &mut h, LOG_OUT);
        assert_eq!(super::token(&h), None);
        assert_eq!(buttons(h.modals.last().unwrap()), [SIGN_IN, CLOSE]);
    }

    #[test]
    fn a_window_closed_while_decor_answers_stays_closed() {
        let closed = || UiEvent::ModalClosed {
            modal: WINDOW,
            reason: lunacord_core::CloseReason::Escape,
        };
        let apply = UiEvent::ModalAction {
            modal: WINDOW,
            action: APPLY,
        };
        // Down, signed out, and one Decor answers.
        for (event, status, windows) in [(CLICK, 503, 1), (CLICK, 401, 1), (apply, 503, 0)] {
            let (p, mut h) = signed_in();
            for call in ["GET", "PUT"] {
                let url = format!("{API_URL}/users/@me/decoration");
                h = h.answer_fetch(call, &url, status, "null");
            }
            let mut host = crate::testutil::DuringFetch {
                rec: &mut h,
                during: Box::new(|rec| p.on_ui(rec, closed())),
            };
            p.on_ui(&mut host, event);
            drop(host);
            assert_eq!(h.modals.len(), windows, "{status}");
            assert_eq!(super::token(&h).is_none(), status == 401);
        }
    }

    #[test]
    fn a_page_holds_whole_presets_and_what_a_window_takes() {
        let decoration = |n: usize| Decoration {
            hash: n.to_string(),
            asset: n.to_string(),
            label: n.to_string(),
        };
        let preset = |from: usize, many: usize| Preset {
            name: from.to_string(),
            about: String::new(),
            decorations: (from..from + many).map(decoration).collect(),
        };
        let mut st = Picker {
            presets: vec![
                preset(0, 50),
                preset(100, 45),
                preset(200, 1),
                preset(300, 97),
            ],
            ..Picker::default()
        };
        let sizes: Vec<usize> = st.pages().iter().map(|p| p.len()).collect();
        assert_eq!(sizes, [2, 1, 1]);
        let host = Rec::default();
        let mut all = Vec::new();
        for page in 0..3 {
            st.page = page;
            let window = st.window(&host, avatar_url(1, None), None);
            assert_eq!(window.check(), Ok(()));
            all.extend(window.item_actions());
        }
        assert_eq!(all.len(), 1 + 50 + 45 + 1 + 97);
    }

    #[test]
    fn a_code_is_never_sent_to_another_address() {
        let p = Decor::with(Arc::new(PictureOverrides::default()), Arc::new(|| 1));
        let mut h = Rec {
            self_id: Some(1),
            draws_modals: true,
            ..Rec::default()
        };
        h.rest_answers.clear();
        act(&p, &mut h, SIGN_IN);
        let route = h.rest_calls[0].0.trim_start_matches("POST ").to_string();
        let mut h = h.answer(
            "POST",
            &route,
            200,
            r#"{"location":"https://decor.fieryflames.dev.evil.example/api/authorize?code=1"}"#,
        );
        act(&p, &mut h, SIGN_IN);
        assert!(h.fetch_calls.is_empty());
    }
}
