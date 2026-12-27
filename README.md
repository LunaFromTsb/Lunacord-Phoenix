<p align="center">
  <img src="assets/logo.svg" alt="Lunacord Phoenix" width="88" height="88" />
</p>

<h1 align="center">Lunacord Phoenix</h1>

<p align="center">
  <strong>The first mod loader for Discord Phoenix, Discord's new native client written in Rust (GPUI).</strong><br />
  Vencord-style plugins for it, in Rust.
</p>

<p align="center">
  <a href="https://lunafromtsb.github.io/Lunacord-Phoenix/"><img src="https://img.shields.io/badge/website-GitHub%20Pages-ff4d1a?style=for-the-badge" alt="Lunacord Phoenix website" /></a>
  <a href="https://discord.gg/shMmM2uS86"><img src="https://img.shields.io/badge/discord-join-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Discord server" /></a>
  <a href="https://github.com/LunaFromTsb/Lunacord-Phoenix/releases/latest"><img src="https://img.shields.io/github/v/release/LunaFromTsb/Lunacord-Phoenix?style=for-the-badge&color=ff8a1f&label=release" alt="Latest release" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-3da639?style=for-the-badge" alt="GPL-3.0" /></a>
</p>

<p align="center">
  <a href="https://lunafromtsb.github.io/Lunacord-Phoenix/">Website</a> ·
  <a href="https://lunafromtsb.github.io/Lunacord-Phoenix/download/">Download</a> ·
  <a href="https://github.com/LunaFromTsb/Lunacord-Phoenix-portable">Portable</a> ·
  <a href="https://lunafromtsb.github.io/Lunacord-Phoenix/plugins/">Plugins</a> ·
  <a href="https://discord.gg/shMmM2uS86">Discord</a> ·
  <a href="docs/README.md">Docs</a> ·
  <a href="CONTRIBUTING.md">Contributing</a>
</p>

---

## Highlights

Phoenix is a compiled Rust binary: there is no JavaScript to patch and no stable ABI between builds. So Lunacord Phoenix does the job in two layers, and an update can break at most the smaller one.

| | |
|:---|:---|
| 🌐 **Network** | A local proxy rewrites Discord's REST and Gateway traffic. Most plugins live here |
| 🎨 **UI** | A small in-process loader for themes, a settings tab and on-screen extras. If it misses after an update, only the UI turns off |

## Install

