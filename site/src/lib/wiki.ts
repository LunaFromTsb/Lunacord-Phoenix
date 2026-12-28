// Wiki copy, English and Russian. Facts come from the repository docs (README, ARCHITECTURE, RUNBOOK,
// SECURITY, GOVERNANCE, docs/plugins/*, docs/phase-2). Update both languages when those change.
// Inline formatting: `code`, **bold**, [text](url).
import type { Lang } from "../i18n";
import type { Block } from "./richtext";

export interface Section { id: string; title: string; blocks: Block[] }
export interface Group { title: string; sections: Section[] }

const REPO = "https://github.com/LunaFromTsb/Lunacord-Phoenix";
const DC = "https://discord.gg/shMmM2uS86";
const DOCS = REPO + "/blob/main/docs";

const cmdTable = (lang: Lang) => ({
  head: lang === "ru" ? ["Команда", "Что делает"] : ["Command", "What it does"],
  rows:
    lang === "ru"
      ? [
          ["`lunacord-phoenix setup`", "Первая настройка: пишет конфиг, создаёт локальный CA, доверяет ему и запускает прокси при входе в систему"],
          ["`lunacord-phoenix launch`", "Запускает прокси и Discord через него (сначала закройте Discord). `--channel stable|ptb|canary|phoenix`, `--release stable|canary` (Phoenix), `--build latest`, `--gate-only`, `--full`, `--transport proxy|in-process`, `--also-inject <DLL>`"],
          ["`lunacord-phoenix run`", "Запускает только прокси (по умолчанию)"],
          ["`lunacord-phoenix stop`", "Останавливает работающий прокси этой установки"],
          ["`lunacord-phoenix autostart discord on|off`", "Windows: открывает Discord через Lunacord Phoenix при входе в систему вместо собственной записи автозапуска Discord (после `setup` включено по умолчанию; `setup --no-discord-autostart` это пропускает)"],
          ["`lunacord-phoenix uninstall`", "Отменяет всё, что сделал `setup`: автозапуск, доверие к CA, созданные файлы (ваш конфиг остаётся)"],
          ["`lunacord-phoenix trust` / `untrust`", "Добавляет локальный CA в хранилища сертификатов, которые использует Discord, или убирает его"],
          ["`lunacord-phoenix plugins`", "Список плагинов и их состояние"],
          ["`lunacord-phoenix enable|disable|toggle <id>`", "Включает, выключает или переключает плагин"],
          ["`lunacord-phoenix install <id|url>`", "Ставит плагин из каталога по id или из https-ссылки на .zip"],
          ["`lunacord-phoenix update [id]`", "Обновляет плагины каталога, у которых есть новая версия"],
          ["`lunacord-phoenix remove <id>`", "Удаляет установленный пакет плагина"],
          ["`lunacord-phoenix catalog`", "Каталог плагинов сообщества и что из него установлено"],
          ["`lunacord-phoenix import-vencord`", "Включает плагины Lunacord Phoenix, соответствующие включённым плагинам Vencord / Vesktop / Equicord, и копирует настройки с тем же именем и типом (`--path FILE`: свой settings.json)"],
          ["`lunacord-phoenix theme import <css>`", "Превращает тему Vencord (CSS) в `theme.toml`; переносятся только цветовые переменные"],
          ["`lunacord-phoenix log [-n N]`", "Последние удалённые и изменённые сообщения, сохранённые message_logger"],
          ["`lunacord-phoenix selftest`", "Проверяет, что всё работает на настоящем Discord (без входа в аккаунт)"],
          ["`lunacord-phoenix phoenix install`", "Ставит Discord Phoenix на ПК, где его нет, с ярлыками через Lunacord Phoenix (`--release stable|canary`)"],
          ["`lunacord-phoenix sigs <exe>`", "Запускает структурные локаторы на exe клиента и показывает, какие цели они находят (только чтение)"],
          ["`lunacord-phoenix check`", "Проверяет, какие сигнатуры сборки клиента находятся в её exe (только чтение)"],
          ["`lunacord-phoenix signatures install|list`", "Обновляет файлы сигнатур, которые читает загрузчик (горячее исправление, Windows)"],
          ["`lunacord-phoenix paths`", "Показывает, где лежат конфиг, CA и данные плагинов"],
          ["`lunacord-phoenix upgrade`", "Проверяет новый релиз сейчас и скачивает его (ставится при следующем запуске Lunacord Phoenix или ярлыка)"],
          ["`lunacord-phoenix dev console|watch`", "Инструменты для авторов плагинов: живая консоль и горячая пересборка"],
          ["`--lang en|ru`", "Язык интерфейса CLI (по умолчанию `language` из config.toml, затем язык ОС)"],
        ]
      : [
          ["`lunacord-phoenix setup`", "First-time setup: writes the config, makes the local CA, trusts it and starts the proxy at login"],
          ["`lunacord-phoenix launch`", "Runs the proxy and starts Discord through it (quit Discord first). `--channel stable|ptb|canary|phoenix`, `--release stable|canary` (Phoenix), `--build latest`, `--gate-only`, `--full`, `--transport proxy|in-process`, `--also-inject <DLL>`"],
          ["`lunacord-phoenix run`", "Runs the proxy only (the default)"],
          ["`lunacord-phoenix stop`", "Stops the running proxy of this install"],
          ["`lunacord-phoenix autostart discord on|off`", "Windows: opens Discord through Lunacord Phoenix at sign-in instead of Discord's own start-up entry (on by default after `setup`; `setup --no-discord-autostart` skips it)"],
          ["`lunacord-phoenix uninstall`", "Undoes everything `setup` did: autostart, CA trust, the files it created (your config stays)"],
          ["`lunacord-phoenix trust` / `untrust`", "Adds or removes the local CA in the certificate stores Discord uses"],
          ["`lunacord-phoenix plugins`", "Lists plugins and whether they are on"],
          ["`lunacord-phoenix enable|disable|toggle <id>`", "Switches a plugin on, off or flips it"],
          ["`lunacord-phoenix install <id|url>`", "Installs a plugin from the catalog by id, or from an https link to a .zip"],
          ["`lunacord-phoenix update [id]`", "Updates catalog plugins that have a newer version"],
          ["`lunacord-phoenix remove <id>`", "Removes an installed plugin package"],
          ["`lunacord-phoenix catalog`", "Lists the community plugin catalog and what is installed"],
          ["`lunacord-phoenix import-vencord`", "Switches on the Lunacord Phoenix plugins that match your enabled Vencord / Vesktop / Equicord plugins and copies the settings of the same name and type (`--path FILE` for a specific settings.json)"],
          ["`lunacord-phoenix theme import <css>`", "Turns a Vencord CSS theme into a `theme.toml`; only its colour variables carry over"],
          ["`lunacord-phoenix log [-n N]`", "The newest deleted and edited messages kept by message_logger"],
          ["`lunacord-phoenix selftest`", "Checks everything works against the real Discord (no login needed)"],
          ["`lunacord-phoenix phoenix install`", "Installs Discord Phoenix on a PC that does not have it, with shortcuts through Lunacord Phoenix (`--release stable|canary`)"],
          ["`lunacord-phoenix sigs <exe>`", "Runs the structural locators on a client exe and shows which targets they find (read-only)"],
          ["`lunacord-phoenix check`", "Checks which signatures of a client build are found in its exe (read-only)"],
          ["`lunacord-phoenix signatures install|list`", "Updates the signature files the loader reads (hot-fix, Windows)"],
          ["`lunacord-phoenix paths`", "Prints where config, CA and plugin data live"],
          ["`lunacord-phoenix upgrade`", "Checks for a new release now and downloads it (installed at the next start of Lunacord Phoenix or the shortcut)"],
          ["`lunacord-phoenix dev console|watch`", "Tools for plugin authors: a live console and hot rebuild"],
          ["`--lang en|ru`", "UI language of the CLI (default: `language` in config.toml, then the OS language)"],
        ],
});

