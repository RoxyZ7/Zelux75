import { invoke } from "@tauri-apps/api/core";

export type Rgb = [number, number, number];
export type Entry = [number, number, number, number];

export interface Key {
  index: number;
  name: string;
  label: string;
  /** x1, y1, x2, y2 in the official app's picture; all zero = not drawn */
  rect: [number, number, number, number];
}

export interface EffectInfo {
  hw: number;
  name: string;
  label: string;
  speed: boolean;
  color: boolean;
}

export interface EffectSlot {
  /** 0-9 */
  brightness: number;
  /** 0-4 */
  speed: number;
  /** 0-6 palette colour, 7 = multicolour */
  color: number;
}

export interface EffectView extends EffectInfo {
  slot: EffectSlot | null;
  palette: Rgb[] | null;
}

export interface DeviceSettings {
  side_mode: number;
  knob_mode: number;
  os_mode: number;
  win_lock: boolean;
  sleep: number;
}

export interface MacroView {
  name: string;
  events: string[];
  event_count: number;
}

/** What a command read or changed; absent fields are unchanged. */
export interface Snapshot {
  mode?: string | null;
  battery?: number | null;
  active_effect?: number | null;
  effects?: EffectView[] | null;
  device?: DeviceSettings | null;
  custom?: Rgb[] | null;
  keymap?: Entry[][] | null;
  factory_keymap?: Entry[][] | null;
  macros?: MacroView[] | null;
}

/** Everything the UI shows, once read from the keyboard. */
export interface Board {
  mode: string;
  battery: number | null;
  active_effect: number;
  effects: EffectView[];
  device: DeviceSettings;
  custom: Rgb[];
  keymap: Entry[][];
  factory_keymap: Entry[][];
  macros: MacroView[];
}

export function merge(board: Board | null, s: Snapshot): Board | null {
  const defined = Object.fromEntries(Object.entries(s).filter(([, v]) => v !== null && v !== undefined));
  if (!board) {
    return "effects" in defined && "keymap" in defined ? ({ battery: null, custom: [] as Rgb[], macros: [] as MacroView[], ...defined } as Board) : null;
  }
  return { ...board, ...defined };
}

export interface Catalog {
  keys: Key[];
  effects: EffectInfo[];
  colors: string[];
  side_modes: string[];
  knob_modes: string[];
  os_modes: string[];
  sleep_choices: number[];
  /** name, label, HID usage */
  hid: [string, string, number][];
  /** name, label, modifier bit */
  modifiers: [string, string, number][];
  layout: string;
}

export interface Status {
  devices: { mode: string; supported: boolean; name: string }[];
  vendor_app_running: boolean;
  connected: boolean;
  /** An AULA S75 Pro, by how it's connected; null when none is there. */
  s75: string | null;
}

export interface EffectChange {
  hw: number;
  brightness?: number;
  speed?: number;
  color?: number;
  rgb?: Rgb;
}

export interface DeviceChange {
  side_mode?: number;
  knob_mode?: number;
  os_mode?: number;
  win_lock?: boolean;
  sleep?: number;
}

export interface MacroSave {
  name: string;
  steps: string[];
  delay: number;
  key: [number, number] | null;
  mode: number;
  count: number;
}

export type AudioMode = "spectrum" | "mirror" | "ripple" | "pulse";

export interface AudioSettings {
  mode: AudioMode;
  /** 0.2 - 4.0 */
  gain: number;
  /** 0 - 9 */
  smoothness: number;
  /** Rainbow colours; off = your `colors`. */
  colorful: boolean;
  /** Kept for older saved settings: the first of `colors`. */
  color: Rgb;
  /** 1-7 colours, spread over the bands (used when not colourful). */
  colors: Rgb[];
  /** Output device to listen to; null = the Windows default. */
  device: string | null;
  /** 0.05 - 1: how bright the lights get at full level. */
  brightness: number;
}

/** One streamed frame: band levels (0..1) and the key colours shown. */
export interface AudioFrame {
  levels: number[];
  keys: [number, Rgb][];
  /** No sound arrived from the device for a second. */
  silent: boolean;
  device: string;
}

export type AnimKind = "stream" | "breathing" | "wave" | "sparkle" | "gradient" | "fire" | "ripple" | "aurora" | "comet" | "custom" | "image";