Download the Windows installer from the [Lunacord Phoenix website](https://lunafromtsb.github.io/Lunacord-Phoenix/download/) or the [latest release](https://github.com/LunaFromTsb/Lunacord-Phoenix/releases/latest). Current installers and supported release builds are for Windows 10 and 11 (x64) only. Run the setup, pick the Discord you use, press **Install Lunacord Phoenix**, and start Discord through Lunacord Phoenix. The setup installs to `%LOCALAPPDATA%\Lunacord Phoenix`, makes the **Discord Phoenix (Lunacord Phoenix)** shortcut (it runs `lunacord-phoenix launch --channel phoenix`), starts Lunacord Phoenix's proxy at sign-in and, if you leave the option on, opens Discord with Lunacord Phoenix at sign-in in place of Discord's own autostart (`lunacord-phoenix autostart discord on|off`). `lunacord-phoenix uninstall` or Windows Installed apps removes everything again.

**Portable (planned):** [Lunacord Phoenix Portable](https://github.com/LunaFromTsb/Lunacord-Phoenix-portable) is Discord Phoenix with Lunacord Phoenix built in, in one folder: no installer, no admin rights, nothing left in AppData, and it updates Lunacord Phoenix and Phoenix by itself. Windows only; not released yet, see [its plan](https://github.com/LunaFromTsb/Lunacord-Phoenix-portable/blob/main/docs/PLAN.md).

> **Status: 1.1.2.** Current installers and supported release builds target Windows 10 and 11 (x64) only. The network layer runs on today's Discord with 60+ plugins, WASM plugins load without a restart, and releases install and update themselves on Windows. On Discord Phoenix **Stable 2.0.101321** Lunacord Phoenix finds hooks from the client's own code, and many on-screen plugins and settings pages work; **Canary 2.0.101441** is supported too, with most hooks found. Development builds are not supported, and a build whose hooks it cannot find starts gate-only, without plugins. CharacterCounter is available on Windows Stable (off by default; it reads the draft from memory only). Client mods break Discord's Terms, as Vencord does: use at your own risk.

## Plugins

Plugin names match Vencord's, so settings carry over 1:1 (the **Import from Vencord** button on the installer's Plugins tab, or `lunacord-phoenix import-vencord`) and Vencord themes convert with `lunacord-phoenix theme import`.

| | | Status |
|:---|:---|:---:|
| `NoTrack` | Blocks Discord's analytics and crash reports (on by default) | ✅ |
| `FakeNitro` · `MessageLogger` · `SilentTyping` · `ClearURLs` · `TextReplace` | The everyday favourites | ✅ |
| `PinDMs` (with categories) · `PermissionsViewer` · `CallTimer` · `ShowConnections` · `ViewIcons` · `ForceOwnerCrown` · `TypingTweaks` | On screen in Discord Phoenix Stable 2.0.101321 | ✅ |
| `AlwaysAnimate` · `QuickMention` · `AddAttachments` · `NoTypingAnimation` | New in 1.0.2: animated emojis, GIFs, stickers and server icons without hovering; mention an author, add a file to your message, still typing dots | ✅ |
| `VoiceChatDoubleClick` · `CtrlEnterSend` · `MemberCount` · `ViewIcons` copy and save | New in 1.0.3: join a voice channel on a double click, Ctrl+Enter sends, member counts in a server's tooltip, copy and save from the avatar viewer; plugin entries show in a message's menu only where they fit, plugin buttons are icons | ✅ |
| `MessageLogger` (Vencord's look) · `QuestMaster` window · `RadialStatus` · `ComposerSelect` · `ColorSighted` · `RoleColorEverywhere` · `BetterRoleDot` · `BetterSettings` | New in 1.0.4 and 1.0.5: deleted messages stay in place under a red tint with the edit history under the name; QuestMaster's own window; a status ring round avatars; Ctrl+Shift+Up/Down select by paragraph in the message box; every status mark in the round online shape; role colours in message text and a row of role colour dots in a profile; settings that open without the fade | ✅ |
| `SpotifyControls` · `PinDMs` · `CallTimer` · `ReadAllNotificationsButton` | Redone in 1.0.5: a Spotify player with shuffle and repeat above the voice panel; PinDMs' menu in one "Pin DMs ›" submenu and categories that open at once; CallTimer with several accounts; one click marks every channel, thread and DM as read | ✅ |
| Themes | Default, High Contrast and Light update themselves with Lunacord Phoenix (a theme you edited is kept) and cover the whole window | ✅ |
| Settings pages | Plugin switches and settings with Vencord's filters, "Manage plugin UI elements", Themes, Experiments, Sessions | ✅ |
| Discord builds | Latest Phoenix Stable or Canary, updated automatically, kept on the previous build until the new one passes the check | ✅ |
| Everything else on screen | UI layer on Phoenix, see the plugin list | ⏳ Phase 2 |

The full list with search: **[Lunacord Phoenix plugins](https://lunafromtsb.github.io/Lunacord-Phoenix/plugins/)**. Every Vencord plugin is mapped one by one in [`docs/PLUGINS.md`](docs/PLUGINS.md). The app is available in English, Polish and Russian.

## Community

Questions, themes, plugin ideas and release news: **[discord.gg/shMmM2uS86](https://discord.gg/shMmM2uS86)**. Bugs and feature requests go to [Issues](https://github.com/LunaFromTsb/Lunacord-Phoenix/issues); vulnerabilities and leaks privately, see [`SECURITY.md`](SECURITY.md).

## Build

```bash
git clone https://github.com/LunaFromTsb/Lunacord-Phoenix && cd Lunacord-Phoenix
cargo run                       # Rust 1.88+
bash scripts/check.sh           # all checks (Windows: powershell -File scripts/check.ps1)
```

Branches, commits and PRs: [`CONTRIBUTING.md`](CONTRIBUTING.md). Rules for people and AI agents: [`AGENTS.md`](docs/AGENTS.md). Where every file lives: [`docs/CODE_MAP.md`](docs/CODE_MAP.md). Porting a plugin into Lunacord Phoenix: [`docs/PORTING_PLUGINS.md`](docs/PORTING_PLUGINS.md). Writing your own WASM plugin (Rust or TypeScript): [`docs/plugins/`](docs/plugins/README.md).

## Team

Lunacord Phoenix is a solo project by Luna, an independent game and software developer known for creating bots, Roblox games, and open-source tools.

| Who | Role | What they work on |
|:---|:---|:---|
| Luna | Founder, main developer | Reverse engineering of Phoenix, the Plugin API, security and releases. |
| Withermind (guideofchroma) | Tester | A tester for Lunacord Phoenix. |
| Placeholder | Logo designer | The logo designer for Lunacord Phoenix. |

The same list is on [the Lunacord Phoenix website](https://lunafromtsb.github.io/Lunacord-Phoenix/credits/).

Contributions are welcome; see [`CONTRIBUTING.md`](CONTRIBUTING.md).

Thanks to [Vencord](https://github.com/Vendicated/Vencord) for the plugin ideas and to [Zed](https://github.com/zed-industries/zed) for open-sourcing GPUI. Not affiliated with Discord Inc., Vencord or Zed Industries.

---

<p align="center">
  <sub>© 2026 Luna · <a href="LICENSE">GPL-3.0</a> · <a href="SECURITY.md">report a leak privately</a></sub>
</p>
