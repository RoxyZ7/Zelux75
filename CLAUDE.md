# Working notes for Zelux75

The app was called AULA Studio until 2026-10-21, then Lumen75, and is now **Zelux75** (`origin: https://github.com/RoxyZ7/Zelux75.git`).

README.md covers features, layout and building. This file covers current implementation status and engineering notes.

## Status

- **2.4G Dongle (`3554:FA09`, Windows 11):** Verified on hardware: lighting, per-key, keys, macros, device settings, backup/restore, audio lighting, animations, tray, autostart, presets.
- **Wired USB (`258A:010C`, 520-byte feature report `0x06`):** All F75 features verified on hardware (`8e565d0`):
  - Read/write lighting block (`0x84` / `0x04`), per-key colours (`0x86` / `0x06`), keymap layers (`0x83` / `0x03`), macros (`0x85` / `0x05`), palettes (`0x8A` / `0x0A`), and live 60 FPS frame stream (`0x08`).
  - `Save for boot` writes static lighting frames (`setCustom`) into keyboard Flash so it lights immediately on power-on before Windows boots.
- **Bluetooth (`3554:FA07` LE / `3554:FA08` classic):** Detection and reads verified on hardware (Windows 10). Code audit complete (`win.rs`, `device.rs`, `protocol.rs`, Flash-write guard in `app.rs`); writes/streams over live BT radio remain hardware-unverified in the current environment until paired (`AULA-F75 5.0 KB` not paired on this test PC).
  - Live frames over BT use `LIVE_GAP_MS_BT = 10` ms (`protocol.rs`).
  - Frontend caches last read snapshot in `localStorage` (`zelux75.board`) and reads only missing page parts via `read_parts`.
  - App Profiles keymap switching includes a Flash-write guard (`last_applied_keymap`) to avoid redundant EEPROM writes, and displays a USB/2.4G recommendation badge in the UI.
- **Auto-update:** GitHub Releases updater (`tauri-plugin-updater` + `tauri-plugin-process`, `latest.json`, toggleable in `Device → App`).
- **Studio (`src/pages/studio.tsx`, `src-tauri/src/studio.rs`):** Layered `.klx` compositions (normal/add/screen/multiply/max, per-layer masks, frame-folder import, `.klx` load/export, and `Save for boot` using rendered Frame 1).
- **Scripts (`src/pages/scripts.tsx`, `src-tauri/src/rhai_host.rs`):** Sandboxed `.rhai` effects rendered via `render(t, x, y, row, key)`.
- **App Profiles (`src/pages/app-profiles.tsx`, `src-tauri/src/app.rs`):** Foreground-window watcher switching per-key presets, animations, built-in effects, Studio `.klx` compositions, and keymap/macro presets with priority ordering (`Move up`/`Move down`), `list_running_processes` picker dialog, live active banner, and restore/keep fallback.
- **Preset Import & Export (`.zeluxpreset`):** Category-selective bundle export/import (`Lighting & colours`, `Keys & macros`, `Studio (.klx)`) with conflict inspection dialog (`Keep existing` vs `Replace existing`).
- **Games (`src/pages/games.tsx`, `league.rs`, `gamelight.rs`, `match_watch.rs`, `valve_gsi.rs`):**
  - **League of Legends:** Riot Live Client Data API (`https://127.0.0.1:2999`, root-pinned `certs/riotgames.pem`).
  - **Counter-Strike 2 & Dota 2:** Official local Valve Game State Integration HTTP listener (`127.0.0.1:3001` / `3002`, VAC-safe, zero memory reads) with Steam `libraryfolders.vdf` auto-detection and `.cfg` installer.
- **AULA S75 Pro (`src-tauri/src/s75/`, `src/pages/s75-*.tsx`):** Supported via USB `0C45:800A` and dongle `05AC:024F` when no F75 is present.

## Protocol & Bluetooth notes

- Wireless (2.4G / BT) packet layout and commands are documented in `src-tauri/src/protocol.rs` (`aula-f75-hub` MIT).
- Over Bluetooth LE, `read()` uses phase-shifting requests (`retries = 60`, `max_stall = 25`), `write()` uses `retries = 8`, and `win::bluetooth_battery()` reads `DEVPKEY_Bluetooth_Battery` before falling back to vendor `0x4A`.
- On Windows, `WinChannel::recv` safely tolerates `ERROR_OPERATION_ABORTED` from worker thread exit without treating it as a disconnect.

## How to work here

- Run `cargo test` and `cargo clippy --all-targets` in `src-tauri`, plus `npx tsc --noEmit` and `npm run build` in the repo root before committing.
- Installers: `npx tauri build` builds NSIS/MSI bundles into `src-tauri/target/release/bundle/{nsis,msi}`. Quit the running app from the tray before reinstalling.
- Close the official AULA app (`OemDrv.exe`) first: it shares the same HID channel.
- Never commit AULA's proprietary binaries or assets (`OemDrv.exe`, firmware, official images). Credit external open-source protocol/license notices in `THIRD_PARTY_NOTICES.md`.
- The UI uses shadcn/ui (`radix-nova` preset, forced dark theme) and localized EN/TH strings via `tx()` / `tr()` in `src/lib/locale.ts`.
