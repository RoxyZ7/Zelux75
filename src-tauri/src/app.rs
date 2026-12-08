//! App-level things: saved settings, the tray icon, starting with Windows, and the
//! animations (which stream from the computer, so they live as long as the app does).

use crate::{anim, gamelight, match_watch, AppState};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

/// Passed by the autostart entry: start hidden in the tray.
pub const MINIMIZED_ARG: &str = "--minimized";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub color_calibration: crate::calibration::ColorCalibration,
    #[serde(default)]
    pub app_profiles: Vec<AppProfile>,
    pub animation: anim::Settings,
    /// Animation running when the app last closed: it starts again with the app.
    pub animation_on: bool,
    /// Pause animations after this many minutes without input (0 = never), so the keyboard
    /// can go to sleep.
    pub idle_pause_minutes: u32,
    /// Closing the window keeps the app running in the tray.
    pub close_to_tray: bool,
    #[serde(default = "default_auto_update")]
    pub auto_update: bool,
    /// Your saved animations, by name.
    pub anim_presets: Vec<AnimPreset>,
    /// Your saved per-key colour layouts, by name.
    pub perkey_presets: Vec<PerkeyPreset>,
    /// Your saved audio lighting settings, by name.
    pub audio_presets: Vec<AudioPreset>,
    /// Which connection to look for: auto, cable, dongle or bluetooth.
    pub connection: crate::device::Connection,
    /// League lighting: watch for matches and light them.
    pub league_on: bool,
    /// What League lighting shows (the current setup).
    pub league_setup: gamelight::Setup,
    /// Your saved League setups, by name.
    pub league_presets: Vec<LeaguePreset>,
    /// Discord lighting: connect to the Discord app and light its events.
    pub discord_on: bool,
    /// Your Discord application and its sign-in.
    pub discord_auth: crate::discord::Auth,
    /// What Discord lighting shows.
    pub discord_setup: crate::discord::Setup,
    /// What the app last set on an S75 Pro (it can't be read back from the keyboard).
    #[cfg(windows)]
    pub s75: crate::s75::app::Saved,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaguePreset {
    pub name: String,
    pub setup: gamelight::Setup,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppProfile { pub process: String, pub composition: String, pub enabled: bool }

/// What League lighting replaced when a match started.
pub enum Resume {
    Animation,
    Audio(crate::audio::Settings),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioPreset {
    pub name: String,
    /// Mode, gain, smoothness and colours (the device isn't part of a preset).
    pub settings: crate::audio::Settings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimPreset {
    pub name: String,
    pub settings: anim::Settings,
    #[serde(default)]
    pub swatch: Vec<crate::protocol::Rgb>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerkeyPreset {
    pub name: String,
    /// 126 colours by matrix index.
    pub colors: Vec<crate::protocol::Rgb>,
}

fn default_auto_update() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        AppConfig {
            color_calibration: crate::calibration::ColorCalibration::default(),
            app_profiles: Vec::new(),
            animation: anim::Settings::default(),
            animation_on: false,
            idle_pause_minutes: 5,
            close_to_tray: true,
            auto_update: true,
            anim_presets: Vec::new(),
            perkey_presets: Vec::new(),
            audio_presets: Vec::new(),
            connection: Default::default(),
            league_on: false,
            league_setup: gamelight::Setup::default(),
            league_presets: Vec::new(),
            discord_on: false,
            discord_auth: Default::default(),
            discord_setup: Default::default(),
            #[cfg(windows)]
            s75: Default::default(),
        }
    }
}

fn config_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("settings.json"))
}

/// The app was called AULA Studio (com.kingk.aulastudio) until 2026-10-21. On the first start
/// under the new name, bring its settings and presets over, and move Start with Windows.
fn migrate_from_old_name(app: &AppHandle) {
    let Some(path) = config_path(app) else { return };
    if path.exists() {
        return;
    }
    let old = path.parent().and_then(|d| d.parent()).map(|d| d.join("com.kingk.aulastudio").join("settings.json"));
    if let (Some(old), Some(dir)) = (old.filter(|o| o.exists()), path.parent()) {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::copy(old, &path);
    }
    if crate::win::remove_run_entry("AULA Studio") {
        let _ = app.autolaunch().enable();
    }
}

pub fn load_config(app: &AppHandle) -> AppConfig {
    let config: AppConfig = config_path(app)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    config.color_calibration.set_global();
    config
}

#[tauri::command]
pub fn calibration_get(app: AppHandle) -> crate::calibration::ColorCalibration {
    load_config(&app).color_calibration
}

#[tauri::command]
pub fn calibration_set(app: AppHandle, calibration: crate::calibration::ColorCalibration) -> crate::calibration::ColorCalibration {
    let value = crate::calibration::ColorCalibration { red: calibration.red.min(100), green: calibration.green.min(100), blue: calibration.blue.min(100) };
    value.set_global();
    with_config(&app, |config| config.color_calibration = value);
    value
}

fn composition_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let path = app.path().app_config_dir().map_err(|e| e.to_string())?.join("compositions");
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    Ok(path)
}

#[tauri::command]
pub fn studio_list(app: AppHandle) -> Result<Vec<String>, String> {
    let dir = composition_dir(&app)?;
    let mut names = std::fs::read_dir(dir).map_err(|e| e.to_string())?.filter_map(|e| e.ok())
        .filter_map(|e| (e.path().extension().is_some_and(|x| x == "klx")).then(|| e.file_name().to_string_lossy().trim_end_matches(".klx").to_string())).collect::<Vec<_>>();
    names.sort();
    Ok(names)
}

