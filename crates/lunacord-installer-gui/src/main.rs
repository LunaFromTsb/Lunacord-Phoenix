//! Lunacord installer window (stage 1.4.3): terms of use, install / repair / uninstall per
//! Discord client, and plugin packages, without a terminal. The work itself is done by
//! `lunacord-installer`, the same code `lunacord-phoenix setup` and `lunacord-phoenix uninstall` run.
//!
//! `--dry-run` keeps every change inside a sandbox folder (`LUNACORD_GUI_SANDBOX`, default
//! `<temp>/lunacord-gui-dry-run`) with a simulated trust store; `--demo` adds two made-up Discord
//! installs to it (for screenshots), `--demo-empty` none.

#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod backdrop;
mod backend;
mod bypass;
#[cfg(debug_assertions)]
mod devshot;
mod discord_build;
mod message_logs;
mod motion;
mod onboarding;
mod packages;
mod pds;
mod portable_ui;
mod sound;
mod splash;
mod tabs;
mod terms;
mod text;
mod theme;
mod update;
mod update_splash;
mod widgets;
mod window;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "--logs") {
        return message_logs::run();
    }
    // `lunacord-phoenix launch` shows this while the setup of an update runs; nothing else is done.
    if let Some(r) = update_splash::maybe_run(&args) {
        return r;
    }
    let mode = backend::Mode::from_args(&args);
    // A downloaded Lunacord update is installed before the window opens (exits when it takes over).
    let notes = update::at_start(&mode);
    // Debug builds: `LUNACORD_GUI_SIZE` (crate::devshot) fixes the size, ignoring the saved one.
    #[cfg(debug_assertions)]
    let fixed = devshot::size();
    #[cfg(not(debug_assertions))]
    let fixed: Option<[f32; 2]> = None;
    let size = fixed.unwrap_or(window::DEFAULT);
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_title("Lunacord Phoenix")
            .with_app_id("dev.lunacord.installer")
            .with_inner_size(size)
            .with_min_inner_size([480.0, 520.0])
            .with_icon(theme::icon_data()),
        persist_window: fixed.is_none(),
        // Portable mode keeps the window's own state in its data folder, not in `%APPDATA%`; a dry
        // run in its sandbox, so it never changes the real window's.
        persistence_path: match &mode.sandbox {
            Some(s) => Some(s.join("window.ron")),
            None => portable_ui::storage_path(if mode.portable() {
                lunacord_core::portable::current()
            } else {
                None
            }),
        },
        ..Default::default()
    };
    eframe::run_native(
        "Lunacord Phoenix",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, mode, notes)))),
    )
}

#[cfg(test)]
mod package_tests {
    #[test]
    fn release_packages_only_the_windows_installer() {
        let manifest = include_str!("../Cargo.toml");
        assert!(manifest.contains("formats = [\"nsis\"]"));
        for format in ["deb", "rpm", "dmg", "appimage"] {
            assert!(!manifest.contains(&format!("[package.metadata.packager.{format}]")));
        }
        let icons = manifest
            .lines()
            .find(|l| l.starts_with("icons = "))
            .expect("icons line");
        assert!(icons.contains("icon-256.png") && !icons.contains("icon-1024.png"));
    }
}
