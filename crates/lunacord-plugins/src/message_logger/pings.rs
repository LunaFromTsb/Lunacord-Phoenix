//! Ghost pings are deleted messages that actually mentioned this account, not text matches.
//! Broadcast opt-outs follow Discord's per-server suppress_everyone/suppress_roles settings.
use crate::bounded::Bounded;
use lunacord_core::Val;
use std::collections::{HashMap, HashSet};
#[derive(Default)]
struct Guild {
    everyone: bool,
    roles: bool,
    mine: HashSet<u64>,
}
pub(super) struct Pings {
    guilds: HashMap<u64, Guild>,
    seen: Bounded<u64, bool>,
    online: bool,
}
impl Default for Pings {
    fn default() -> Self {
        Self {
            guilds: HashMap::new(),
            seen: Bounded::new(32768),
            online: false,
        }
    }
}
impl Pings {
    fn settings(&mut self, value: &Val) {
        if let Some(id) = value.id_at(&["guild_id"]) {
            let guild = self.guilds.entry(id).or_default();
            if let Some(flag) = value.get("suppress_everyone").and_then(Val::as_bool) {
                guild.everyone = flag;
            }
            if let Some(flag) = value.get("suppress_roles").and_then(Val::as_bool) {
                guild.roles = flag;
            }
        }
    }
    fn member(&mut self, guild: u64, member: &Val, me: Option<u64>) {
        if me.is_some()
            && member.id_at(&["user", "id"]) == me
            && let Some(roles) = member.get("roles")
        {
            self.guilds.entry(guild).or_default().mine =
                roles.as_list().iter().filter_map(Val::snowflake).collect();
        }
    }
    pub fn observe(&mut self, name: &str, data: &Val, me: Option<u64>) {
        match name {
            "READY" => {
                *self = Self::default();
                let settings = data.get("user_guild_settings");
                for row in settings
                    .and_then(|v| v.get("entries"))
                    .or(settings)
                    .map(Val::as_list)
                    .unwrap_or_default()
                {
                    self.settings(row);
                }
                self.online = matches!(
                    data.str_at(&["user_settings", "status"]),
                    Some("online" | "dnd")
                );
                if let Some(sessions) = data.get("sessions") {
                    self.sessions(sessions);
                }
                for guild in data.get("guilds").map(Val::as_list).unwrap_or_default() {
                    self.observe("GUILD_CREATE", guild, me);
                }
            }
            "USER_GUILD_SETTINGS_UPDATE" => self.settings(data),
            "SESSIONS_REPLACE" => self.sessions(data),
            "GUILD_CREATE" | "GUILD_MEMBERS_CHUNK" => {
                if let Some(id) = data.id_at(&["guild_id"]).or_else(|| data.id_at(&["id"])) {
                    for member in data.get("members").map(Val::as_list).unwrap_or_default() {
                        self.member(id, member, me);
                    }
                }
            }
            "GUILD_MEMBER_UPDATE" => {
                if let Some(id) = data.id_at(&["guild_id"]) {
                    self.member(id, data, me);
                }
            }
            "MESSAGE_CREATE" | "MESSAGE_UPDATE" => {
                if let Some(id) = data.id_at(&["id"]) {
                    let pinged =
                        self.seen.get(&id).copied().unwrap_or(false) || self.matches(data, me);
                    self.seen.put(id, pinged);
                }
            }
            _ => {}
        }
        if self.guilds.len() > 4096 {
            self.guilds.clear();
        }
    }
    fn sessions(&mut self, sessions: &Val) {
        self.online = sessions
            .as_list()
            .iter()
            .any(|session| matches!(session.str_at(&["status"]), Some("online" | "dnd")));
    }
    fn matches(&self, message: &Val, me: Option<u64>) -> bool {
        let Some(me) = me else {
            return false;
        };
        if message.id_at(&["author", "id"]) == Some(me) {
            return false;
        }
        if let Some(mentioned) = message.get("mentioned").and_then(Val::as_bool) {
            return mentioned;
        }
        if message
            .get("mentions")
            .map(Val::as_list)
            .unwrap_or_default()
            .iter()
            .any(|user| user.id_at(&["id"]) == Some(me))
        {
            return true;
        }
        let guild = message
            .id_at(&["guild_id"])
            .and_then(|id| self.guilds.get(&id));
        if message
            .get("mention_roles")
            .map(Val::as_list)
            .unwrap_or_default()
            .iter()
            .filter_map(Val::snowflake)
            .any(|role| guild.is_some_and(|g| !g.roles && g.mine.contains(&role)))
        {
            return true;
        }
        let broadcast = message.get("mention_everyone").and_then(Val::as_bool) == Some(true);
        if !broadcast || guild.is_some_and(|g| g.everyone) {
            return false;
        }
        let content = message.str_at(&["content"]).unwrap_or_default();
        // The server's mention flag proves permission to broadcast. @here also needs an
        // active session; a quoted or disallowed literal without the flag never qualifies.
        content.contains("@everyone") || (content.contains("@here") && self.online)
    }
    pub fn was_pinged(&self, message: &Val, me: Option<u64>) -> bool {
        if let Some(known) = message.id_at(&["id"]).and_then(|id| self.seen.get(&id)) {
            return *known;
        }
        // A history/cache-only broadcast has no receipt-time session or suppression record.
        // Do not guess that it pinged us. Direct recipients or the client's own explicit
        // mentioned flag can still prove a personal mention in an older saved message.
        let Some(me) = me else {
            return false;
        };
        if message.id_at(&["author", "id"]) == Some(me) {
            return false;
        }
        message.get("mentioned").and_then(Val::as_bool) == Some(true)
            || message
                .get("mentions")
                .map(Val::as_list)
                .unwrap_or_default()
                .iter()
                .any(|user| user.id_at(&["id"]) == Some(me))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testutil::j;
    #[test]
    fn actual_mentions_roles_and_broadcast_preferences_decide_ghost_pings() {
        let mut p = Pings::default();
        p.observe("READY", &j(r#"{"user_guild_settings":{"entries":[{"guild_id":"9","suppress_everyone":true,"suppress_roles":false}]},"sessions":[{"status":"online"}],"guilds":[{"id":"9","members":[{"user":{"id":"1"},"roles":["77"]}]}]}"#), Some(1));
        let direct = j(r#"{"id":"10","guild_id":"9","author":{"id":"2"},"mentions":[{"id":"1"}]}"#);
        p.observe("MESSAGE_CREATE", &direct, Some(1));
        assert!(p.was_pinged(&direct, Some(1)));
        let broadcast = j(
            r#"{"id":"11","guild_id":"9","author":{"id":"2"},"mention_everyone":true,"content":"@everyone hi"}"#,
        );
        p.observe("MESSAGE_CREATE", &broadcast, Some(1));
        assert!(!p.was_pinged(&broadcast, Some(1)));
        p.observe(
            "USER_GUILD_SETTINGS_UPDATE",
            &j(r#"{"guild_id":"9","suppress_everyone":false}"#),
            Some(1),
        );
        assert!(
            !p.was_pinged(&broadcast, Some(1)),
            "keep eligibility at receipt, not deletion"
        );
        assert!(p.matches(&j(r#"{"id":"12","guild_id":"9","author":{"id":"2"},"mention_everyone":true,"content":"@everyone hi"}"#), Some(1)));
        assert!(p.matches(&j(r#"{"id":"13","guild_id":"9","author":{"id":"2"},"mention_everyone":true,"content":"@here"}"#), Some(1)));
        assert!(!p.matches(&j(r#"{"id":"14","guild_id":"9","author":{"id":"2"},"mention_everyone":false,"content":"@everyone @here"}"#), Some(1)));
        assert!(!p.was_pinged(&j(r#"{"id":"1000","guild_id":"9","author":{"id":"2"},"mention_everyone":true,"content":"@everyone"}"#), Some(1)), "never invent ping eligibility for history-only broadcasts");
        let role = j(r#"{"id":"15","guild_id":"9","author":{"id":"2"},"mention_roles":["77"]}"#);
        assert!(p.matches(&role, Some(1)));
        p.observe(
            "USER_GUILD_SETTINGS_UPDATE",
            &j(r#"{"guild_id":"9","suppress_roles":true}"#),
            Some(1),
        );
        assert!(!p.matches(&role, Some(1)));
        p.observe(
            "SESSIONS_REPLACE",
            &j(r#"[{"status":"invisible"}]"#),
            Some(1),
        );
        assert!(!p.matches(&j(r#"{"id":"16","guild_id":"9","author":{"id":"2"},"mention_everyone":true,"content":"@here"}"#), Some(1)));
        assert!(!p.was_pinged(
            &j(r#"{"id":"17","author":{"id":"1"},"mentions":[{"id":"1"}]}"#),
            Some(1)
        ));
    }
}