export const WIKI: Record<Lang, Group[]> = {
  en: [
    {
      title: "Start here",
      sections: [
        {
          id: "overview",
          title: "What is Lunacord Phoenix",
          blocks: [
            { p: "Lunacord Phoenix adds plugins and themes to Discord's native desktop client (Project Phoenix, built with Rust and GPUI) and to the Discord you use today. It is free and open source under GPL-3.0-or-later, has no telemetry and needs no account." },
            { p: "Phoenix is a compiled program, so there is no JavaScript to patch and no stable binary interface between builds. Vencord's approach cannot work there. Lunacord Phoenix does the job in two layers, and a Discord update can break at most the smaller one:" },
            {
              table: {
                head: ["Layer", "What it is", "If an update breaks it"],
                rows: [
                  ["**Network**", "A local proxy rewrites Discord's REST and Gateway traffic. Most plugins live here", "Rarely breaks. Fixed in the proxy's codec, not in plugins"],
                  ["**UI**", "A small in-process loader: themes, a settings tab, on-screen plugins, menu entries", "Only the UI turns off: Discord opens gate-only, without plugins, until a Lunacord Phoenix update supports the build"],
                  ["**Plugins**", "One Plugin API; built-in Rust plugins and sandboxed WASM packages from third parties", "Frozen at v1, so old plugins keep loading"],
                ],
              },
            },
            { note: "Status: 1.0.6 (released 13 December 2026). Current installers and releases target Windows 10 and 11 (x64) only. The network layer runs on today's Discord with 60+ plugins, WASM plugins load without a restart, and releases install and update themselves on Windows. On Discord Phoenix **Stable 2.0.101321** (the default, also Discord's early-access Phoenix) on Windows Lunacord Phoenix finds every hook from the client's own code and draws inside it: its settings section, themes, menu entries, chat bar buttons, toasts, plugin windows and many on-screen plugins; **Canary 2.0.101441** is supported with most hooks found. A newer Canary may start gate-only until it is supported. CharacterCounter (off by default) works on Windows Stable only." },
          ],
        },
        {
          id: "quick-start",
          title: "Quick start",
          blocks: [
            { ol: [
              "Download the installer for your system from the [Download](/download) page.",
              "Run the setup. If SmartScreen warns, click **More info**, then **Run anyway**.",
              "Open Lunacord Phoenix, pick the Discord you use and press **Install Lunacord Phoenix**. Your system may ask you to confirm the local certificate.",
              "Start Discord through Lunacord Phoenix: with the **Discord Phoenix (Lunacord Phoenix)** shortcut or **Open Discord** in its window. Using Discord's early-access Phoenix (**Settings → Phoenix → Switch to Phoenix**)? Open it with that shortcut too.",
              "Turn plugins on in Settings. Only `no_track` is on by default.",
            ] },
            { p: "In a terminal the same thing is `lunacord-phoenix setup` followed by `lunacord-phoenix launch`. Close Discord completely before launching." },
            { note: "Client mods break Discord's Terms of Service. Your account could be limited or banned: use Lunacord Phoenix at your own risk." },
          ],
        },
        {
          id: "requirements",
          title: "Requirements",
          blocks: [
            {
              table: {
                head: ["System", "Supported", "Package"],
                rows: [
                  ["Windows", "Windows 10 and 11, x64 (only supported release platform)", "`lunacord-phoenix-installer_<version>_x64-setup.exe`"],
                ],
              },
            },
            { ul: [
              "Discord Phoenix: Stable 2.0.101321 (the default, also the early-access one) and Canary 2.0.101441 on Windows. Development builds are not supported.",
              "The ordinary (Electron) Discord Stable, PTB and Canary: network plugins only.",
              "The in-process UI layer and current release builds are Windows-only.",
            ] },
          ],
        },
      ],
    },
    {
      title: "Using Lunacord Phoenix",
      sections: [
        {
          id: "install",
          title: "Installing and updating",
          blocks: [
            { p: "**Which file:** Windows 10 or 11 (x64): `lunacord-phoenix-installer_<version>_x64-setup.exe`. Current release installers are Windows-only." },
            { p: "**Check before you run.** Releases have no publisher certificate. Compare the file with `SHA256SUMS` from the same release:" },
            { code: "Get-FileHash .\\<file> -Algorithm SHA256" },
            { p: "`SHA256SUMS` itself is signed with the owner's minisign key: `minisign -Vm SHA256SUMS -p update-key.pub` must print \"Signature and comment signature verified\"." },
            { p: "**Automatic updates.** Once a day an installed Lunacord Phoenix checks GitHub for a newer published Windows release (no drafts, no prereleases), in the background of the window and of the proxy and a few seconds after Discord has started through the shortcut. It downloads the installer, `SHA256SUMS` and `SHA256SUMS.minisig` and verifies them. It installs the update when you start Discord with the **Discord Phoenix (Lunacord Phoenix)** shortcut while no Discord is open, or when the Lunacord Phoenix window or the background proxy starts, or in the background once Discord is closed. Never mid-session. In Discord a toast says \"Lunacord Phoenix <version> is ready\" within seconds of the download and how to get it (restart Discord with Ctrl+R: it installs before the client starts), and after an update another one links to \"What's new\"." },
            { ul: [
              "Turn it off: Settings in the window, or `[update] auto = false` in `config.toml`.",
              "Check now: `lunacord-phoenix upgrade`. State is in `updates/state.json` in the data folder.",
              "Update by hand: install the new file over the old one. Settings, the CA and plugins stay in the data folder.",
              "CLI archives and source builds are never updated automatically.",
            ] },
          ],
        },
        {
          id: "launch",
          title: "Starting Discord",
          blocks: [
            { p: "Always start Discord through Lunacord Phoenix, so it goes through the proxy or gets the loader." },
            { code: "lunacord-phoenix launch                      # one client installed\nlunacord-phoenix launch --channel canary     # stable | ptb | canary | phoenix\nlunacord-phoenix launch --channel phoenix --release canary --build latest   # Phoenix: stable (default) | canary\nlunacord-phoenix phoenix install             # no Phoenix yet\nlunacord-phoenix launch --channel phoenix --transport proxy" },
            { ul: [
              "With several clients installed and no `--channel`, `launch` lists them and stops: it never picks silently.",
              "`lunacord-phoenix setup --channel canary` adds a Start-menu shortcut \"Discord Canary (Lunacord Phoenix)\"; `uninstall` removes it.",
              "If the proxy already runs (autostart), `launch` just starts the client with the proxy flag.",
            ] },
            { p: "**Phoenix transports.** On Desktop Phoenix `launch` prints one line saying which transport it picked and why: `in-process, no proxy` or `through the Lunacord Phoenix proxy`. Force a mode with `--transport proxy` or `--transport in-process` (or `[phoenix] transport` in `config.toml`). A build marked failed stays on the proxy until a Lunacord Phoenix update; deleting `phoenix-check.json` from the data folder makes the next launch check again." },
            { p: "**Other mods.** On Phoenix another mod's DLL can load next to Lunacord Phoenix's loader: `--also-inject <DLL>` (repeatable) or `[phoenix] also_inject` in `config.toml`. A missing file stops the launch." },
            { p: "**Getting Phoenix.** First try Discord's early access: **Settings → Phoenix → Switch to Phoenix**; Discord restarts into Phoenix. Then open it with the **Discord Phoenix (Lunacord Phoenix)** shortcut: Lunacord Phoenix loads only when it starts Phoenix itself, Discord's own shortcut starts Phoenix without it. After Discord updates Phoenix the shortcut just starts the new one; a build Lunacord Phoenix does not support yet starts gate-only, without plugins. No Phoenix page in your settings? The **Install** tab shows **Install Discord Phoenix**; or run `lunacord-phoenix phoenix install [--release stable|canary]`. A Phoenix Lunacord Phoenix installs opens past its \"This app isn't available for your account\" screen when started through Lunacord Phoenix, and its own restart (Ctrl+R) goes through Lunacord Phoenix too." },
            { p: "**Phoenix: Stable or Canary.** Lunacord Phoenix supports Phoenix **Stable 2.0.101321** and **Canary 2.0.101441**; a newer Canary may start gate-only until it is supported, and Development is not supported. The **Install** tab's **Discord build** card chooses the release (Stable by default), shows the build **Open Discord** starts and updates to the newest one in a click. Nothing replaces your installed Discord: new builds are kept beside it." },
            { p: "**Updates.** Discord updates its early-access Phoenix itself. For a Phoenix Lunacord Phoenix installed, each start looks for a newer build of the release and downloads it in the background, checked by Discord's SHA-256. It is used once it passes Lunacord Phoenix's check; until then you stay on the previous one, and with none that passes, the newest opens gate-only. From a terminal: `lunacord-phoenix launch --channel phoenix --release <stable|canary> --build <latest|version|installed>`." },
            { p: "**Gate-only.** Phoenix with no plugins, no proxy and no Lunacord Phoenix hook (a Phoenix Lunacord Phoenix installed keeps only its access-screen bypass). It is chosen by itself on a build where Lunacord Phoenix cannot find its hooks (for example a newer Canary). Force it with `--gate-only`, try every hook with `--full`, or set **Gate-only start** in the app's Settings (`[phoenix] gate_only`)." },
          ],
        },
        {
          id: "plugins-use",
          title: "Using plugins",
          blocks: [
            { p: "Plugin names match Vencord's; ids are the `snake_case` form (`MessageLogger` is `message_logger`). Only `no_track` is on by default, as in Vencord." },
            { code: "lunacord-phoenix plugins                # list with on/off\nlunacord-phoenix enable message_logger\nlunacord-phoenix disable fake_nitro\nlunacord-phoenix toggle fake_nitro" },
            { ul: [
              "A **Gateway plugin** takes effect when Discord reconnects: press Ctrl+R in Discord.",
              "Plugin settings live in `config.toml` (section `[plugins.<id>]`) and in the window's Settings; the file is reloaded on change, and a mistake is reported as `config not reloaded` in the log.",
              "Many plugins answer in chat to a `/lunacord-phoenix ...` command with a local message only you see.",
              "A plugin's entry in a message's right-click menu is drawn only where it fits (Silent Delete on your own messages, image entries on messages with an image, and so on). Plugin buttons in the chat bar and under Home in the server list are icons; hover one for its name.",
              "Browse everything, with status and layer, on the [Plugins](/plugins) page.",
            ] },
            {
              table: {
                head: ["Status", "Meaning"],
                rows: [
                  ["Ready", "Works today"],
                  ["Partial", "Works in part; the page says what is missing"],
                  ["Planned", "Not built yet, usually waits for the UI layer on Phoenix"],
                  ["Built in", "Lunacord Phoenix replaces it with its own feature (for example crash recovery)"],
                  ["Not applicable", "Does not exist on a native client (DevTools, CSS fixes, web-only features)"],
                ],
              },
            },
          ],
        },
        {
          id: "settings-pages",
          title: "Settings pages in Discord",
          blocks: [
            { p: "On Phoenix, Lunacord Phoenix has its own section at the end of Discord's settings sidebar: **Lunacord Phoenix**, **Plugins**, **Themes**, **Backup & Restore**, and **Experiments** and **Sessions** while those plugins are on." },
            { p: "**Plugins** has Vencord's filters (**Show All**, **Show Favorites**, **Show Enabled**, **Show New** and more), **Filter by Tags** and **Manage plugin UI elements**, a switch for each button plugins put over the chat box." },
            { p: "A plugin's window closes with its X, Escape or a click outside. A plugin read at start shows a **Restart required!** card when you switch it." },
          ],
        },
        {
          id: "plugin-notes",
          title: "Plugins that changed in 1.0.5",
          blocks: [
            { p: "What the newer on-screen plugins do and where their settings are. All of them are on the [Plugins](/plugins) page; a plugin read at start needs a client restart (Ctrl+R is not enough) after you switch it." },
            {
              table: {
                head: ["Plugin", "What it does"],
                rows: [
                  ["MessageLogger", "Looks like Vencord's. A deleted message stays in place under a dim red tint (setting `deleteStyle`: `overlay`, the default, or `text` for red text). Your own deleted messages stay too. Edit history sits under the name when `inlineEdits` is on (off by default); `collapseDeleted` folds deleted messages. Kept messages never ping you."],
                  ["PinDMs", "All its menu lines are in one **Pin DMs ›** submenu of a DM's menu (up to 15 categories, plus New category and Edit categories). A collapsed category leaves no gap, and opening it shows its DMs at once."],
                  ["QuestMaster", "Has its own window: a button in the title bar, a page in Lunacord Phoenix's settings, or `/lunacord-phoenix quests open`. Pick quests, set how many run at once (games up to 4, videos up to 8), press START. Quests it cannot do are skipped."],
                  ["SpotifyControls", "A player above the voice panel: cover, title and artists, five buttons (shuffle, previous, play or pause, next, repeat) and the progress bar. It covers nothing and follows the sidebar's width."],
                  ["ReadAllNotificationsButton", "One click marks every unread server channel, thread, DM and group DM as read, and the badges clear at once."],
                  ["CallTimer", "Shows how long you have been in a call, on the \"Voice Connected\" line. Works with several accounts signed in."],
                  ["RadialStatus", "A status ring around avatars instead of the dot (only avatars that show a status get one)."],
                  ["ColorSighted", "Every status mark is drawn round with its own colour, as in Vencord. Needs a restart."],
                  ["RoleColorEverywhere", "Role colours in more places; with `colorChatMessages` on, a message's text takes its author's role colour."],
                  ["BetterRoleDot", "A row of role colour dots under a profile's roles; a click copies the colour."],
                  ["ComposerSelect", "In the message box Ctrl+Shift+Up/Down selects by paragraph, Ctrl+Up/Down moves the caret by paragraph. Windows, needs a restart."],
                  ["BetterSettings", "Settings open and close without the fade (`disableFade`, on). Needs a restart."],
                  ["ShowMeYourName", "Shows the username next to the nickname; it stays when you open a profile or scroll history."],
                ],
              },
            },
          ],
        },
        {
          id: "vencord-migration",
          title: "Coming from Vencord",
          blocks: [
            { ul: [
              "The \"Import from Vencord\" button on the Lunacord Phoenix app's Plugins tab does the same in one click. `lunacord-phoenix import-vencord` reads your Vencord, Vesktop or Equicord `settings.json` (found automatically, or `--path FILE`) and switches on the matching Lunacord Phoenix plugins and copies their settings of the same name and type. It tells you how many it enabled and how many have no counterpart.",
              "`lunacord-phoenix theme import <theme.css>` converts the colour variables of a Vencord CSS theme into a `theme.toml`, and lists what does not carry over.",
              "Vencord plugins that need DOM or CSS (DevTools helpers, CSS fixes) do not exist on a native client and are marked Not applicable.",
              "Visual plugins and Vencord's panels are in scope for Phoenix: they arrive with the UI layer.",
            ] },
          ],
        },
        {
          id: "commands",
          title: "Command reference",
          blocks: [
            { p: "Run `lunacord-phoenix --help` for the full list in your language. The main commands:" },
            { table: cmdTable("en") },
          ],
        },
        {
          id: "config",
          title: "Configuration",
          blocks: [
            { p: "`lunacord-phoenix paths` prints where the config, the CA, the plugins and the logs are. The main file is `config.toml` in Lunacord Phoenix's data folder." },
            { code: "# config.toml (excerpt)\nlanguage = \"en\"                  # en | ru\nlisten   = \"127.0.0.1:18463\"     # the local proxy\nupstream = \"socks5://127.0.0.1:1080\"   # optional: send Lunacord Phoenix's own connections through a VPN or proxy\n\n[update]\nauto = true                      # false = never install updates by itself\n\n[phoenix]\ntransport   = \"auto\"             # auto | proxy | in-process\nfull_ready  = true               # ask the gateway for a full READY on Phoenix\nalso_inject = []                 # other mods' DLLs to load next to the loader\n\n[plugins.music_rich_presence]\nfetch_hosts = [\"my-listenbrainz.example\"]" },
            { ul: [
              "The proxy listens on `127.0.0.1` only and refuses everything else.",
              "`upstream` accepts `socks5://host:port` or `http://host:port`. Credentials in the address are not supported, and the update check does not use it.",
              "`fetch_hosts` lets you add exact host names to a plugin's allowed outside hosts; a plugin cannot write it.",
              "A table left in `config.toml` for a removed plugin is ignored.",
            ] },
          ],
        },
        {
          id: "themes",
          title: "Themes",
          blocks: [
            { p: "A theme is a small TOML file with a name and a palette. The loader reads it and paints the client; while you edit the file, the client follows within two seconds." },
            { code: "name = \"Midnight\"\n\n[colors]\nbackground = \"#101014\"\n\"background.secondary\" = \"rgb(20, 20, 26)\"\ntext = \"hsl(0, 0%, 93%)\"\n\"text.muted\" = \"#9a9aa6cc\"     # with alpha\nbrand = \"#8c9eff\"" },
            { ul: [
              "Colours: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`/`rgba()`, `hsl()`/`hsla()`.",
              "A bad entry is skipped and reported; the rest of the theme loads.",
              "Built-in themes: `default`, `light` and `high-contrast` (every text colour at least 7:1). Since 1.0.5 High Contrast (black) and Light (white) cover the whole window.",
              "Shipped themes update themselves: when Lunacord Phoenix ships a newer version of one and you have not edited the file, it is replaced on the next start. A theme you edited is left as it is (to get the new one, delete your copy or copy your changes into a new theme).",
              "Fields every built-in sets: `background`, `background.secondary`, `background.tertiary`, `background.floating`, `text`, `text.muted`, `text.link`, `brand`, and the status dots `online`, `idle`, `dnd`, `offline`.",
            ] },
            { note: "Status: on Phoenix (in-process) a theme now repaints the client's live palette by Phoenix's real token names, and editing `theme.toml` or picking a theme on Lunacord Phoenix's Themes page applies it without a restart." },
            { note: "ClientTheme (a plugin, off by default) recolours the client's grey from one colour. With its default colour it also repaints Discord's own Nitro colour theme grey: turn ClientTheme off if you use a Nitro colour theme." },
          ],
        },
      ],
    },
    {
      title: "Under the hood",
      sections: [
        {
          id: "how-it-works",
          title: "How it works",
          blocks: [
            { p: "**Network layer.** `lunacord-phoenix launch` starts a local proxy on `127.0.0.1` and starts Discord pointed at it (`--proxy-server`). Discord's API and Gateway connections are terminated by the proxy with a certificate from Lunacord Phoenix's local CA, handed to the plugin chain as typed events, and re-encoded. Everything else (CDN, media, voice, other sites) goes through a plain tunnel." },
            { p: "**Plugin chain.** Each plugin subscribes to events (REST requests and responses, Gateway dispatches, outgoing frames, timers, message-menu clicks) and answers with a verdict: `Pass`, `Changed`, `Drop` or `Reply` (a local answer). Plugins can also call back into Discord as your client does (`Host::rest`) with a session header kept in memory only." },
            { p: "**UI layer.** Current release builds target Windows only. On Windows `lunacord-phoenix launch` starts Phoenix and injects the loader (`version.dll` from Lunacord Phoenix's `loader` folder), which hooks Phoenix's own functions. On the 2.0.x builds every target is found structurally from the client's own code, with no signature table. The loader can run the whole chain **in-process**, with no proxy; the proxy stays as the fallback. On a build where Lunacord Phoenix cannot find its hooks, Phoenix starts gate-only, without plugins, until a Lunacord Phoenix update supports it." },
            { p: "**Plugins as code.** Built-in plugins are Rust crates (`lunacord-plugins`); third-party plugins are WASM components against `wit/lunacord.wit`, run with wasmtime in a sandbox, and are loaded, reloaded and unloaded without a restart. A broken new version leaves the old one running." },
            { p: "**Crates.** `lunacord-core` (config, API types), `lunacord-proxy` (TLS, codecs), `lunacord-transport`, `lunacord-plugins` (built-ins), `lunacord-plugin-runtime` (WASM), `lunacord-plugin-sdk` (+ macros), `lunacord-loader` (the in-process DLL), `lunacord-installer` and `-installer-gui`, `lunacord-catalog`, `lunacord-i18n`, `lunacord-cli`. Where every file lives: [CODE_MAP.md](" + DOCS + "/CODE_MAP.md); the design: [ARCHITECTURE.md](" + DOCS + "/ARCHITECTURE.md)." },
          ],
        },
        {
          id: "security",
          title: "Security model",
          blocks: [
            { p: "No telemetry is collected for the developers. External services still see your IP address: GitHub serves updates, badges and catalogs; user-added catalogs are read from their own sites. Optional Translate sends translated message text to Google, and FontLoader sends font searches and family names to Google Fonts only when you search or apply. No external service receives your Discord session token." },
            {
              table: {
                head: ["", ""],
                rows: [
                  ["**Local CA**", "Created on your computer on first run; unique to each install; never sent anywhere; 10-year life; limited by an X.509 name constraint to `discord.com`, `discordapp.com`, `discord.gg` and subdomains. `ca.key` is readable by its owner only"],
                  ["**Proxy**", "Accepts `127.0.0.1` only. Decrypts only Discord's API and Gateway"],
                  ["**Your session**", "The `Authorization` header is held in memory only, never written, never given to plugins; dropped after 30 minutes idle or on a 401. Calls go only to the Discord API host your client uses"],
                  ["**IPC pipe**", "The Windows named pipe `\\\\.\\pipe\\lunacord-<SID>` accepts only your user, only from this computer; it can set `[loader]` keys and report the client build, nothing else"],
                  ["**WASM plugins**", "No files, no network, no process; only the `rights` in `plugin.toml` (none by default); 50 ms soft / 1 s hard time limit per event and 32 MiB of memory"],
                  ["**Updates**", "Only published releases, only when `SHA256SUMS` is signed with the owner's offline minisign key for that exact version and the installer's SHA-256 matches. CI never sees the key"],
                  ["**Telemetry**", "None"],
                ],
              },
            },
            { p: "Remove the CA with `lunacord-phoenix untrust`, then delete the data folder. A leaked `ca.key` only ever endangered Discord's domains. More: [SECURITY.md](" + REPO + "/blob/main/SECURITY.md) (it includes the audit, findings A1 to A6)." },
            { note: "Found a vulnerability or a leak? Report it privately by DM to `xaronplayz9624` on Discord, never in a public issue." },
          ],
        },
        {
          id: "data",
          title: "Files Lunacord Phoenix creates",
          blocks: [
            { p: "Run `lunacord-phoenix paths` for the exact folders on your system. In the data folder:" },
            {
              table: {
                head: ["File", "What it is"],
                rows: [
                  ["`config.toml`", "Your settings. Kept by uninstall"],
                  ["`ca.pem`, `ca.key`", "The local certificate authority and its key (owner-only)"],
                  ["`plugins/<id>/`", "Installed third-party plugin packages. Kept by uninstall"],
                  ["`install.log`", "Every step `setup` made, so `uninstall` can undo it; keeps failed steps until they succeed"],
                  ["`launch.log`, `loader.log`", "What the launcher and the loader did"],
                  ["`updates/state.json`", "Update check state (`last_check`, `pending`, `applied`, `error`)"],
                  ["`phoenix-check.json`", "Cached result of Lunacord Phoenix's check of a Phoenix build"],
                  ["`signatures/`", "Optional newer signature tables that replace the compiled-in ones"],
                  ["`dev-token`", "Token for `lunacord-phoenix dev console`, new at every proxy start"],
                ],
              },
            },
            { p: "`lunacord-phoenix uninstall` also removes what a running Lunacord Phoenix left in the data folder (the dev token, `launch.log`, update state with any downloaded installer, the onboarding marker). `config.toml` and plugin packages stay." },
          ],
        },
      ],
    },
    {
      title: "Troubleshooting",
      sections: [
        {
          id: "troubleshooting",
          title: "Troubleshooting",
          blocks: [
            { p: "**The first two minutes:**" },
            { code: "lunacord-phoenix selftest     # REST + Gateway against the real Discord, no login\nlunacord-phoenix paths        # where config, CA and logs are\nlunacord-phoenix plugins      # which plugins are on\nLUNACORD_LOG=lunacord=debug lunacord-phoenix run   # more logging" },
            { p: "In the log look for `refused a connection`, `gateway:`, `config not reloaded`, `no certificate for`, TLS errors (`UnknownIssuer`, `BadCertificate`) and panics." },
            {
              table: {
                head: ["Symptom", "What to do"],
                rows: [
                  ["Discord shows \"connecting\" forever", "Is the proxy running? Is the port free (`listen`)? Start Discord with `lunacord-phoenix launch`"],
                  ["Certificate / TLS errors", "`lunacord-phoenix trust`, then restart Discord"],
                  ["Works in the browser, not in the app", "The app started without the proxy: quit it fully and use `lunacord-phoenix launch`"],
                  ["Breaks after enabling a plugin", "`lunacord-phoenix disable <id>`, reproduce, attach the debug log to an issue"],
                  ["A Gateway plugin does nothing", "Press Ctrl+R in Discord so it reconnects"],
                  ["Config change ignored", "`config not reloaded` in the log means a TOML error"],
                  ["Loader missing after a Discord update (Electron Discord, Windows)", "Discord moved to a new `app-x.y.z` folder. Start Discord with `lunacord-phoenix launch`: it copies `version.dll` first. Quit Discord fully if the old DLL is locked"],
                  ["\"belongs to another program\"", "Another tool put its own `version.dll` there. Remove or rename it, then `lunacord-phoenix launch`. Lunacord Phoenix never overwrites a file it did not write"],
                  ["Loader cannot reach the proxy", "`loader.log` shows `ipc: no proxy reachable`: the client started without `lunacord-phoenix run`/`launch`. Harmless; start with `lunacord-phoenix launch`"],
                  ["Client crashes on start with the loader", "Start it once with `lunacord-phoenix launch --channel phoenix --gate-only` and file a bug with the client version and `loader.log`"],
                  ["Port used by another program", "Change `listen` in `config.toml`"],
                  ["Phoenix shows \"This app isn't available for your account\"", "Phoenix started without Lunacord Phoenix: start it from the Lunacord Phoenix window or the **Discord Phoenix (Lunacord Phoenix)** shortcut"],
                  ["The app offers **Update to …**", "A newer build of the release is out: press it, or just open Discord, which downloads it in the background"],
                  ["A new Discord build opens without plugins", "Expected when the build does not pass Lunacord Phoenix's check (for example a Canary newer than 2.0.101441): it starts gate-only until Lunacord Phoenix is updated"],
                  ["Phoenix: a click on a member-list row does nothing", "The client's own fault, it happens gate-only too: click the author of a message or open the DM"],
                ],
              },
            },
            { p: "**Phoenix in-process.** Local replies, dropping or changing an outgoing gateway frame, `Host::rest` / `Host::fetch` and a full `READY` all work in-process. Gateway frames a plugin queues on its own (outside a client frame) are still dropped there; if that matters, launch with `--transport proxy`. Each hook logs its first call, so one that installed but never saw traffic is easy to spot." },
            { p: "**VPN, zapret, blocked network.** Set `upstream = \"socks5://127.0.0.1:1080\"` in `config.toml` and check with `lunacord-phoenix selftest`." },
            { p: "**Antivirus / SmartScreen.** Check the hash against `SHA256SUMS`. If it matches and Defender quarantines `version.dll`, it is a false positive: tell us the release and the detection name in [Discord](" + DC + ")." },
            { p: "**Update refused.** Messages such as \"does not match its line in SHA256SUMS\" or \"does not verify with Lunacord Phoenix's key\" mean nothing was installed. Run `lunacord-phoenix upgrade` again; if the signature message persists, report it privately at once." },
            { p: "**Removing everything by hand** (program already gone): remove the certificate named \"Lunacord Phoenix local CA (this computer only)\" with the Windows certificate manager. Suspect a leak? `lunacord-phoenix untrust`, delete the data folder, report privately." },
            { p: "The full runbook: [RUNBOOK.md](" + DOCS + "/RUNBOOK.md)." },
          ],
        },
      ],
    },
    {
      title: "For developers",
      sections: [
        {
          id: "plugin-dev",
          title: "Writing a plugin",
          blocks: [
            { p: "A third-party plugin is one **WASM component** built against `wit/lunacord.wit` (world `plugin`, package `lunacord:plugin@1.0.0`) plus a `plugin.toml` next to it, in `plugins/<id>/` of the data folder. The Plugin API is **frozen at v1**: a plugin built today keeps loading in every later 1.x." },
            { code: "my_plugin/\n├── plugin.toml        # id, api = 1, events, rights, fetch hosts, [[menu]], [[setting]]\n├── plugin.wasm        # the component\n└── i18n/              # optional\n    ├── en.ftl\n    └── ru.ftl" },
            { ul: [
              "The component exports `manifest()`, `wants(kind)` and `on-event(event)`; you answer each event with `Pass`, `Changed`, `Drop` or `Reply`.",
              "It has no sockets, files, clock or WASI. Everything goes through the `host` interface, and every call needs a **right** listed in `plugin.toml`.",
              "The user sees events and rights and approves before install. Ask for the least.",
              "Never log message text or what the user typed; do not log `request_query()`.",
            ] },
            {
              table: {
                head: ["", "Rust", "TypeScript"],
                rows: [
                  ["Tooling", "`lunacord-plugin-sdk`, `#[lunacord::plugin]`, target `wasm32-wasip2`", "componentize-js with `jco`, `tsc`, esbuild"],
                  ["Size", "tens of kilobytes", "about 12 MB (a JavaScript engine is inside)"],
                  ["Load time", "well under a second", "about 17 s per load in a release build"],
                  ["Template", "`examples/hello-plugin`", "`examples/hello-plugin-ts`"],
                ],
              },
            },
            { p: "Develop with `lunacord-phoenix dev console` (live plugin logs, events, verdicts and timings; toggle, reload, replay) and `lunacord-phoenix dev watch` (rebuild on change and hot-reload). Install your build with `lunacord-phoenix install`. Guides: [quick start](" + DOCS + "/plugins/quick-start.md), [events](" + DOCS + "/plugins/events.md), [rights](" + DOCS + "/plugins/rights.md), [publishing](" + DOCS + "/plugins/publishing.md), [localization](" + DOCS + "/plugins/localization.md), [themes](" + DOCS + "/plugins/themes.md)." },
          ],
        },
        {
          id: "events",
          title: "Events and verdicts",
          blocks: [
            { ul: [
              "**REST** request and response events: filter with `\"METHOD route\"` (with a space), for example `\"POST /channels/*/messages\"`.",
              "**Gateway** dispatches (incoming) and outgoing frames, plus `LUNACORD_LOCAL_DELETE` (your own message deletes, before Discord confirms) and `LUNACORD_TIMER`.",
              "**UI events**: `ui:menu_action`, `ui:user_menu_action`, `ui:channel_menu_action`, `ui:server_menu_action` when a plugin's `[[menu]]` entry is clicked in Phoenix's context menus; `ui:modal_field`, `ui:modal_action`, `ui:modal_closed` for a modal the plugin opened with `Host::open_modal` (Phoenix, in-process).",
              "Messages sent or edited with files (`multipart/form-data`) reach plugins with `payload_json` as the body.",
            ] },
            {
              table: {
                head: ["Verdict", "Effect"],
                rows: [
                  ["`Pass`", "Leave it as it is"],
                  ["`Changed`", "Replace the body or payload with yours"],
                  ["`Drop`", "Do not forward it"],
                  ["`Reply`", "Answer locally without reaching Discord (for example a `/lunacord-phoenix` command)"],
                ],
              },
            },
            { p: "What each event carries and which verdicts it honours: [events.md](" + DOCS + "/plugins/events.md)." },
          ],
        },
        {
          id: "rights",
          title: "Rights and limits",
          blocks: [
            { p: "A call without its right returns an error to the plugin. Typical rights cover reading or changing events, calling Discord's API as the user (`rest`), sending frames (`emit_send`), fetching from allowed outside hosts (`fetch` with a host list), timers and settings. The exact table with the `Host` methods behind each right is in [rights.md](" + DOCS + "/plugins/rights.md)." },
            { ul: [
              "Time: 50 ms soft limit with strikes, 1 s hard limit per event. A plugin that hits its limit or panics is disabled and the log names it.",
              "Memory: 32 MiB.",
              "Outside fetches go only to hosts in the plugin's `fetch` list; the user's session is never attached.",
              "`rest` and `emit_send` act as the user: say so in your description if it could get an account flagged.",
            ] },
          ],
        },
        {
          id: "publishing",
          title: "Publishing",
          blocks: [
            { ul: [
              "Lay the package out as above, fill in `plugin.toml`, and version it with SemVer. v1 freeze means additive changes only.",
              "Describe settings with `[[setting]]` (kinds: bool, number, text, choice, list) so the settings tab can draw them; label menu entries and settings in `i18n/<lang>.ftl`.",
              "Users install with `lunacord-phoenix install <id>` (catalog) or `lunacord-phoenix install <https://...zip>`; `lunacord-phoenix catalog` lists what is available, `lunacord-phoenix update` updates.",
              "Community catalog: `catalog/plugins.json` in the repository. The review checks the rights you ask for.",
              "Licence: your plugin may be any licence; the SDK, `wit/` and templates are MIT.",
            ] },
          ],
        },
        {
          id: "porting",
          title: "Porting a Vencord plugin",
          blocks: [
            { p: "To build a plugin into Lunacord Phoenix itself as a native Rust plugin (`crates/lunacord-plugins/`), follow [PORTING_PLUGINS.md](" + DOCS + "/PORTING_PLUGINS.md). Both projects are GPL-3.0-or-later, so Vencord code may be adapted with attribution. Every plugin is mapped in [PLUGINS.md](" + DOCS + "/PLUGINS.md): name, layer (network, UI, theme), the version it targets and its status." },
          ],
        },
        {
          id: "build",
          title: "Building from source",
          blocks: [
            { code: "cd Lunacord-Phoenix\ncargo run                       # Rust 1.88+\nbash scripts/check.sh           # all checks\n# Windows: powershell -File scripts/check.ps1" },
            { p: "The website is an Astro project in `site/`: `npm ci`, `npm test`, `npm run build` there." },
          ],
        },
        {
          id: "contributing",
          title: "Contributing and governance",
          blocks: [
            { ul: [
              "Work through branches and pull requests: [CONTRIBUTING.md](" + REPO + "/blob/main/CONTRIBUTING.md). Plugins, tests, fixtures, docs and research are open to everyone.",
              "Every pull request is assigned to LunaFromTsb and goes through their review. Changes to the CA, TLS, trust stores, the proxy and the loader always need the owner's review.",
              "Disputed technical questions are decided by the project lead and recorded as a ruling in [DECISIONS.md](" + DOCS + "/DECISIONS.md).",
              "Bugs and ideas: [Issues](" + REPO + "/issues). Vulnerabilities and leaks: privately only.",
              "Rules for people and AI agents: [AGENTS.md](" + DOCS + "/AGENTS.md).",
            ] },
          ],
        },
        {
          id: "releases",
          title: "How releases work",
          blocks: [
            { ol: [
              "The owner bumps `[workspace.package] version` in `Cargo.toml` and adds a `## [<version>]` section to `docs/CHANGELOG.md`; it becomes the release notes.",
              "The owner pushes a tag `v<version>`. A tag with a `-` (for example `v0.5.0-rc.1`) is a prerelease. Contributors never push `v*` tags.",
              "CI builds the Windows CLI, loader and installer, writes `SHA256SUMS` and leaves a **draft** release.",
              "The owner runs `scripts/sign-release.ps1 -Tag v<version>`: it verifies every file, signs `SHA256SUMS` with the offline minisign key, uploads `SHA256SUMS.minisig` and publishes.",
              "Publishing a release posts a short update to the community Discord with what changed and the download link.",
              "Installed copies download the signed release within a day and install it at the next start through Lunacord Phoenix or its shortcut (the background proxy also installs it once Discord is closed).",
            ] },
          ],
        },
        {
          id: "glossary",
          title: "Glossary",
          blocks: [
            {
              table: {
                head: ["Term", "Meaning"],
                rows: [
                  ["Phoenix", "Discord's new native desktop client (Rust, GPUI)"],
                  ["Electron client", "Today's Discord Stable, PTB and Canary"],
                  ["CA", "Certificate authority: here, Lunacord Phoenix's own, local and limited to Discord's domains"],
                  ["Proxy", "The local program that sits between your client and Discord"],
                  ["Loader", "The in-process part of the UI layer: `version.dll` on Windows"],
                  ["Transport", "How Lunacord Phoenix reaches traffic: through the proxy or in-process"],
                  ["Signature", "A byte pattern that finds a function in a given Phoenix build (the `signatures/` tables; the 2.0.x builds need none)"],
                  ["Locator", "Code that finds a function in a Phoenix build from the client's own code (structurally), so no per-build table is needed"],
                  ["Gate-only", "Phoenix started without plugins or hooks, on a build Lunacord Phoenix does not support yet"],
                  ["Gateway", "Discord's real-time WebSocket connection"],
                  ["REST", "Discord's HTTP API"],
                  ["Verdict", "A plugin's answer to an event: Pass, Changed, Drop, Reply"],
                  ["Right", "A permission a WASM plugin declares in `plugin.toml`"],
                  ["WIT / WASM", "The interface language and binary format of third-party plugins"],
                  ["Phase 2", "The roadmap from Phoenix Canary to v1.0: in-process transport, themes, settings tab, full Vencord parity"],
                ],
              },
            },
          ],
        },
      ],
    },
  ],
  ru: [
    {
      title: "С чего начать",
      sections: [
        {
          id: "overview",
          title: "Что такое Lunacord Phoenix",
          blocks: [
            { p: "Lunacord Phoenix добавляет плагины и темы в нативный клиент Discord для компьютера (Project Phoenix, написан на Rust и GPUI) и в Discord, которым вы пользуетесь сейчас. Бесплатно, открытый код под GPL-3.0-or-later, без телеметрии и без аккаунта." },
            { p: "Phoenix: скомпилированная программа: JavaScript для патча нет, и нет стабильного бинарного интерфейса между сборками. Подход Vencord там не работает. Lunacord Phoenix решает задачу в два слоя, и обновление Discord может сломать самое большее меньший из них:" },
            {
              table: {
                head: ["Слой", "Что это", "Если обновление его сломало"],
                rows: [
                  ["**Сеть**", "Локальный прокси переписывает REST- и Gateway-трафик Discord. Здесь живёт большинство плагинов", "Ломается редко. Чинится в кодеке прокси, а не в плагинах"],
                  ["**UI**", "Небольшой загрузчик внутри процесса: темы, вкладка настроек, плагины на экране, пункты меню", "Отключается только UI: Discord открывается только с обходом, без плагинов, пока обновление Lunacord Phoenix не поддержит сборку"],
                  ["**Плагины**", "Один Plugin API; встроенные плагины на Rust и сторонние WASM-пакеты в песочнице", "Заморожен на v1, старые плагины продолжают загружаться"],
                ],
              },
            },
            { note: "Статус: 1.0.6 (вышла 13 декабря 2026). Текущие установщики и релизы предназначены только для Windows 10 и 11 (x64). Сетевой слой работает на нынешнем Discord с 60+ плагинами, WASM-плагины загружаются без перезапуска, релизы ставятся и обновляются в Windows. В Discord Phoenix **Stable 2.0.101321** (по умолчанию, в том числе Phoenix раннего доступа от Discord) на Windows Lunacord Phoenix находит все хуки по коду самого клиента и рисует внутри него: свой раздел настроек, темы, пункты меню, кнопки в поле ввода, уведомления, окна плагинов и много экранных плагинов; **Canary 2.0.101441** поддерживается, большинство хуков находится. Более новый Canary может запускаться только с обходом, пока его не поддержат. CharacterCounter (по умолчанию выключен) работает только в Windows Stable." },
          ],
        },
        {
          id: "quick-start",
          title: "Быстрый старт",
          blocks: [
            { ol: [
              "Скачайте установщик для своей системы на странице [Скачать](/ru/download).",
              "Запустите установщик. При предупреждении SmartScreen нажмите **Подробнее**, затем **Выполнить в любом случае**.",
              "Откройте Lunacord Phoenix, выберите свой Discord и нажмите **Установить Lunacord Phoenix**. Система может попросить подтвердить локальный сертификат.",
              "Запустите Discord через Lunacord Phoenix: ярлыком **Discord Phoenix (Lunacord Phoenix)** или кнопкой **Открыть Discord** в его окне. Пользуетесь Phoenix раннего доступа от Discord (**Настройки → Phoenix → Switch to Phoenix**)? Открывайте его тем же ярлыком.",
              "Включите плагины в настройках. По умолчанию включён только `no_track`.",
            ] },
            { p: "В терминале то же самое: `lunacord-phoenix setup`, затем `lunacord-phoenix launch`. Перед запуском полностью закройте Discord." },
            { note: "Моды клиента нарушают Условия использования Discord. Аккаунт могут ограничить или забанить: используйте Lunacord Phoenix на свой риск." },
          ],
        },
        {
          id: "requirements",
          title: "Требования",
          blocks: [
            {
              table: {
                head: ["Система", "Поддерживается", "Пакет"],
                rows: [
                  ["Windows", "Windows 10 и 11, x64", "`lunacord-phoenix-installer_<версия>_x64-setup.exe`"],
                ],
              },
            },
            { ul: [
              "Discord Phoenix: Stable 2.0.101321 (по умолчанию, в том числе ранний доступ) и Canary 2.0.101441 на Windows. Сборки Development не поддерживаются.",
              "Обычный (Electron) Discord Stable, PTB и Canary: только сетевые плагины.",
              "UI-слой и текущие сборки релизов поддерживают только Windows.",
            ] },
          ],
        },
      ],
    },
    {
      title: "Работа с Lunacord Phoenix",
      sections: [
        {
          id: "install",
          title: "Установка и обновление",
          blocks: [
            { p: "**Какой файл:** Windows 10 или 11 (x64): `lunacord-phoenix-installer_<версия>_x64-setup.exe`. Текущие релизы доступны только для Windows." },
            { p: "**Проверьте перед запуском.** У релизов нет сертификата издателя. Сверьте файл с `SHA256SUMS` из того же релиза:" },
            { code: "Get-FileHash .\\<файл> -Algorithm SHA256" },
            { p: "Сам `SHA256SUMS` подписан ключом minisign владельца: `minisign -Vm SHA256SUMS -p update-key.pub` должен вывести «Signature and comment signature verified»." },
            { p: "**Автообновление.** Раз в сутки установленный Lunacord Phoenix проверяет на GitHub новый опубликованный релиз для Windows (не черновик и не пре-релиз): в фоне окна и прокси и через несколько секунд после запуска Discord ярлыком. Он скачивает установщик, `SHA256SUMS` и `SHA256SUMS.minisig` и проверяет их. Ставит обновление, когда вы запускаете Discord ярлыком **Discord Phoenix (Lunacord Phoenix)** и другой Discord не открыт, или при запуске окна Lunacord Phoenix или фонового прокси, или в фоне, когда Discord закрыт. Посреди сессии никогда. В Discord уведомление «Lunacord Phoenix <версия> is ready» появляется через несколько секунд после загрузки и говорит, как получить обновление (перезапустите Discord через Ctrl+R: оно ставится до старта клиента), а после обновления второе уведомление даёт ссылку на список изменений." },
            { ul: [
              "Отключить: настройки окна или `[update] auto = false` в `config.toml`.",
              "Проверить сейчас: `lunacord-phoenix upgrade`. Состояние лежит в `updates/state.json` в папке данных.",
              "Обновить вручную: поставьте новый файл поверх старого. Настройки, CA и плагины остаются в папке данных.",
              "Консольные архивы и сборки из исходников автоматически не обновляются.",
            ] },
          ],
        },
        {
          id: "launch",
          title: "Запуск Discord",
          blocks: [
            { p: "Всегда запускайте Discord через Lunacord Phoenix: так он идёт через прокси или получает загрузчик." },
            { code: "lunacord-phoenix launch                      # установлен один клиент\nlunacord-phoenix launch --channel canary     # stable | ptb | canary | phoenix\nlunacord-phoenix launch --channel phoenix --release canary --build latest   # Phoenix: stable (default) | canary\nlunacord-phoenix phoenix install             # no Phoenix yet\nlunacord-phoenix launch --channel phoenix --transport proxy" },
            { ul: [
              "Если клиентов несколько и `--channel` не указан, `launch` покажет список и остановится: он никогда не выбирает молча.",
              "`lunacord-phoenix setup --channel canary` добавляет ярлык в меню «Пуск» «Discord Canary (Lunacord Phoenix)»; `uninstall` его убирает.",
              "Если прокси уже работает (автозапуск), `launch` просто запускает клиент с флагом прокси.",
            ] },
            { p: "**Транспорты Phoenix.** На Desktop Phoenix `launch` печатает одну строку: какой транспорт выбран и почему, `in-process, no proxy` или `through the Lunacord Phoenix proxy`. Режим можно задать флагом `--transport proxy` или `--transport in-process` (или `[phoenix] transport` в `config.toml`). Сборка, помеченная как неудачная, остаётся на прокси до обновления Lunacord Phoenix; если удалить `phoenix-check.json` из папки данных, следующий запуск проверит снова." },
            { p: "**Другие моды.** В Phoenix DLL другого мода может загрузиться рядом с загрузчиком Lunacord Phoenix: `--also-inject <DLL>` (можно повторять) или `[phoenix] also_inject` в `config.toml`. Если файла нет, запуск останавливается." },
            { p: "**Как получить Phoenix.** Сначала попробуйте ранний доступ в Discord: **Настройки → Phoenix → Switch to Phoenix**; Discord перезапустится в Phoenix. Потом открывайте его ярлыком **Discord Phoenix (Lunacord Phoenix)**: Lunacord Phoenix загружается, только когда сам запускает Phoenix, а собственный ярлык Discord запускает Phoenix без него. После обновления Phoenix ярлык просто запустит новую версию; сборка, которую Lunacord Phoenix пока не поддерживает, запустится только с обходом, без плагинов. Нет страницы Phoenix в настройках? На вкладке **Установка** есть карточка **Установить Discord Phoenix**; или выполните `lunacord-phoenix phoenix install [--release stable|canary]`. Phoenix, который поставил Lunacord Phoenix, при запуске через Lunacord Phoenix проходит экран «This app isn't available for your account», и его собственный перезапуск (Ctrl+R) тоже идёт через Lunacord Phoenix." },
            { p: "**Phoenix: Stable или Canary.** Lunacord Phoenix поддерживает Phoenix **Stable 2.0.101321** и **Canary 2.0.101441**; более новый Canary может запускаться только с обходом, пока его не поддержат, а Development не поддерживается. В карточке **Сборка Discord** на вкладке **Установка** выбирается релиз (по умолчанию Stable), видно, какую сборку запускает **Открыть Discord**, и есть обновление до новейшей в один клик. Установленный Discord не заменяется: новые сборки хранятся рядом." },
            { p: "**Обновления.** Phoenix раннего доступа обновляет сам Discord. Для Phoenix, который поставил Lunacord Phoenix, при каждом запуске Lunacord Phoenix ищет сборку новее и скачивает её в фоне, сверяя с SHA-256 от Discord. Она используется, когда пройдёт проверку Lunacord Phoenix; до этого остаётся предыдущая, а если не проходит ни одна, новейшая открывается только с обходом. Из терминала: `lunacord-phoenix launch --channel phoenix --release <stable|canary> --build <latest|версия|installed>`." },
            { p: "**Только обход (gate-only).** Phoenix без плагинов, прокси и хуков Lunacord Phoenix (в Phoenix, который поставил Lunacord Phoenix, остаётся только обход экрана доступа). Включается сам на сборке, где Lunacord Phoenix не находит свои хуки (например, на более новом Canary). Включить принудительно: `--gate-only`, попробовать все хуки: `--full`, или настройка **Запуск только с обходом** в приложении (`[phoenix] gate_only`)." },
          ],
        },
        {
          id: "plugins-use",
          title: "Работа с плагинами",
          blocks: [
            { p: "Названия плагинов совпадают с Vencord; id в форме `snake_case` (`MessageLogger` становится `message_logger`). По умолчанию включён только `no_track`, как и в Vencord." },
            { code: "lunacord-phoenix plugins                # список с состоянием\nlunacord-phoenix enable message_logger\nlunacord-phoenix disable fake_nitro\nlunacord-phoenix toggle fake_nitro" },
            { ul: [
              "**Плагин Gateway** вступает в силу при переподключении Discord: нажмите Ctrl+R в Discord.",
              "Настройки плагинов лежат в `config.toml` (раздел `[plugins.<id>]`) и в настройках окна; файл перечитывается при изменении, а ошибка отмечается в логе как `config not reloaded`.",
              "Многие плагины отвечают в чате на команду `/lunacord-phoenix ...` локальным сообщением, видимым только вам.",
              "Пункт плагина в меню сообщения рисуется только там, где он подходит (Silent Delete у ваших сообщений, пункты про картинки у сообщений с картинкой и так далее). Кнопки плагинов в поле ввода и под Home в списке серверов это иконки; наведите на неё, чтобы увидеть название.",
              "Все плагины со статусом и слоем есть на странице [Плагины](/ru/plugins).",
            ] },
            {
              table: {
                head: ["Статус", "Значение"],
                rows: [
                  ["Готов", "Работает уже сегодня"],
                  ["Частично", "Работает не целиком; на странице сказано, чего не хватает"],
                  ["В планах", "Ещё не сделан, обычно ждёт UI-слоя на Phoenix"],
                  ["Встроено", "Lunacord Phoenix заменяет его своей функцией (например, восстановление после сбоя)"],
                  ["Неприменимо", "В нативном клиенте не существует (DevTools, правки CSS, веб-функции)"],
                ],
              },
            },
          ],
        },
        {
          id: "settings-pages",
          title: "Страницы настроек в Discord",
          blocks: [
            { p: "В Phoenix у Lunacord Phoenix свой раздел в конце боковой панели настроек Discord: **Lunacord Phoenix**, **Plugins**, **Themes**, **Backup & Restore**, а также **Эксперименты** и **Сеансы**, пока включены эти плагины." },
            { p: "На странице **Plugins** есть фильтры Vencord (все, избранные, включённые, новые и другие), **Фильтр по тегам** и **Элементы интерфейса плагинов** с переключателем для каждой кнопки, которую плагины добавляют над полем ввода." },
            { p: "Окно плагина закрывается крестиком, клавишей Escape или кликом мимо. Если переключить плагин, который читается при запуске, появится карточка **Требуется перезапуск!**." },
          ],
        },
        {
          id: "plugin-notes",
          title: "Плагины, изменившиеся в 1.0.5",
          blocks: [
            { p: "Что делают новые экранные плагины и где их настройки. Все они есть на странице [Плагины](/ru/plugins); плагин, который читается при старте, после переключения требует перезапуска клиента (одного Ctrl+R мало)." },
            {
              table: {
                head: ["Плагин", "Что делает"],
                rows: [
                  ["MessageLogger", "Выглядит как у Vencord. Удалённое сообщение остаётся на месте под тусклой красной заливкой (настройка `deleteStyle`: `overlay` по умолчанию или `text` для красного текста). Ваши удалённые сообщения тоже остаются. История правок под именем, если включено `inlineEdits` (по умолчанию выключено); `collapseDeleted` сворачивает удалённые. Сохранённые сообщения никогда не пингуют."],
                  ["PinDMs", "Все его пункты собраны в одно подменю **Pin DMs ›** в меню ЛС (до 15 категорий, плюс New category и Edit categories). Свёрнутая категория не оставляет пустоты, а при раскрытии её ЛС видны сразу."],
                  ["QuestMaster", "Своё окно: кнопка в заголовке окна, страница в настройках Lunacord Phoenix или `/lunacord-phoenix quests open`. Выберите квесты, задайте, сколько идёт одновременно (игры до 4, видео до 8) и нажмите START. Квесты, которые он не умеет, пропускаются."],
                  ["SpotifyControls", "Плеер над голосовой панелью: обложка, название и исполнители, пять кнопок (перемешать, назад, пауза или пуск, вперёд, повтор) и полоса прогресса. Ничего не закрывает и следует за шириной боковой панели."],
                  ["ReadAllNotificationsButton", "Один клик отмечает прочитанными все непрочитанные каналы серверов, ветки, ЛС и групповые ЛС, значки пропадают сразу."],
                  ["CallTimer", "Показывает, сколько вы в звонке, на строке «Voice Connected». Работает, когда выполнен вход в несколько аккаунтов."],
                  ["RadialStatus", "Кольцо статуса вокруг аватара вместо точки (кольцо только у аватаров, у которых виден статус)."],
                  ["ColorSighted", "Каждая отметка статуса круглая и своего цвета, как у Vencord. Нужен перезапуск."],
                  ["RoleColorEverywhere", "Цвета ролей в большем числе мест; при включённом `colorChatMessages` текст сообщения берёт цвет роли автора."],
                  ["BetterRoleDot", "Ряд точек цветов ролей под ролями профиля; клик копирует цвет."],
                  ["ComposerSelect", "В поле ввода Ctrl+Shift+Вверх/Вниз выделяет по абзацам, Ctrl+Вверх/Вниз двигает курсор по абзацам. Windows, нужен перезапуск."],
                  ["BetterSettings", "Настройки открываются и закрываются без затухания (`disableFade`, включено). Нужен перезапуск."],
                  ["ShowMeYourName", "Показывает имя пользователя рядом с ником; оно остаётся, когда вы открываете профиль или листаете историю."],
                ],
              },
            },
          ],
        },
        {
          id: "vencord-migration",
          title: "Переход с Vencord",
          blocks: [
            { ul: [
              "Кнопка «Import from Vencord» на вкладке Plugins приложения Lunacord Phoenix делает то же в один клик. `lunacord-phoenix import-vencord` читает `settings.json` вашего Vencord, Vesktop или Equicord (находит сам или `--path FILE`) и включает соответствующие плагины Lunacord Phoenix, копируя их настройки с тем же именем и типом. Он сообщает, сколько включил и для скольких нет аналога.",
              "`lunacord-phoenix theme import <theme.css>` превращает цветовые переменные CSS-темы Vencord в `theme.toml` и перечисляет, что не перенеслось.",
              "Плагины Vencord, которым нужны DOM или CSS (помощники DevTools, правки CSS), в нативном клиенте не существуют и помечены как «Неприменимо».",
              "Визуальные плагины и панели Vencord входят в план для Phoenix: они придут вместе с UI-слоем.",
            ] },
          ],
        },
        {
          id: "commands",
          title: "Справочник команд",
          blocks: [
            { p: "`lunacord-phoenix --help` покажет полный список на вашем языке. Основные команды:" },
            { table: cmdTable("ru") },
          ],
        },
        {
          id: "config",
          title: "Настройка",
          blocks: [
            { p: "`lunacord-phoenix paths` показывает, где лежат конфиг, CA, плагины и логи. Основной файл: `config.toml` в папке данных Lunacord Phoenix." },
            { code: "# config.toml (фрагмент)\nlanguage = \"ru\"                  # en | ru\nlisten   = \"127.0.0.1:18463\"     # локальный прокси\nupstream = \"socks5://127.0.0.1:1080\"   # необязательно: соединения самого Lunacord Phoenix через VPN или прокси\n\n[update]\nauto = true                      # false = никогда не ставить обновления самому\n\n[phoenix]\ntransport   = \"auto\"             # auto | proxy | in-process\nfull_ready  = true               # просить у gateway полный READY в Phoenix\nalso_inject = []                 # DLL других модов рядом с загрузчиком\n\n[plugins.music_rich_presence]\nfetch_hosts = [\"my-listenbrainz.example\"]" },
            { ul: [
              "Прокси слушает только `127.0.0.1` и отклоняет всё остальное.",
              "`upstream` принимает `socks5://host:port` или `http://host:port`. Логин и пароль в адресе не поддерживаются, проверка обновлений его не использует.",
              "`fetch_hosts` позволяет добавить точные имена хостов в список внешних хостов плагина; сам плагин записать туда ничего не может.",
              "Раздел в `config.toml` для удалённого плагина игнорируется.",
            ] },
          ],
        },
        {
          id: "themes",
          title: "Темы",
          blocks: [
            { p: "Тема это небольшой TOML-файл с названием и палитрой. Загрузчик читает его и красит клиент; пока вы правите файл, клиент меняется в течение двух секунд." },
            { code: "name = \"Midnight\"\n\n[colors]\nbackground = \"#101014\"\n\"background.secondary\" = \"rgb(20, 20, 26)\"\ntext = \"hsl(0, 0%, 93%)\"\n\"text.muted\" = \"#9a9aa6cc\"     # с альфой\nbrand = \"#8c9eff\"" },
            { ul: [
              "Цвета: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`/`rgba()`, `hsl()`/`hsla()`.",
              "Неверная запись пропускается с сообщением; остальная тема загружается.",
              "Встроенные темы: `default`, `light` и `high-contrast` (каждый цвет текста контрастнее 7:1). С 1.0.5 High Contrast (чёрная) и Light (белая) закрашивают всё окно.",
              "Встроенные темы обновляются сами: если вышла новая версия темы и вы не правили файл, он заменяется при следующем запуске. Отредактированная вами тема остаётся как есть (чтобы получить новую, удалите свою копию или перенесите правки в новую тему).",
              "Поля, которые задаёт каждая встроенная тема: `background`, `background.secondary`, `background.tertiary`, `background.floating`, `text`, `text.muted`, `text.link`, `brand` и индикаторы статуса `online`, `idle`, `dnd`, `offline`.",
            ] },
            { note: "Статус: в Phoenix (внутри процесса) тема перекрашивает живую палитру клиента по настоящим именам токенов Phoenix, а правка `theme.toml` или выбор темы на странице Themes в настройках Lunacord Phoenix применяется без перезапуска." },
            { note: "ClientTheme (плагин, по умолчанию выключен) перекрашивает серые цвета клиента из одного цвета. С цветом по умолчанию он перекрашивает в серый и Nitro-тему цветов Discord: выключите ClientTheme, если пользуетесь ей." },
          ],
        },
      ],
    },
    {
      title: "Как это устроено",
      sections: [
        {
          id: "how-it-works",
          title: "Как это работает",
          blocks: [
            { p: "**Сетевой слой.** `lunacord-phoenix launch` запускает локальный прокси на `127.0.0.1` и стартует Discord, направленный на него (`--proxy-server`). API- и Gateway-соединения Discord прокси завершает сам с сертификатом локального CA Lunacord Phoenix, передаёт цепочке плагинов как типизированные события и кодирует обратно. Всё остальное (CDN, медиа, голос, другие сайты) идёт через обычный туннель." },
            { p: "**Цепочка плагинов.** Каждый плагин подписывается на события (REST-запросы и ответы, Gateway-события, исходящие кадры, таймеры, клики в меню сообщения) и отвечает вердиктом: `Pass`, `Changed`, `Drop` или `Reply` (локальный ответ). Плагины могут и сами обращаться к Discord, как ваш клиент (`Host::rest`), с заголовком сессии, который хранится только в памяти." },
            { p: "**UI-слой.** Текущие релизы предназначены только для Windows. `lunacord-phoenix launch` запускает Phoenix и внедряет загрузчик (`version.dll` из папки `loader` Lunacord Phoenix), который перехватывает функции самого Phoenix. На сборках 2.0.x каждая цель находится структурно, по коду клиента, без таблицы сигнатур. Загрузчик может выполнять всю цепочку **внутри процесса**, без прокси; прокси остаётся запасным вариантом. На сборке, где Lunacord Phoenix не находит свои хуки, Phoenix запускается только с обходом, без плагинов, пока обновление Lunacord Phoenix её не поддержит." },
            { p: "**Плагины как код.** Встроенные плагины это крейты Rust (`lunacord-plugins`); сторонние это WASM-компоненты по `wit/lunacord.wit`, работают под wasmtime в песочнице и загружаются, перезагружаются и выгружаются без перезапуска. Сломанная новая версия оставляет работать старую." },
            { p: "**Крейты.** `lunacord-core` (конфиг, типы API), `lunacord-proxy` (TLS, кодеки), `lunacord-transport`, `lunacord-plugins` (встроенные), `lunacord-plugin-runtime` (WASM), `lunacord-plugin-sdk` (+ макросы), `lunacord-loader` (DLL внутри процесса), `lunacord-installer` и `-installer-gui`, `lunacord-catalog`, `lunacord-i18n`, `lunacord-cli`. Где что лежит: [CODE_MAP.md](" + DOCS + "/CODE_MAP.md); устройство: [ARCHITECTURE.md](" + DOCS + "/ARCHITECTURE.md)." },
          ],
        },
        {
          id: "security",
          title: "Модель безопасности",
          blocks: [
            { p: "Телеметрия для разработчиков не собирается. Внешние сервисы всё же видят ваш IP-адрес: GitHub отдаёт обновления, значки и каталоги; добавленные вами каталоги читаются с их сайтов. Необязательный Translate отправляет переводимый текст в Google, а FontLoader отправляет запросы и названия шрифтов в Google Fonts только при поиске или применении. Токен сессии Discord внешним сервисам не передаётся." },
            {
              table: {
                head: ["", ""],
                rows: [
                  ["**Локальный CA**", "Создаётся на вашем компьютере при первом запуске; уникален для каждой установки; никуда не отправляется; срок жизни 10 лет; ограничением имён X.509 привязан к `discord.com`, `discordapp.com`, `discord.gg` и поддоменам. `ca.key` читается только владельцем"],
                  ["**Прокси**", "Принимает только `127.0.0.1`. Расшифровывает только API и Gateway Discord"],
                  ["**Ваша сессия**", "Заголовок `Authorization` хранится только в памяти, не записывается и не передаётся плагинам; сбрасывается через 30 минут простоя или при 401. Вызовы идут только на хост API Discord, который использует ваш клиент"],
                  ["**IPC-канал**", "Именованный канал Windows `\\\\.\\pipe\\lunacord-<SID>` принимает только вашего пользователя и только с этого компьютера; через него можно менять ключи `[loader]` и сообщать сборку клиента, больше ничего"],
                  ["**WASM-плагины**", "Без файлов, сети и процесса; только права из `plugin.toml` (по умолчанию никаких); лимит времени на событие 50 мс мягкий / 1 с жёсткий и 32 МиБ памяти"],
                  ["**Обновления**", "Только опубликованные релизы, только если `SHA256SUMS` подписан офлайн-ключом minisign владельца для именно этой версии и SHA-256 установщика совпадает. CI ключа не видит"],
                  ["**Телеметрия**", "Нет"],
                ],
              },
            },
            { p: "Убрать CA: `lunacord-phoenix untrust`, затем удалить папку данных. Утёкший `ca.key` угрожал бы только доменам Discord. Подробнее: [SECURITY.md](" + REPO + "/blob/main/SECURITY.md) (там же аудит, находки A1-A6)." },
            { note: "Нашли уязвимость или утечку? Сообщите приватно личным сообщением `xaronplayz9624` в Discord, не в публичном issue." },
          ],
        },
        {
          id: "data",
          title: "Какие файлы создаёт Lunacord Phoenix",
          blocks: [
            { p: "`lunacord-phoenix paths` покажет точные папки в вашей системе. В папке данных:" },
            {
              table: {
                head: ["Файл", "Что это"],
                rows: [
                  ["`config.toml`", "Ваши настройки. При удалении сохраняется"],
                  ["`ca.pem`, `ca.key`", "Локальный центр сертификации и его ключ (только для владельца)"],
                  ["`plugins/<id>/`", "Установленные пакеты сторонних плагинов. При удалении сохраняются"],
                  ["`install.log`", "Каждый шаг `setup`, чтобы `uninstall` мог его отменить; неудавшиеся шаги хранятся, пока не выполнятся"],
                  ["`launch.log`, `loader.log`", "Что делали запускатор и загрузчик"],
                  ["`updates/state.json`", "Состояние проверки обновлений (`last_check`, `pending`, `applied`, `error`)"],
                  ["`phoenix-check.json`", "Кэш результата проверки сборки Phoenix"],
                  ["`signatures/`", "Необязательные более новые таблицы сигнатур, заменяющие встроенные"],
                  ["`dev-token`", "Токен для `lunacord-phoenix dev console`, новый при каждом запуске прокси"],
                ],
              },
            },
            { p: "`lunacord-phoenix uninstall` также удаляет то, что работающий Lunacord Phoenix оставил в папке данных (токен разработчика, `launch.log`, состояние обновлений со скачанным установщиком, отметку онбординга). `config.toml` и пакеты плагинов остаются." },
          ],
        },
      ],
    },
    {
      title: "Если что-то не так",
      sections: [
        {
          id: "troubleshooting",
          title: "Решение проблем",
          blocks: [
            { p: "**Первые две минуты:**" },
            { code: "lunacord-phoenix selftest     # REST + Gateway на настоящем Discord, без входа\nlunacord-phoenix paths        # где конфиг, CA и логи\nlunacord-phoenix plugins      # какие плагины включены\nLUNACORD_LOG=lunacord=debug lunacord-phoenix run   # подробнее в лог" },
            { p: "В логе ищите `refused a connection`, `gateway:`, `config not reloaded`, `no certificate for`, ошибки TLS (`UnknownIssuer`, `BadCertificate`) и паники." },
            {
              table: {
                head: ["Симптом", "Что делать"],
                rows: [
                  ["Discord вечно «подключается»", "Работает ли прокси? Свободен ли порт (`listen`)? Запускайте через `lunacord-phoenix launch`"],
                  ["Ошибки сертификата / TLS", "`lunacord-phoenix trust`, затем перезапустите Discord"],
                  ["В браузере работает, в приложении нет", "Приложение запущено без прокси: закройте его полностью и используйте `lunacord-phoenix launch`"],
                  ["Ломается после включения плагина", "`lunacord-phoenix disable <id>`, воспроизведите, приложите отладочный лог к issue"],
                  ["Плагин Gateway ничего не делает", "Нажмите Ctrl+R в Discord, чтобы он переподключился"],
                  ["Изменение конфига не применилось", "`config not reloaded` в логе значит ошибку в TOML"],
                  ["Загрузчик пропал после обновления Discord (Electron-Discord, Windows)", "Discord переехал в новую папку `app-x.y.z`. Запустите через `lunacord-phoenix launch`: он сначала скопирует `version.dll`. Если старая DLL занята, полностью закройте Discord"],
                  ["«belongs to another program»", "Другая программа положила свой `version.dll`. Удалите или переименуйте его, затем `lunacord-phoenix launch`. Lunacord Phoenix никогда не перезаписывает файл, который не писал сам"],
                  ["Загрузчик не достучался до прокси", "`loader.log`: `ipc: no proxy reachable`: клиент запущен без `lunacord-phoenix run`/`launch`. Это безвредно; запускайте через `lunacord-phoenix launch`"],
                  ["Клиент падает при запуске с загрузчиком", "Запустите его один раз командой `lunacord-phoenix launch --channel phoenix --gate-only` и сообщите об ошибке с версией клиента и `loader.log`"],
                  ["Порт занят другой программой", "Измените `listen` в `config.toml`"],
                  ["Phoenix показывает «This app isn't available for your account»", "Phoenix запущен без Lunacord Phoenix: запустите его из окна Lunacord Phoenix или ярлыком **Discord Phoenix (Lunacord Phoenix)**"],
                  ["Приложение предлагает **Обновить до …**", "Вышла сборка новее: нажмите или просто откройте Discord, он скачает её в фоне"],
                  ["Новая сборка Discord открывается без плагинов", "Так и задумано, когда сборка не проходит проверку Lunacord Phoenix (например, Canary новее 2.0.101441): она запускается только с обходом, пока Lunacord Phoenix не обновится"],
                  ["Phoenix: клик по участнику в списке ничего не делает", "Это ошибка самого клиента, так и при запуске только с обходом: кликните по автору сообщения или откройте ЛС"],
                ],
              },
            },
            { p: "**Phoenix in-process.** Локальные ответы, отбрасывание и изменение исходящего кадра gateway, `Host::rest` / `Host::fetch` и полный `READY` работают внутри процесса. Кадры gateway, которые плагин ставит в очередь сам (вне кадра клиента), там пока теряются; если это важно, запускайте с `--transport proxy`. Каждый хук пишет в лог первый вызов, поэтому хук, который встал, но не увидел трафика, легко заметить." },
            { p: "**VPN, zapret, заблокированная сеть.** Укажите `upstream = \"socks5://127.0.0.1:1080\"` в `config.toml` и проверьте `lunacord-phoenix selftest`." },
            { p: "**Антивирус / SmartScreen.** Сверьте хэш с `SHA256SUMS`. Если он совпал, а Defender помещает `version.dll` в карантин, это ложное срабатывание: сообщите нам релиз и название детекта в [Discord](" + DC + ")." },
            { p: "**Обновление отклонено.** Сообщения вроде «does not match its line in SHA256SUMS» или «does not verify with Lunacord Phoenix's key» означают, что ничего не установлено. Выполните `lunacord-phoenix upgrade` ещё раз; если сообщение про подпись повторяется, сразу сообщите приватно." },
            { p: "**Удалить всё вручную** (программы уже нет): удалите сертификат «Lunacord Phoenix local CA (this computer only)» через диспетчер сертификатов Windows. Подозреваете утечку? `lunacord-phoenix untrust`, удалите папку данных, сообщите приватно." },
            { p: "Полный runbook: [RUNBOOK.md](" + DOCS + "/RUNBOOK.md)." },
          ],
        },
      ],
    },
    {
      title: "Разработчикам",
      sections: [
        {
          id: "plugin-dev",
          title: "Пишем плагин",
          blocks: [
            { p: "Сторонний плагин это один **WASM-компонент**, собранный по `wit/lunacord.wit` (world `plugin`, пакет `lunacord:plugin@1.0.0`), и `plugin.toml` рядом, в `plugins/<id>/` папки данных. Plugin API **заморожен на v1**: плагин, собранный сегодня, продолжит загружаться во всех следующих 1.x." },
            { code: "my_plugin/\n├── plugin.toml        # id, api = 1, events, rights, fetch hosts, [[menu]], [[setting]]\n├── plugin.wasm        # компонент\n└── i18n/              # необязательно\n    ├── en.ftl\n    └── ru.ftl" },
            { ul: [
              "Компонент экспортирует `manifest()`, `wants(kind)` и `on-event(event)`; на каждое событие вы отвечаете `Pass`, `Changed`, `Drop` или `Reply`.",
              "В нём нет сокетов, файлов, часов и WASI. Всё идёт через интерфейс `host`, и каждый вызов требует **права** (right), перечисленного в `plugin.toml`.",
              "Пользователь видит события и права и подтверждает перед установкой. Просите минимум.",
              "Никогда не пишите в лог текст сообщений и то, что набрал пользователь; не логируйте `request_query()`.",
            ] },
            {
              table: {
                head: ["", "Rust", "TypeScript"],
                rows: [
                  ["Инструменты", "`lunacord-plugin-sdk`, `#[lunacord::plugin]`, цель `wasm32-wasip2`", "componentize-js с `jco`, `tsc`, esbuild"],
                  ["Размер", "десятки килобайт", "около 12 МБ (внутри движок JavaScript)"],
                  ["Время загрузки", "заметно меньше секунды", "около 17 с на загрузку в релизной сборке"],
                  ["Шаблон", "`examples/hello-plugin`", "`examples/hello-plugin-ts`"],
                ],
              },
            },
            { p: "Разрабатывайте с `lunacord-phoenix dev console` (живые логи плагинов, события, вердикты и тайминги; включение, перезагрузка, повтор) и `lunacord-phoenix dev watch` (пересборка при изменении и горячая перезагрузка). Ставьте сборку командой `lunacord-phoenix install`. Руководства: [быстрый старт](" + DOCS + "/plugins/quick-start.md), [события](" + DOCS + "/plugins/events.md), [права](" + DOCS + "/plugins/rights.md), [публикация](" + DOCS + "/plugins/publishing.md), [локализация](" + DOCS + "/plugins/localization.md), [темы](" + DOCS + "/plugins/themes.md)." },
          ],
        },
        {
          id: "events",
          title: "События и вердикты",
          blocks: [
            { ul: [
              "События **REST** (запрос и ответ): фильтр `\"METHOD route\"` (с пробелом), например `\"POST /channels/*/messages\"`.",
              "События **Gateway** (входящие) и исходящие кадры, а также `LUNACORD_LOCAL_DELETE` (ваши собственные удаления сообщений, до подтверждения Discord) и `LUNACORD_TIMER`.",
              "**События UI**: `ui:menu_action`, `ui:user_menu_action`, `ui:channel_menu_action`, `ui:server_menu_action` приходят, когда в контекстном меню Phoenix нажат пункт `[[menu]]` плагина; `ui:modal_field`, `ui:modal_action`, `ui:modal_closed` приходят для модального окна, которое плагин открыл через `Host::open_modal` (Phoenix, внутри процесса).",
              "Сообщения, отправленные или изменённые с файлами (`multipart/form-data`), доходят до плагинов с `payload_json` в качестве тела.",
            ] },
            {
              table: {
                head: ["Вердикт", "Действие"],
                rows: [
                  ["`Pass`", "Оставить как есть"],
                  ["`Changed`", "Заменить тело или данные своими"],
                  ["`Drop`", "Не пересылать"],
                  ["`Reply`", "Ответить локально, не доходя до Discord (например, команда `/lunacord-phoenix`)"],
                ],
              },
            },
            { p: "Что несёт каждое событие и какие вердикты оно принимает: [events.md](" + DOCS + "/plugins/events.md)." },
          ],
        },
        {
          id: "rights",
          title: "Права и лимиты",
          blocks: [
            { p: "Вызов без своего права возвращает плагину ошибку. Типичные права: читать или менять события, вызывать API Discord от имени пользователя (`rest`), отправлять кадры (`emit_send`), запрашивать внешние разрешённые хосты (`fetch` со списком хостов), таймеры и настройки. Точная таблица с методами `Host` за каждым правом лежит в [rights.md](" + DOCS + "/plugins/rights.md)." },
            { ul: [
              "Время: мягкий лимит 50 мс со штрафными баллами, жёсткий 1 с на событие. Плагин, который выбил лимит или упал, отключается, а лог называет его.",
              "Память: 32 МиБ.",
              "Внешние запросы идут только на хосты из списка `fetch` плагина; сессия пользователя никогда не прикладывается.",
              "`rest` и `emit_send` действуют от имени пользователя: укажите это в описании, если из-за них аккаунт могут пометить.",
            ] },
          ],
        },
        {
          id: "publishing",
          title: "Публикация",
          blocks: [
            { ul: [
              "Разложите пакет как показано выше, заполните `plugin.toml` и версионируйте по SemVer. Заморозка v1 означает только добавляющие изменения.",
              "Описывайте настройки через `[[setting]]` (виды: bool, number, text, choice, list), чтобы вкладка настроек могла их нарисовать; подписи пунктов меню и настроек кладите в `i18n/<lang>.ftl`.",
              "Пользователи ставят командой `lunacord-phoenix install <id>` (каталог) или `lunacord-phoenix install <https://...zip>`; `lunacord-phoenix catalog` показывает доступное, `lunacord-phoenix update` обновляет.",
              "Каталог сообщества: `catalog/plugins.json` в репозитории. При проверке смотрят на запрошенные права.",
              "Лицензия: ваш плагин может быть под любой лицензией; SDK, `wit/` и шаблоны под MIT.",
            ] },
          ],
        },
        {
          id: "porting",
          title: "Порт плагина Vencord",
          blocks: [
            { p: "Чтобы встроить плагин в сам Lunacord Phoenix как нативный на Rust (`crates/lunacord-plugins/`), следуйте [PORTING_PLUGINS.md](" + DOCS + "/PORTING_PLUGINS.md). Оба проекта под GPL-3.0-or-later, поэтому код Vencord можно адаптировать с указанием авторства. Каждый плагин сопоставлен в [PLUGINS.md](" + DOCS + "/PLUGINS.md): название, слой (сеть, UI, тема), целевая версия и статус." },
          ],
        },
        {
          id: "build",
          title: "Сборка из исходников",
          blocks: [
            { code: "cd Lunacord-Phoenix\ncargo run                       # Rust 1.88+\nbash scripts/check.sh           # все проверки\n# Windows: powershell -File scripts/check.ps1" },
            { p: "Сайт это проект Astro в `site/`: там `npm ci`, `npm test`, `npm run build`." },
          ],
        },
        {
          id: "contributing",
          title: "Вклад и управление проектом",
          blocks: [
            { ul: [
              "Работайте через ветки и pull request'ы: [CONTRIBUTING.md](" + REPO + "/blob/main/CONTRIBUTING.md). Плагины, тесты, фикстуры, документация и исследования открыты для всех.",
              "Каждый pull request назначается на LunaFromTsb и проходит его проверку. Изменения в CA, TLS, хранилищах доверия, прокси и загрузчике всегда требуют проверки владельца.",
              "Спорные технические вопросы решает руководитель проекта и записывает как решение в [DECISIONS.md](" + DOCS + "/DECISIONS.md).",
              "Ошибки и идеи: [Issues](" + REPO + "/issues). Уязвимости и утечки: только приватно.",
              "Правила для людей и ИИ-агентов: [AGENTS.md](" + DOCS + "/AGENTS.md).",
            ] },
          ],
        },
        {
          id: "releases",
          title: "Как выходят релизы",
          blocks: [
            { ol: [
              "Владелец повышает `[workspace.package] version` в `Cargo.toml` и добавляет раздел `## [<версия>]` в `docs/CHANGELOG.md`; он становится описанием релиза.",
              "Владелец пушит тег `v<версия>`. Тег с `-` (например, `v0.5.0-rc.1`) считается пре-релизом. Участники теги `v*` не пушат.",
              "CI собирает CLI, загрузчик и установщик Windows, пишет `SHA256SUMS` и оставляет **черновик** релиза.",
              "Владелец запускает `scripts/sign-release.ps1 -Tag v<версия>`: он проверяет каждый файл, подписывает `SHA256SUMS` офлайн-ключом minisign, загружает `SHA256SUMS.minisig` и публикует.",
              "При публикации релиза в Discord сообщества уходит короткое обновление: что изменилось и ссылка на скачивание.",
              "Установленные копии скачивают подписанный релиз в течение суток и ставят его при следующем запуске через Lunacord Phoenix или его ярлык (фоновый прокси тоже ставит его, когда Discord закрыт).",
            ] },
          ],
        },
        {
          id: "glossary",
          title: "Глоссарий",
          blocks: [
            {
              table: {
                head: ["Термин", "Значение"],
                rows: [
                  ["Phoenix", "Новый нативный клиент Discord для компьютера (Rust, GPUI)"],
                  ["Electron-клиент", "Нынешние Discord Stable, PTB и Canary"],
                  ["CA", "Центр сертификации: здесь собственный, локальный Lunacord Phoenix, ограниченный доменами Discord"],
                  ["Прокси", "Локальная программа между вашим клиентом и Discord"],
                  ["Загрузчик", "Часть UI-слоя внутри процесса: `version.dll` в Windows"],
                  ["Транспорт", "Способ, которым Lunacord Phoenix достаёт трафик: через прокси или внутри процесса"],
                  ["Сигнатура", "Байтовый шаблон, находящий функцию в конкретной сборке Phoenix (таблицы `signatures/`; сборкам 2.0.x они не нужны)"],
                  ["Локатор", "Код, который находит функцию в сборке Phoenix по коду самого клиента (структурно), без таблицы для каждой сборки"],
                  ["Только обход (gate-only)", "Phoenix, запущенный без плагинов и хуков, на сборке, которую Lunacord Phoenix пока не поддерживает"],
                  ["Gateway", "Постоянное WebSocket-соединение Discord"],
                  ["REST", "HTTP API Discord"],
                  ["Вердикт", "Ответ плагина на событие: Pass, Changed, Drop, Reply"],
                  ["Право (right)", "Разрешение, которое WASM-плагин объявляет в `plugin.toml`"],
                  ["WIT / WASM", "Язык интерфейсов и бинарный формат сторонних плагинов"],
                  ["Фаза 2", "План от Phoenix Canary до v1.0: транспорт внутри процесса, темы, вкладка настроек, полный паритет с Vencord"],
                ],
              },
            },
          ],
        },
      ],
    },
  ],
};