/** A frame of your own animation: every key's colour (by matrix index), shown and then faded. */
export interface CustomFrame {
  colors: Rgb[];
  hold_ms: number;
  fade_ms: number;
}
/** How a picture is laid over the board. */
export type ImageFit = "fill" | "fit" | "stretch";
export type AnimDirection = "right" | "left" | "up" | "down";

export interface AnimSettings {
  kind: AnimKind;
  /** 1-7 colours */
  colors: Rgb[];
  /** 0.1 - 3 */
  speed: number;
  /** 0.05 - 1 */
  brightness: number;
  direction: AnimDirection;
  /** For "image": the app's copy of the picture. */
  image: string | null;
  fit: ImageFit;
  /** For "custom": your frames, played in order and looped. */
  frames: CustomFrame[];
}

export interface ImageInfo {
  path: string;
  name: string;
  frames: number;
  seconds: number;
  colors: Rgb[];
}

export interface AnimState {
  running: boolean;
  settings: AnimSettings;
}

export interface AnimFrame {
  keys: [number, Rgb][];
  /** Paused because the computer is idle. */
  paused: boolean;
}

/** Which connection the app looks for. */
export type Connection = "auto" | "cable" | "dongle" | "bluetooth";

export interface AppSettings {
  start_with_windows: boolean;
  close_to_tray: boolean;
  auto_update: boolean;
  idle_pause_minutes: number;
  connection: Connection;
}

// ------------------------------------------------------------ League lighting

export type LeagueValue = "health" | "resource" | "gold" | "level" | "respawn";
export type EffectStyle = "flash" | "pulse" | "wave";
export type GameEventKind =
  | "kill"
  | "death"
  | "assist"
  | "firstblood"
  | "multikill"
  | "ace"
  | "dragon"
  | "herald"
  | "baron"
  | "turret"
  | "inhibitor"
  | "levelup"
  | "win"
  | "lose";

export interface LeagueBackground {
  kind: "off" | "solid" | "team";
  color: Rgb;
}

export interface LeagueBar {
  value: LeagueValue;
  /** Matrix indexes, filled in this order. */
  keys: number[];
  /** Black on a resource bar: the resource's own colour. */
  full: Rgb;
  empty: Rgb;
  reverse: boolean;
  /** Full amount, for gold. */
  max: number;
}

export interface LeagueDead {
  on: boolean;
  dim: Rgb;
  countdown_keys: number[];
  countdown: Rgb;
}

export interface LeagueEffect {
  event: GameEventKind;
  on: boolean;
  style: EffectStyle;
  /** null for a dragon: the drake's own colour. */
  color: Rgb | null;
  ms: number;
}

export interface LeagueSetup {
  background: LeagueBackground;
  bars: LeagueBar[];
  dead: LeagueDead;
  events: LeagueEffect[];
}

export interface LeagueState {
  on: boolean;
  setup: LeagueSetup;
  /** A match is running. */
  live: boolean;
  /** Why it isn't lighting the match. */
  status: string | null;
}

export type Cs2Value = "health" | "armor" | "ammo" | "money" | "bomb";
export type Cs2EventKind = "kill" | "headshot" | "death" | "bomb_planted" | "bomb_defused" | "bomb_exploded" | "round_win" | "round_lose";
export interface Cs2Bar { value: Cs2Value; keys: number[]; full: Rgb; empty: Rgb; reverse: boolean; max: number }
export interface Cs2Effect { event: Cs2EventKind; on: boolean; style: EffectStyle; color: Rgb; ms: number }
export interface Cs2Setup {
  port: number;
  background: LeagueBackground;
  bars: Cs2Bar[];
  dead: LeagueDead;
  flash_overlay: boolean;
  smoke_overlay: boolean;
  bomb_pulse: boolean;
  events: Cs2Effect[];
}
export interface Dota2ValueType { }
export type Dota2Value = "health" | "mana" | "gold" | "level" | "respawn";
export type Dota2EventKind = "kill" | "death" | "roshan" | "aegis" | "buyback" | "win" | "lose";
export interface Dota2Bar { value: Dota2Value; keys: number[]; full: Rgb; empty: Rgb; reverse: boolean; max: number }
export interface Dota2Effect { event: Dota2EventKind; on: boolean; style: EffectStyle; color: Rgb; ms: number }
export interface Dota2Setup {
  port: number;
  background: LeagueBackground;
  bars: Dota2Bar[];
  dead: LeagueDead;
  events: Dota2Effect[];
}
export interface ValveCfgStatus { installed: boolean; cfg_path: string | null; game_dir: string | null; port: number }
export interface Cs2State { on: boolean; setup: Cs2Setup; live: boolean; status: string | null; cfg: ValveCfgStatus }
export interface Dota2State { on: boolean; setup: Dota2Setup; live: boolean; status: string | null; cfg: ValveCfgStatus }