#[tauri::command]
pub fn studio_save(app: AppHandle, composition: crate::studio::Composition) -> Result<(), String> {
    let name = composition.name.trim();
    if name.is_empty() || name.len() > 80 || name.chars().any(|c| c == '/' || c == '\\' || c == ':') { return Err("Composition name must be 1–80 characters and cannot contain path characters".into()); }
    if composition.version != 1 { return Err("Unsupported composition version".into()); }
    composition.frames()?;
    let file = composition_dir(&app)?.join(format!("{name}.klx"));
    if std::fs::symlink_metadata(&file).is_ok_and(|m| m.file_type().is_symlink()) { return Err("Composition path cannot be a symbolic link".into()); }
    let data = serde_json::to_vec_pretty(&composition).map_err(|e| e.to_string())?;
    std::fs::write(file, data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn studio_play(app: AppHandle, name: String) -> Result<(), String> {
    if name.is_empty() || name.chars().any(|c| c == '/' || c == '\\' || c == ':') { return Err("Invalid composition name".into()); }
    let path = composition_dir(&app)?.join(format!("{name}.klx"));
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    if data.len() > 8 * 1024 * 1024 { return Err("Composition file exceeds 8 MiB".into()); }
    let json: serde_json::Value = serde_json::from_slice(&data).map_err(|e| format!("Invalid .klx composition: {e}"))?;
    let comp: crate::studio::Composition = match serde_json::from_value(json.clone()) { Ok(comp) => comp, Err(_) => crate::studio::import_keylux(json).map_err(|e| format!("Invalid or unsupported .klx composition: {e}"))? };
    let settings = crate::studio::settings(&comp)?;
    with_config(&app, |c| c.animation = settings);
    start_animation(&app);
    Ok(())
}

#[tauri::command]
pub fn studio_import_folder(path: String, name: String) -> Result<crate::studio::Composition, String> {
    let dir = PathBuf::from(path);
    if !dir.is_dir() { return Err("Choose a folder containing PNG, JPEG or WebP frames".into()); }
    let mut files = std::fs::read_dir(&dir).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg" | "webp")))
        .collect::<Vec<_>>();
    files.sort_by(|a,b| a.file_name().cmp(&b.file_name()));
    if files.is_empty() { return Err("No supported images found in this folder".into()); }
    if files.len() > 300 { return Err("Frame folders are limited to 300 images".into()); }
    let mut frames = Vec::with_capacity(files.len());
    for file in files {
        let clip = crate::imagelight::load(&file, crate::imagelight::Fit::Fill)?;
        let mut colors = vec![[0,0,0]; crate::studio::KEY_COUNT];
        for (index, color) in clip.at(0.0) { if (*index as usize) < colors.len() { colors[*index as usize] = *color; } }
        frames.push(anim::Frame { colors, hold_ms: 50, fade_ms: 0 });
    }
    let composition = crate::studio::Composition { version: 1, name, layers: vec![crate::studio::Layer { name: "Imported frames".into(), visible: true, opacity: 1.0, blend: Default::default(), mask: Vec::new(), content: crate::studio::LayerContent::Frames { frames } }] };
    composition.frames()?;
    Ok(composition)
}

#[tauri::command]
pub fn studio_import_klx(app: AppHandle, path: String) -> Result<crate::studio::Composition, String> {
    let file = PathBuf::from(path);
    let metadata = std::fs::symlink_metadata(&file).map_err(|e| e.to_string())?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() > 8 * 1024 * 1024 { return Err("Choose a regular .klx file up to 8 MiB".into()); }
    let bytes = std::fs::read(file).map_err(|e| e.to_string())?;
    let json: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let composition = match serde_json::from_value::<crate::studio::Composition>(json.clone()) { Ok(c) => c, Err(_) => crate::studio::import_keylux(json)? };
    composition.frames()?;
    studio_save(app, composition.clone())?;
    Ok(composition)
}

fn effects_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let path = app.path().app_config_dir().map_err(|e| e.to_string())?.join("effects");
    std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
    Ok(path)
}

#[tauri::command]
pub fn scripts_list(app: AppHandle) -> Result<Vec<String>, String> {
    let dir = effects_dir(&app)?;
    let mut names = std::fs::read_dir(dir).map_err(|e| e.to_string())?.filter_map(|e| e.ok())
        .filter_map(|e| (e.path().extension().is_some_and(|x| x == "rhai")).then(|| e.file_name().to_string_lossy().trim_end_matches(".rhai").to_string())).collect::<Vec<_>>();
    names.sort();
    Ok(names)
}

#[tauri::command]
pub fn script_save(app: AppHandle, name: String, source: String) -> Result<(), String> {
    if source.len() > 256 * 1024 { return Err("Script exceeds 256 KiB".into()); }
    let dir = effects_dir(&app)?;
    let _ = crate::rhai_host::compile_frames(&source, 0.1, 1)?;
    let safe = name.trim();
    if safe.is_empty() || safe.len() > 100 || !safe.chars().all(|c| c.is_ascii_alphanumeric() || "-_ ".contains(c)) { return Err("Invalid script name".into()); }
    let file = dir.join(format!("{safe}.rhai"));
    if std::fs::symlink_metadata(&file).is_ok_and(|m| m.file_type().is_symlink()) { return Err("Script path cannot be a symbolic link".into()); }
    std::fs::write(file, source).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn script_play(app: AppHandle, name: String) -> Result<(), String> {
    let dir = effects_dir(&app)?;
    let source = crate::rhai_host::read_script(&dir, &name)?;
    let frames = tauri::async_runtime::spawn_blocking(move || crate::rhai_host::compile_frames(&source, 5.0, 20))
        .await.map_err(|e| e.to_string())??;
    let settings = anim::Settings { kind: anim::Kind::Custom, frames, ..anim::Settings::default() };
    with_config(&app, |c| c.animation = settings);
    start_animation(&app);
    Ok(())
}

#[tauri::command]
pub fn app_profiles_get(app: AppHandle) -> Vec<AppProfile> { app.state::<AppState>().config.lock().unwrap().app_profiles.clone() }

#[tauri::command]
pub fn app_profiles_set(app: AppHandle, profiles: Vec<AppProfile>) -> Result<Vec<AppProfile>, String> {
    if profiles.len() > 64 { return Err("At most 64 app profiles are supported".into()); }
    for profile in &profiles {
        if profile.process.is_empty() || profile.process.len() > 260 || profile.process.chars().any(|c| c == '/' || c == '\\')
            || profile.composition.is_empty() || profile.composition.len() > 80 || profile.composition.chars().any(|c| c == '/' || c == '\\' || c == ':') {
            return Err("Invalid process or composition name".into());
        }
    }
    with_config(&app, |c| c.app_profiles = profiles.clone());
    Ok(profiles)
}

#[cfg(windows)]
fn foreground_process() -> Option<String> {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
        UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
    };
    unsafe {
        let window = GetForegroundWindow();
        if window.is_null() { return None; }
        let mut pid = 0u32;
        GetWindowThreadProcessId(window, &mut pid);
        if pid == 0 { return None; }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() { return None; }
        let mut buf = vec![0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 { return None; }
        Some(String::from_utf16_lossy(&buf[..len as usize]).rsplit(|c| c == '\\' || c == '/').next()?.to_string())
    }
}

#[cfg(windows)]
fn watch_app_profiles(app: AppHandle) {
    std::thread::spawn(move || {
        let mut active: Option<String> = None;
        let mut previous: Option<anim::Settings> = None;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(400));
            let process = foreground_process().unwrap_or_default();
            let matched = {
                let state = app.state::<AppState>();
                let config = state.config.lock().unwrap();
                config.app_profiles.iter().find(|p| p.enabled && p.process.eq_ignore_ascii_case(&process)).cloned()
            };
            let key = matched.as_ref().map(|p| p.process.to_ascii_lowercase());
            if key == active { continue; }
            active = key;
            let Some(profile) = matched else {
                if let Some(settings) = previous.take() {
                    with_config(&app, |c| c.animation = settings);
                    start_animation(&app);
                }
                continue;
            };
            let path = match composition_dir(&app) { Ok(dir) => dir.join(format!("{}.klx", profile.composition)), Err(_) => continue };
            let Ok(data) = std::fs::read(path) else { continue };
            if data.len() > 8 * 1024 * 1024 { continue; }
            let Ok(json) = serde_json::from_slice::<serde_json::Value>(&data) else { continue };
            let comp = match serde_json::from_value::<crate::studio::Composition>(json.clone()) { Ok(comp) => comp, Err(_) => match crate::studio::import_keylux(json) { Ok(comp) => comp, Err(_) => continue } };
            let Ok(settings) = crate::studio::settings(&comp) else { continue };
            if previous.is_none() { previous = Some(app.state::<AppState>().config.lock().unwrap().animation.clone()); }
            with_config(&app, |c| c.animation = settings);
            start_animation(&app);
        }
    });
}

