//! TimezoneDB: show the local time of the people you talk to (Vencord userplugin: TimezoneDB).
//!
//! Ported from the TimezoneDB plugin for Vencord (https://wiki.vencord.dev/article/TimezoneDB,
//! Vencord pull request 376; GPL-3.0-or-later, Copyright (c) 2022 AAGaming and contributors). The
//! plugin keeps a timezone per user in two places: a list of your own (`/lunacord-phoenix timezone`,
//! saved in the plugin's store, always wins) and the public TimezoneDB service, where people set
//! their own zone (the browser's zone, after signing in with Discord). Vencord shows the local
//! time on profiles and next to message timestamps.
//!
//! Here: `MESSAGE_CREATE` notes who wrote each message; the first time an author is seen their zone
//! is asked from the service (`GET /api/user/{id}`, answer
//! `{"userId": "1", "timezoneId": "Europe/Berlin", "timezone": "+1"}`, 404 for a user who set none), the answer is kept for an hour and a failure pauses the lookups
//! for five minutes. The header shows the message's send time in the author's timezone,
//! bracketed beside the client's timestamp, such as `18:20 (15:20)`. Its instant comes from
//! the message snowflake, so old messages use historical daylight-saving rules. The loader
//! extends the existing timestamp text node (`lunacord_loader::hooks::header_nodes`, from
//! [`shared_zones`]); proxy launches synchronize author zones over `timezone.sub`.
//! REST history records old message authors; public lookups run later through host timers.
//!
//! needs: the profile popout line and the user context menu entry; the service's sign-in (to
//! set your own zone) stays on its web page.
//!
//! Switching it on: `[plugins.timezone_db] enabled = true`. Settings: `showInMessages` (true),
//! `use24Hour` (true), `lookUp` (true; off keeps to your own list and never calls the service).

use crate::bounded::Bounded;
use crate::commands::{self, Args, Kept, Subcommand};
use crate::header_marks::{HeaderMark, Mark, author_names};
use crate::state::Shared;
use lunacord_core::{Event, EventKind, Host, Manifest, Plugin, Val, Verdict};
use std::time::{Duration, Instant};

pub const PLUGIN_ID: &str = "timezone_db";
const API_HOST: &str = "timezonedb.catvibers.me";
const KV_OVERRIDES: &str = "overrides";
/// How long a looked-up zone (or "none") is trusted.
const TTL: Duration = Duration::from_secs(3600);
/// How long the service is left alone after a failed call.
const PAUSE: Duration = Duration::from_secs(300);
/// Authors whose zone is kept, and messages whose author is remembered.
const ZONES: usize = 2048;
const MESSAGES: usize = 4096;
const HISTORY_LOOKUP: &str = "timezone_history_lookup";
const GREY: u32 = 0x949BA4;

/// Discord snowflakes encode the creation instant, including for messages loaded from cache.
fn message_time(id: u64) -> Option<jiff::Timestamp> {
    if id == 0 {
        return None;
    }
    jiff::Timestamp::from_millisecond((id >> 22) as i64 + 1_420_070_400_000).ok()
}

/// The clock text of `zone` (an IANA name) at `now`: `14:05`, or `2:05 PM` when `h24` is off.
/// `None` for a name the zone database does not know.
fn clock_text(zone: &str, now: jiff::Timestamp, h24: bool) -> Option<String> {
    let tz = jiff::tz::TimeZone::get(zone).ok()?;
    let t = now.to_zoned_datetime(tz);
    let (h, m) = (t.hour(), t.minute());
    Some(if h24 {
        format!("{h:02}:{m:02}")
    } else {
        let (h12, am) = (if h % 12 == 0 { 12 } else { h % 12 }, h < 12);
        format!("{h12}:{m:02} {}", if am { "AM" } else { "PM" })
    })
}

/// A zone name as the service and the command write it: trimmed, and known to the database.
fn valid_zone(name: &str) -> Option<String> {
    let name = name.trim();
    let tz = jiff::tz::TimeZone::get(name).ok()?;
    // `get` is case-insensitive; keep the database's own spelling.
    tz.iana_name().map(str::to_string)
}

/// The zone in the service's answer, `timezoneId`. Its `timezone` field is only the current UTC
/// offset (`+1`), which would go stale at the next clock change.
fn zone_of(body: &Val) -> Option<String> {
    valid_zone(body.str_at(&["timezoneId"])?)
}

/// A user id from what was typed: `123`, `<@123>` or `<@!123>`.
fn user_id(text: &str) -> Option<u64> {
    text.trim()
        .trim_start_matches("<@")
        .trim_end_matches('>')
        .trim_start_matches('!')
        .parse()
        .ok()
}

#[derive(Clone, Copy)]
struct Opts {
    in_messages: bool,
    h24: bool,
    look_up: bool,
}

impl Opts {
    fn read(host: &dyn Host) -> Opts {
        let flag =
            |k: &str, default: bool| host.setting(k).and_then(|v| v.as_bool()).unwrap_or(default);
        Opts {
            in_messages: flag("showInMessages", true),
            h24: flag("use24Hour", true),
            look_up: flag("lookUp", true),
        }
    }
}

/// What the service said about one user, and when.
struct Found {
    zone: Option<String>,
    at: Instant,
}

