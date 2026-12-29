# Nudge

A Windows focus timer with a cat or dog that sits on your desktop. When a site or app on your blocklist opens during a session, it reaches across the screen and closes it. Your data stays on your computer.

## Run it

You need Node 20+, Rust (MSVC toolchain), the Visual Studio C++ Build Tools and WebView2 (built into Windows 11).

```
npm install
npm run app        # development, with its own database
npm run package    # installer, in src-tauri/target/release/bundle/nsis (needs the signing key, below)
cd src-tauri && cargo test
```

The installer is per user and needs no administrator rights. It is not code-signed, so SmartScreen will warn until you add a certificate under `bundle.windows` in `src-tauri/tauri.conf.json`.

## Browser extension

Works in Chrome, Edge and other Chromium browsers.

1. In Nudge, open Settings, Blocking and click **Extension folder**.
2. Open `chrome://extensions` or `edge://extensions`, turn on developer mode, choose **Load unpacked** and pick that folder.
3. Click **Copy pairing code** in Nudge, then click the Nudge icon in the browser and paste it.

## Releases and updates

Nudge looks for a newer GitHub release once a day, downloads it, and installs it when you click **Restart to update**. Updates must be signed with the private key that matches `pubkey` in `src-tauri/tauri.conf.json`. Keep that key safe and never commit it: without it, installed copies can't be updated.

Building locally: `export TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/nudge.key)" TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""` before `npm run package`.

Once, give GitHub Actions the key: `gh secret set TAURI_SIGNING_PRIVATE_KEY --repo Rohit-1123/Nudge < ~/.tauri/nudge.key`

For each release, raise `version` in `src-tauri/tauri.conf.json`, commit, then push a matching tag such as `v0.2.0`. The workflow in `.github/workflows/release.yml` does the rest.

## How it fits together

Rust makes every decision; the windows only draw.

| Where | What |
| --- | --- |
| `src-tauri/src/timer.rs` | Timer state machine. Sleep pauses it, a crash recovers it. |
| `src-tauri/src/focus.rs` | Shared state, the clock thread and the session lifecycle |
| `src-tauri/src/rules.rs` | Matching sites and programs; allow rules win |
| `src-tauri/src/blocker.rs` | One distraction from detection to record, including the paw |
| `src-tauri/src/bridge.rs` | WebSocket for the extension on `127.0.0.1:47821` |
| `src-tauri/src/win.rs` | Win32: foreground hook, window frame, polite close |
| `src-tauri/src/rewards.rs` | XP, levels, streaks, achievements |
| `src-tauri/src/shell.rs` | Windows, tray, menus, notifications |
| `src-tauri/src/update.rs` | Signed updates from GitHub Releases |
| `src-tauri/src/db.rs`, `migrations/` | SQLite schema, migrations and reports |
| `src/windows`, `src/pages` | The dashboard, companion and paw windows, and the seven pages |
| `src/characters` | The characters |
| `extension/` | The Manifest V3 extension |

**Safety.** Apps get the same request as clicking the X, so they can still ask to save; nothing is terminated. Browsers and Windows' own programs can't be added as blocked apps. If the paw animation fails, a timer finishes the close.

**Privacy.** The extension compares addresses inside the browser and sends one only when it matches a rule during a session. The database keeps the rule that matched, not the address. The bridge accepts only extension origins with the pairing code.

## Add a character, or use Rive or Lottie

A character is a React component that shows a `mood` inside a 200 × 200 box. Add an entry to `src/characters/index.ts` and its coats to `src/tokens.css`. To use Rive or Lottie, install the player and make that entry's `View` a component that passes `mood` to it.
