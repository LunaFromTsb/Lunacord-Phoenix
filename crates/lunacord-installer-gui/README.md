# lunacord-installer-gui

The Lunacord Phoenix installer window (`lunacord-phoenix-installer`, stage 1.4.3): terms of use, install / repair /
uninstall per Discord client, and plugin packages, without a terminal. All changes to the machine go
through `lunacord-phoenix-installer`, the same code `lunacord-phoenix setup` and `lunacord-phoenix uninstall` run.

The window starts the `lunacord-phoenix` binary for autostart, shortcuts and "Open Discord", so ship both
files in one folder (or point `LUNACORD_BIN` at it).

```bash
cargo build -p lunacord-cli -p lunacord-installer-gui
./target/debug/lunacord-phoenix-installer                    # the real thing
./target/debug/lunacord-phoenix-installer --dry-run --demo   # sandbox + two made-up Discord installs
./target/debug/lunacord-phoenix-installer --dry-run --open path/to/plugin.zip
```

`--dry-run` keeps every folder under `LUNACORD_GUI_SANDBOX` (default `<temp>/lunacord-gui-dry-run`)
and simulates the trust store, registry, launchd and systemd; nothing outside the sandbox changes.

Look: one palette in `src/theme.rs`, motion in `src/motion.rs` (interruptible tweens, custom
easing, "Reduce motion" in Settings). Font: Onest (SIL OFL 1.1, `LICENSES/OFL-onest.txt`); icons:
Phosphor (MIT, through `egui-phosphor`).
