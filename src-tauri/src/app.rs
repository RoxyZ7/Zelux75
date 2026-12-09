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
    #[serde(default = "default_auto_update")]
    pub app_profiles_on: bool,
    #[serde(default)]
    pub app_profiles_fallback: AppProfileFallback,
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
    /// Your saved keymap + macro presets, by name.
    #[serde(default)]
    pub keymap_presets: Vec<KeymapMacroPreset>,
    /// Which connection to look for: auto, cable, dongle or bluetooth.
    pub connection: crate::device::Connection,
    /// League lighting: watch for matches and light them.
    pub league_on: bool,
    /// What League lighting shows (the current setup).
    pub league_setup: gamelight::Setup,
    /// Your saved League setups, by name.
    pub league_presets: Vec<LeaguePreset>,
    /// CS2 GSI lighting.
    #[serde(default)]
    pub cs2_on: bool,
    #[serde(default)]
    pub cs2_setup: crate::valve_gsi::Cs2Setup,
    #[serde(default)]
    pub cs2_presets: Vec<crate::valve_gsi::Cs2Preset>,
    #[serde(default)]
    pub cs2_cfg_dir: Option<String>,
    /// Dota 2 GSI lighting.
    #[serde(default)]
    pub dota2_on: bool,
    #[serde(default)]
    pub dota2_setup: crate::valve_gsi::Dota2Setup,
    #[serde(default)]
    pub dota2_presets: Vec<crate::valve_gsi::Dota2Preset>,
    #[serde(default)]
    pub dota2_cfg_dir: Option<String>,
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AppLightingAction {
    None,
    Studio { name: String },
    Perkey { name: String },
    Animation { name: String },
    Effect { hw: u8 },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AppProfileFallback {
    #[default]
    Restore,
    Keep,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppProfile {
    pub process: String,
    #[serde(default)]
    pub composition: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub lighting: Option<AppLightingAction>,
    #[serde(default)]
    pub keymap_preset: Option<String>,
}

impl AppProfile {
    pub fn effective_lighting(&self) -> AppLightingAction {
        if let Some(action) = &self.lighting {
            return action.clone();
        }
        let legacy = self.composition.trim();
        if !legacy.is_empty() {
            AppLightingAction::Studio { name: legacy.to_string() }
        } else {
            AppLightingAction::None
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct KeymapMacroPreset {
    pub name: String,
    /// Base (0) and Fn (1) layers, each 126 entries.
    pub keymap: Vec<Vec<crate::protocol::Entry>>,
    /// Raw 512-byte macro store.
    #[serde(default)]
    pub macro_store: Vec<u8>,
}

/// What game/app lighting replaced when a match started.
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
            app_profiles_on: true,
            app_profiles_fallback: AppProfileFallback::Restore,
            animation: anim::Settings::default(),
            animation_on: false,
            idle_pause_minutes: 5,
            close_to_tray: true,
            auto_update: true,
            anim_presets: Vec::new(),
            perkey_presets: Vec::new(),
            audio_presets: Vec::new(),
            keymap_presets: Vec::new(),
            connection: Default::default(),
            league_on: false,
            league_setup: gamelight::Setup::default(),
            league_presets: Vec::new(),
            cs2_on: false,
            cs2_setup: crate::valve_gsi::Cs2Setup::default(),
            cs2_presets: Vec::new(),
            cs2_cfg_dir: None,
            dota2_on: false,
            dota2_setup: crate::valve_gsi::Dota2Setup::default(),
            dota2_presets: Vec::new(),
            dota2_cfg_dir: None,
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

fn resolve_studio_composition(
    app: &AppHandle,
    name: Option<String>,
    composition: Option<crate::studio::Composition>,
) -> Result<crate::studio::Composition, String> {
    if let Some(comp) = composition {
        comp.frames()?;
        return Ok(comp);
    }
    let raw_name = name.ok_or_else(|| "Provide a composition name or object".to_string())?;
    let trimmed = raw_name.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c == '/' || c == '\\' || c == ':') {
        return Err("Invalid composition name".into());
    }
    let path = composition_dir(app)?.join(format!("{trimmed}.klx"));
    let data = std::fs::read(path).map_err(|e| e.to_string())?;
    if data.len() > 8 * 1024 * 1024 {
        return Err("Composition file exceeds 8 MiB".into());
    }
    let json: serde_json::Value =
        serde_json::from_slice(&data).map_err(|e| format!("Invalid .klx composition: {e}"))?;
    match serde_json::from_value::<crate::studio::Composition>(json.clone()) {
        Ok(comp) => Ok(comp),
        Err(_) => crate::studio::import_keylux(json)
            .map_err(|e| format!("Invalid or unsupported .klx composition: {e}")),
    }
}

#[tauri::command]
pub fn studio_load(app: AppHandle, name: String) -> Result<crate::studio::Composition, String> {
    resolve_studio_composition(&app, Some(name), None)
}

#[tauri::command]
pub fn studio_delete(app: AppHandle, name: String) -> Result<Vec<String>, String> {
    let trimmed = name.trim();
    if trimmed.is_empty() || trimmed.chars().any(|c| c == '/' || c == '\\' || c == ':') {
        return Err("Invalid composition name".into());
    }
    let path = composition_dir(&app)?.join(format!("{trimmed}.klx"));
    if path.exists() {
        std::fs::remove_file(path).map_err(|e| e.to_string())?;
    }
    studio_list(app)
}

#[tauri::command]
pub fn studio_export_klx(
    app: AppHandle,
    path: String,
    name: Option<String>,
    composition: Option<crate::studio::Composition>,
) -> Result<(), String> {
    let comp = resolve_studio_composition(&app, name, composition)?;
    let target = PathBuf::from(path);
    if std::fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("Export path cannot be a symbolic link".into());
    }
    let data = serde_json::to_vec_pretty(&comp).map_err(|e| e.to_string())?;
    std::fs::write(target, data).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn studio_boot_frame(
    app: AppHandle,
    name: Option<String>,
    composition: Option<crate::studio::Composition>,
) -> Result<crate::studio::BootFrame, String> {
    let comp = resolve_studio_composition(&app, name, composition)?;
    crate::studio::boot_frame(&comp)
}

#[tauri::command]
pub fn studio_play(app: AppHandle, name: String) -> Result<(), String> {
    let comp = resolve_studio_composition(&app, Some(name), None)?;
    let settings = crate::studio::settings(&comp)?;
    with_config(&app, |c| c.animation = settings);
    league_step_aside(&app);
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppProfileActive {
    pub process: String,
    pub lighting: AppLightingAction,
    pub keymap_preset: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AppProfilesState {
    pub on: bool,
    pub fallback: AppProfileFallback,
    pub profiles: Vec<AppProfile>,
    pub active: Option<AppProfileActive>,
}

fn validate_profiles(profiles: &[AppProfile]) -> Result<(), String> {
    if profiles.len() > 64 {
        return Err("At most 64 app profiles are supported".into());
    }
    let bad_name = |s: &str| s.len() > 80 || s.chars().any(|c| c == '/' || c == '\\' || c == ':');
    for profile in profiles {
        if profile.process.trim().is_empty()
            || profile.process.len() > 260
            || profile.process.chars().any(|c| c == '/' || c == '\\')
        {
            return Err("Invalid process name".into());
        }
        if bad_name(&profile.composition) {
            return Err("Invalid composition name".into());
        }
        match profile.effective_lighting() {
            AppLightingAction::None | AppLightingAction::Effect { .. } => {}
            AppLightingAction::Studio { name }
            | AppLightingAction::Perkey { name }
            | AppLightingAction::Animation { name } => {
                if name.trim().is_empty() || bad_name(&name) {
                    return Err("Invalid lighting preset name".into());
                }
            }
        }
        if let Some(k) = &profile.keymap_preset {
            if bad_name(k) {
                return Err("Invalid keymap preset name".into());
            }
        }
    }
    Ok(())
}

fn app_profiles_state(app: &AppHandle) -> AppProfilesState {
    let state = app.state::<AppState>();
    let c = state.config.lock().unwrap();
    AppProfilesState {
        on: c.app_profiles_on,
        fallback: c.app_profiles_fallback,
        profiles: c.app_profiles.clone(),
        active: state.app_profile_active.lock().unwrap().clone(),
    }
}

#[tauri::command]
pub fn app_profiles_get(app: AppHandle) -> Vec<AppProfile> {
    app.state::<AppState>().config.lock().unwrap().app_profiles.clone()
}

#[tauri::command]
pub fn app_profiles_set(app: AppHandle, profiles: Vec<AppProfile>) -> Result<Vec<AppProfile>, String> {
    validate_profiles(&profiles)?;
    with_config(&app, |c| c.app_profiles = profiles.clone());
    Ok(profiles)
}

#[tauri::command]
pub fn app_profiles_state_get(app: AppHandle) -> AppProfilesState {
    app_profiles_state(&app)
}

#[tauri::command]
pub fn app_profiles_state_set(
    app: AppHandle,
    on: Option<bool>,
    fallback: Option<AppProfileFallback>,
    profiles: Option<Vec<AppProfile>>,
) -> Result<AppProfilesState, String> {
    if let Some(ref list) = profiles {
        validate_profiles(list)?;
    }
    with_config(&app, |c| {
        if let Some(v) = on {
            c.app_profiles_on = v;
        }
        if let Some(fb) = fallback {
            c.app_profiles_fallback = fb;
        }
        if let Some(list) = profiles {
            c.app_profiles = list;
        }
    });
    let state_view = app_profiles_state(&app);
    let _ = app.emit("app-profile-state", &state_view);
    Ok(state_view)
}

#[tauri::command]
pub async fn list_running_processes() -> Result<Vec<crate::win::RunningApp>, String> {
    tauri::async_runtime::spawn_blocking(crate::win::list_running_processes)
        .await
        .map_err(|e| e.to_string())
}

fn capture_keymap_preset_kb(kb: &mut crate::device::Keyboard, name: &str) -> crate::device::Result<KeymapMacroPreset> {
    let base = crate::entries(&kb.get_matrix(0)?);
    let fn_layer = crate::entries(&kb.get_matrix(1)?);
    let macro_store = kb.get_macro_store()?;
    Ok(KeymapMacroPreset {
        name: name.to_string(),
        keymap: vec![base, fn_layer],
        macro_store,
    })
}

fn pack_matrix_entries(entries: &[crate::protocol::Entry]) -> Result<Vec<u8>, String> {
    if entries.len() != crate::protocol::MATRIX_LEN {
        return Err(format!("Keymap layer needs {} entries", crate::protocol::MATRIX_LEN));
    }
    let mut raw = Vec::with_capacity(crate::protocol::MATRIX_BYTES);
    for e in entries {
        raw.extend_from_slice(e);
    }
    Ok(raw)
}

fn apply_keymap_preset_kb(kb: &mut crate::device::Keyboard, preset: &KeymapMacroPreset) -> Result<(), String> {
    if preset.keymap.len() < 2 {
        return Err("Keymap preset must include base and Fn layers".into());
    }
    let l0 = pack_matrix_entries(&preset.keymap[0])?;
    let l1 = pack_matrix_entries(&preset.keymap[1])?;
    if !preset.macro_store.is_empty() {
        let mut store = preset.macro_store.clone();
        store.resize(crate::protocol::MACRO_STORE_LEN, 0);
        kb.set_macro_store(&store).map_err(|e| e.to_string())?;
    }
    kb.set_matrix(&l0, 0).map_err(|e| e.to_string())?;
    kb.set_matrix(&l1, 1).map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(any(windows, test))]
#[derive(Debug, Clone)]
struct PreviousLighting {
    was_on: bool,
    settings: anim::Settings,
    hw_led: Option<crate::protocol::LedConfig>,
    hw_custom: Option<Vec<u8>>,
}

#[cfg(any(windows, test))]
#[derive(Debug, Clone, PartialEq, Eq)]
enum HwRestoreOp {
    Led(crate::protocol::LedConfig),
    Custom(Vec<u8>),
}

#[cfg(any(windows, test))]
fn plan_hw_restore(
    hw_led: Option<crate::protocol::LedConfig>,
    hw_custom: Option<Vec<u8>>,
) -> Vec<HwRestoreOp> {
    match (hw_led, hw_custom) {
        (Some(led), Some(custom)) => {
            if led.effect() == crate::protocol::CUSTOM_EFFECT {
                vec![HwRestoreOp::Led(led), HwRestoreOp::Custom(custom)]
            } else {
                vec![HwRestoreOp::Custom(custom), HwRestoreOp::Led(led)]
            }
        }
        (Some(led), None) => vec![HwRestoreOp::Led(led)],
        (None, Some(custom)) => vec![HwRestoreOp::Custom(custom)],
        (None, None) => Vec::new(),
    }
}

#[cfg(windows)]
fn capture_previous_lighting_base(app: &AppHandle) -> PreviousLighting {
    let state = app.state::<AppState>();
    let was_on = state.anim.lock().unwrap().is_some();
    let settings = state.config.lock().unwrap().animation.clone();
    PreviousLighting {
        was_on,
        settings,
        hw_led: None,
        hw_custom: None,
    }
}

#[cfg(windows)]
fn ensure_previous_hw_snapshot(app: &AppHandle, prev: &mut Option<PreviousLighting>, need_custom: bool) {
    let slot = prev.get_or_insert_with(|| capture_previous_lighting_base(app));
    if slot.hw_led.is_some() && (!need_custom || slot.hw_custom.is_some()) {
        return;
    }
    if crate::win::vendor_app_running() {
        return;
    }
    let state = app.state::<AppState>();
    let Ok(mut guard) = state.kb.lock() else { return };
    if guard.is_none() {
        *guard = crate::open_keyboard().ok();
    }
    let Some(kb) = guard.as_mut() else { return };
    if slot.hw_led.is_none() {
        slot.hw_led = kb.get_led().ok();
    }
    let was_custom = slot.hw_led.as_ref().is_some_and(|l| l.effect() == crate::protocol::CUSTOM_EFFECT);
    if (need_custom || was_custom) && slot.hw_custom.is_none() {
        slot.hw_custom = kb.get_custom().ok();
    }
}

#[cfg(windows)]
fn restore_hw_lighting(
    app: &AppHandle,
    hw_led: Option<crate::protocol::LedConfig>,
    hw_custom: Option<Vec<u8>>,
) {
    let ops = plan_hw_restore(hw_led, hw_custom);
    if ops.is_empty() || crate::win::vendor_app_running() {
        return;
    }
    let state = app.state::<AppState>();
    let Ok(mut guard) = state.kb.lock() else { return };
    if guard.is_none() {
        *guard = crate::open_keyboard().ok();
    }
    let Some(kb) = guard.as_mut() else { return };
    for op in ops {
        match op {
            HwRestoreOp::Led(led) => {
                let _ = kb.set_led(&led);
            }
            HwRestoreOp::Custom(custom) => {
                let _ = kb.set_custom(&custom);
            }
        }
    }
}

#[cfg(windows)]
fn any_live_game_owns_kb(app: &AppHandle) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    let state = app.state::<AppState>();
    let l = state.league.lock().unwrap().as_ref().is_some_and(|h| !h.step_aside.load(Relaxed))
        && state.league_live.load(Relaxed);
    let c = state.cs2.lock().unwrap().as_ref().is_some_and(|h| !h.step_aside.load(Relaxed))
        && state.cs2_live.load(Relaxed);
    let d = state.dota2.lock().unwrap().as_ref().is_some_and(|h| !h.step_aside.load(Relaxed))
        && state.dota2_live.load(Relaxed);
    l || c || d
}

#[cfg(windows)]
fn apply_kb_lighting_colors_or_effect(app: &AppHandle, colors: Option<Vec<crate::protocol::Rgb>>, effect_hw: Option<u8>) {
    if crate::win::vendor_app_running() {
        return;
    }
    stop_animation(app, false);
    let state = app.state::<AppState>();
    let Ok(mut guard) = state.kb.lock() else { return };
    if guard.is_none() {
        *guard = crate::open_keyboard().ok();
    }
    let Some(kb) = guard.as_mut() else { return };
    if let Some(colors) = colors {
        if colors.len() == crate::protocol::MATRIX_LEN {
            if let Ok(mut led) = kb.get_led() {
                if led.effect() != crate::protocol::CUSTOM_EFFECT || kb.mode == crate::device::Mode::Wired {
                    led.set_effect(crate::protocol::CUSTOM_EFFECT);
                    let _ = kb.set_led(&led);
                }
                let pairs: Vec<(u8, crate::protocol::Rgb)> = colors.into_iter().enumerate().map(|(i, c)| (i as u8, c)).collect();
                let _ = kb.set_custom(&crate::protocol::custom_from_colors(&pairs));
            }
        }
    } else if let Some(hw) = effect_hw {
        if let Ok(mut led) = kb.get_led() {
            led.set_effect(hw);
            let _ = kb.set_led(&led);
            if hw == crate::protocol::CUSTOM_EFFECT && kb.mode == crate::device::Mode::Wired {
                if let Ok(custom) = kb.get_custom() {
                    let _ = kb.set_custom(&custom);
                }
            }
        }
    }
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
        let mut previous_lighting: Option<PreviousLighting> = None;
        let mut previous_keymap: Option<KeymapMacroPreset> = None;
        let mut last_applied_keymap: Option<String> = None;

        loop {
            std::thread::sleep(std::time::Duration::from_millis(400));
            let (enabled_global, fallback, profiles, anim_presets, perkey_presets, keymap_presets) = {
                let state = app.state::<AppState>();
                let config = state.config.lock().unwrap();
                (
                    config.app_profiles_on,
                    config.app_profiles_fallback,
                    config.app_profiles.clone(),
                    config.anim_presets.clone(),
                    config.perkey_presets.clone(),
                    config.keymap_presets.clone(),
                )
            };

            let matched = if enabled_global {
                let process = foreground_process().unwrap_or_default();
                profiles
                    .into_iter()
                    .find(|p| p.enabled && p.process.eq_ignore_ascii_case(&process))
            } else {
                None
            };

            let action = matched.as_ref().map(|p| p.effective_lighting()).unwrap_or(AppLightingAction::None);
            let want_keymap = matched
                .as_ref()
                .and_then(|p| p.keymap_preset.as_ref())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
            let key = matched.as_ref().map(|p| {
                format!(
                    "{}|{:?}|{}",
                    p.process.to_ascii_lowercase(),
                    action,
                    want_keymap.as_deref().unwrap_or("")
                )
            });
            if key == active {
                continue;
            }
            active = key;

            let Some(profile) = matched else {
                *app.state::<AppState>().app_profile_active.lock().unwrap() = None;
                let _ = app.emit("app-profile-state", app_profiles_state(&app));

                if fallback == AppProfileFallback::Restore {
                    if !any_live_game_owns_kb(&app) {
                        if let Some(prev) = previous_lighting.take() {
                            with_config(&app, |c| c.animation = prev.settings);
                            if prev.was_on {
                                restore_hw_lighting(&app, prev.hw_led, prev.hw_custom);
                                start_animation(&app);
                            } else {
                                stop_animation(&app, true);
                                restore_hw_lighting(&app, prev.hw_led, prev.hw_custom);
                            }
                        }
                    } else {
                        previous_lighting = None;
                    }
                    // Flash-write guard: only rewrite Flash when a different keymap was actually applied
                    if last_applied_keymap.is_some() {
                        if let Some(prev_km) = previous_keymap.take() {
                            if !crate::win::vendor_app_running() {
                                if let Ok(mut guard) = app.state::<AppState>().kb.lock() {
                                    if guard.is_none() {
                                        *guard = crate::open_keyboard().ok();
                                    }
                                    if let Some(kb) = guard.as_mut() {
                                        let _ = apply_keymap_preset_kb(kb, &prev_km);
                                    }
                                }
                            }
                        }
                        last_applied_keymap = None;
                    }
                } else {
                    previous_lighting = None;
                    previous_keymap = None;
                }
                continue;
            };

            *app.state::<AppState>().app_profile_active.lock().unwrap() = Some(AppProfileActive {
                process: profile.process.clone(),
                lighting: action.clone(),
                keymap_preset: want_keymap.clone(),
            });
            let _ = app.emit("app-profile-state", app_profiles_state(&app));

            // 1. Lighting switch (yields if a live game owns the keyboard)
            if !any_live_game_owns_kb(&app) {
                match action {
                    AppLightingAction::None => {}
                    AppLightingAction::Studio { name } => {
                        if let Ok(comp) = resolve_studio_composition(&app, Some(name), None)
                            && let Ok(settings) = crate::studio::settings(&comp)
                        {
                            if previous_lighting.is_none() {
                                previous_lighting = Some(capture_previous_lighting_base(&app));
                            }
                            with_config(&app, |c| c.animation = settings);
                            start_animation(&app);
                        }
                    }
                    AppLightingAction::Animation { name } => {
                        if let Some(preset) = anim_presets.iter().find(|p| p.name.eq_ignore_ascii_case(&name)) {
                            if previous_lighting.is_none() {
                                previous_lighting = Some(capture_previous_lighting_base(&app));
                            }
                            with_config(&app, |c| c.animation = preset.settings.clone());
                            start_animation(&app);
                        }
                    }
                    AppLightingAction::Perkey { name } => {
                        if let Some(preset) = perkey_presets.iter().find(|p| p.name.eq_ignore_ascii_case(&name)) {
                            ensure_previous_hw_snapshot(&app, &mut previous_lighting, true);
                            apply_kb_lighting_colors_or_effect(&app, Some(preset.colors.clone()), None);
                        }
                    }
                    AppLightingAction::Effect { hw } => {
                        ensure_previous_hw_snapshot(
                            &app,
                            &mut previous_lighting,
                            hw == crate::protocol::CUSTOM_EFFECT,
                        );
                        apply_kb_lighting_colors_or_effect(&app, None, Some(hw));
                    }
                }
            }

            // 2. Keymap / Macro preset switch with Flash-write guard
            let target_norm = want_keymap.as_ref().map(|s| s.to_ascii_lowercase());
            if target_norm != last_applied_keymap {
                match target_norm {
                    Some(ref norm) => {
                        if let Some(preset) = keymap_presets.iter().find(|k| k.name.to_ascii_lowercase() == *norm) {
                            if !crate::win::vendor_app_running() {
                                if let Ok(mut guard) = app.state::<AppState>().kb.lock() {
                                    if guard.is_none() {
                                        *guard = crate::open_keyboard().ok();
                                    }
                                    if let Some(kb) = guard.as_mut() {
                                        if previous_keymap.is_none() {
                                            if let Ok(snap) = capture_keymap_preset_kb(kb, "__previous__") {
                                                previous_keymap = Some(snap);
                                            }
                                        }
                                        if apply_keymap_preset_kb(kb, preset).is_ok() {
                                            last_applied_keymap = Some(norm.clone());
                                        }
                                    }
                                }
                            }
                        }
                    }
                    None => {
                        if fallback == AppProfileFallback::Restore && last_applied_keymap.is_some() {
                            if let Some(prev_km) = previous_keymap.take() {
                                if !crate::win::vendor_app_running() {
                                    if let Ok(mut guard) = app.state::<AppState>().kb.lock() {
                                        if guard.is_none() {
                                            *guard = crate::open_keyboard().ok();
                                        }
                                        if let Some(kb) = guard.as_mut() {
                                            let _ = apply_keymap_preset_kb(kb, &prev_km);
                                        }
                                    }
                                }
                            }
                            last_applied_keymap = None;
                        }
                    }
                }
            }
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
    valve_step_aside(app, crate::valve_gsi::ValveGame::Cs2);
    valve_step_aside(app, crate::valve_gsi::ValveGame::Dota2);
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
    valve_step_aside(&app, crate::valve_gsi::ValveGame::Cs2);
    valve_step_aside(&app, crate::valve_gsi::ValveGame::Dota2);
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
    let cs2 = state.cs2.lock().unwrap().as_ref().is_some_and(|h| !h.step_aside.load(Relaxed));
    if cs2 && state.cs2_live.load(Relaxed) {
        return Some(Playing { kind: "cs2", label: "Counter-Strike 2 match".into() });
    }
    let dota2 = state.dota2.lock().unwrap().as_ref().is_some_and(|h| !h.step_aside.load(Relaxed));
    if dota2 && state.dota2_live.load(Relaxed) {
        return Some(Playing { kind: "dota2", label: "Dota 2 match".into() });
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
        Some("cs2") => valve_step_aside(&a, crate::valve_gsi::ValveGame::Cs2),
        Some("dota2") => valve_step_aside(&a, crate::valve_gsi::ValveGame::Dota2),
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

#[derive(Debug, Clone, Serialize)]
pub struct Presets {
    animations: Vec<AnimPreset>,
    perkey: Vec<PerkeyPreset>,
    audio: Vec<AudioPreset>,
    keymap: Vec<KeymapMacroPreset>,
    league: Vec<LeaguePreset>,
    cs2: Vec<crate::valve_gsi::Cs2Preset>,
    dota2: Vec<crate::valve_gsi::Dota2Preset>,
    /// The ready-made League setups (not saved, not deletable).
    league_ready: Vec<LeaguePreset>,
    cs2_ready: Vec<crate::valve_gsi::Cs2Preset>,
    dota2_ready: Vec<crate::valve_gsi::Dota2Preset>,
    /// The ready-made animations (not saved, not deletable).
    animations_ready: Vec<AnimPreset>,
}

fn presets(c: &AppConfig) -> Presets {
    Presets {
        animations: c.anim_presets.clone(),
        perkey: c.perkey_presets.clone(),
        audio: c.audio_presets.clone(),
        keymap: c.keymap_presets.clone(),
        league: c.league_presets.clone(),
        cs2: c.cs2_presets.clone(),
        dota2: c.dota2_presets.clone(),
        animations_ready: anim::ready_made().into_iter().map(|(name, settings)| AnimPreset { name: name.into(), swatch: settings.colors.clone(), settings }).collect(),
        league_ready: gamelight::ready_made()
            .into_iter()
            .map(|(name, setup)| LeaguePreset { name: name.into(), setup })
            .collect(),
        cs2_ready: crate::valve_gsi::cs2_ready_made()
            .into_iter()
            .map(|(name, setup)| crate::valve_gsi::Cs2Preset { name: name.into(), setup })
            .collect(),
        dota2_ready: crate::valve_gsi::dota2_ready_made()
            .into_iter()
            .map(|(name, setup)| crate::valve_gsi::Dota2Preset { name: name.into(), setup })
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

#[tauri::command]
pub fn preset_delete(app: AppHandle, kind: String, name: String) -> Result<Presets, String> {
    let n = name.to_lowercase();
    with_config(&app, |c| {
        match kind.as_str() {
            "animation" => c.anim_presets.retain(|p| p.name.to_lowercase() != n),
            "perkey" => c.perkey_presets.retain(|p| p.name.to_lowercase() != n),
            "audio" => c.audio_presets.retain(|p| p.name.to_lowercase() != n),
            "keymap" => c.keymap_presets.retain(|p| p.name.to_lowercase() != n),
            "league" => c.league_presets.retain(|p| p.name.to_lowercase() != n),
            "cs2" => c.cs2_presets.retain(|p| p.name.to_lowercase() != n),
            "dota2" => c.dota2_presets.retain(|p| p.name.to_lowercase() != n),
            _ => return Err(format!("unknown preset kind {kind}")),
        }
        Ok(presets(c))
    })
}

/// Save the keyboard's current base/Fn keymaps and macro store under a preset name.
#[tauri::command]
pub async fn keymap_preset_save(app: AppHandle, state: tauri::State<'_, AppState>, name: String) -> Result<Presets, String> {
    let name = clean_name(&name)?;
    let preset = crate::with_kb(state, move |kb| capture_keymap_preset_kb(kb, &name)).await?;
    Ok(with_config(&app, |c| {
        upsert(&mut c.keymap_presets, preset, |p| &p.name);
        presets(c)
    }))
}

/// Write a saved keymap + macro preset directly to the keyboard's flash memory.
#[tauri::command]
pub async fn keymap_preset_apply(app: AppHandle, state: tauri::State<'_, AppState>, name: String) -> Result<crate::Snapshot, String> {
    let preset = {
        let app_state = app.state::<AppState>();
        let cfg = app_state.config.lock().unwrap();
        cfg.keymap_presets
            .iter()
            .find(|p| p.name.eq_ignore_ascii_case(&name))
            .cloned()
            .ok_or_else(|| format!("Keymap preset '{name}' not found"))?
    };
    crate::with_kb(state, move |kb| {
        apply_keymap_preset_kb(kb, &preset).map_err(crate::device::DeviceError)?;
        let base = crate::entries(&kb.get_matrix(0)?);
        let fn_layer = crate::entries(&kb.get_matrix(1)?);
        let macros = crate::macros_view(&kb.get_macro_store()?);
        Ok(crate::Snapshot {
            keymap: Some(vec![base, fn_layer]),
            macros: Some(macros),
            ..Default::default()
        })
    })
    .await
}

// ------------------------------------------------------------ .zeluxpreset export & import

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LightingPresetGroup {
    #[serde(default)]
    pub perkey: Vec<PerkeyPreset>,
    #[serde(default)]
    pub animations: Vec<AnimPreset>,
    #[serde(default)]
    pub audio: Vec<AudioPreset>,
    #[serde(default)]
    pub league: Vec<LeaguePreset>,
    #[serde(default)]
    pub cs2: Vec<crate::valve_gsi::Cs2Preset>,
    #[serde(default)]
    pub dota2: Vec<crate::valve_gsi::Dota2Preset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ZeluxPresetBundle {
    pub version: u32,
    #[serde(default)]
    pub lighting: Option<LightingPresetGroup>,
    #[serde(default)]
    pub keymap: Option<Vec<KeymapMacroPreset>>,
    #[serde(default)]
    pub studio: Option<Vec<crate::studio::Composition>>,
}

#[derive(Debug, Clone, Serialize, Default, PartialEq, Eq)]
pub struct BundleCounts {
    pub lighting: usize,
    pub perkey: usize,
    pub animations: usize,
    pub audio: usize,
    pub league: usize,
    pub cs2: usize,
    pub dota2: usize,
    pub keymap: usize,
    pub studio: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct BundleInspect {
    pub counts: BundleCounts,
    pub conflicts: BundleCounts,
}

#[derive(Debug, Clone, Serialize)]
pub struct BundleImportResult {
    pub imported: BundleCounts,
    pub presets: Presets,
    pub studio: Vec<String>,
    pub applied_keymap: Option<String>,
    pub keymap_warning: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConflictPolicy {
    Keep,
    Replace,
}

impl ConflictPolicy {
    fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "keep" => Ok(Self::Keep),
            "replace" => Ok(Self::Replace),
            other => Err(format!("Unknown conflict policy: {other}")),
        }
    }
}

fn unique_name(existing: &[String], base: &str) -> String {
    let trimmed = base.trim();
    if !existing.iter().any(|x| x.eq_ignore_ascii_case(trimmed)) {
        return trimmed.to_string();
    }
    let mut n = 2usize;
    loop {
        let candidate = format!("{trimmed} ({n})");
        if !existing.iter().any(|x| x.eq_ignore_ascii_case(&candidate)) {
            return candidate;
        }
        n += 1;
    }
}

fn merge_list<T: Clone>(
    target: &mut Vec<T>,
    incoming: Vec<T>,
    policy: ConflictPolicy,
    name_of: impl Fn(&T) -> &str,
    set_name: impl Fn(&mut T, String),
) -> (usize, Option<String>) {
    let mut count = 0;
    let mut first_name = None;
    for mut item in incoming {
        let orig = name_of(&item).trim().to_string();
        if orig.is_empty() {
            continue;
        }
        let final_name = match policy {
            ConflictPolicy::Replace => {
                set_name(&mut item, orig.clone());
                upsert(target, item, &name_of);
                orig
            }
            ConflictPolicy::Keep => {
                let names: Vec<String> = target.iter().map(|x| name_of(x).to_string()).collect();
                let next_name = unique_name(&names, &orig);
                set_name(&mut item, next_name.clone());
                target.push(item);
                target.sort_by_key(|x| name_of(x).to_lowercase());
                next_name
            }
        };
        if first_name.is_none() {
            first_name = Some(final_name);
        }
        count += 1;
    }
    (count, first_name)
}

fn build_bundle(c: &AppConfig, studio_items: Vec<crate::studio::Composition>, cats: &[String]) -> ZeluxPresetBundle {
    let want = |k: &str| cats.iter().any(|x| x == k);
    ZeluxPresetBundle {
        version: 1,
        lighting: want("lighting").then(|| LightingPresetGroup {
            perkey: c.perkey_presets.clone(),
            animations: c.anim_presets.clone(),
            audio: c.audio_presets.clone(),
            league: c.league_presets.clone(),
            cs2: c.cs2_presets.clone(),
            dota2: c.dota2_presets.clone(),
        }),
        keymap: want("keymap").then(|| c.keymap_presets.clone()),
        studio: want("studio").then_some(studio_items),
    }
}

fn count_bundle(bundle: &ZeluxPresetBundle) -> BundleCounts {
    let l = bundle.lighting.as_ref();
    let perkey = l.map_or(0, |x| x.perkey.len());
    let animations = l.map_or(0, |x| x.animations.len());
    let audio = l.map_or(0, |x| x.audio.len());
    let league = l.map_or(0, |x| x.league.len());
    let cs2 = l.map_or(0, |x| x.cs2.len());
    let dota2 = l.map_or(0, |x| x.dota2.len());
    BundleCounts {
        lighting: perkey + animations + audio + league + cs2 + dota2,
        perkey,
        animations,
        audio,
        league,
        cs2,
        dota2,
        keymap: bundle.keymap.as_ref().map_or(0, |x| x.len()),
        studio: bundle.studio.as_ref().map_or(0, |x| x.len()),
    }
}

fn read_bundle_file(path: &str) -> Result<ZeluxPresetBundle, String> {
    let file = PathBuf::from(path);
    let meta = std::fs::symlink_metadata(&file).map_err(|e| e.to_string())?;
    if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 16 * 1024 * 1024 {
        return Err("Choose a regular .zeluxpreset file up to 16 MiB".into());
    }
    let bytes = std::fs::read(&file).map_err(|e| e.to_string())?;
    let bundle: ZeluxPresetBundle = serde_json::from_slice(&bytes).map_err(|e| format!("Invalid .zeluxpreset file: {e}"))?;
    if bundle.version != 1 {
        return Err(format!("Unsupported preset bundle version {}", bundle.version));
    }
    Ok(bundle)
}

fn merge_bundle_into_config(
    cfg: &mut AppConfig,
    existing_studio: &[String],
    bundle: ZeluxPresetBundle,
    cats: &[String],
    policy: ConflictPolicy,
) -> Result<(BundleCounts, Vec<crate::studio::Composition>, Option<String>), String> {
    let want = |k: &str| cats.iter().any(|x| x == k);
    let mut imported = BundleCounts::default();
    let mut first_keymap = None;

    if want("lighting")
        && let Some(l) = bundle.lighting
    {
        for p in &l.perkey {
            if p.colors.len() != crate::protocol::MATRIX_LEN {
                return Err(format!("Per-key preset '{}' must have 126 colours", p.name));
            }
        }
        for a in &l.animations {
            if a.settings.colors.is_empty() || a.settings.colors.len() > 7 {
                return Err(format!("Animation preset '{}' needs 1–7 colours", a.name));
            }
        }
        for a in &l.audio {
            if a.settings.colors.len() > 7 {
                return Err(format!("Audio preset '{}' takes at most 7 colours", a.name));
            }
        }
        imported.perkey = merge_list(&mut cfg.perkey_presets, l.perkey, policy, |p| &p.name, |p, n| p.name = n).0;
        imported.animations = merge_list(&mut cfg.anim_presets, l.animations, policy, |p| &p.name, |p, n| p.name = n).0;
        imported.audio = merge_list(&mut cfg.audio_presets, l.audio, policy, |p| &p.name, |p, n| p.name = n).0;
        imported.league = merge_list(&mut cfg.league_presets, l.league, policy, |p| &p.name, |p, n| p.name = n).0;
        imported.cs2 = merge_list(&mut cfg.cs2_presets, l.cs2, policy, |p| &p.name, |p, n| p.name = n).0;
        imported.dota2 = merge_list(&mut cfg.dota2_presets, l.dota2, policy, |p| &p.name, |p, n| p.name = n).0;
        imported.lighting = imported.perkey + imported.animations + imported.audio + imported.league + imported.cs2 + imported.dota2;
    }

    if want("keymap")
        && let Some(km) = bundle.keymap
    {
        for k in &km {
            if k.keymap.len() < 2 || k.keymap[0].len() != crate::protocol::MATRIX_LEN || k.keymap[1].len() != crate::protocol::MATRIX_LEN {
                return Err(format!("Keymap preset '{}' has invalid matrix dimensions", k.name));
            }
        }
        let (count, first) = merge_list(&mut cfg.keymap_presets, km, policy, |p| &p.name, |p, n| p.name = n);
        imported.keymap = count;
        first_keymap = first;
    }

    let mut studio_to_write = Vec::new();
    if want("studio")
        && let Some(comps) = bundle.studio
    {
        let mut names = existing_studio.to_vec();
        for mut comp in comps {
            comp.frames()?;
            let raw = comp.name.trim().to_string();
            if raw.is_empty() || raw.chars().any(|c| c == '/' || c == '\\' || c == ':') {
                continue;
            }
            let final_name = match policy {
                ConflictPolicy::Replace => raw,
                ConflictPolicy::Keep => {
                    let u = unique_name(&names, &raw);
                    names.push(u.clone());
                    u
                }
            };
            comp.name = final_name;
            studio_to_write.push(comp);
        }
        imported.studio = studio_to_write.len();
    }

    Ok((imported, studio_to_write, first_keymap))
}

#[tauri::command]
pub fn presets_export_bundle(app: AppHandle, path: String, categories: Vec<String>) -> Result<BundleCounts, String> {
    let target = PathBuf::from(&path);
    if std::fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("Export path cannot be a symbolic link".into());
    }
    let studio_items = if categories.iter().any(|c| c == "studio") {
        let mut out = Vec::new();
        for name in studio_list(app.clone())? {
            if let Ok(comp) = resolve_studio_composition(&app, Some(name), None) {
                out.push(comp);
            }
        }
        out
    } else {
        Vec::new()
    };
    let bundle = {
        let state = app.state::<AppState>();
        let cfg = state.config.lock().unwrap();
        build_bundle(&cfg, studio_items, &categories)
    };
    let counts = count_bundle(&bundle);
    let data = serde_json::to_vec_pretty(&bundle).map_err(|e| e.to_string())?;
    std::fs::write(target, data).map_err(|e| e.to_string())?;
    Ok(counts)
}

#[tauri::command]
pub fn presets_inspect_bundle(app: AppHandle, path: String) -> Result<BundleInspect, String> {
    let bundle = read_bundle_file(&path)?;
    let counts = count_bundle(&bundle);
    let studio_names = studio_list(app.clone()).unwrap_or_default();
    let state = app.state::<AppState>();
    let cfg = state.config.lock().unwrap();
    let has = |names: &[String], target: &str| names.iter().any(|n| n.eq_ignore_ascii_case(target.trim()));

    let mut conflicts = BundleCounts::default();
    if let Some(l) = &bundle.lighting {
        let pk: Vec<String> = cfg.perkey_presets.iter().map(|x| x.name.clone()).collect();
        let an: Vec<String> = cfg.anim_presets.iter().map(|x| x.name.clone()).collect();
        let au: Vec<String> = cfg.audio_presets.iter().map(|x| x.name.clone()).collect();
        let lg: Vec<String> = cfg.league_presets.iter().map(|x| x.name.clone()).collect();
        let c2: Vec<String> = cfg.cs2_presets.iter().map(|x| x.name.clone()).collect();
        let d2: Vec<String> = cfg.dota2_presets.iter().map(|x| x.name.clone()).collect();
        conflicts.perkey = l.perkey.iter().filter(|x| has(&pk, &x.name)).count();
        conflicts.animations = l.animations.iter().filter(|x| has(&an, &x.name)).count();
        conflicts.audio = l.audio.iter().filter(|x| has(&au, &x.name)).count();
        conflicts.league = l.league.iter().filter(|x| has(&lg, &x.name)).count();
        conflicts.cs2 = l.cs2.iter().filter(|x| has(&c2, &x.name)).count();
        conflicts.dota2 = l.dota2.iter().filter(|x| has(&d2, &x.name)).count();
        conflicts.lighting = conflicts.perkey + conflicts.animations + conflicts.audio + conflicts.league + conflicts.cs2 + conflicts.dota2;
    }
    if let Some(km) = &bundle.keymap {
        let names: Vec<String> = cfg.keymap_presets.iter().map(|x| x.name.clone()).collect();
        conflicts.keymap = km.iter().filter(|x| has(&names, &x.name)).count();
    }
    if let Some(st) = &bundle.studio {
        conflicts.studio = st.iter().filter(|x| has(&studio_names, &x.name)).count();
    }
    Ok(BundleInspect { counts, conflicts })
}

#[tauri::command]
pub async fn presets_import_bundle(
    app: AppHandle,
    path: String,
    categories: Vec<String>,
    conflict: String,
) -> Result<BundleImportResult, String> {
    let policy = ConflictPolicy::parse(&conflict)?;
    let bundle = read_bundle_file(&path)?;
    let existing_studio = studio_list(app.clone())?;
    let (imported, studio_to_write, first_keymap_name) = {
        let state = app.state::<AppState>();
        let mut cfg = state.config.lock().unwrap();
        let (counts, studios, first_km) = merge_bundle_into_config(&mut cfg, &existing_studio, bundle, &categories, policy)?;
        save_config(&app, &cfg);
        (counts, studios, first_km)
    };
    for comp in studio_to_write {
        studio_save(app.clone(), comp)?;
    }

    let mut applied_keymap = None;
    let mut keymap_warning = None;
    if let Some(km_name) = first_keymap_name {
        let preset_opt = app.state::<AppState>().config.lock().unwrap().keymap_presets.iter().find(|p| p.name == km_name).cloned();
        if let Some(preset) = preset_opt {
            let app2 = app.clone();
            let res = tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
                if crate::win::vendor_app_running() {
                    return Err("Close the official AULA app before writing keys/macros to the keyboard".into());
                }
                let state = app2.state::<AppState>();
                let mut guard = state.kb.lock().map_err(|_| "Keyboard lock poisoned".to_string())?;
                if guard.is_none() {
                    *guard = Some(crate::open_keyboard().map_err(|e| e.to_string())?);
                }
                let kb = guard.as_mut().unwrap();
                if let Err(e) = apply_keymap_preset_kb(kb, &preset) {
                    *guard = None;
                    return Err(e);
                }
                Ok(())
            })
            .await
            .map_err(|e| e.to_string())?;
            match res {
                Ok(()) => applied_keymap = Some(km_name),
                Err(w) => keymap_warning = Some(w),
            }
        }
    }

    Ok(BundleImportResult {
        imported,
        presets: presets_get(app.clone()),
        studio: studio_list(app)?,
        applied_keymap,
        keymap_warning,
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
    let cs2 = state.cs2.lock().unwrap().take();
    if let Some(h) = cs2 {
        h.stop();
    }
    let dota2 = state.dota2.lock().unwrap().take();
    if let Some(h) = dota2 {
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
    let cs2_on = app.state::<AppState>().config.lock().unwrap().cs2_on;
    let dota2_on = app.state::<AppState>().config.lock().unwrap().dota2_on;
    if cs2_on {
        start_valve(app, crate::valve_gsi::ValveGame::Cs2);
    }
    if dota2_on {
        start_valve(app, crate::valve_gsi::ValveGame::Dota2);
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

// ------------------------------------------------------------ Valve GSI (CS2 & Dota 2)

#[derive(Serialize, Clone)]
pub struct Cs2State {
    pub on: bool,
    pub setup: crate::valve_gsi::Cs2Setup,
    pub live: bool,
    pub status: Option<String>,
    pub cfg: crate::valve_gsi::ValveCfgStatus,
}

#[derive(Serialize, Clone)]
pub struct Dota2State {
    pub on: bool,
    pub setup: crate::valve_gsi::Dota2Setup,
    pub live: bool,
    pub status: Option<String>,
    pub cfg: crate::valve_gsi::ValveCfgStatus,
}

fn cs2_state(app: &AppHandle) -> Cs2State {
    let state = app.state::<AppState>();
    let c = state.config.lock().unwrap();
    let cfg = crate::valve_gsi::cfg_status(
        crate::valve_gsi::ValveGame::Cs2,
        c.cs2_setup.port,
        c.cs2_cfg_dir.as_deref().map(std::path::Path::new),
    );
    Cs2State {
        on: c.cs2_on,
        setup: c.cs2_setup.clone(),
        live: state.cs2_live.load(std::sync::atomic::Ordering::Relaxed),
        status: state.cs2_status.lock().unwrap().clone(),
        cfg,
    }
}

fn dota2_state(app: &AppHandle) -> Dota2State {
    let state = app.state::<AppState>();
    let c = state.config.lock().unwrap();
    let cfg = crate::valve_gsi::cfg_status(
        crate::valve_gsi::ValveGame::Dota2,
        c.dota2_setup.port,
        c.dota2_cfg_dir.as_deref().map(std::path::Path::new),
    );
    Dota2State {
        on: c.dota2_on,
        setup: c.dota2_setup.clone(),
        live: state.dota2_live.load(std::sync::atomic::Ordering::Relaxed),
        status: state.dota2_status.lock().unwrap().clone(),
        cfg,
    }
}

fn notify_valve(app: &AppHandle, game: crate::valve_gsi::ValveGame) {
    match game {
        crate::valve_gsi::ValveGame::Cs2 => {
            let _ = app.emit("cs2-state", cs2_state(app));
        }
        crate::valve_gsi::ValveGame::Dota2 => {
            let _ = app.emit("dota2-state", dota2_state(app));
        }
    }
}

pub fn valve_step_aside(app: &AppHandle, game: crate::valve_gsi::ValveGame) {
    let state = app.state::<AppState>();
    let (slot, resume) = match game {
        crate::valve_gsi::ValveGame::Cs2 => (&state.cs2, &state.cs2_resume),
        crate::valve_gsi::ValveGame::Dota2 => (&state.dota2, &state.dota2_resume),
    };
    if let Some(h) = slot.lock().unwrap().as_ref() {
        h.step_aside.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    *resume.lock().unwrap() = None;
    notify_valve(app, game);
}

fn valve_take(app: &AppHandle, game: crate::valve_gsi::ValveGame) -> bool {
    use crate::device::Mode;
    let state = app.state::<AppState>();
    let (live_flag, status_lock, resume_lock) = match game {
        crate::valve_gsi::ValveGame::Cs2 => (&state.cs2_live, &state.cs2_status, &state.cs2_resume),
        crate::valve_gsi::ValveGame::Dota2 => (&state.dota2_live, &state.dota2_status, &state.dota2_resume),
    };
    live_flag.store(true, std::sync::atomic::Ordering::Relaxed);
    let mode = {
        let mut kb = state.kb.lock().unwrap();
        if kb.is_none() {
            *kb = crate::open_keyboard().ok();
        }
        kb.as_ref().map(|k| k.mode)
    };
    let status = match mode {
        None => Some("Can't reach the keyboard, so this match isn't lit.".to_string()),
        Some(Mode::Bluetooth) => Some("Game lighting needs the USB cable or the 2.4G dongle.".to_string()),
        Some(_) => None,
    };
    let take = status.is_none();
    *status_lock.lock().unwrap() = status;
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
        *resume_lock.lock().unwrap() = resume;
    }
    notify_valve(app, game);
    take
}

fn valve_give_back(app: &AppHandle, game: crate::valve_gsi::ValveGame) {
    let state = app.state::<AppState>();
    let (live_flag, status_lock, resume_lock, err_event) = match game {
        crate::valve_gsi::ValveGame::Cs2 => (&state.cs2_live, &state.cs2_status, &state.cs2_resume, "cs2-error"),
        crate::valve_gsi::ValveGame::Dota2 => (&state.dota2_live, &state.dota2_status, &state.dota2_resume, "dota2-error"),
    };
    live_flag.store(false, std::sync::atomic::Ordering::Relaxed);
    *status_lock.lock().unwrap() = None;
    let resume = resume_lock.lock().unwrap().take();
    match resume {
        Some(Resume::Animation) => start_animation(app),
        Some(Resume::Audio(s)) => {
            if let Err(e) = crate::start_audio(app, s) {
                let _ = app.emit(err_event, e);
            }
        }
        None => {}
    }
    notify_valve(app, game);
}

fn start_valve(app: &AppHandle, game: crate::valve_gsi::ValveGame) {
    use crate::valve_gsi::{run::GameSetup, ValveGame};
    let state = app.state::<AppState>();
    let slot = match game {
        ValveGame::Cs2 => &state.cs2,
        ValveGame::Dota2 => &state.dota2,
    };
    let mut guard = slot.lock().unwrap();
    if guard.is_some() {
        return;
    }
    let setup = {
        let c = state.config.lock().unwrap();
        match game {
            ValveGame::Cs2 => GameSetup::Cs2(c.cs2_setup.clone()),
            ValveGame::Dota2 => GameSetup::Dota2(c.dota2_setup.clone()),
        }
    };
    let app2 = app.clone();
    let frame_ev = match game {
        ValveGame::Cs2 => "cs2-frame",
        ValveGame::Dota2 => "dota2-frame",
    };
    let err_ev = match game {
        ValveGame::Cs2 => "cs2-error",
        ValveGame::Dota2 => "dota2-error",
    };
    *guard = Some(crate::valve_gsi::run::start(state.kb.clone(), crate::open_keyboard, setup, move |ev| {
        use crate::valve_gsi::run::Event;
        match ev {
            Event::Started => return valve_take(&app2, game),
            Event::Ended => valve_give_back(&app2, game),
            Event::Frame(keys) => {
                let _ = app2.emit(frame_ev, keys);
            }
            Event::Error(e) => {
                let state = app2.state::<AppState>();
                let status_lock = match game {
                    ValveGame::Cs2 => &state.cs2_status,
                    ValveGame::Dota2 => &state.dota2_status,
                };
                *status_lock.lock().unwrap() = Some(e.clone());
                notify_valve(&app2, game);
                let _ = app2.emit(err_ev, e);
            }
        }
        true
    }));
}

fn stop_valve(app: &AppHandle, game: crate::valve_gsi::ValveGame) {
    let state = app.state::<AppState>();
    let (slot, live_flag, status_lock) = match game {
        crate::valve_gsi::ValveGame::Cs2 => (&state.cs2, &state.cs2_live, &state.cs2_status),
        crate::valve_gsi::ValveGame::Dota2 => (&state.dota2, &state.dota2_live, &state.dota2_status),
    };
    let handle = slot.lock().unwrap().take();
    if let Some(h) = handle {
        h.stop();
    }
    *status_lock.lock().unwrap() = None;
    if live_flag.load(std::sync::atomic::Ordering::Relaxed) {
        valve_give_back(app, game);
    } else {
        notify_valve(app, game);
    }
}

#[tauri::command]
pub fn cs2_get(app: AppHandle) -> Cs2State {
    cs2_state(&app)
}

#[tauri::command]
pub async fn cs2_set(app: AppHandle, on: Option<bool>, setup: Option<crate::valve_gsi::Cs2Setup>) -> Result<Cs2State, String> {
    with_config(&app, |c| {
        if let Some(v) = on {
            c.cs2_on = v;
        }
        if let Some(s) = &setup {
            c.cs2_setup = s.clone();
        }
    });
    if let Some(s) = setup {
        if let Some(h) = app.state::<AppState>().cs2.lock().unwrap().as_ref() {
            *h.setup.lock().unwrap() = crate::valve_gsi::run::GameSetup::Cs2(s);
        }
    }
    if let Some(v) = on {
        let a = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if v {
                start_valve(&a, crate::valve_gsi::ValveGame::Cs2);
            } else {
                stop_valve(&a, crate::valve_gsi::ValveGame::Cs2);
            }
        })
        .await
        .map_err(|e| e.to_string())?;
    }
    notify_valve(&app, crate::valve_gsi::ValveGame::Cs2);
    Ok(cs2_state(&app))
}

#[tauri::command]
pub fn cs2_preset_save(app: AppHandle, name: String, setup: crate::valve_gsi::Cs2Setup) -> Result<Presets, String> {
    let name = clean_name(&name)?;
    Ok(with_config(&app, |c| {
        upsert(&mut c.cs2_presets, crate::valve_gsi::Cs2Preset { name, setup }, |p| &p.name);
        presets(c)
    }))
}

#[tauri::command]
pub fn dota2_get(app: AppHandle) -> Dota2State {
    dota2_state(&app)
}

#[tauri::command]
pub async fn dota2_set(app: AppHandle, on: Option<bool>, setup: Option<crate::valve_gsi::Dota2Setup>) -> Result<Dota2State, String> {
    with_config(&app, |c| {
        if let Some(v) = on {
            c.dota2_on = v;
        }
        if let Some(s) = &setup {
            c.dota2_setup = s.clone();
        }
    });
    if let Some(s) = setup {
        if let Some(h) = app.state::<AppState>().dota2.lock().unwrap().as_ref() {
            *h.setup.lock().unwrap() = crate::valve_gsi::run::GameSetup::Dota2(s);
        }
    }
    if let Some(v) = on {
        let a = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            if v {
                start_valve(&a, crate::valve_gsi::ValveGame::Dota2);
            } else {
                stop_valve(&a, crate::valve_gsi::ValveGame::Dota2);
            }
        })
        .await
        .map_err(|e| e.to_string())?;
    }
    notify_valve(&app, crate::valve_gsi::ValveGame::Dota2);
    Ok(dota2_state(&app))
}

#[tauri::command]
pub fn dota2_preset_save(app: AppHandle, name: String, setup: crate::valve_gsi::Dota2Setup) -> Result<Presets, String> {
    let name = clean_name(&name)?;
    Ok(with_config(&app, |c| {
        upsert(&mut c.dota2_presets, crate::valve_gsi::Dota2Preset { name, setup }, |p| &p.name);
        presets(c)
    }))
}

#[tauri::command]
pub fn valve_cfg_status(app: AppHandle, game: crate::valve_gsi::ValveGame) -> crate::valve_gsi::ValveCfgStatus {
    let state = app.state::<AppState>();
    let c = state.config.lock().unwrap();
    let (port, custom) = match game {
        crate::valve_gsi::ValveGame::Cs2 => (c.cs2_setup.port, c.cs2_cfg_dir.as_deref()),
        crate::valve_gsi::ValveGame::Dota2 => (c.dota2_setup.port, c.dota2_cfg_dir.as_deref()),
    };
    crate::valve_gsi::cfg_status(game, port, custom.map(std::path::Path::new))
}

#[tauri::command]
pub fn valve_cfg_install(
    app: AppHandle,
    game: crate::valve_gsi::ValveGame,
    custom_dir: Option<String>,
) -> Result<crate::valve_gsi::ValveCfgStatus, String> {
    let port = {
        let state = app.state::<AppState>();
        let c = state.config.lock().unwrap();
        match game {
            crate::valve_gsi::ValveGame::Cs2 => c.cs2_setup.port,
            crate::valve_gsi::ValveGame::Dota2 => c.dota2_setup.port,
        }
    };
    let dir = match custom_dir {
        Some(ref p) => std::path::PathBuf::from(p),
        None => crate::valve_gsi::detect_game_cfg_dir(game).ok_or_else(|| {
            "Could not locate Steam game folder automatically. Use Browse game folder instead.".to_string()
        })?,
    };
    let status = crate::valve_gsi::install_cfg(game, &dir, port)?;
    with_config(&app, |c| match game {
        crate::valve_gsi::ValveGame::Cs2 => c.cs2_cfg_dir = status.game_dir.clone(),
        crate::valve_gsi::ValveGame::Dota2 => c.dota2_cfg_dir = status.game_dir.clone(),
    });
    notify_valve(&app, game);
    Ok(status)
}

#[tauri::command]
pub fn valve_cfg_text(app: AppHandle, game: crate::valve_gsi::ValveGame) -> String {
    let state = app.state::<AppState>();
    let c = state.config.lock().unwrap();
    let port = match game {
        crate::valve_gsi::ValveGame::Cs2 => c.cs2_setup.port,
        crate::valve_gsi::ValveGame::Dota2 => c.dota2_setup.port,
    };
    crate::valve_gsi::generate_cfg(game, port)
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

    #[test]
    fn old_app_profile_with_composition_migrates_compatibly() {
        let legacy: AppProfile = serde_json::from_str(r#"{"process":"Code.exe","composition":"Focus","enabled":true}"#).unwrap();
        assert_eq!(legacy.effective_lighting(), AppLightingAction::Studio { name: "Focus".into() });
        assert_eq!(legacy.keymap_preset, None);
    }

    #[test]
    fn preset_bundle_merge_respects_keep_vs_replace_and_categories() {
        let mut cfg = AppConfig::default();
        cfg.perkey_presets.push(PerkeyPreset { name: "Gamer".into(), colors: vec![[1, 2, 3]; 126] });
        cfg.keymap_presets.push(KeymapMacroPreset {
            name: "FPS".into(),
            keymap: vec![vec![[0, 0, 0, 0]; 126], vec![[0, 0, 0, 0]; 126]],
            macro_store: vec![],
        });

        let incoming = ZeluxPresetBundle {
            version: 1,
            lighting: Some(LightingPresetGroup {
                perkey: vec![PerkeyPreset { name: "Gamer".into(), colors: vec![[9, 9, 9]; 126] }],
                ..Default::default()
            }),
            keymap: Some(vec![KeymapMacroPreset {
                name: "FPS".into(),
                keymap: vec![vec![[1, 0, 0, 4]; 126], vec![[0, 0, 0, 0]; 126]],
                macro_store: vec![0, 0, 0, 0],
            }]),
            studio: None,
        };

        // Keep existing: only lighting selected -> keymap skipped, perkey gets renamed
        let (counts, _, first_km) = merge_bundle_into_config(&mut cfg, &[], incoming.clone(), &["lighting".into()], ConflictPolicy::Keep).unwrap();
        assert_eq!(counts.perkey, 1);
        assert_eq!(counts.keymap, 0);
        assert_eq!(first_km, None);
        assert_eq!(cfg.perkey_presets.len(), 2);
        assert!(cfg.perkey_presets.iter().any(|p| p.name == "Gamer (2)" && p.colors[0] == [9, 9, 9]));
        assert!(cfg.perkey_presets.iter().any(|p| p.name == "Gamer" && p.colors[0] == [1, 2, 3]));

        // Replace existing on keymap
        let (counts2, _, first_km2) = merge_bundle_into_config(&mut cfg, &[], incoming, &["keymap".into()], ConflictPolicy::Replace).unwrap();
        assert_eq!(counts2.keymap, 1);
        assert_eq!(first_km2.as_deref(), Some("FPS"));
        assert_eq!(cfg.keymap_presets.len(), 1);
        assert_eq!(cfg.keymap_presets[0].keymap[0][0], [1, 0, 0, 4]);
    }

    #[test]
    fn preset_bundle_import_selects_imported_keymap_even_when_alpha_exists() {
        let mut cfg = AppConfig::default();
        cfg.keymap_presets.push(KeymapMacroPreset {
            name: "Alpha".into(),
            keymap: vec![vec![[0, 0, 0, 0]; 126], vec![[0, 0, 0, 0]; 126]],
            macro_store: vec![],
        });

        let zeta_bundle = ZeluxPresetBundle {
            version: 1,
            lighting: None,
            keymap: Some(vec![KeymapMacroPreset {
                name: "Zeta".into(),
                keymap: vec![vec![[1, 0, 0, 4]; 126], vec![[0, 0, 0, 0]; 126]],
                macro_store: vec![],
            }]),
            studio: None,
        };

        // Even though "Alpha" sorts before "Zeta", Keep returns "Zeta" as the imported keymap
        let (counts, _, first_km) =
            merge_bundle_into_config(&mut cfg, &[], zeta_bundle.clone(), &["keymap".into()], ConflictPolicy::Keep).unwrap();
        assert_eq!(counts.keymap, 1);
        assert_eq!(first_km.as_deref(), Some("Zeta"));
        assert_eq!(cfg.keymap_presets[0].name, "Alpha");

        // Importing "Zeta" again with Keep renames to "Zeta (2)" and returns "Zeta (2)"
        let (_, _, first_km_dup) =
            merge_bundle_into_config(&mut cfg, &[], zeta_bundle, &["keymap".into()], ConflictPolicy::Keep).unwrap();
        assert_eq!(first_km_dup.as_deref(), Some("Zeta (2)"));
    }

    #[test]
    fn hw_restore_orders_led_before_custom_only_for_custom_effect() {
        let mut custom_led = crate::protocol::LedConfig::parse(&crate::protocol::factory::led()).unwrap();
        custom_led.set_effect(crate::protocol::CUSTOM_EFFECT);
        let custom_bytes = vec![7u8; crate::protocol::CUSTOM_LEN];

        let ops_custom = plan_hw_restore(Some(custom_led.clone()), Some(custom_bytes.clone()));
        assert_eq!(
            ops_custom,
            vec![HwRestoreOp::Led(custom_led), HwRestoreOp::Custom(custom_bytes.clone())]
        );

        let mut wave_led = crate::protocol::LedConfig::parse(&crate::protocol::factory::led()).unwrap();
        wave_led.set_effect(2);
        let ops_wave = plan_hw_restore(Some(wave_led.clone()), Some(custom_bytes.clone()));
        assert_eq!(
            ops_wave,
            vec![HwRestoreOp::Custom(custom_bytes), HwRestoreOp::Led(wave_led)]
        );
    }
}
