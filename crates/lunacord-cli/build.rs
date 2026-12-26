//! Embeds the app icon and version info in `lunacord-phoenix.exe` (the proxy that autostart and the
//! shortcuts run), so Task Manager and Explorer show the Discord Phoenix logo there too. The
//! installer GUI keeps the original flame icon. Other targets need nothing.

const ICON: &str = "../lunacord-installer-gui/assets/icon/phoenix-icon.ico";

/// Runs with the rights of whoever starts it. Without a word on that, Windows takes a program with
/// "installer" in its name for a setup and refuses to start it without administrator rights
/// (error 740; seen with Lunacord Phoenix Portable, 2026-12-22).
const MANIFEST: &str = r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo>
</assembly>"#;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={ICON}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon(ICON)
        .set_manifest(MANIFEST)
        .set("ProductName", "Lunacord Phoenix")
        .set("FileDescription", "Lunacord Phoenix proxy")
        .set(
            "LegalCopyright",
            "Copyright (C) 2026 LunaRBX. GPL-3.0-or-later.",
        );
    res.compile().expect("embedding the Windows icon resource");
}