fn save_config(app: &AppHandle, c: &AppConfig) {
    let Some(path) = config_path(app) else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Ok(s) = serde_json::to_string_pretty(c) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, s).is_ok() {
            let _ = std::fs::rename(tmp, path);
        }
    }
}

pub(crate) fn with_config<T>(app: &AppHandle, f: impl FnOnce(&mut AppConfig) -> T) -> T {
    let state = app.state::<AppState>();
    let mut c = state.config.lock().unwrap();
    let r = f(&mut c);
    save_config(app, &c);
    r
}

// ------------------------------------------------------------ animations

#[derive(Serialize, Clone)]
pub struct AnimState {
    running: bool,
    settings: anim::Settings,
}

fn anim_state(app: &AppHandle) -> AnimState {
    let state = app.state::<AppState>();
    let running = state.anim.lock().map(|a| a.is_some()).unwrap_or(false);
    let settings = state.config.lock().unwrap().animation.clone();
    AnimState { running, settings }
}

fn notify(app: &AppHandle) {
    let s = anim_state(app);
    if let Some(item) = app.state::<AppState>().tray_anim.lock().unwrap().as_ref() {
        let _ = item.set_checked(s.running);
    }
    let _ = app.emit("anim-state", s);
}

/// Start (or keep running with new settings) the animation; stops the audio lighting, since
/// only one thing can stream frames at a time.
pub fn start_animation(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Some(h) = state.audio.lock().unwrap().take() {
        h.stop();
        let _ = app.emit("audio-stopped", ());
    }
    let (settings, idle) = {
        let c = state.config.lock().unwrap();
        (c.animation.clone(), c.idle_pause_minutes * 60)
    };
    {
        let mut slot = state.anim.lock().unwrap();
        if let Some(h) = slot.as_ref() {
            *h.settings.lock().unwrap() = settings;
            h.idle_pause.store(idle, std::sync::atomic::Ordering::Relaxed);
        } else {
            let emitter = app.clone();
            *slot = Some(anim::run::start(state.kb.clone(), crate::open_keyboard, settings, idle, move |ev| {
                let _ = match ev {
                    anim::run::Event::Frame(f) => emitter.emit("anim-frame", f),
                    anim::run::Event::Error(e) => emitter.emit("anim-error", e),
                };
            }));
        }
    }
    with_config(app, |c| c.animation_on = true);
    notify(app);
}

