# Zelux75 Integration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Turn the existing Zelux75 repository into a Thai and English desktop app based on Lumen75, with safe extensible lighting tools, a polished README, and an updated GitHub main branch.

**Architecture:** Preserve this repository's Git history and adopt Lumen75's Tauri 2/Rust/React implementation. Extend the existing animation stream through a single frame pipeline; keep feature modules isolated and ensure only the existing device transport owns HID. Use local font packages so Thai Noto Sans Thai and English Google Sans Flex work offline.

**Tech Stack:** Tauri 2, Rust 2024, React 19, TypeScript, Tailwind CSS 4.

**Spec:** User-provided `zelux75_lumen75_keylux.md` (development guide and four-phase roadmap).

## Global Constraints

- Support AULA F75 and preserve Lumen75 S75 Pro behavior.
- Route all streamed frame sources through one transport owner; never open parallel HID sessions.
- Do not implement firmware flashing or command sweeps.
- Display Thai with Noto Sans Thai and English with Google Sans Flex, bundled locally.
- Preserve upstream notices and add Lumen75 and Keylux attribution.
- Do not run tests unless the user asks.

## Review Focus

- Missing or malformed composition frames must not panic or index beyond 80 keys.
- Imported images with zero dimensions or malformed data must return errors.
- Unknown scripts and invalid profile paths must be rejected safely.
- Profile changes and layered sources must not start a second HID writer.
- Keyboard diagnostics and persistent per-key writes must not send unverified command sweeps.

---

### Task 1: Bring in the Lumen75 application base

**Files:** app source tree, package manifests, LICENSE, notices.

- [ ] Copy the Lumen75 project files while preserving Zelux75's `.git` directory.
- [ ] Rebrand package, Rust crate, Tauri identifier, app settings keys, icons, and visible UI.
- [ ] Keep upstream copyright and document the new Lumen75/Keylux attribution.

### Task 2: Localized typography and README

**Files:** `src/index.css`, `src/main.tsx`, `src/App.tsx`, `README.md`.

- [ ] Bundle Noto Sans Thai and Google Sans Flex; apply Thai/English locale-aware font stacks.
- [ ] Translate the primary navigation and onboarding copy into Thai, retaining English labels where useful.
- [ ] Replace the inherited README with a branded, bilingual guide and accurate feature status.

### Task 3: Frame and color foundations

**Files:** `src-tauri/src/led_map.rs`, `src-tauri/src/calibration.rs`, `src-tauri/src/anim.rs`, `src-tauri/src/lib.rs`.

- [ ] Add a normalized 80-key frame representation and per-connection frame limits.
- [ ] Add persisted device calibration and route streamed frames through one calibrated send path.
- [ ] Retain existing idle/key-hold guards and the single keyboard handle.

### Task 4: Studio and compositions

**Files:** `src-tauri/src/studio/*`, `src-tauri/src/lib.rs`, `src/pages/studio.tsx`, `src/components/*`.

- [ ] Import GIF and static image/frame folders into normalized keyboard keyframes.
- [ ] Add safe `.klx` serialization and static/keyframe composition layers with masks.
- [ ] Add a Studio page for layer editing, masks, preview, timeline and playback.

### Task 5: Script effects and app profiles

**Files:** `src-tauri/src/rhai_host.rs`, `src-tauri/src/app_profiles.rs`, `src-tauri/src/lib.rs`, `src/pages/scripts.tsx`, `src/pages/app-profiles.tsx`.

- [ ] Add bounded Rhai script metadata/rendering and a scripts directory.
- [ ] Add Windows foreground-app profile matching and persisted rules.
- [ ] Add pages to list effects, edit controls and configure per-app lighting.

### Task 6: Calibration UI, diagnostics, and release docs

**Files:** `src/pages/device.tsx`, `src/App.tsx`, `src-tauri/src/device.rs`, `README.md`, `THIRD_PARTY_NOTICES.md`.

- [ ] Add RGB calibration controls, reset and white preview.
- [ ] Add read-only HID diagnostics; leave persistent wired per-key writes disabled unless verified protocol support is present.
- [ ] Update README screenshots/status/build instructions and verify the final diff before pushing.