export interface KeymapMacroPreset {
  name: string;
  keymap: Entry[][];
  macro_store: number[];
}

export interface Presets {
  animations: { name: string; settings: AnimSettings; swatch: Rgb[] }[];
  perkey: { name: string; colors: Rgb[] }[];
  audio: { name: string; settings: AudioSettings }[];
  keymap: KeymapMacroPreset[];
  league: { name: string; setup: LeagueSetup }[];
  cs2: { name: string; setup: Cs2Setup }[];
  dota2: { name: string; setup: Dota2Setup }[];
  /** Ready-made animations that come with the app. */
  animations_ready: { name: string; settings: AnimSettings; swatch: Rgb[] }[];
  /** Ready-made League setups that come with the app. */
  league_ready: { name: string; setup: LeagueSetup }[];
  cs2_ready: { name: string; setup: Cs2Setup }[];
  dota2_ready: { name: string; setup: Dota2Setup }[];
}

export type DiscordIndicator = "in_voice" | "others_speaking" | "speaking" | "muted" | "deafened";
export type DiscordEvent = "notification" | "joined_voice" | "left_voice" | "user_joined" | "user_left";

export interface DiscordSetup {
  background: { kind: "off" | "solid"; color: Rgb };
  indicators: { indicator: DiscordIndicator; on: boolean; keys: number[]; color: Rgb }[];
  effects: { event: DiscordEvent; on: boolean; style: EffectStyle; color: Rgb; ms: number }[];
}

export interface DiscordVoice {
  in_voice: boolean;
  muted: boolean;
  deafened: boolean;
  speaking: boolean;
  others_speaking: number;
}

export interface DiscordState {
  on: boolean;
  status: string;
  voice: DiscordVoice;
  setup: DiscordSetup;
  client_id: string;
  has_secret: boolean;
  signed_in: boolean;
}

export interface DiscordChange {
  on?: boolean;
  setup?: DiscordSetup;
  clientId?: string;
  clientSecret?: string;
}

/** The stream lighting the keyboard; `kind` is also the page it belongs to. */
export interface Playing {
  kind: "league" | "cs2" | "dota2" | "animation" | "audio";
  label: string;
}

export interface ReadProgress {
  step: number;
  total: number;
  what: string;
}

export interface S75Lighting {
  mode: number;
  rgb: Rgb;
  colorful: boolean;
  /** 0-5 */
  brightness: number;
  /** 0-5 */
  speed: number;
  /** 0 left, 1 right, 2 up, 3 down */
  direction: number;
}

export interface S75Settings {
  win_lock: boolean;
  alt_f4_lock: boolean;
  alt_tab_lock: boolean;
  /** 0 while held, 1 toggle */
  fn_switch: number;
  /** 0 never, 1 one minute, 2 five, 3 thirty */
  sleep: number;
  /** 1-5 */
  response: number;
}

export interface ColorCalibration { red: number; green: number; blue: number }
export interface StudioLayer { name: string; visible: boolean; opacity: number; blend: "normal" | "add" | "screen" | "multiply" | "max"; mask: boolean[]; content: { type: "static"; color: Rgb } | { type: "frames"; frames: AnimFrame[] } }
export interface StudioComposition { version: number; name: string; layers: StudioLayer[] }
export interface StudioBootFrame { colors: Rgb[]; frame_count: number }
export type AppLightingAction =
  | { kind: "none" }
  | { kind: "studio"; name: string }
  | { kind: "perkey"; name: string }
  | { kind: "animation"; name: string }
  | { kind: "effect"; hw: number };