struct State {
    /// The user's zones from the service.
    found: Bounded<u64, Found>,
    /// Message id to its author and the names the client may show them under.
    authors: Bounded<u64, (u64, Vec<String>)>,
    /// Your own list, read from the store when a message arrives or a command runs.
    mine: Vec<(u64, String)>,
    paused_until: Option<Instant>,
    h24: bool,
    remote: Bounded<u64, HeaderZone>,
    remote_users: Bounded<u64, UserZone>,
    pending: std::collections::VecDeque<u64>,
    mine_loaded: bool,
    mine_stored: bool,
    legacy_checked: bool,
    legacy: Option<Vec<(u64, String)>>,
}

impl Default for State {
    fn default() -> Self {
        State {
            found: Bounded::new(ZONES),
            authors: Bounded::new(MESSAGES),
            mine: Vec::new(),
            paused_until: None,
            h24: true,
            remote: Bounded::new(MESSAGES),
            remote_users: Bounded::new(ZONES),
            pending: std::collections::VecDeque::new(),
            mine_loaded: false,
            mine_stored: false,
            legacy_checked: false,
            legacy: None,
        }
    }
}

impl State {
    /// The zone to show for `user`: your own entry first, then the service's.
    fn zone_of(&self, user: u64) -> Option<String> {
        self.mine
            .iter()
            .find(|(id, _)| *id == user)
            .map(|(_, z)| z.clone())
            .or_else(|| self.found.get(&user)?.zone.clone())
    }
}

fn decode_mine(value: Val) -> Vec<(u64, String)> {
    let Val::Map(fields) = value else {
        return Vec::new();
    };
    let mut out: Vec<(u64, String)> = fields
        .iter()
        .filter_map(|(k, v)| Some((k.as_str()?.parse().ok()?, valid_zone(v.as_str()?)?)))
        .collect();
    out.sort();
    out
}

fn write_mine(host: &mut dyn Host, mine: &[(u64, String)]) {
    let map = mine
        .iter()
        .map(|(id, zone)| (Val::Str(id.to_string()), Val::Str(zone.clone())))
        .collect();
    host.kv_set(KV_OVERRIDES, Val::Map(map));
}

/// A known message's timezone, synchronized to proxy-mode renderers. The renderer
/// computes the current time locally, so the clock does not freeze at synchronization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeaderZone {
    pub id: u64,
    pub names: Vec<String>,
    pub zone: String,
    pub h24: bool,
}

/// One author's timezone, also usable for native messages loaded entirely from local cache.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserZone {
    pub user: u64,
    pub zone: String,
    pub h24: bool,
}

/// The header clocks of the built-in plugin, which the loader's row hook reads.
#[derive(Clone, Default)]
pub struct Zones(Shared<State>);

impl Zones {
    /// Current-time compatibility for callers of the newer upstream pipe interface.
    pub fn clock_of(&self, message: u64) -> Clock {
        let user = self.0.lock().authors.get(&message).map(|(user, _)| *user);
        user.map(|user| self.clock_of_user(user))
            .unwrap_or_default()
    }

    /// A current-time clock for the upstream user-menu interface. Message headers still use
    /// the stored IANA zone at the message timestamp through `of_author`.
    pub fn clock_of_user(&self, user: u64) -> Clock {
        let st = self.0.lock();
        let remote = st.remote_users.get(&user);
        let zone = remote
            .map(|row| row.zone.clone())
            .or_else(|| st.zone_of(user));
        let offset_min = zone.and_then(|zone| {
            let tz = jiff::tz::TimeZone::get(&zone).ok()?;
            Some(
                tz.to_offset(jiff::Timestamp::now())
                    .seconds()
                    .div_euclid(60),
            )
        });
        Clock {
            offset_min,
            h24: remote.map_or(st.h24, |row| row.h24),
            pending: st.pending.contains(&user),
        }
    }

    pub fn users(&self) -> Vec<UserZone> {
        let st = self.0.lock();
        let mut known: std::collections::BTreeMap<_, _> = st
            .found
            .iter()
            .filter_map(|(&user, found)| Some((user, found.zone.clone()?)))
            .collect();
        for (user, zone) in st
            .legacy
            .as_ref()
            .filter(|_| !st.mine_stored)
            .unwrap_or(&st.mine)
        {
            known.insert(*user, zone.clone());
        }
        known
            .into_iter()
            .map(|(user, zone)| UserZone {
                user,
                zone,
                h24: st.h24,
            })
            .collect()
    }
    pub fn of_author(&self, user: u64, message: u64) -> Option<HeaderMark> {
        let st = self.0.lock();
        let remote = st.remote_users.get(&user);
        let zone = remote
            .map(|row| row.zone.clone())
            .or_else(|| st.zone_of(user))?;
        let h24 = remote.map_or(st.h24, |row| row.h24);
        Some(HeaderMark {
            names: vec![],
            mark: Mark {
                text: format!("({})", clock_text(&zone, message_time(message)?, h24)?),
                color: GREY,
            },
        })
    }
    pub fn apply_users(&self, reset: bool, users: &[UserZone], remove: &[u64]) {
        let mut st = self.0.lock();
        if reset {
            st.remote_users = Bounded::new(ZONES);
        }
        for row in users {
            if row.user != 0 && valid_zone(&row.zone).is_some() {
                st.remote_users.put(row.user, row.clone());
            }
        }
        for user in remove {
            st.remote_users.remove(user);
        }
    }

    /// Known history and live messages with an available author timezone.
    pub fn all(&self) -> Vec<HeaderZone> {
        let st = self.0.lock();
        let mut rows: Vec<_> = st
            .authors
            .iter()
            .filter_map(|(&id, (author, names))| {
                Some(HeaderZone {
                    id,
                    names: names.clone(),
                    zone: st.zone_of(*author)?,
                    h24: st.h24,
                })
            })
            .collect();
        rows.sort_by_key(|row| row.id);
        rows
    }