pub fn stop_animation(app: &AppHandle, remember: bool) {
    let handle = app.state::<AppState>().anim.lock().unwrap().take();
    if let Some(h) = handle {
        h.stop();
    }
    if remember {
        with_config(app, |c| c.animation_on = false);
    }
    notify(app);
}

/// Stop any active computer-streamed lighting so hardware-stored lighting shows cleanly.
pub fn stop_live_streams(app: &AppHandle) {
    if app.state::<AppState>().anim.lock().unwrap().is_some() {
        stop_animation(app, true);
    }
    if let Some(h) = app.state::<AppState>().audio.lock().unwrap().take() {
        h.stop();
        let _ = app.emit("audio-stopped", ());
    }
    league_step_aside(app);
    notify_league(app);
}

#[tauri::command]
pub fn anim_get(app: AppHandle) -> AnimState {
    anim_state(&app)
}

#[tauri::command]
pub async fn anim_start(app: AppHandle, settings: anim::Settings) -> Result<AnimState, String> {
    if crate::win::vendor_app_running() {
        return Err("The official AULA app (OemDrv.exe) is running. Quit it first (also from the tray).".into());
    }
    with_config(&app, |c| c.animation = settings);
    league_step_aside(&app); // your choice wins over League lighting for the rest of a match
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || start_animation(&a)).await.map_err(|e| e.to_string())?;
    Ok(anim_state(&app))
}

#[derive(Serialize)]
pub struct ImageInfo {
    /// The app's own copy, which the animation and presets point to.
    path: String,
    name: String,
    frames: usize,
    seconds: f32,
    colors: Vec<crate::protocol::Rgb>,
}

/// Check that a picture plays, then keep a copy in the app's folder, so moving or deleting
/// the original doesn't break the animation or a preset. Copies are named by content, so
/// choosing the same picture twice keeps one copy.
#[tauri::command]
pub async fn anim_image_import(app: AppHandle, path: String) -> Result<ImageInfo, String> {
    use std::hash::{Hash, Hasher};
    let dir = app.path().app_config_dir().map_err(|e| e.to_string())?.join("images");
    tauri::async_runtime::spawn_blocking(move || {
        let src = PathBuf::from(&path);
        let clip = crate::imagelight::load(&src, crate::imagelight::Fit::Fill)?;
        let bytes = std::fs::read(&src).map_err(|e| format!("Can't read the image: {e}"))?;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        bytes.hash(&mut h);
        let name = src.file_name().and_then(|n| n.to_str()).unwrap_or("image").to_string();
        let folder = dir.join(format!("{:016x}", h.finish()));
        let dest = folder.join(&name);
        if !dest.exists() {
            std::fs::create_dir_all(&folder).map_err(|e| format!("Can't keep a copy of the image: {e}"))?;
            std::fs::write(&dest, &bytes).map_err(|e| format!("Can't keep a copy of the image: {e}"))?;
        }
        Ok(ImageInfo { path: dest.to_string_lossy().into_owned(), name, frames: clip.frames(), seconds: clip.seconds(), colors: clip.palette(5) })
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Preview frames at `t` seconds, one for each of `kinds` with these settings: the page's
/// keyboard before you turn the animation on, and the picker's cards.
#[tauri::command]
pub async fn anim_preview(settings: anim::Settings, kinds: Vec<anim::Kind>, t: f32) -> Vec<Vec<(u8, crate::protocol::Rgb)>> {
    tauri::async_runtime::spawn_blocking(move || {
        let leds = crate::audio::leds();
        kinds.into_iter().map(|kind| anim::preview(&leds, &anim::Settings { kind, ..settings.clone() }, t)).collect()
    })
    .await
    .unwrap_or_default()
}

/// New settings: saved, and applied at once if the animation runs.
#[tauri::command]
pub fn anim_update(app: AppHandle, settings: anim::Settings) {
    with_config(&app, |c| c.animation = settings.clone());
    if let Some(h) = app.state::<AppState>().anim.lock().unwrap().as_ref() {
        *h.settings.lock().unwrap() = settings;
    }
}

#[tauri::command]
pub async fn anim_stop(app: AppHandle) -> Result<AnimState, String> {
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || stop_animation(&a, true)).await.map_err(|e| e.to_string())?;
    Ok(anim_state(&app))
}

// ------------------------------------------------------------ what's lighting the keyboard

/// The stream lighting the keyboard right now, for the header.
#[derive(Serialize, Clone, PartialEq)]
pub struct Playing {
    /// "league", "animation" or "audio": also the page it belongs to.
    kind: &'static str,
    label: String,
}

fn playing_now(app: &AppHandle) -> Option<Playing> {
    use std::sync::atomic::Ordering::Relaxed;
    let state = app.state::<AppState>();
    let league = state.league.lock().unwrap().as_ref().is_some_and(|h| !h.step_aside.load(Relaxed));
    if league && state.league_live.load(Relaxed) {
        return Some(Playing { kind: "league", label: "League of Legends match".into() });
    }
    if state.anim.lock().unwrap().is_some() {
        let kind = state.config.lock().unwrap().animation.kind;
        let name = match kind {
            anim::Kind::Stream => "Stream",
            anim::Kind::Breathing => "Breathing",
            anim::Kind::Wave => "Wave",
            anim::Kind::Sparkle => "Sparkle",
            anim::Kind::Gradient => "Gradient",
            anim::Kind::Fire => "Fire",
            anim::Kind::Ripple => "Ripple",
            anim::Kind::Aurora => "Aurora",
            anim::Kind::Comet => "Comet",
            anim::Kind::Custom => "Custom",
            anim::Kind::Image => "Image",
        };
        return Some(Playing { kind: "animation", label: format!("{name} animation") });
    }
    if state.audio.lock().unwrap().is_some() {
        return Some(Playing { kind: "audio", label: "Audio lighting".into() });
    }
    None
}

#[tauri::command]
pub fn playing(app: AppHandle) -> Option<Playing> {
    playing_now(&app)
}

/// Stop whatever is lighting the keyboard; it goes back to its own effect. League lighting
/// steps aside for the rest of the match (it stays on for the next one).
#[tauri::command]
pub async fn stop_playing(app: AppHandle) -> Result<Option<Playing>, String> {
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || match playing_now(&a).map(|p| p.kind) {
        Some("league") => {
            league_step_aside(&a);
            notify_league(&a);
        }
        Some("animation") => stop_animation(&a, true),
        Some("audio") => {
            let handle = a.state::<AppState>().audio.lock().unwrap().take();
            if let Some(h) = handle {
                h.stop();
            }
            let _ = a.emit("audio-stopped", ());
        }
        _ => {}
    })
    .await
    .map_err(|e| e.to_string())?;
    Ok(playing_now(&app))
}

// ------------------------------------------------------------ your presets

#[derive(Serialize)]
pub struct Presets {
    animations: Vec<AnimPreset>,
    perkey: Vec<PerkeyPreset>,
    audio: Vec<AudioPreset>,
    league: Vec<LeaguePreset>,
    /// The ready-made League setups (not saved, not deletable).
    league_ready: Vec<LeaguePreset>,
    /// The ready-made animations (not saved, not deletable).
    animations_ready: Vec<AnimPreset>,
}

fn presets(c: &AppConfig) -> Presets {
    Presets {
        animations: c.anim_presets.clone(),
        perkey: c.perkey_presets.clone(),
        audio: c.audio_presets.clone(),
        league: c.league_presets.clone(),
        animations_ready: anim::ready_made().into_iter().map(|(name, settings)| AnimPreset { name: name.into(), swatch: settings.colors.clone(), settings }).collect(),
        league_ready: gamelight::ready_made()
            .into_iter()
            .map(|(name, setup)| LeaguePreset { name: name.into(), setup })
            .collect(),
    }
}

fn clean_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() {
        return Err("Give the preset a name.".into());
    }
    Ok(n.chars().take(40).collect())
}