export type AppProfileFallback = "restore" | "keep";
export interface AppProfile {
  process: string;
  composition: string;
  enabled: boolean;
  lighting?: AppLightingAction;
  keymap_preset?: string | null;
}
export interface AppProfileActive { process: string; lighting: AppLightingAction; keymap_preset: string | null }
export interface AppProfilesState {
  on: boolean;
  fallback: AppProfileFallback;
  profiles: AppProfile[];
  active: AppProfileActive | null;
}
export interface RunningApp { process: string; title: string }
export type PresetCategory = "lighting" | "keymap" | "studio";
export type BundleConflict = "keep" | "replace";
export interface BundleCounts {
  lighting: number;
  perkey: number;
  animations: number;
  audio: number;
  league: number;
  cs2: number;
  dota2: number;
  keymap: number;
  studio: number;
}
export interface BundleInspect { counts: BundleCounts; conflicts: BundleCounts }
export interface BundleImportResult {
  imported: BundleCounts;
  presets: Presets;
  studio: string[];
  applied_keymap: string | null;
  keymap_warning: string | null;
}

/** What Lumen75 last set on the S75 Pro (it can't be read back). */
export interface S75Saved {
  lighting: S75Lighting;
  bar: number;
  settings: S75Settings;
  /** Per-key colours by key index (128 slots). */
  perkey: Rgb[];
  /** 0-5 */
  perkey_brightness: number;
  /** Remapped keys, base and Fn layer: [key index, entry]. */
  keymap: [[number, Entry][], [number, Entry][]];
  macros: S75Macro[];
}

export type S75Step =
  | { kind: "key_down"; usage: number }
  | { kind: "key_up"; usage: number }
  | { kind: "mouse_down"; button: number }
  | { kind: "mouse_up"; button: number }
  | { kind: "delay"; ms: number };

export interface S75Macro {
  name: string;
  steps: S75Step[];
  /** The steps as typed, to edit again. */
  text: string;
}

export interface S75Catalog {
  keys: Key[];
  /** mode, name, controls (1 brightness, 2 speed, 4 left/right, 8 up/down, 0x10 rainbow, 0x20 colour) */
  effects: [number, string, number][];
  bar_modes: [number, string][];
  sleep: [number, string][];
  hid: [string, string, number][];
  modifiers: [string, string, number][];
  media: [string, number][];
  mouse: [string, [number, number]][];
}

export interface S75State {
  connection: string | null;
  saved: S75Saved;
  catalog: S75Catalog;
}

/** The tables `readParts` can read. "lighting" also holds the device settings. */
export type ReadPart = "lighting" | "keymap" | "battery" | "custom" | "macros";