    /// Apply proxy updates and return only IDs whose headers changed.
    pub fn apply_remote(&self, reset: bool, rows: &[HeaderZone], remove: &[u64]) -> Vec<u64> {
        let mut st = self.0.lock();
        let mut dirty = Vec::new();
        if reset {
            dirty.extend(st.remote.iter().map(|(&id, _)| id));
            st.remote = Bounded::new(MESSAGES);
        }
        for row in rows {
            if valid_zone(&row.zone).is_some() && st.remote.get(&row.id) != Some(row) {
                dirty.push(row.id);
                let (_, evicted) = st.remote.put(row.id, row.clone());
                dirty.extend(evicted.into_iter().map(|(id, _)| id));
            }
        }
        for id in remove {
            if st.remote.get(id).is_some() {
                dirty.push(*id);
            }
            st.remote.remove(id);
        }
        dirty.sort_unstable();
        dirty.dedup();
        dirty
    }
    /// The send time from the message ID, converted to its author's timezone.
    pub fn of_message(&self, id: u64) -> Option<HeaderMark> {
        self.of_message_at(id, message_time(id)?)
    }

    fn of_message_at(&self, id: u64, now: jiff::Timestamp) -> Option<HeaderMark> {
        let st = self.0.lock();
        if let Some(remote) = st.remote.get(&id) {
            return Some(HeaderMark {
                names: remote.names.clone(),
                mark: Mark {
                    text: format!("({})", clock_text(&remote.zone, now, remote.h24)?),
                    color: GREY,
                },
            });
        }
        let (author, names) = st.authors.get(&id)?;
        let text = clock_text(&st.zone_of(*author)?, now, st.h24)?;
        Some(HeaderMark {
            names: names.clone(),
            mark: Mark {
                text: format!("({text})"),
                color: GREY,
            },
        })
    }
}

pub fn shared_zones() -> Zones {
    static SHARED: std::sync::OnceLock<Shared<State>> = std::sync::OnceLock::new();
    Zones(SHARED.get_or_init(Shared::default).clone())
}

pub struct TimezoneDb {
    prepared: Kept,
    manifest: Manifest,
    state: Shared<State>,
}

impl TimezoneDb {
    pub fn new() -> TimezoneDb {
        TimezoneDb::with_state(Shared::default())
    }

    /// The built-in plugin, sharing its zones with [`shared_zones`].
    pub fn builtin() -> TimezoneDb {
        TimezoneDb::with_state(shared_zones().0)
    }

    fn with_state(state: Shared<State>) -> TimezoneDb {
        TimezoneDb {
            prepared: Shared::default(),
            manifest: {
                let mut m = Manifest::new(
                    PLUGIN_ID,
                    "TimezoneDB",
                    env!("CARGO_PKG_VERSION"),
                    "Shows the local time of the people you talk to",
                );
                m.authors = vec!["Cheterin Group".into()];
                m.fetch = vec![API_HOST.into()];
                m
            },
            state,
        }
    }

    /// The service's zone for `user`, from the cache or the network; `None` when unknown, paused
    /// or the lookup failed.
    fn look_up(&self, host: &mut dyn Host, user: u64) -> Option<String> {
        {
            let st = self.state.lock();
            if let Some(f) = st.found.get(&user)
                && f.at.elapsed() < TTL
            {
                return f.zone.clone();
            }
            if st.paused_until.is_some_and(|t| Instant::now() < t) {
                return None;
            }
        }
        let url = format!("https://{API_HOST}/api/user/{user}");
        let zone = match host.fetch_with("GET", &url, &[("Accept", "application/json")], None) {
            Ok(r) if r.status == 200 => r.body.as_ref().and_then(zone_of),
            // The user set no zone.
            Ok(r) if r.status == 404 => None,
            Ok(r) => {
                host.log(&format!("TimezoneDB answered {}", r.status));
                self.pause();
                return None;
            }
            Err(e) => {
                host.log(&format!("TimezoneDB: {e}"));
                self.pause();
                return None;
            }
        };
        self.state.lock().found.put(
            user,
            Found {
                zone: zone.clone(),
                at: Instant::now(),
            },
        );
        zone
    }

    fn pause(&self) {
        self.state.lock().paused_until = Some(Instant::now() + PAUSE);
    }

    /// The `/lunacord-phoenix timezone` command. Register it with `Commands::with`.
    pub fn command(&self) -> Box<dyn Subcommand> {
        commands::kept_answer(
            PLUGIN_ID,
            "timezone",
            "Show or set the timezone of a user (your own list wins over TimezoneDB)",
            &self.prepared,
        )
        .option(
            "zones",
            "List valid timezone names: all or a region such as Europe/",
            false,
        )
        .option("user", "User id or mention", false)
        .option("zone", "Timezone name, like Europe/Berlin, or clear", false)
        .boxed()
    }
    /// Read and write only under TimezoneDB's host scope, never the commands scope.
    fn sync_mine(&self, host: &mut dyn Host) {
        let load = !self.state.lock().mine_loaded;
        let saved = if load {
            host.kv_get(KV_OVERRIDES)
        } else {
            None
        };
        let write = {
            let mut state = self.state.lock();
            if load {
                state.mine_stored = matches!(saved, Some(Val::Map(_)));
                state.mine = saved.map(decode_mine).unwrap_or_default();
                state.mine_loaded = true;
            }
            if state.mine_stored {
                state.legacy = None;
                None
            } else if let Some(legacy) = state.legacy.take() {
                state.mine = legacy;
                state.mine_stored = true;
                Some(state.mine.clone())
            } else {
                None
            }
        };
        if let Some(mine) = write {
            write_mine(host, &mine);
        }
    }

