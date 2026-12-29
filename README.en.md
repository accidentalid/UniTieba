<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" height="96" alt="UniTieba logo" />

# UniTieba

[简体中文](./README.md) · **English**

An unofficial desktop client for Baidu Tieba, a Chinese forum platform. Follow several threads in tabs or keep a forum open beside the thread you're reading.

![Windows](<https://img.shields.io/badge/Windows-10%2F11%20(x64)-0078D4?style=flat-square>)
![macOS and Linux Beta](https://img.shields.io/badge/macOS%20%26%20Linux-Beta-805AD5?style=flat-square)
![Tech](https://img.shields.io/badge/Built%20With-Tauri%202%20%2B%20Vue%203%20%2B%20Rust-F74C00?style=flat-square)
![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=flat-square)
[![Release](https://img.shields.io/github/v/release/accidentalid/UniTieba?style=flat-square)](https://github.com/accidentalid/UniTieba/releases/latest)

[Latest stable release](https://github.com/accidentalid/UniTieba/releases/latest) · [All releases and previews](https://github.com/accidentalid/UniTieba/releases) · [Installation](#installation) · [Keyboard shortcuts](#keyboard-shortcuts)

</div>

> [!NOTE]
> [UniTieba v1.1.1](https://github.com/accidentalid/UniTieba/releases/tag/v1.1.1) brings the **English interface** and the **Windows mini window** to the stable channel. UniTieba opens in English unless your preferred system language is Chinese.

## Installation

Open [Releases](https://github.com/accidentalid/UniTieba/releases), choose a version and expand **Assets**. Close UniTieba before upgrading.

| Platform               | Download                               | How to install                                                                                                                          |
| ---------------------- | -------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------- |
| Windows 10 or 11 (x64) | `*_x64-setup.exe` or `*_x64_en-US.msi` | Run the setup wizard (recommended) or use Windows Installer.                                                                            |
| macOS (Apple silicon)  | `*_aarch64.dmg`                        | Open the disk image and drag UniTieba to Applications.                                                                                  |
| macOS (Intel)          | `*_x64.dmg`                            | Open the disk image and drag UniTieba to Applications.                                                                                  |
| Linux (x86-64)         | `*_amd64.AppImage` or `*_amd64.deb`    | Allow the AppImage to run as a program in its file properties, then open it. On Debian or Ubuntu, you can also install the DEB package. |

**Windows** requires the Microsoft Edge WebView2 Runtime. If the app reports that it's missing, install the [Evergreen Bootstrapper](https://developer.microsoft.com/en-us/microsoft-edge/webview2/).

**macOS and Linux support is in beta.** On Linux, saving your sign-in requires a desktop Secret Service provider. On macOS, the builds use an ad hoc signature and have not been notarized by Apple. If macOS can't verify the developer, check the download source and integrity before following [Apple's instructions](https://support.apple.com/en-us/102445). Stop if macOS reports malware.

### First launch

- **Language.** UniTieba follows your preferred system language at startup. Simplified and Traditional Chinese locales use the Chinese interface. All other locales, including unknown locales and Linux sessions with `LC_ALL=C` or `LC_ALL=C.UTF-8`, use English. Posts, replies and usernames stay in their original language.
- **Browse as a guest.** Review the third-party client notice, then select **Continue as guest** in the sign-in window to browse **Trending**. UniTieba remembers your acceptance across upgrades if you keep the local app data.
- **Clipboard links.** By default, opening search reads the clipboard once and checks for Tieba links locally. To preview a thread, UniTieba sends its ID and any page number or reply ID to Tieba. It keeps the raw clipboard text out of search history. You can disable detection at first launch or under **Settings → Browsing & interaction** and paste links manually.

### Updates

Choose **Settings → About → Update channel**. New installations default to **Stable**. Both channels offer stable releases, and **Preview** also includes betas and other prereleases. Upgrades preserve your choice.

UniTieba checks GitHub at startup by default. Select **Update now** in the sidebar to read the release notes and choose a download. You decide when to download and install it. Dismiss the notification to skip it for this session, or choose **Turn off** to disable startup checks. You can still check manually or turn checks back on under **Settings → About**.

## Features

### Tabs and split view

Threads open in new tabs by default. Under **Settings → Browsing & interaction → Open threads in**, choose **Current tab**, **New tab** or **Split view**. Split view keeps the list in one pane and reuses the other for each thread you select. You can open up to 20 thread tabs across both panes. Home and Settings tabs don't count toward the limit.

Choose a light, dark or system theme, a layered or flat layout, and an accent color. In **Settings → Appearance**, preview the reading background, font size, line spacing and text width.

### Mini window on Windows

Select **Open in mini window** in the title bar on Home, in a forum or in a thread. You can also right-click a thread to open it there. The mini window supports tabs, resizing and always-on-top mode. Images start collapsed, while Tieba emoticons appear inline.

- **Dock to an edge.** Turn off always-on-top mode and drag the window to the left or right edge of the screen. Move the pointer away to collapse it to a handle. Hover over the handle to resume reading.
- **Stealth mode** hides the contents when the pointer leaves the window and reveals them when it returns.
- **Quick replies.** Enable **Settings → Labs → Posting and replies** to send text and emoticons. Drafts sync with the main window, where you also sign in and complete verification.

### Find and read threads

- **Discover forums.** Browse trending categories, topics and rankings. Sign in for **For You** and **Following**. Switch **My forums** between a grid and a list.
- **Search or open a link.** Press `Ctrl + K` to find forums, threads and people, or paste a Tieba link. If a link includes both a page number and a reply ID, the reply takes priority. If it was deleted, you can start from the top.
- **Pick up where you left off.** Open **Reading** to see local history and resume a thread, even as a guest. Sign in to access **Favorites**. **Profile** lets you filter your loaded threads, replies and followed forums.
- **Navigate replies.** Show only the original author's posts, reverse the order or jump to a reply from the side panel. Open **Messages** to see replies, mentions and likes. Selecting a message opens the thread and highlights the relevant reply.
- **Find and copy text.** Press `Ctrl + F` to search the title and loaded replies. **Copy post text** copies the original post as plain text. Right-click a reply and choose **Copy as Markdown** to include its author, reply number and a link to the thread.
- **View media.** Play videos inline or open images in the viewer. Tall images open at the top and fit the window width. Scroll to read them or hold `Ctrl` while scrolling to zoom. Double-click to switch between actual size and fit. Switch from **This reply** to **All loaded images** to browse across replies. Right-click to copy or save the original.
- **Filter the feed.** UniTieba filters marked ads, promotional cards and live streams from Home. You can block keywords locally, hide images or preview them on hover.

### Accounts, local data and Labs

- **Sign in** with a QR code, the built-in browser or a BDUSS import. The Rust backend handles Tieba API requests and stores credentials in Windows Credential Manager, macOS Keychain or Linux Secret Service.
- **Private browsing** pauses updates to local history, recently visited forums and search terms. Guests and each account have separate records. Manage them under **Settings → Storage & history**.
- **Posting and replies** is off by default. Turn it on under **Settings → Labs** to start threads, post replies and join nested discussions. You can add emoticons, paste or drag in images, and complete verification when prompted. UniTieba corrects JPEG orientation and removes EXIF data. Some PNG and GIF files pass through unchanged and may retain metadata.
- **Reply drafts** store text only, with up to 30 drafts organized by account and reply target. Sending a reply clears its draft. Private drafts last only for the current account session. Clear drafts under **Settings → Storage & history**.
- **Read-only MCP service** is an optional local service for AI clients. After signing in, open **Settings → Labs → Read-only MCP service** for a Claude Code command, Codex configuration or generic JSON. The service can search threads and read replies and nested comments. It starts disabled and runs only for the current session when enabled.
- **Diagnostics.** Under **Settings → Logs & diagnostics**, change the local log folder or export a redacted `.zip` containing logs and error reports.

## Keyboard shortcuts

| Shortcut or gesture                 | Action                                                                   |
| ----------------------------------- | ------------------------------------------------------------------------ |
| `Ctrl + T` / `Ctrl + W`             | Open a tab / close the current tab                                       |
| `Ctrl + R`                          | Refresh the current pane                                                 |
| `Ctrl + \`                          | Toggle split view. Double-click the divider to reset the split to 50/50. |
| `Ctrl + 1 … 8` / `Ctrl + 9`         | Select tab 1 through 8 / the last tab in the current pane                |
| `Ctrl + Tab` / `Ctrl + Shift + Tab` | Select the next / previous tab in the current pane                       |
| `Alt + ←` / `Alt + →`               | Go back / forward in the current pane                                    |
| `Ctrl + K`                          | Open search                                                              |
| `Ctrl + F`                          | Find text in the thread title and loaded replies                         |
| `Enter` / `Shift + Enter`           | Find the next / previous match                                           |
| `←` / `→` / `R`                     | Show the previous image / next image / rotate the image                  |
| `Ctrl + B`                          | Toggle the sidebar                                                       |
| `Shift + click` or middle-click     | Open a thread in the other pane                                          |
| `Ctrl + click`                      | Open a thread in a new tab                                               |
| `Ctrl + Enter`                      | Send a reply or publish a thread with posting enabled in Labs            |
| `?` / `Esc`                         | Show shortcuts / dismiss the current overlay                             |

In the main window on macOS, you can also use `⌘` in place of `Ctrl` to open and close tabs, refresh, toggle split view and open search.

## Development

UniTieba uses **Tauri 2 and Rust** for the desktop app and **Vue 3 and TypeScript** for the Fluent Design 2 interface.

### Prerequisites

- Node.js 22.13.0 or later, pnpm 10.x and Rust 1.92 or later (2024 edition).
- Follow the [Tauri setup guide](https://v2.tauri.app/start/prerequisites/) for your platform. You'll need MSVC on Windows, Xcode Command Line Tools on macOS or development packages including WebKitGTK 4.1 on Linux.
- The build compiles Tieba protocol definitions with `protox` and `prost-build`. You can skip installing `protoc`.

### Run and build

From the repository root, install dependencies and start the desktop app with hot reload.

```bash
pnpm install
pnpm tauri dev
```

To build installers, run the command for your operating system.

```bash
pnpm tauri build --bundles nsis,msi     # Windows
pnpm tauri build --bundles dmg          # macOS
pnpm tauri build --bundles deb,appimage # Linux
```

### Checks and tests

```bash
pnpm format:check
pnpm lint
pnpm typecheck
pnpm test
pnpm build

cd src-tauri
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

> [!IMPORTANT]
> If a debug build or a probe in `src-tauri/examples/` needs an authenticated session, point `UNITIEBA_BDUSS_FILE` to a read-only file outside the repository. Only debug builds use this variable. Keep personal credentials out of source files, logs and Git history.

### Releases

Pushing a version tag triggers the [Release workflow](.github/workflows/release.yml). It runs checks, builds packages for Windows, macOS and Linux, then publishes all six installers together. For a trial build, select the manual workflow's `build_only` option to download artifacts without creating a tag or release.

Commit release notes in `.github/release-notes/<tag>.md` with the change. If the file is missing, the workflow lists commit titles since the previous tag. Tags with prerelease suffixes and `v0.x` tags default to prereleases. To publish a stable `v0.x` build manually, clear the `prerelease` option.

### Repository layout

```text
UniTieba/
├── .github/workflows/       # CI and release workflows
├── scripts/                 # Icon generation and screenshot checks
├── src/
│   ├── components/          # Shell, thread cards, media, replies and dialogs
│   ├── composables/         # Pagination, posting, image uploads and confirmation
│   ├── lib/i18n.ts          # UI language and bilingual strings
│   ├── mini/                # Windows mini window
│   ├── stores/              # Workspace, account, library and settings
│   └── views/               # Feeds, forums, threads, search and profiles
├── src-tauri/
│   ├── proto/               # Tieba protocol definitions
│   ├── src/api/             # Tieba API implementation
│   ├── src/commands/        # Tauri commands and typed IPC
│   ├── src/diagnostics.rs   # Log rotation, redaction and diagnostic exports
│   ├── src/locale.rs        # Startup language for native windows and the WebView
│   ├── src/mcp/             # Local read-only MCP service
│   ├── src/net.rs           # URL validation
│   └── src/store.rs         # System credential storage
└── tests/                   # Frontend tests
```

## Acknowledgments

Thanks to the following projects for their work on the Tieba protocol, interface design and icons.

- [lumina37/aiotieba](https://github.com/lumina37/aiotieba)
- [HuanCheng65/Oolong](https://github.com/HuanCheng65/Oolong)
- [Vkango/NeoTieba](https://github.com/Vkango/NeoTieba)
- [clb-128258/TiebaDesktop](https://github.com/clb-128258/TiebaDesktop)
- [Microsoft Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons)

## License and disclaimer

UniTieba is licensed under [GPL-3.0-only](./LICENSE).

UniTieba is an independent project with no affiliation with Baidu or Baidu Tieba. The project is intended for personal learning and technical discussion. The authors prohibit commercial use and automated activity that artificially inflates engagement. Use the client at your own risk.
