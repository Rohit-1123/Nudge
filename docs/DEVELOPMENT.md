# Working on Nudge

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

The installed app writes its pairing code to `extension/pairing.json` beside the extension, so loading that folder pairs it. Development builds don't write that file: load the repository's `extension` folder and paste the code from Settings, Blocking. To run a debug build beside an installed Nudge, set `NUDGE_PORT` and override `identifier` with `--config`. Set `NUDGE_FAST` to turn the pause reminder and "Still there?" minutes into seconds.

## Releases and updates

Nudge looks for a newer GitHub release once a day, downloads it, and installs it when you click **Restart to update**. Updates must be signed with the private key that matches `pubkey` in `src-tauri/tauri.conf.json`. Keep that key safe and never commit it: without it, installed copies can't be updated.

Building locally: `export TAURI_SIGNING_PRIVATE_KEY="$(cat ~/.tauri/nudge.key)" TAURI_SIGNING_PRIVATE_KEY_PASSWORD=""` before `npm run package`.

Once, give GitHub Actions the key: `gh secret set TAURI_SIGNING_PRIVATE_KEY --repo Rohit-1123/Nudge < ~/.tauri/nudge.key`

For each release, raise `version` in `src-tauri/tauri.conf.json` and `extension/manifest.json`, commit, then push a matching tag such as `v0.2.0`. The workflow in `.github/workflows/release.yml` does the rest.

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

**Safety.** Apps get the same request as clicking the X, so they can still ask to save; nothing is terminated. Browsers the extension supports and Windows' own programs can't be added as blocked apps. If the paw animation fails, a timer finishes the close.

**Errors.** Use `log!`, not `eprintln!`. It also writes to `nudge.log` beside the database.

**Strict mode.** Anything that ends or weakens blocking goes through `focus::loosen`, which waits 10 seconds in a strict session.

**Privacy.** The extension compares addresses inside the browser and sends one only when it matches a rule during a session. The database keeps the rule that matched, not the address. The bridge accepts only extension origins with the pairing code.

## Add a character, or use Rive or Lottie

A character is a React component that shows a `mood` inside a 200 × 200 box. Add an entry to `src/characters/index.ts` and its coats to `src/tokens.css`. To use Rive or Lottie, install the player and make that entry's `View` a component that passes `mood` to it.