    fn answer(&self, host: &mut dyn Host, args: &Args) -> String {
        if let Some(filter) = args.get("zones") {
            let filter = if filter.eq_ignore_ascii_case("all") {
                ""
            } else {
                filter
            };
            let names: Vec<_> = jiff::tz::db()
                .available()
                .filter(|name| {
                    name.to_string()
                        .to_ascii_lowercase()
                        .contains(&filter.to_ascii_lowercase())
                })
                .collect();
            let shown = names
                .iter()
                .take(30)
                .map(|n| format!("`{n}`"))
                .collect::<Vec<_>>()
                .join(", ");
            return format!(
                "Valid IANA timezone names ({} matches): {shown}\nUse `zones:Europe/` or another region to filter. Full list: https://lunafromtsb.github.io/Lunacord-Phoenix/plugins/TimezoneDB/",
                names.len()
            );
        }
        self.sync_mine(host);
        let mine = self.state.lock().mine.clone();
        let Some(typed) = args.get("user") else {
            if mine.is_empty() {
                return "No timezones of your own yet. `/lunacord-phoenix timezone user:<id> \
                                zone:Europe/Berlin` sets one, `zone:clear` removes it. \
                                Valid names include `Europe/London`, `America/New_York`, `Asia/Kolkata`, \
                                `Asia/Tokyo`, `Australia/Sydney`, `Etc/UTC`. Use `zones:all` to list names."
                            .into();
            }
            let now = jiff::Timestamp::now();
            let h24 = Opts::read(host).h24;
            let mut out = format!("**{} timezones of your own**", mine.len());
            for (id, zone) in &mine {
                let time = clock_text(zone, now, h24).unwrap_or_default();
                out.push_str(&format!("\n- <@{id}> {zone} ({time})"));
            }
            return out;
        };
        let Some(user) = user_id(typed) else {
            return "`user` must be a user id or a mention.".into();
        };
        if let Some(zone) = args.get("zone") {
            let mut mine = mine;
            if zone.trim().eq_ignore_ascii_case("clear") {
                mine.retain(|(id, _)| *id != user);
                write_mine(host, &mine);
                {
                    let mut state = self.state.lock();
                    state.mine = mine;
                    state.mine_stored = true;
                    state.mine_loaded = true;
                }
                return format!("Removed the timezone of <@{user}>.");
            }
            let Some(zone) = valid_zone(zone) else {
                return format!(
                    "`{}` is not a timezone name. Use one like `Europe/Berlin` or `America/New_York`.",
                    zone.trim()
                );
            };
            mine.retain(|(id, _)| *id != user);
            mine.push((user, zone.clone()));
            mine.sort();
            write_mine(host, &mine);
            {
                let mut state = self.state.lock();
                state.mine = mine;
                state.mine_stored = true;
                state.mine_loaded = true;
            }
            return format!("<@{user}> is now in {zone}.");
        }
        let opts = Opts::read(host);
        let own = mine
            .iter()
            .find(|(id, _)| *id == user)
            .map(|(_, z)| z.clone());
        let (zone, from) = match own {
            Some(z) => (Some(z), "your list"),
            None if opts.look_up => (self.look_up(host, user), "TimezoneDB"),
            None => (None, "your list"),
        };
        match zone {
            Some(z) => format!(
                "<@{user}>: {z}, {} now (from {from}).",
                clock_text(&z, jiff::Timestamp::now(), opts.h24).unwrap_or_default()
            ),
            None => format!("No timezone known for <@{user}>."),
        }
    }
}

fn recover_legacy_for(state: &Shared<State>, host: &dyn Host) {
    if host.plugin_enabled(PLUGIN_ID) == Some(false) {
        return;
    }
    {
        let mut state = state.lock();
        if state.mine_stored || state.legacy_checked {
            return;
        }
        state.legacy_checked = true;
    }
    if let Some(value) = host.kv_get(KV_OVERRIDES) {
        let mine = decode_mine(value);
        if !mine.is_empty() {
            state.lock().legacy = Some(mine);
        }
    }
}

/// Import v1.4.16 and earlier overrides from the Commands-owned store once, without
/// granting TimezoneDB access to another plugin's storage or changing the Host API.
pub fn recover_legacy_command_store(host: &dyn Host) {
    recover_legacy_for(&shared_zones().0, host);
}

/// Hydrate saved overrides in the owning host scope before the proxy publishes author zones.
/// This also works when every visible message came from the client's local cache.
pub fn hydrate_overrides(host: &mut dyn Host) {
    TimezoneDb::builtin().sync_mine(host);
}

impl Default for TimezoneDb {
    fn default() -> Self {
        Self::new()
    }
}

fn is_history(method: &str, route: &str) -> bool {
    let path = route.split('?').next().unwrap_or_default();
    let parts: Vec<_> = path.trim_matches('/').split('/').collect();
    method == "GET" && matches!(parts.as_slice(), ["channels", _, "messages"])
}

impl Plugin for TimezoneDb {
    fn manifest(&self) -> &Manifest {
        &self.manifest
    }

    fn wants(&self, event: &EventKind) -> bool {
        match event {
            EventKind::Dispatch { name } => {
                matches!(
                    *name,
                    "READY" | "RESUMED" | "MESSAGE_CREATE" | lunacord_core::plugin::TIMER_EVENT
                )
            }
            EventKind::RestRequest { method, route } => commands::is_interaction(method, route),
            EventKind::RestResponse { method, route } => is_history(method, route),
            _ => false,
        }
    }