/// Insert or replace (same name, ignoring case) and keep the list sorted by name.
fn upsert<T>(list: &mut Vec<T>, item: T, name_of: impl Fn(&T) -> &str) {
    let name = name_of(&item).to_lowercase();
    match list.iter().position(|x| name_of(x).to_lowercase() == name) {
        Some(i) => list[i] = item,
        None => list.push(item),
    }
    list.sort_by_key(|x| name_of(x).to_lowercase());
}

#[tauri::command]
pub fn presets_get(app: AppHandle) -> Presets {
    presets(&app.state::<AppState>().config.lock().unwrap())
}

/// Save an animation under a name (replaces one with the same name).
#[tauri::command]
pub fn anim_preset_save(app: AppHandle, name: String, settings: anim::Settings, swatch: Vec<crate::protocol::Rgb>) -> Result<Presets, String> {
    let name = clean_name(&name)?;
    if settings.colors.is_empty() || settings.colors.len() > 7 {
        return Err("An animation needs 1 to 7 colours.".into());
    }
    Ok(with_config(&app, |c| {
        upsert(&mut c.anim_presets, AnimPreset { name, settings, swatch }, |p| &p.name);
        presets(c)
    }))
}

/// Save a per-key layout under a name (replaces one with the same name).
#[tauri::command]
pub fn perkey_preset_save(app: AppHandle, name: String, colors: Vec<crate::protocol::Rgb>) -> Result<Presets, String> {
    let name = clean_name(&name)?;
    if colors.len() != crate::protocol::MATRIX_LEN {
        return Err("A per-key layout needs 126 colours.".into());
    }
    Ok(with_config(&app, |c| {
        upsert(&mut c.perkey_presets, PerkeyPreset { name, colors }, |p| &p.name);
        presets(c)
    }))
}

/// Save audio lighting settings under a name (replaces one with the same name).
#[tauri::command]
pub fn audio_preset_save(app: AppHandle, name: String, mut settings: crate::audio::Settings) -> Result<Presets, String> {
    let name = clean_name(&name)?;
    if settings.colors.len() > 7 {
        return Err("Audio lighting takes at most 7 colours.".into());
    }
    settings.device = None; // the device belongs to your setup, not to the look
    Ok(with_config(&app, |c| {
        upsert(&mut c.audio_presets, AudioPreset { name, settings }, |p| &p.name);
        presets(c)
    }))
}

/// Delete a preset: `kind` is "animation", "perkey" or "audio".
#[tauri::command]
pub fn preset_delete(app: AppHandle, kind: String, name: String) -> Result<Presets, String> {
    let n = name.to_lowercase();
    with_config(&app, |c| {
        match kind.as_str() {
            "animation" => c.anim_presets.retain(|p| p.name.to_lowercase() != n),
            "perkey" => c.perkey_presets.retain(|p| p.name.to_lowercase() != n),
            "audio" => c.audio_presets.retain(|p| p.name.to_lowercase() != n),
            "league" => c.league_presets.retain(|p| p.name.to_lowercase() != n),
            _ => return Err(format!("unknown preset kind {kind}")),
        }
        Ok(presets(c))
    })
}

