//! Optional native startup welcome. The loader owns replay and local image loading.
use phoecord_core::{
    Event, EventKind, Host, Manifest, Plugin, SettingKind, SettingSpec, Val, Verdict,
};

pub const ID: &str = "startup_splash";
pub const DEFAULT_TITLE: &str = "LUNACORD PHOENIX";

pub struct StartupSplash(Manifest);

impl Default for StartupSplash {
    fn default() -> Self {
        let mut m = Manifest::new(
            ID,
            "StartupSplash",
            env!("CARGO_PKG_VERSION"),
            "Plays the fiery welcome at startup with your own title and logo",
        );
        m.authors = vec!["LunaRBX".into()];
        m.settings = vec![
            SettingSpec::new(
                "title",
                SettingKind::Text,
                Val::Str(DEFAULT_TITLE.into()),
                "startup-splash-title",
            ),
            SettingSpec::new(
                "logo_path",
                SettingKind::Text,
                Val::Str(String::new()),
                "startup-splash-logo",
            ),
        ];
        Self(m)
    }
}

impl Plugin for StartupSplash {
    fn manifest(&self) -> &Manifest {
        &self.0
    }
    fn wants(&self, _: &EventKind) -> bool {
        false
    }
    fn on_event(&self, _: &mut dyn Host, _: Event<'_>) -> Verdict {
        Verdict::Pass
    }
}