    fn wants_gateway(&self) -> bool {
        true
    }

    fn on_event(&self, host: &mut dyn Host, event: Event<'_>) -> Verdict {
        self.sync_mine(host);
        if let Event::RestRequest {
            method,
            route,
            body: Some(body),
        } = &event
            && commands::is_interaction(method, route)
            && let Some(call) = commands::invocation(body)
            && call.sub == "timezone"
        {
            let args = Args {
                options: call.options.into_iter().collect(),
            };
            *self.prepared.lock() = Some(self.answer(host, &args));
            return Verdict::Pass;
        }
        if let Event::RestResponse {
            method,
            route,
            status: 200,
            body,
        } = &event
            && is_history(method, route)
        {
            let opts = Opts::read(host);
            if !opts.in_messages {
                return Verdict::Pass;
            }
            let schedule = {
                let mut st = self.state.lock();
                st.h24 = opts.h24;
                for message in body.as_list() {
                    let (Some(id), Some(author)) =
                        (message.id_at(&["id"]), message.id_at(&["author", "id"]))
                    else {
                        continue;
                    };
                    if message.at(&["author", "bot"]).and_then(Val::as_bool) == Some(true) {
                        continue;
                    }
                    st.authors.put(id, (author, author_names(message)));
                    if opts.look_up
                        && st.zone_of(author).is_none()
                        && !st.pending.contains(&author)
                        && st.pending.len() < ZONES
                    {
                        st.pending.push_back(author);
                    }
                }
                !st.pending.is_empty()
            };
            if schedule {
                host.cancel_schedule(HISTORY_LOOKUP);
                if host.schedule(1, HISTORY_LOOKUP).is_err() {
                    self.state.lock().pending.clear();
                }
            }
            return Verdict::Pass;
        }
        if let Event::Dispatch {
            name: lunacord_core::plugin::TIMER_EVENT,
            payload,
            ..
        } = &event
            && payload.str_at(&["d", "tag"]) == Some(HISTORY_LOOKUP)
        {
            let opts = Opts::read(host);
            if !opts.in_messages || !opts.look_up {
                self.state.lock().pending.clear();
                return Verdict::Pass;
            }
            let author = self.state.lock().pending.pop_front();
            if let Some(author) = author {
                self.look_up(host, author);
            }
            if !self.state.lock().pending.is_empty() {
                let _ = host.schedule(100, HISTORY_LOOKUP);
            }
            return Verdict::Pass;
        }
        let Event::Dispatch {
            name: "MESSAGE_CREATE",
            payload,
            ..
        } = event
        else {
            return Verdict::Pass;
        };
        let Some(d) = payload.get("d") else {
            return Verdict::Pass;
        };
        let (Some(id), Some(author)) = (d.id_at(&["id"]), d.id_at(&["author", "id"])) else {
            return Verdict::Pass;
        };
        let opts = Opts::read(host);
        if !opts.in_messages || d.at(&["author", "bot"]).and_then(Val::as_bool) == Some(true) {
            return Verdict::Pass;
        }
        {
            let mut st = self.state.lock();
            st.h24 = opts.h24;
            st.authors.put(id, (author, author_names(d)));
        }
        let has_own = self.state.lock().mine.iter().any(|(u, _)| *u == author);
        if opts.look_up && !has_own {
            let queued = {
                let mut st = self.state.lock();
                if !st.pending.contains(&author) && st.pending.len() < ZONES {
                    st.pending.push_back(author);
                }
                !st.pending.is_empty()
            };
            if queued && host.schedule(1, HISTORY_LOOKUP).is_err() {
                self.state.lock().pending.clear();
            }
        }
        Verdict::Pass
    }
}

pub const MENU_TIME: &str = "local_time";
/// What a row needs to draw a clock: numbers only, so it can cross the pipe.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    /// The author's offset from UTC now, in minutes; `None`: no zone known.
    pub offset_min: Option<i32>,
    pub h24: bool,
    /// The author's zone is being looked up: ask again soon.
    pub pending: bool,
}

/// `14:05`, or `2:05 PM` when `h24` is off.
fn time_text(h: i64, m: i64, h24: bool) -> String {
    if h24 {
        format!("{h:02}:{m:02}")
    } else {
        let (h12, am) = (if h % 12 == 0 { 12 } else { h % 12 }, h < 12);
        format!("{h12}:{m:02} {}", if am { "AM" } else { "PM" })
    }
}