/// Save a League setup under a name (replaces one with the same name).
#[tauri::command]
pub fn league_preset_save(app: AppHandle, name: String, setup: gamelight::Setup) -> Result<Presets, String> {
    let name = clean_name(&name)?;
    Ok(with_config(&app, |c| {
        upsert(&mut c.league_presets, LeaguePreset { name, setup }, |p| &p.name);
        presets(c)
    }))
}

// ------------------------------------------------------------ League lighting

#[derive(Serialize, Clone)]
pub struct LeagueState {
    on: bool,
    setup: gamelight::Setup,
    /// A match is running.
    live: bool,
    /// Why it isn't lighting the match, in one line.
    status: Option<String>,
}

fn league_state(app: &AppHandle) -> LeagueState {
    let state = app.state::<AppState>();
    let c = state.config.lock().unwrap();
    LeagueState {
        on: c.league_on,
        setup: c.league_setup.clone(),
        live: state.league_live.load(std::sync::atomic::Ordering::Relaxed),
        status: state.league_status.lock().unwrap().clone(),
    }
}

fn notify_league(app: &AppHandle) {
    let _ = app.emit("league-state", league_state(app));
}

/// Leave the keyboard to what the owner just started, for the rest of the match: nothing is
/// brought back at its end. Only for the owner's own starts (button, tray), not for the app
/// bringing something back.
pub fn league_step_aside(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Some(h) = state.league.lock().unwrap().as_ref() {
        h.step_aside.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    *state.league_resume.lock().unwrap() = None;
}

/// A match started: take the keyboard if it's on the cable or the dongle, remembering what
/// was streaming. Returns whether League lighting took it.
fn league_take(app: &AppHandle) -> bool {
    use crate::device::Mode;
    let state = app.state::<AppState>();
    state.league_live.store(true, std::sync::atomic::Ordering::Relaxed);
    let mode = {
        let mut kb = state.kb.lock().unwrap();
        if kb.is_none() {
            *kb = crate::open_keyboard().ok();
        }
        kb.as_ref().map(|k| k.mode)
    };
    let status = match mode {
        None => Some("Can't reach the keyboard, so this match isn't lit.".to_string()),
        Some(Mode::Bluetooth) => Some("League lighting needs the USB cable or the 2.4G dongle.".to_string()),
        Some(_) => None,
    };
    let take = status.is_none();
    *state.league_status.lock().unwrap() = status;
    if take {
        let anim_running = state.anim.lock().unwrap().is_some();
        let audio = state.audio.lock().unwrap().take();
        let resume = if anim_running {
            stop_animation(app, false);
            Some(Resume::Animation)
        } else if let Some(h) = audio {
            let settings = h.settings.lock().unwrap().clone();
            h.stop();
            let _ = app.emit("audio-stopped", ());
            Some(Resume::Audio(settings))
        } else {
            None
        };
        *state.league_resume.lock().unwrap() = resume;
    }
    notify_league(app);
    take
}

/// The match is over: bring back what it replaced.
fn league_give_back(app: &AppHandle) {
    let state = app.state::<AppState>();
    state.league_live.store(false, std::sync::atomic::Ordering::Relaxed);
    *state.league_status.lock().unwrap() = None;
    let resume = state.league_resume.lock().unwrap().take();
    match resume {
        Some(Resume::Animation) => start_animation(app),
        Some(Resume::Audio(s)) => {
            if let Err(e) = crate::start_audio(app, s) {
                let _ = app.emit("league-error", e);
            }
        }
        None => {}
    }
    notify_league(app);
}

fn start_league(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut slot = state.league.lock().unwrap();
    if slot.is_some() {
        return;
    }
    let setup = state.config.lock().unwrap().league_setup.clone();
    let app2 = app.clone();
    *slot = Some(match_watch::run::start(state.kb.clone(), crate::open_keyboard, setup, move |ev| {
        use match_watch::run::Event;
        match ev {
            Event::Started => return league_take(&app2),
            Event::Ended => league_give_back(&app2),
            Event::Frame(keys) => {
                let _ = app2.emit("league-frame", keys);
            }
            Event::Error(e) => {
                let _ = app2.emit("league-error", e);
            }
        }
        true
    }));
}

fn stop_league(app: &AppHandle) {
    let state = app.state::<AppState>();
    let handle = state.league.lock().unwrap().take();
    if let Some(h) = handle {
        h.stop();
    }
    // turned off mid-match: hand back as if it ended
    if state.league_live.load(std::sync::atomic::Ordering::Relaxed) {
        league_give_back(app);
    }
}

#[tauri::command]
pub fn league_get(app: AppHandle) -> LeagueState {
    league_state(&app)
}

/// Turn League lighting on or off, or change its setup (saved, and applied at once).
#[tauri::command]
pub async fn league_set(app: AppHandle, on: Option<bool>, setup: Option<gamelight::Setup>) -> Result<LeagueState, String> {
    with_config(&app, |c| {
        if let Some(v) = on {
            c.league_on = v;
        }
        if let Some(s) = &setup {
            c.league_setup = s.clone();
        }
    });
    if let Some(s) = setup {
        if let Some(h) = app.state::<AppState>().league.lock().unwrap().as_ref() {
            *h.setup.lock().unwrap() = s;
        }
    }
    if let Some(v) = on {
        let a = app.clone();
        tauri::async_runtime::spawn_blocking(move || if v { start_league(&a) } else { stop_league(&a) })
            .await
            .map_err(|e| e.to_string())?;
    }
    notify_league(&app);
    Ok(league_state(&app))
}

// ------------------------------------------------------------ app settings

#[derive(Serialize)]
pub struct AppSettings {
    start_with_windows: bool,
    close_to_tray: bool,
    auto_update: bool,
    idle_pause_minutes: u32,
    connection: crate::device::Connection,
}

#[derive(Deserialize)]
pub struct AppSettingsChange {
    start_with_windows: Option<bool>,
    close_to_tray: Option<bool>,
    auto_update: Option<bool>,
    idle_pause_minutes: Option<u32>,
    connection: Option<crate::device::Connection>,
}

fn app_settings(app: &AppHandle) -> AppSettings {
    let c = app.state::<AppState>().config.lock().unwrap().clone();
    AppSettings {
        start_with_windows: app.autolaunch().is_enabled().unwrap_or(false),
        close_to_tray: c.close_to_tray,
        auto_update: c.auto_update,
        idle_pause_minutes: c.idle_pause_minutes,
        connection: c.connection,
    }
}

#[tauri::command]
pub fn app_settings_get(app: AppHandle) -> AppSettings {
    app_settings(&app)
}

#[tauri::command]
pub fn app_settings_set(app: AppHandle, change: AppSettingsChange) -> Result<AppSettings, String> {
    if let Some(on) = change.start_with_windows {
        let r = if on { app.autolaunch().enable() } else { app.autolaunch().disable() };
        r.map_err(|e| format!("Start with Windows: {e}"))?;
    }
    with_config(&app, |c| {
        if let Some(v) = change.close_to_tray {
            c.close_to_tray = v;
        }
        if let Some(v) = change.auto_update {
            c.auto_update = v;
        }
        if let Some(v) = change.idle_pause_minutes {
            c.idle_pause_minutes = v.min(240);
        }
        if let Some(v) = change.connection {
            c.connection = v;
        }
    });
    if let Some(v) = change.connection {
        crate::device::set_connection(v);
        // the next command (or animation frame) opens the keyboard over the new choice
        *app.state::<AppState>().kb.lock().unwrap() = None;
    }
    if let Some(m) = change.idle_pause_minutes {
        if let Some(h) = app.state::<AppState>().anim.lock().unwrap().as_ref() {
            h.idle_pause.store(m.min(240) * 60, std::sync::atomic::Ordering::Relaxed);
        }
    }
    Ok(app_settings(&app))
}

// ------------------------------------------------------------ window and tray

pub fn show_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// Stop streaming, then exit (the keyboard goes back to its own effect).
pub fn quit(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Some(h) = state.anim.lock().unwrap().take() {
        h.stop();
    }
    if let Some(h) = state.audio.lock().unwrap().take() {
        h.stop();
    }
    let discord = state.discord.lock().unwrap().take();
    if let Some(h) = discord {
        h.stop();
    }
    // taken out first: the watcher may need this lock while it hands back at a match end
    let league = state.league.lock().unwrap().take();
    if let Some(h) = league {
        h.stop();
    }
    app.exit(0);
}

fn build_tray(app: &AppHandle, animation_on: bool) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", "Open Zelux75", true, None::<&str>)?;
    let anim_item = CheckMenuItem::with_id(app, "animation", "Animation", true, animation_on, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &anim_item, &sep, &quit_item])?;
    *app.state::<AppState>().tray_anim.lock().unwrap() = Some(anim_item);
    // A tray-sized version of the logo (tray-icon.svg): the full app icon is a blur at 16-24 px.
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/tray@2x.png"))?;
    TrayIconBuilder::with_id("main")
        .icon(icon)
        .tooltip("Zelux75")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => show_window(app),
            "animation" => {
                let app = app.clone();
                std::thread::spawn(move || {
                    let running = app.state::<AppState>().anim.lock().unwrap().is_some();
                    if running {
                        stop_animation(&app, true);
                    } else {
                        league_step_aside(&app);
                        start_animation(&app);
                    }
                });
            }
            "quit" => quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