export const api = {
  calibrationTest: () => invoke<void>("calibration_test"),
  appProfilesGet: () => invoke<AppProfile[]>("app_profiles_get"),
  appProfilesSet: (profiles: AppProfile[]) => invoke<AppProfile[]>("app_profiles_set", { profiles }),
  appProfilesStateGet: () => invoke<AppProfilesState>("app_profiles_state_get"),
  appProfilesStateSet: (change: { on?: boolean; fallback?: AppProfileFallback; profiles?: AppProfile[] }) =>
    invoke<AppProfilesState>("app_profiles_state_set", change),
  listRunningProcesses: () => invoke<RunningApp[]>("list_running_processes"),
  scriptsList: () => invoke<string[]>("scripts_list"),
  scriptSave: (name: string, source: string) => invoke<void>("script_save", { name, source }),
  scriptPlay: (name: string) => invoke<void>("script_play", { name }),
  studioList: () => invoke<string[]>("studio_list"),
  studioLoad: (name: string) => invoke<StudioComposition>("studio_load", { name }),
  studioDelete: (name: string) => invoke<string[]>("studio_delete", { name }),
  studioSave: (composition: StudioComposition) => invoke<void>("studio_save", { composition }),
  studioExportKlx: (path: string, opts: { name?: string; composition?: StudioComposition }) =>
    invoke<void>("studio_export_klx", { path, ...opts }),
  studioBootFrame: (opts: { name?: string; composition?: StudioComposition }) =>
    invoke<StudioBootFrame>("studio_boot_frame", opts),
  studioPlay: (name: string) => invoke<void>("studio_play", { name }),
  studioImportFolder: (path: string, name: string) => invoke<StudioComposition>("studio_import_folder", { path, name }),
  studioImportKlx: (path: string) => invoke<StudioComposition>("studio_import_klx", { path }),
  calibrationGet: () => invoke<ColorCalibration>("calibration_get"),
  calibrationSet: (calibration: ColorCalibration) => invoke<ColorCalibration>("calibration_set", { calibration }),
  s75Get: () => invoke<S75State>("s75_get"),
  s75SetLighting: (lighting: S75Lighting) => invoke<S75Saved>("s75_set_lighting", { lighting }),
  s75SetBar: (mode: number) => invoke<S75Saved>("s75_set_bar", { mode }),
  s75SetSettings: (settings: S75Settings) => invoke<S75Saved>("s75_set_settings", { settings }),
  s75Battery: () => invoke<number | null>("s75_battery"),
  s75SetPerkey: (colors: Rgb[], brightness: number) => invoke<S75Saved>("s75_set_perkey", { colors, brightness }),
  s75ReadPerkey: () => invoke<S75Saved>("s75_read_perkey"),
  s75SetKey: (layer: number, index: number, entry: Entry | null) => invoke<S75Saved>("s75_set_key", { layer, index, entry }),
  s75SetMacros: (macros: S75Macro[]) => invoke<S75Saved>("s75_set_macros", { macros }),
  s75ScreenPreview: (path: string, fit: ImageFit) => invoke<string>("s75_screen_preview", { path, fit }),
  s75UploadScreen: (path: string, fit: ImageFit) => invoke<number>("s75_upload_screen", { path, fit }),
  s75SyncClock: () => invoke<void>("s75_sync_clock"),
  playing: () => invoke<Playing | null>("playing"),
  stopPlaying: () => invoke<Playing | null>("stop_playing"),
  discordGet: () => invoke<DiscordState>("discord_get"),
  discordSet: (change: DiscordChange) => invoke<DiscordState>("discord_set", { ...change }),
  discordReconnect: (signOut: boolean) => invoke<DiscordState>("discord_reconnect", { signOut }),
  presetsGet: () => invoke<Presets>("presets_get"),
  animPresetSave: (name: string, settings: AnimSettings, swatch: Rgb[]) => invoke<Presets>("anim_preset_save", { name, settings, swatch }),
  perkeyPresetSave: (name: string, colors: Rgb[]) => invoke<Presets>("perkey_preset_save", { name, colors }),
  audioPresetSave: (name: string, settings: AudioSettings) => invoke<Presets>("audio_preset_save", { name, settings }),
  keymapPresetSave: (name: string) => invoke<Presets>("keymap_preset_save", { name }),
  keymapPresetApply: (name: string) => invoke<Snapshot>("keymap_preset_apply", { name }),
  presetDelete: (kind: "animation" | "perkey" | "audio" | "keymap" | "league" | "cs2" | "dota2", name: string) =>
    invoke<Presets>("preset_delete", { kind, name }),
  presetsExportBundle: (path: string, categories: PresetCategory[]) =>
    invoke<BundleCounts>("presets_export_bundle", { path, categories }),
  presetsInspectBundle: (path: string) => invoke<BundleInspect>("presets_inspect_bundle", { path }),
  presetsImportBundle: (path: string, categories: PresetCategory[], conflict: BundleConflict) =>
    invoke<BundleImportResult>("presets_import_bundle", { path, categories, conflict }),
  leagueGet: () => invoke<LeagueState>("league_get"),
  leagueSet: (change: { on?: boolean; setup?: LeagueSetup }) => invoke<LeagueState>("league_set", change),
  leaguePresetSave: (name: string, setup: LeagueSetup) => invoke<Presets>("league_preset_save", { name, setup }),
  cs2Get: () => invoke<Cs2State>("cs2_get"),
  cs2Set: (change: { on?: boolean; setup?: Cs2Setup }) => invoke<Cs2State>("cs2_set", change),
  cs2PresetSave: (name: string, setup: Cs2Setup) => invoke<Presets>("cs2_preset_save", { name, setup }),
  dota2Get: () => invoke<Dota2State>("dota2_get"),
  dota2Set: (change: { on?: boolean; setup?: Dota2Setup }) => invoke<Dota2State>("dota2_set", change),
  dota2PresetSave: (name: string, setup: Dota2Setup) => invoke<Presets>("dota2_preset_save", { name, setup }),
  valveCfgStatus: (game: "cs2" | "dota2") => invoke<ValveCfgStatus>("valve_cfg_status", { game }),
  valveCfgInstall: (game: "cs2" | "dota2", customDir?: string) => invoke<ValveCfgStatus>("valve_cfg_install", { game, customDir }),
  valveCfgText: (game: "cs2" | "dota2") => invoke<string>("valve_cfg_text", { game }),
  animGet: () => invoke<AnimState>("anim_get"),
  animPreview: (settings: AnimSettings, kinds: AnimKind[], t: number) =>
    invoke<[number, Rgb][][]>("anim_preview", { settings, kinds, t }),
  audioPreview: (on: boolean, settings: AudioSettings) => invoke<void>("audio_preview", { on, settings }),
  animImageImport: (path: string) => invoke<ImageInfo>("anim_image_import", { path }),
  animStart: (settings: AnimSettings) => invoke<AnimState>("anim_start", { settings }),
  animUpdate: (settings: AnimSettings) => invoke<void>("anim_update", { settings }),
  animStop: () => invoke<AnimState>("anim_stop"),
  appSettingsGet: () => invoke<AppSettings>("app_settings_get"),
  appSettingsSet: (change: Partial<AppSettings>) => invoke<AppSettings>("app_settings_set", { change }),
  audioStart: (settings: AudioSettings) => invoke<void>("audio_start", { settings }),
  audioUpdate: (settings: AudioSettings) => invoke<void>("audio_update", { settings }),
  audioStop: () => invoke<void>("audio_stop"),
  audioRunning: () => invoke<boolean>("audio_running"),
  audioDevices: () => invoke<{ devices: string[]; default: string | null }>("audio_devices"),
  catalog: () => invoke<Catalog>("catalog"),
  status: () => invoke<Status>("status"),
  readAll: () => invoke<Snapshot>("read_all"),
  /** Read only some tables (over Bluetooth every table is slow). */
  readParts: (parts: ReadPart[]) => invoke<Snapshot>("read_parts", { parts }),
  /** How the keyboard is connected, without reading anything. */
  connectionMode: () => invoke<string>("connection_mode"),
  readBattery: () => invoke<number | null>("read_battery"),
  setEffect: (change: EffectChange) => invoke<Snapshot>("set_effect", { change }),
  resetPalette: (hw: number) => invoke<Snapshot>("reset_palette", { hw }),
  setCustom: (colors: Rgb[], stopStream?: boolean) => invoke<Snapshot>("set_custom", { colors, stopStream }),
  setDevice: (change: DeviceChange) => invoke<Snapshot>("set_device", { change }),
  setKeys: (layer: number, changes: [number, Entry][]) => invoke<Snapshot>("set_keys", { layer, changes }),
  resetKeys: (layer: number, indices: number[]) => invoke<Snapshot>("reset_keys", { layer, indices }),
  saveMacro: (m: MacroSave) => invoke<Snapshot>("save_macro", { m }),
  deleteMacro: (index: number) => invoke<Snapshot>("delete_macro", { index }),
  backup: (folder: string) => invoke<string[]>("backup", { folder }),
  restore: (folder: string) => invoke<string[]>("restore", { folder }),
};

export const toHex = ([r, g, b]: Rgb) => "#" + [r, g, b].map((v) => v.toString(16).padStart(2, "0")).join("");

export const fromHex = (hex: string): Rgb => {
  const h = hex.replace("#", "");
  return [0, 2, 4].map((i) => parseInt(h.slice(i, i + 2), 16)) as Rgb;
};

/** A typed hex code ("#f80", "ff8800", any case) as "#rrggbb", or null if it isn't one. */
export const parseHex = (text: string): string | null => {
  const h = text.trim().replace(/^#/, "").toLowerCase();
  if (/^[0-9a-f]{3}$/.test(h)) return "#" + [...h].map((c) => c + c).join("");
  return /^[0-9a-f]{6}$/.test(h) ? "#" + h : null;
};

export const sameEntry = (a: Entry, b: Entry) => a.every((v, i) => v === b[i]);