/// The local time of someone `offset_min` minutes from UTC, at `now_ms` (Unix milliseconds).
/// `None` for an offset no zone has.
pub fn offset_time(offset_min: i32, h24: bool, now_ms: i64) -> Option<String> {
    if offset_min.abs() > 26 * 60 {
        return None;
    }
    let minutes = (now_ms.div_euclid(60_000) + i64::from(offset_min)).rem_euclid(24 * 60);
    Some(time_text(minutes / 60, minutes % 60, h24))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::Args;
    use crate::testutil::{Rec, j};

    fn at(s: &str) -> jiff::Timestamp {
        s.parse().unwrap()
    }

    fn create(p: &TimezoneDb, h: &mut Rec, id: u64, author: u64) {
        let mut frame = j(&format!(
            r#"{{"op":0,"t":"MESSAGE_CREATE","d":{{"id":"{id}","channel_id":"5","content":"hi","author":{{"id":"{author}","username":"ann","global_name":"Ann"}}}}}}"#
        ));
        let mut ex = Vec::new();
        let v = p.on_event(
            h,
            Event::Dispatch {
                name: "MESSAGE_CREATE",
                payload: &mut frame,
                extra: &mut ex,
            },
        );
        assert_eq!(v, Verdict::Pass);
        // Service lookups happen on the scheduled worker, never while dispatching the message.
        let mut timer = Rec::timer_frame(HISTORY_LOOKUP);
        p.on_event(
            h,
            Event::Dispatch {
                name: lunacord_core::plugin::TIMER_EVENT,
                payload: &mut timer,
                extra: &mut ex,
            },
        );
    }

    fn run(p: &TimezoneDb, h: &mut Rec, options: &[(&str, &str)]) -> String {
        p.answer(
            h,
            &Args {
                options: options
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
            },
        )
    }

    const NOW: &str = "2026-12-20T13:05:00Z";

    #[test]
    fn clock_text_in_both_formats_and_with_dst() {
        assert_eq!(
            clock_text("Europe/Berlin", at(NOW), true).as_deref(),
            Some("14:05")
        );
        assert_eq!(
            clock_text("Asia/Tokyo", at(NOW), false).as_deref(),
            Some("10:05 PM")
        );
        // Summer time: Berlin is two hours ahead in July.
        assert_eq!(
            clock_text("Europe/Berlin", at("2026-07-01T00:30:00Z"), true).as_deref(),
            Some("02:30")
        );
        assert_eq!(
            clock_text("Pacific/Auckland", at("2026-12-20T11:00:00Z"), false).as_deref(),
            Some("12:00 AM")
        );
        assert_eq!(clock_text("Not/AZone", at(NOW), true), None);
    }

    #[test]
    fn zone_names_and_answers() {
        assert_eq!(
            valid_zone(" europe/berlin ").as_deref(),
            Some("Europe/Berlin")
        );
        assert_eq!(valid_zone("Mars/Base"), None);
        assert_eq!(
            zone_of(&j(r#"{"timezoneId":"America/New_York"}"#)).as_deref(),
            Some("America/New_York")
        );
        assert_eq!(zone_of(&j(r#"{"timezoneId":"nope"}"#)), None);
        // The service's answer as it is; the offset alone is not a zone.
        assert_eq!(
            zone_of(&j(
                r#"{"userId":"1","timezoneId":"Europe/Berlin","timezone":"+1"}"#
            ))
            .as_deref(),
            Some("Europe/Berlin")
        );
        assert_eq!(zone_of(&j(r#"{"timezone":"+1"}"#)), None);
        assert_eq!(user_id("<@!42>"), Some(42));
        assert_eq!(user_id(" 7 "), Some(7));
        assert_eq!(user_id("bob"), None);
    }

    #[test]
    fn a_message_gets_its_authors_local_time() {
        let p = TimezoneDb::new();
        let url = format!("GET https://{API_HOST}/api/user/77");
        let mut h = Rec::default().answer_fetch(
            "GET",
            &url["GET ".len()..],
            200,
            r#"{"timezoneId":"Europe/Berlin"}"#,
        );
        create(&p, &mut h, 900, 77);
        let zones = Zones(p.state.clone());
        let mark = zones.of_message_at(900, at(NOW)).unwrap();
        assert_eq!(mark.mark.text, "(14:05)");
        assert_eq!(mark.names, ["Ann", "ann"]);
        // The second message of the same author does not ask again.
        create(&p, &mut h, 901, 77);
        assert_eq!(h.fetch_calls.len(), 1);
        assert!(zones.of_message_at(901, at(NOW)).is_some());
        assert!(zones.of_message_at(1, at(NOW)).is_none());
    }

    #[test]
    fn unknown_users_failures_and_bots_show_nothing() {
        let p = TimezoneDb::new();
        let mut h = Rec::default();
        create(&p, &mut h, 900, 77);
        assert!(Zones(p.state.clone()).of_message_at(900, at(NOW)).is_none());
        // A refused call pauses the service: the next author is not asked.
        let q = TimezoneDb::new();
        let mut h = Rec::default().answer_fetch(
            "GET",
            &format!("https://{API_HOST}/api/user/1"),
            500,
            "{}",
        );
        create(&q, &mut h, 10, 1);
        create(&q, &mut h, 11, 2);
        assert_eq!(h.fetch_calls.len(), 1);
        assert!(h.logs.iter().any(|l| l.contains("500")));
        // A switched-off message clock is not even noted.
        let b = TimezoneDb::new();
        let mut h = Rec::default().with("showInMessages", Val::Bool(false));
        create(&b, &mut h, 10, 1);
        assert!(h.fetch_calls.is_empty());
    }

    #[test]
    fn your_own_list_wins_and_needs_no_network() {
        let p = TimezoneDb::new();
        let mut h = Rec::default();
        assert!(
            run(&p, &mut h, &[("user", "<@77>"), ("zone", "asia/tokyo")]).contains("Asia/Tokyo")
        );
        create(&p, &mut h, 900, 77);
        assert!(
            h.fetch_calls.is_empty(),
            "an entry of your own skips the service"
        );
        let mark = Zones(p.state.clone()).of_message_at(900, at(NOW)).unwrap();
        assert_eq!(mark.mark.text, "(22:05)");
        assert!(run(&p, &mut h, &[]).contains("<@77> Asia/Tokyo"));
        assert!(run(&p, &mut h, &[("user", "77")]).contains("from your list"));
        assert!(run(&p, &mut h, &[("user", "77"), ("zone", "clear")]).contains("Removed"));
        assert!(run(&p, &mut h, &[]).contains("No timezones of your own"));
    }

    #[test]
    fn the_command_refuses_bad_input_and_asks_the_service() {
        let p = TimezoneDb::new();
        let mut h = Rec::default().answer_fetch(
            "GET",
            &format!("https://{API_HOST}/api/user/5"),
            200,
            r#"{"timezoneId":"Asia/Kolkata"}"#,
        );
        assert!(run(&p, &mut h, &[("user", "x")]).contains("must be a user id"));
        assert!(
            run(&p, &mut h, &[("user", "5"), ("zone", "Mars/Base")]).contains("not a timezone")
        );
        assert!(run(&p, &mut h, &[("user", "5")]).contains("Asia/Kolkata"));
        let mut off = Rec::default().with("lookUp", Val::Bool(false));
        assert!(run(&p, &mut off, &[("user", "5")]).contains("No timezone known"));
        assert!(off.fetch_calls.is_empty());
        assert_eq!(p.manifest().fetch, [API_HOST]);
    }
    fn history(p: &TimezoneDb, h: &mut Rec, text: &str) {
        let mut body = j(text);
        assert_eq!(
            p.on_event(
                h,
                Event::RestResponse {
                    method: "GET",
                    route: "/channels/5/messages",
                    status: 200,
                    body: &mut body,
                }
            ),
            Verdict::Pass
        );
    }

    #[test]
    fn old_messages_and_later_overrides_reach_proxy_snapshots() {
        let p = TimezoneDb::new();
        let mut h = Rec::default().with("lookUp", Val::Bool(false));
        history(
            &p,
            &mut h,
            r#"[{"id":"801","author":{"id":"77","username":"ann"}},{"id":"802","author":{"id":"77","global_name":"Ann"}}]"#,
        );
        let zones = Zones(p.state.clone());
        assert!(zones.all().is_empty());
        run(
            &p,
            &mut h,
            &[("user", "77"), ("zone", "America/Argentina/Buenos_Aires")],
        );
        let rows = zones.all();
        assert_eq!(rows.iter().map(|r| r.id).collect::<Vec<_>>(), [801, 802]);
        assert_eq!(rows[0].names, ["ann"]);
        let renderer = Zones::default();
        assert_eq!(renderer.apply_remote(true, &rows, &[]), [801, 802]);
        assert_eq!(
            renderer.of_message_at(801, at(NOW)).unwrap().mark.text,
            "(10:05)"
        );
        assert_eq!(
            renderer
                .of_message_at(801, at("2026-12-20T13:06:00Z"))
                .unwrap()
                .mark
                .text,
            "(10:06)"
        );
        assert!(renderer.apply_remote(false, &rows, &[]).is_empty());
        assert_eq!(renderer.apply_remote(false, &[], &[801]), [801]);
        assert!(renderer.of_message(801).is_none());
        assert_eq!(renderer.apply_remote(true, &[], &[]), [802]);
        assert!(h.fetch_calls.is_empty());
    }

    #[test]
    fn history_lookups_are_deferred_and_deduplicated() {
        let p = TimezoneDb::new();
        let mut h = Rec::default().answer_fetch(
            "GET",
            &format!("https://{API_HOST}/api/user/77"),
            200,
            r#"{"timezoneId":"Asia/Tokyo"}"#,
        );
        history(
            &p,
            &mut h,
            r#"[{"id":"901","author":{"id":"77","username":"ann"}},{"id":"902","author":{"id":"77","username":"ann"}}]"#,
        );
        assert!(
            h.fetch_calls.is_empty(),
            "history response never waits on the service"
        );
        assert_eq!(h.scheduled, [(1, HISTORY_LOOKUP.to_string())]);
        assert_eq!(p.state.lock().pending.len(), 1);
        let mut frame = Rec::timer_frame(HISTORY_LOOKUP);
        p.on_event(
            &mut h,
            Event::Dispatch {
                name: lunacord_core::plugin::TIMER_EVENT,
                payload: &mut frame,
                extra: &mut vec![],
            },
        );
        assert_eq!(h.fetch_calls.len(), 1);
        assert_eq!(Zones(p.state.clone()).all().len(), 2);
        assert!(p.state.lock().pending.is_empty());
    }

    #[test]
    fn malformed_zones_and_disabled_history_do_not_create_clocks() {
        let renderer = Zones::default();
        assert!(
            renderer
                .apply_remote(
                    false,
                    &[HeaderZone {
                        id: 1,
                        names: vec![],
                        zone: "Mars/Base".into(),
                        h24: true
                    }],
                    &[]
                )
                .is_empty()
        );
        let p = TimezoneDb::new();
        let mut h = Rec::default().with("showInMessages", Val::Bool(false));
        history(&p, &mut h, r#"[{"id":"801","author":{"id":"77"}}]"#);
        assert_eq!(p.state.lock().authors.len(), 0);
        assert!(h.scheduled.is_empty());
        assert!(p.wants(&EventKind::RestResponse {
            method: "GET",
            route: "/channels/5/messages?before=9"
        }));
        assert!(!p.wants(&EventKind::RestResponse {
            method: "GET",
            route: "/channels/5/messages/7"
        }));
    }
    fn owned_command(
        p: &TimezoneDb,
        owner: &mut Rec,
        framework: &mut Rec,
        options: &[(&str, &str)],
    ) -> String {
        let options: Vec<_> = options
            .iter()
            .map(|(name, value)| serde_json::json!({"name":name,"type":3,"value":value}))
            .collect();
        let mut body = Val::from_json(serde_json::json!({
            "application_id": commands::APP_ID, "type":2,
            "data":{"name":commands::COMMAND_NAME,"options":[{"name":"timezone","type":1,"options":options}]}
        }));
        assert!(p.wants(&EventKind::RestRequest {
            method: "POST",
            route: "/interactions"
        }));
        assert_eq!(
            p.on_event(
                owner,
                Event::RestRequest {
                    method: "POST",
                    route: "/interactions",
                    body: Some(&mut body)
                }
            ),
            Verdict::Pass
        );
        p.command().run(
            framework,
            &Args {
                options: Default::default(),
            },
        )
    }

    #[test]
    fn command_uses_owner_storage_and_survives_messages_and_restart() {
        let p = TimezoneDb::new();
        let mut owner = Rec::default().with("use24Hour", Val::Bool(false));
        let mut commands = Rec::default();
        assert!(
            owned_command(
                &p,
                &mut owner,
                &mut commands,
                &[("user", "77"), ("zone", "America/Argentina/Buenos_Aires")]
            )
            .contains("Buenos_Aires")
        );
        assert!(
            commands.kv.is_empty(),
            "the commands plugin must never own timezone storage"
        );
        assert!(owner.kv.contains_key(KV_OVERRIDES));
        create(&p, &mut owner, 990, 77);
        assert_eq!(
            Zones(p.state.clone())
                .of_message_at(990, at(NOW))
                .unwrap()
                .mark
                .text,
            "(10:05 AM)"
        );
        let restarted = TimezoneDb::new();
        create(&restarted, &mut owner, 991, 77);
        assert_eq!(
            Zones(restarted.state.clone()).all()[0].zone,
            "America/Argentina/Buenos_Aires"
        );
        assert!(owner.fetch_calls.is_empty());
        assert!(
            owned_command(
                &restarted,
                &mut owner,
                &mut commands,
                &[("user", "77"), ("zone", "clear")]
            )
            .contains("Removed")
        );
        assert!(Zones(restarted.state.clone()).all().is_empty());
    }

    #[test]
    fn old_command_store_migrates_without_overriding_an_explicit_clear() {
        let p = TimezoneDb::new();
        let mut owner = Rec::default().with("lookUp", Val::Bool(false));
        let mut commands = Rec::default();
        commands.kv.insert(
            KV_OVERRIDES.into(),
            j(r#"{"77":"America/Argentina/Buenos_Aires"}"#),
        );
        create(&p, &mut owner, 900, 77);
        recover_legacy_for(&p.state, &commands);
        create(&p, &mut owner, 901, 77);
        assert_eq!(
            Zones(p.state.clone()).all().len(),
            2,
            "migration restores clocks on already loaded messages too"
        );
        assert!(owner.kv.contains_key(KV_OVERRIDES));
        owned_command(
            &p,
            &mut owner,
            &mut commands,
            &[("user", "77"), ("zone", "clear")],
        );
        let restarted = TimezoneDb::new();
        recover_legacy_for(&restarted.state, &commands);
        create(&restarted, &mut owner, 902, 77);
        assert!(
            Zones(restarted.state.clone()).all().is_empty(),
            "cleared canonical storage wins over an old legacy copy"
        );
    }
    #[test]
    fn configured_author_clocks_do_not_require_any_observed_message() {
        let p = TimezoneDb::new();
        let mut owner = Rec::default();
        let mut framework = Rec::default();
        owned_command(
            &p,
            &mut owner,
            &mut framework,
            &[("user", "77"), ("zone", "America/Argentina/Buenos_Aires")],
        );
        let local = Zones(p.state.clone());
        assert!(
            local.all().is_empty(),
            "no message IDs have crossed the proxy"
        );
        let users = local.users();
        assert_eq!(users.len(), 1);
        let renderer = Zones::default();
        renderer.apply_users(true, &users, &[]);
        assert!(
            renderer
                .of_author(77, 999)
                .unwrap()
                .mark
                .text
                .starts_with("(")
        );
        assert!(renderer.of_message(999).is_none());
        renderer.apply_users(false, &[], &[77]);
        assert!(renderer.of_author(77, 999).is_none());
    }

    #[test]
    fn message_clocks_use_send_time_and_historical_dst_not_the_current_clock() {
        let renderer = Zones::default();
        renderer.apply_users(
            true,
            &[UserZone {
                user: 77,
                zone: "America/Argentina/Buenos_Aires".into(),
                h24: true,
            }],
            &[],
        );
        let id_at = |time: &str| ((at(time).as_millisecond() - 1_420_070_400_000) as u64) << 22;
        let first = id_at("2026-12-21T18:20:00Z");
        let second = id_at("2026-12-21T18:10:00Z");
        assert_eq!(renderer.of_author(77, first).unwrap().mark.text, "(15:20)");
        assert_eq!(renderer.of_author(77, second).unwrap().mark.text, "(15:10)");
        assert!(renderer.of_author(77, 0).is_none());
        renderer.apply_users(
            false,
            &[UserZone {
                user: 77,
                zone: "Europe/Berlin".into(),
                h24: true,
            }],
            &[],
        );
        assert_eq!(
            renderer
                .of_author(77, id_at("2026-01-01T18:20:00Z"))
                .unwrap()
                .mark
                .text,
            "(19:20)"
        );
        assert_eq!(
            renderer
                .of_author(77, id_at("2026-07-01T18:20:00Z"))
                .unwrap()
                .mark
                .text,
            "(20:20)"
        );
    }
}