/// Load the settings, add the tray icon, show the window unless autostarted, and resume the
/// animation if it was running when the app last closed.
pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    migrate_from_old_name(app);
    let config = load_config(app);
    crate::device::set_connection(config.connection);
    let resume = config.animation_on;
    let league = config.league_on;
    *app.state::<AppState>().config.lock().unwrap() = config;
    build_tray(app, false)?;
    if !std::env::args().any(|a| a == MINIMIZED_ARG) {
        show_window(app);
    }
    if resume {
        let app = app.clone();
        std::thread::spawn(move || start_animation(&app));
    }
    if league {
        start_league(app);
    }
    watch_app_profiles(app.clone());
    if app.state::<AppState>().config.lock().unwrap().discord_on {
        start_discord(app);
    }
    Ok(())
}

// ------------------------------------------------------------ Discord

#[derive(Serialize, Clone)]
pub struct DiscordState {
    on: bool,
    status: String,
    voice: crate::discord::Voice,
    setup: crate::discord::Setup,
    client_id: String,
    /// A secret is saved (it's never sent back to the page).
    has_secret: bool,
    signed_in: bool,
}

fn discord_state(app: &AppHandle) -> DiscordState {
    let state = app.state::<AppState>();
    let c = state.config.lock().unwrap();
    DiscordState {
        on: c.discord_on,
        status: if c.discord_on { state.discord_status.lock().unwrap().clone() } else { "Off.".into() },
        voice: state.discord_voice.lock().unwrap().clone(),
        setup: c.discord_setup.clone(),
        client_id: c.discord_auth.client_id.clone(),
        has_secret: !c.discord_auth.client_secret.is_empty(),
        signed_in: !c.discord_auth.refresh_token.is_empty() || !c.discord_auth.access_token.is_empty(),
    }
}

