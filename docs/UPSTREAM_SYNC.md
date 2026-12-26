# Windows upstream sync

Last integrated source snapshot: `6cf0c75d5da46993f1b02090e44b840ca0ab57e0` (upstream 1.6.3), released here as **1.6.0**.

The Git merge base predates the recent source imports. For the next sync, compare the upstream delta from the snapshot above; do not import the full old delta again.

Preserve the maintained MessageLogger backend, archive UI/media storage and integration, the original `themes/midnight.toml`, StartupSplash and custom logos. Import upstream Midnight only as `themes/midnight-v2.toml`, named Midnight v2. The release's byte-level preservation record is `docs/releases/1.6.0-preserved.json`; it describes this release, rather than prohibiting future owner-requested changes.

Keep Lunacord Phoenix branding, command namespace, data-directory migration, Windows executable and shortcut identity, signing trust and custom profile/media overlays. Windows-only packaging excludes Android crates, APK/library builds, Android installer UI and mobile release workflows. Shared desktop features that display another user's mobile status remain desktop code.

Native service code belongs to `lunacord-loader/src/flow` behind `flow-service`; `lunacord-flow` is the executable/API shim. The optional helper stays off and is never installed during an ordinary update.

Keep the full UI loader DLL before building the standalone helper with its smaller feature graph. Restore or explicitly package that saved UI DLL as `loader/version.dll`; do not accidentally ship the helper-only loader in the portable archive.

Run formatting, strict workspace Clippy, workspace tests, localization checks and website checks before signing. Native visual checks are reported separately from automated tests. Publish a draft with checksums first; the owner signs it locally using the existing minisign key. Main merges remain owner-controlled.