fn notify_discord(app: &AppHandle) {
    let _ = app.emit("discord-state", discord_state(app));
}

fn start_discord(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut slot = state.discord.lock().unwrap();
    if slot.is_some() {
        return;
    }
    let (auth, setup) = {
        let c = state.config.lock().unwrap();
        (c.discord_auth.clone(), c.discord_setup.clone())
    };
    let app2 = app.clone();
    *slot = Some(crate::discord::run::start(state.kb.clone(), crate::open_keyboard, auth, setup, move |ev| {
        use crate::discord::run::Event;
        let state = app2.state::<AppState>();
        match ev {
            Event::Status(s) => {
                *state.discord_status.lock().unwrap() = s;
                notify_discord(&app2);
            }
            Event::Voice(v) => {
                *state.discord_voice.lock().unwrap() = v;
                notify_discord(&app2);
            }
            Event::Auth(a) => {
                with_config(&app2, |c| c.discord_auth = a);
                notify_discord(&app2);
            }
            Event::Frame(keys) => {
                let _ = app2.emit("discord-frame", keys);
            }
        }
    }));
}

fn stop_discord(app: &AppHandle) {
    let state = app.state::<AppState>();
    let handle = state.discord.lock().unwrap().take();
    if let Some(h) = handle {
        h.stop();
    }
    *state.discord_voice.lock().unwrap() = Default::default();
}

#[tauri::command]
pub fn discord_get(app: AppHandle) -> DiscordState {
    discord_state(&app)
}

/// Change Discord lighting. New app details sign out first (the old sign-in was for another
/// app) and reconnect; a new setup applies at once.
#[tauri::command]
pub async fn discord_set(
    app: AppHandle,
    on: Option<bool>,
    setup: Option<crate::discord::Setup>,
    client_id: Option<String>,
    client_secret: Option<String>,
) -> Result<DiscordState, String> {
    let restart = client_id.is_some() || client_secret.is_some();
    let (now_on, setup_now) = with_config(&app, |c| {
        if let Some(id) = client_id {
            c.discord_auth = crate::discord::Auth { client_id: id.trim().to_string(), ..c.discord_auth.clone() };
        }
        if let Some(secret) = client_secret {
            c.discord_auth.client_secret = secret.trim().to_string();
        }
        if restart {
            c.discord_auth.access_token.clear();
            c.discord_auth.refresh_token.clear();
            c.discord_auth.expires_at = 0;
        }
        if let Some(s) = setup {
            c.discord_setup = s;
        }
        if let Some(o) = on {
            c.discord_on = o;
        }
        (c.discord_on, c.discord_setup.clone())
    });
    if let Some(h) = app.state::<AppState>().discord.lock().unwrap().as_ref() {
        *h.setup.lock().unwrap() = setup_now;
    }
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        if restart || !now_on {
            stop_discord(&a);
        }
        if now_on {
            start_discord(&a);
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    notify_discord(&app);
    Ok(discord_state(&app))
}

/// Connect again (after declining the approval, say), keeping the app details.
#[tauri::command]
pub async fn discord_reconnect(app: AppHandle, sign_out: bool) -> Result<DiscordState, String> {
    if sign_out {
        with_config(&app, |c| {
            c.discord_auth.access_token.clear();
            c.discord_auth.refresh_token.clear();
            c.discord_auth.expires_at = 0;
        });
    }
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        stop_discord(&a);
        if a.state::<AppState>().config.lock().unwrap().discord_on {
            start_discord(&a);
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    notify_discord(&app);
    Ok(discord_state(&app))
}

/// Window close: keep running in the tray, or quit.
pub fn on_close_requested(window: &tauri::Window<Wry>, api: &tauri::CloseRequestApi) {
    let app = window.app_handle();
    let to_tray = app.state::<AppState>().config.lock().map(|c| c.close_to_tray).unwrap_or(true);
    if to_tray {
        api.prevent_close();
        let _ = window.hide();
    } else {
        quit(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_under_an_existing_name_replaces_it() {
        let mut list: Vec<(String, u8)> = Vec::new();
        upsert(&mut list, ("Sunset".into(), 1), |p| &p.0);
        upsert(&mut list, ("aqua".into(), 2), |p| &p.0);
        upsert(&mut list, ("SUNSET".into(), 3), |p| &p.0); // same name, other case
        assert_eq!(list, vec![("aqua".to_string(), 2), ("SUNSET".to_string(), 3)]);
    }

    #[test]
    fn old_settings_without_league_still_load() {
        let c: AppConfig = serde_json::from_str(r#"{"close_to_tray": false}"#).unwrap();
        assert!(!c.close_to_tray);
        assert!(!c.league_on);
        assert_eq!(c.league_setup, crate::gamelight::Setup::default());
        assert!(c.league_presets.is_empty());
    }

    #[test]
    fn preset_names() {
        assert!(clean_name("   ").is_err());
        assert_eq!(clean_name("  My red  ").unwrap(), "My red");
        assert_eq!(clean_name(&"x".repeat(80)).unwrap().len(), 40);
    }

    #[test]
    fn old_settings_files_still_load() {
        // written before presets existed: the preset lists default to empty
        let c: AppConfig = serde_json::from_str(r#"{"animation_on": true, "idle_pause_minutes": 10}"#).unwrap();
        assert!(c.animation_on && c.auto_update && c.anim_presets.is_empty() && c.perkey_presets.is_empty());
        assert_eq!(c.idle_pause_minutes, 10);
    }
}
