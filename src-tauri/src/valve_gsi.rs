//! Valve Game State Integration (CS2 & Dota 2): official local HTTP telemetry
//! listener, setup/rendering, Steam `.cfg` discovery and installer. Never touches
//! game memory (VAC safe).

use crate::audio::Led;
use crate::gamelight::{
    apply_style_overlay, group_colors, keys, mix, paint_bar, ratio, Background, BackgroundKind,
    DeadState, Style,
};
use crate::protocol::Rgb;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const CS2_DEFAULT_PORT: u16 = 3001;
pub const DOTA2_DEFAULT_PORT: u16 = 3002;
const MAX_BODY_BYTES: usize = 512 * 1024;
const IDLE_END_SECS: f32 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ValveGame {
    Cs2,
    Dota2,
}

impl ValveGame {
    pub fn cfg_filename(self) -> &'static str {
        "gamestate_integration_zelux75.cfg"
    }

    pub fn cfg_parts(self) -> &'static [&'static str] {
        match self {
            ValveGame::Cs2 => &["Counter-Strike Global Offensive", "game", "csgo", "cfg"],
            ValveGame::Dota2 => &["dota 2 beta", "game", "dota", "cfg"],
        }
    }

    pub fn default_port(self) -> u16 {
        match self {
            ValveGame::Cs2 => CS2_DEFAULT_PORT,
            ValveGame::Dota2 => DOTA2_DEFAULT_PORT,
        }
    }
}

// ------------------------------------------------------------ Shared UI/Setup helpers

const NUMBER_ROW: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
const F_ROW: [&str; 12] = [
    "f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12",
];
const Q_ROW: [&str; 10] = ["q", "w", "e", "r", "t", "y", "u", "i", "o", "p"];
const BOTTOM_ROW: [&str; 10] = [
    "z", "x", "c", "v", "b", "n", "m", "comma", "period", "slash",
];

// ------------------------------------------------------------ CS2 setup, state, rendering

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cs2Value {
    Health,
    Armor,
    Ammo,
    Money,
    Bomb,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cs2Bar {
    pub value: Cs2Value,
    pub keys: Vec<u8>,
    pub full: Rgb,
    pub empty: Rgb,
    pub reverse: bool,
    /// Full scale for money (ignored for %, ammo uses active clip max).
    pub max: u32,
}

impl Default for Cs2Bar {
    fn default() -> Self {
        Cs2Bar {
            value: Cs2Value::Health,
            keys: Vec::new(),
            full: [0, 255, 0],
            empty: [255, 0, 0],
            reverse: false,
            max: 16000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cs2EventKind {
    Kill,
    Headshot,
    Death,
    BombPlanted,
    BombDefused,
    BombExploded,
    RoundWin,
    RoundLose,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cs2EventEffect {
    pub event: Cs2EventKind,
    pub on: bool,
    pub style: Style,
    pub color: Rgb,
    pub ms: u32,
}

impl Default for Cs2EventEffect {
    fn default() -> Self {
        Cs2EventEffect {
            event: Cs2EventKind::Kill,
            on: true,
            style: Style::Flash,
            color: [255, 255, 255],
            ms: 600,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cs2Setup {
    pub port: u16,
    pub background: Background,
    pub bars: Vec<Cs2Bar>,
    pub dead: DeadState,
    pub flash_overlay: bool,
    pub smoke_overlay: bool,
    pub bomb_pulse: bool,
    pub events: Vec<Cs2EventEffect>,
}

fn cs2_fx(event: Cs2EventKind, on: bool, style: Style, color: Rgb) -> Cs2EventEffect {
    let ms = match (event, style) {
        (Cs2EventKind::BombExploded | Cs2EventKind::RoundWin | Cs2EventKind::RoundLose, _) => 2500,
        (_, Style::Flash) => 600,
        _ => 1200,
    };
    Cs2EventEffect { event, on, style, color, ms }
}

impl Default for Cs2Setup {
    fn default() -> Self {
        use Cs2EventKind::*;
        Cs2Setup {
            port: CS2_DEFAULT_PORT,
            background: Background::default(),
            bars: vec![
                Cs2Bar {
                    value: Cs2Value::Health,
                    keys: keys(NUMBER_ROW),
                    full: [0, 230, 90],
                    empty: [255, 30, 0],
                    reverse: false,
                    max: 0,
                },
                Cs2Bar {
                    value: Cs2Value::Armor,
                    keys: keys(F_ROW),
                    full: [0, 150, 255],
                    empty: [15, 25, 45],
                    reverse: false,
                    max: 0,
                },
                Cs2Bar {
                    value: Cs2Value::Ammo,
                    keys: keys(Q_ROW),
                    full: [255, 190, 0],
                    empty: [50, 20, 0],
                    reverse: false,
                    max: 0,
                },
            ],
            dead: DeadState {
                on: true,
                dim: [35, 35, 40],
                countdown_keys: Vec::new(),
                countdown: [255, 255, 255],
            },
            flash_overlay: true,
            smoke_overlay: true,
            bomb_pulse: true,
            events: vec![
                cs2_fx(Kill, true, Style::Flash, [255, 215, 0]),
                cs2_fx(Headshot, true, Style::Flash, [255, 70, 0]),
                cs2_fx(Death, true, Style::Pulse, [255, 0, 0]),
                cs2_fx(BombPlanted, true, Style::Wave, [255, 40, 0]),
                cs2_fx(BombDefused, true, Style::Wave, [0, 170, 255]),
                cs2_fx(BombExploded, true, Style::Pulse, [255, 90, 0]),
                cs2_fx(RoundWin, true, Style::Wave, [0, 255, 128]),
                cs2_fx(RoundLose, true, Style::Pulse, [255, 30, 30]),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Cs2Preset {
    pub name: String,
    pub setup: Cs2Setup,
}

pub fn cs2_ready_made() -> Vec<(&'static str, Cs2Setup)> {
    let solid = |color| Background { kind: BackgroundKind::Solid, color };
    vec![
        ("CT / T Tactical", Cs2Setup::default()),
        (
            "Bomb Watch",
            Cs2Setup {
                background: solid([10, 14, 24]),
                bars: vec![
                    Cs2Bar {
                        value: Cs2Value::Health,
                        keys: keys(NUMBER_ROW),
                        full: [0, 255, 140],
                        empty: [140, 0, 20],
                        reverse: false,
                        max: 0,
                    },
                    Cs2Bar {
                        value: Cs2Value::Bomb,
                        keys: keys(F_ROW),
                        full: [255, 30, 0],
                        empty: [40, 0, 0],
                        reverse: false,
                        max: 40,
                    },
                    Cs2Bar {
                        value: Cs2Value::Money,
                        keys: keys(BOTTOM_ROW),
                        full: [255, 200, 0],
                        empty: [30, 20, 0],
                        reverse: false,
                        max: 16000,
                    },
                ],
                ..Cs2Setup::default()
            },
        ),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cs2Team {
    #[default]
    Unknown,
    Ct,
    T,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cs2Bomb {
    #[default]
    None,
    Planted,
    Defused,
    Exploded,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Cs2Snapshot {
    pub in_match: bool,
    pub local_player: bool,
    pub team: Cs2Team,
    pub health: u32,
    pub armor: u32,
    pub flashed: u8,
    pub smoked: u8,
    pub money: u32,
    pub ammo_clip: u32,
    pub ammo_clip_max: u32,
    pub round_kills: u32,
    pub round_killhs: u32,
    pub bomb: Cs2Bomb,
    pub win_team: Cs2Team,
    pub round_phase: String,
}

/// Parse Valve CS2 Game State Integration JSON payload.
pub fn parse_cs2_gsi(raw: &str) -> Result<Cs2Snapshot, String> {
    let v: serde_json::Value = serde_json::from_str(raw).map_err(|e| format!("Invalid CS2 JSON: {e}"))?;
    let map_phase = v
        .get("map")
        .and_then(|m| m.get("phase"))
        .and_then(|p| p.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let round_phase = v
        .get("round")
        .and_then(|r| r.get("phase"))
        .and_then(|p| p.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let provider_id = v.get("provider").and_then(|p| p.get("steamid")).and_then(|s| s.as_str());
    let player = v.get("player");
    let player_id = player.and_then(|p| p.get("steamid")).and_then(|s| s.as_str());
    let local_player = match (provider_id, player_id) {
        (Some(a), Some(b)) => a == b,
        (_, Some(_)) => true,
        _ => false,
    };
    let in_match = !map_phase.is_empty() && map_phase != "gameover" && player.is_some();

    let team = match player.and_then(|p| p.get("team")).and_then(|t| t.as_str()) {
        Some("CT") => Cs2Team::Ct,
        Some("T") => Cs2Team::T,
        _ => Cs2Team::Unknown,
    };
    let state = player.and_then(|p| p.get("state"));
    let num = |obj: Option<&serde_json::Value>, k: &str| -> u32 {
        obj.and_then(|o| o.get(k)).and_then(|x| x.as_u64()).unwrap_or(0) as u32
    };
    let health = num(state, "health");
    let armor = num(state, "armor");
    let flashed = num(state, "flashed").min(255) as u8;
    let smoked = num(state, "smoked").min(255) as u8;
    let money = num(state, "money");
    let round_kills = num(state, "round_kills");
    let round_killhs = num(state, "round_killhs");

    let mut ammo_clip = 0;
    let mut ammo_clip_max = 0;
    if let Some(weapons) = player.and_then(|p| p.get("weapons")).and_then(|w| w.as_object()) {
        for w in weapons.values() {
            if w.get("state").and_then(|s| s.as_str()) == Some("active") {
                ammo_clip = w.get("ammo_clip").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
                ammo_clip_max = w.get("ammo_clip_max").and_then(|x| x.as_u64()).unwrap_or(0) as u32;
                break;
            }
        }
    }

    let bomb = match v.get("round").and_then(|r| r.get("bomb")).and_then(|b| b.as_str()) {
        Some("planted") => Cs2Bomb::Planted,
        Some("defused") => Cs2Bomb::Defused,
        Some("exploded") => Cs2Bomb::Exploded,
        _ => Cs2Bomb::None,
    };
    let win_team = match v.get("round").and_then(|r| r.get("win_team")).and_then(|t| t.as_str()) {
        Some("CT") => Cs2Team::Ct,
        Some("T") => Cs2Team::T,
        _ => Cs2Team::Unknown,
    };

    Ok(Cs2Snapshot {
        in_match,
        local_player,
        team,
        health,
        armor,
        flashed,
        smoked,
        money,
        ammo_clip,
        ammo_clip_max,
        round_kills,
        round_killhs,
        bomb,
        win_team,
        round_phase,
    })
}

#[derive(Default)]
pub struct Cs2Tracker {
    prev: Option<Cs2Snapshot>,
    bomb_planted_at: Option<Instant>,
}

impl Cs2Tracker {
    pub fn update(&mut self, cur: &Cs2Snapshot, now: Instant) -> Vec<Cs2EventKind> {
        if cur.bomb == Cs2Bomb::Planted {
            if self.bomb_planted_at.is_none() {
                self.bomb_planted_at = Some(now);
            }
        } else {
            self.bomb_planted_at = None;
        }
        let mut events = Vec::new();
        if let Some(prev) = &self.prev {
            if cur.local_player && prev.local_player {
                if cur.round_killhs > prev.round_killhs {
                    events.push(Cs2EventKind::Headshot);
                } else if cur.round_kills > prev.round_kills {
                    events.push(Cs2EventKind::Kill);
                }
                if prev.health > 0 && cur.health == 0 {
                    events.push(Cs2EventKind::Death);
                }
            }
            if prev.bomb != Cs2Bomb::Planted && cur.bomb == Cs2Bomb::Planted {
                events.push(Cs2EventKind::BombPlanted);
            }
            if prev.bomb != Cs2Bomb::Defused && cur.bomb == Cs2Bomb::Defused {
                events.push(Cs2EventKind::BombDefused);
            }
            if prev.bomb != Cs2Bomb::Exploded && cur.bomb == Cs2Bomb::Exploded {
                events.push(Cs2EventKind::BombExploded);
            }
            if prev.win_team == Cs2Team::Unknown && cur.win_team != Cs2Team::Unknown && cur.team != Cs2Team::Unknown {
                if cur.win_team == cur.team {
                    events.push(Cs2EventKind::RoundWin);
                } else {
                    events.push(Cs2EventKind::RoundLose);
                }
            }
        }
        self.prev = Some(cur.clone());
        events
    }

    pub fn bomb_remaining_fraction(&self, now: Instant) -> f32 {
        let Some(at) = self.bomb_planted_at else {
            return 0.0;
        };
        let elapsed = now.saturating_duration_since(at).as_secs_f32();
        (1.0 - elapsed / 40.0).clamp(0.0, 1.0)
    }
}

#[derive(Debug, Clone)]
pub struct Cs2ActiveEffect {
    pub effect: Cs2EventEffect,
    pub start: f32,
}

pub fn render_cs2(
    setup: &Cs2Setup,
    snap: &Cs2Snapshot,
    bomb_fraction: f32,
    active: &mut Vec<Cs2ActiveEffect>,
    leds: &[Led],
    now: f32,
) -> Vec<(Rgb, Vec<u8>)> {
    let team_rgb = match snap.team {
        Cs2Team::Ct => [0, 95, 255],
        Cs2Team::T => [255, 145, 0],
        Cs2Team::Unknown => [20, 20, 28],
    };
    let base = match setup.background.kind {
        BackgroundKind::Off => [0, 0, 0],
        BackgroundKind::Solid => setup.background.color,
        BackgroundKind::Team => team_rgb,
    };
    let mut colors: HashMap<u8, Rgb> = leds.iter().map(|l| (l.index, base)).collect();

    if snap.local_player && snap.health == 0 && setup.dead.on {
        colors.values_mut().for_each(|c| *c = setup.dead.dim);
    } else if snap.local_player {
        for bar in &setup.bars {
            let fraction = match bar.value {
                Cs2Value::Health => ratio(snap.health as f32, 100.0),
                Cs2Value::Armor => ratio(snap.armor as f32, 100.0),
                Cs2Value::Ammo => {
                    if snap.ammo_clip_max == 0 {
                        continue;
                    }
                    ratio(snap.ammo_clip as f32, snap.ammo_clip_max as f32)
                }
                Cs2Value::Money => ratio(snap.money as f32, bar.max.max(1) as f32),
                Cs2Value::Bomb => bomb_fraction,
            };
            paint_bar(&mut colors, &bar.keys, bar.reverse, fraction, bar.full, bar.empty);
        }
    }

    if setup.bomb_pulse && snap.bomb == Cs2Bomb::Planted {
        // Urgent C4 pulse whose cadence tightens as timer runs out
        let freq = 1.5 + (1.0 - bomb_fraction) * 4.5;
        let pulse = ((now * freq * std::f32::consts::TAU).sin() * 0.5 + 0.5) * 0.45;
        for c in colors.values_mut() {
            *c = mix(*c, [255, 20, 0], pulse);
        }
    }

    if setup.smoke_overlay && snap.smoked > 10 {
        let strength = (snap.smoked as f32 / 255.0) * 0.65;
        for c in colors.values_mut() {
            *c = mix(*c, [145, 155, 165], strength);
        }
    }

    if setup.flash_overlay && snap.flashed > 10 {
        let strength = (snap.flashed as f32 / 255.0) * 0.9;
        for c in colors.values_mut() {
            *c = mix(*c, [255, 255, 255], strength);
        }
    }

    active.retain(|a| now < a.start + (a.effect.ms as f32 / 1000.0));
    if active.len() > 1 {
        active.drain(..active.len() - 1);
    }
    if let Some(a) = active.last() {
        let len = a.effect.ms.max(1) as f32 / 1000.0;
        let p = ((now - a.start) / len).fract();
        apply_style_overlay(&mut colors, leds, a.effect.style, a.effect.color, p);
    }

    group_colors(colors)
}

// ------------------------------------------------------------ Dota 2 setup, state, rendering

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dota2Value {
    Health,
    Mana,
    Gold,
    Level,
    Respawn,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dota2Bar {
    pub value: Dota2Value,
    pub keys: Vec<u8>,
    pub full: Rgb,
    pub empty: Rgb,
    pub reverse: bool,
    pub max: u32,
}

impl Default for Dota2Bar {
    fn default() -> Self {
        Dota2Bar {
            value: Dota2Value::Health,
            keys: Vec::new(),
            full: [0, 255, 60],
            empty: [255, 0, 0],
            reverse: false,
            max: 5000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Dota2EventKind {
    Kill,
    Death,
    Roshan,
    Aegis,
    Buyback,
    Win,
    Lose,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dota2EventEffect {
    pub event: Dota2EventKind,
    pub on: bool,
    pub style: Style,
    pub color: Rgb,
    pub ms: u32,
}

impl Default for Dota2EventEffect {
    fn default() -> Self {
        Dota2EventEffect {
            event: Dota2EventKind::Kill,
            on: true,
            style: Style::Flash,
            color: [255, 215, 0],
            ms: 600,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dota2Setup {
    pub port: u16,
    pub background: Background,
    pub bars: Vec<Dota2Bar>,
    pub dead: DeadState,
    pub events: Vec<Dota2EventEffect>,
}

fn dota2_fx(event: Dota2EventKind, on: bool, style: Style, color: Rgb) -> Dota2EventEffect {
    let ms = match (event, style) {
        (Dota2EventKind::Win | Dota2EventKind::Lose, _) => 3000,
        (_, Style::Flash) => 600,
        _ => 1200,
    };
    Dota2EventEffect { event, on, style, color, ms }
}

impl Default for Dota2Setup {
    fn default() -> Self {
        use Dota2EventKind::*;
        Dota2Setup {
            port: DOTA2_DEFAULT_PORT,
            background: Background::default(),
            bars: vec![
                Dota2Bar {
                    value: Dota2Value::Health,
                    keys: keys(NUMBER_ROW),
                    full: [0, 240, 80],
                    empty: [255, 20, 0],
                    reverse: false,
                    max: 0,
                },
                Dota2Bar {
                    value: Dota2Value::Mana,
                    keys: keys(F_ROW),
                    full: [0, 130, 255],
                    empty: [10, 20, 50],
                    reverse: false,
                    max: 0,
                },
                Dota2Bar {
                    value: Dota2Value::Gold,
                    keys: keys(BOTTOM_ROW),
                    full: [255, 195, 0],
                    empty: [25, 18, 0],
                    reverse: false,
                    max: 5000,
                },
            ],
            dead: DeadState::default(),
            events: vec![
                dota2_fx(Kill, true, Style::Flash, [255, 215, 0]),
                dota2_fx(Death, true, Style::Pulse, [255, 0, 0]),
                dota2_fx(Roshan, true, Style::Wave, [255, 110, 0]),
                dota2_fx(Aegis, true, Style::Wave, [255, 220, 80]),
                dota2_fx(Buyback, true, Style::Flash, [255, 215, 0]),
                dota2_fx(Win, true, Style::Wave, [0, 255, 128]),
                dota2_fx(Lose, true, Style::Pulse, [255, 0, 0]),
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Dota2Preset {
    pub name: String,
    pub setup: Dota2Setup,
}

pub fn dota2_ready_made() -> Vec<(&'static str, Dota2Setup)> {
    let solid = |color| Background { kind: BackgroundKind::Solid, color };
    vec![
        ("Radiant / Dire Classic", Dota2Setup::default()),
        (
            "Crimson Carry",
            Dota2Setup {
                background: solid([20, 4, 8]),
                bars: vec![
                    Dota2Bar {
                        value: Dota2Value::Health,
                        keys: keys(NUMBER_ROW),
                        full: [255, 40, 40],
                        empty: [40, 0, 0],
                        reverse: false,
                        max: 0,
                    },
                    Dota2Bar {
                        value: Dota2Value::Mana,
                        keys: keys(F_ROW),
                        full: [0, 180, 255],
                        empty: [10, 15, 35],
                        reverse: false,
                        max: 0,
                    },
                    Dota2Bar {
                        value: Dota2Value::Gold,
                        keys: keys(Q_ROW),
                        full: [255, 180, 0],
                        empty: [30, 15, 0],
                        reverse: false,
                        max: 6000,
                    },
                ],
                ..Dota2Setup::default()
            },
        ),
    ]
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dota2Team {
    #[default]
    Unknown,
    Radiant,
    Dire,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dota2Snapshot {
    pub in_match: bool,
    pub team: Dota2Team,
    pub health: u32,
    pub max_health: u32,
    pub mana: u32,
    pub max_mana: u32,
    pub alive: bool,
    pub respawn_seconds: u32,
    pub gold: u32,
    pub level: u32,
    pub kills: u32,
    pub deaths: u32,
    pub has_aegis: bool,
    pub roshan_state: String,
    pub win_team: Dota2Team,
}

pub fn parse_dota2_gsi(raw: &str) -> Result<Dota2Snapshot, String> {
    let v: serde_json::Value = serde_json::from_str(raw).map_err(|e| format!("Invalid Dota 2 JSON: {e}"))?;
    let map = v.get("map");
    let game_state = map
        .and_then(|m| m.get("game_state"))
        .and_then(|s| s.as_str())
        .unwrap_or("");
    let in_match = matches!(
        game_state,
        "DOTA_GAMERULES_STATE_HERO_SELECTION"
            | "DOTA_GAMERULES_STATE_STRATEGY_TIME"
            | "DOTA_GAMERULES_STATE_PRE_GAME"
            | "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS"
            | "DOTA_GAMERULES_STATE_POST_GAME"
    ) && v.get("hero").is_some();

    let team_of = |s: Option<&str>| match s {
        Some("radiant") => Dota2Team::Radiant,
        Some("dire") => Dota2Team::Dire,
        _ => Dota2Team::Unknown,
    };
    let player = v.get("player");
    let hero = v.get("hero");
    let num = |obj: Option<&serde_json::Value>, k: &str| -> u32 {
        obj.and_then(|o| o.get(k)).and_then(|x| x.as_u64()).unwrap_or(0) as u32
    };
    let team = team_of(player.and_then(|p| p.get("team_name")).and_then(|t| t.as_str()));
    let win_team = team_of(map.and_then(|m| m.get("win_team")).and_then(|t| t.as_str()));
    let roshan_state = map
        .and_then(|m| m.get("roshan_state"))
        .and_then(|s| s.as_str())
        .unwrap_or("")
        .to_string();

    let mut has_aegis = false;
    if let Some(items) = v.get("items").and_then(|x| x.as_object()) {
        for item in items.values() {
            if item.get("name").and_then(|n| n.as_str()) == Some("item_aegis") {
                has_aegis = true;
                break;
            }
        }
    }

    Ok(Dota2Snapshot {
        in_match,
        team,
        health: num(hero, "health"),
        max_health: num(hero, "max_health"),
        mana: num(hero, "mana"),
        max_mana: num(hero, "max_mana"),
        alive: hero.and_then(|h| h.get("alive")).and_then(|a| a.as_bool()).unwrap_or(true),
        respawn_seconds: num(hero, "respawn_seconds"),
        gold: num(player, "gold"),
        level: num(hero, "level"),
        kills: num(player, "kills"),
        deaths: num(player, "deaths"),
        has_aegis,
        roshan_state,
        win_team,
    })
}

#[derive(Default)]
pub struct Dota2Tracker {
    prev: Option<Dota2Snapshot>,
    dead_total: f32,
}

impl Dota2Tracker {
    pub fn update(&mut self, cur: &Dota2Snapshot) -> (Vec<Dota2EventKind>, f32) {
        if !cur.alive {
            let r = cur.respawn_seconds as f32;
            self.dead_total = self.dead_total.max(r).max(1.0);
        } else {
            self.dead_total = 0.0;
        }
        let respawn_fraction = if !cur.alive && self.dead_total > 0.0 {
            (cur.respawn_seconds as f32 / self.dead_total).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let mut events = Vec::new();
        if let Some(prev) = &self.prev {
            if cur.kills > prev.kills {
                events.push(Dota2EventKind::Kill);
            }
            if prev.alive && !cur.alive {
                events.push(Dota2EventKind::Death);
            }
            if !prev.alive && cur.alive && prev.respawn_seconds > 2 {
                // Bought back early while timer still had >2 s left
                events.push(Dota2EventKind::Buyback);
            }
            if !prev.has_aegis && cur.has_aegis {
                events.push(Dota2EventKind::Aegis);
            }
            if prev.roshan_state != cur.roshan_state && cur.roshan_state == "alive" && !prev.roshan_state.is_empty() {
                events.push(Dota2EventKind::Roshan);
            }
            if prev.win_team == Dota2Team::Unknown && cur.win_team != Dota2Team::Unknown && cur.team != Dota2Team::Unknown {
                if cur.win_team == cur.team {
                    events.push(Dota2EventKind::Win);
                } else {
                    events.push(Dota2EventKind::Lose);
                }
            }
        }
        self.prev = Some(cur.clone());
        (events, respawn_fraction)
    }
}

#[derive(Debug, Clone)]
pub struct Dota2ActiveEffect {
    pub effect: Dota2EventEffect,
    pub start: f32,
}

pub fn render_dota2(
    setup: &Dota2Setup,
    snap: &Dota2Snapshot,
    respawn_fraction: f32,
    active: &mut Vec<Dota2ActiveEffect>,
    leds: &[Led],
    now: f32,
) -> Vec<(Rgb, Vec<u8>)> {
    let team_rgb = match snap.team {
        Dota2Team::Radiant => [25, 190, 80],
        Dota2Team::Dire => [225, 35, 35],
        Dota2Team::Unknown => [15, 20, 25],
    };
    let base = match setup.background.kind {
        BackgroundKind::Off => [0, 0, 0],
        BackgroundKind::Solid => setup.background.color,
        BackgroundKind::Team => team_rgb,
    };
    let mut colors: HashMap<u8, Rgb> = leds.iter().map(|l| (l.index, base)).collect();

    if !snap.alive && setup.dead.on {
        colors.values_mut().for_each(|c| *c = setup.dead.dim);
        let d = &setup.dead;
        paint_bar(&mut colors, &d.countdown_keys, false, respawn_fraction, d.countdown, d.dim);
    } else {
        for bar in &setup.bars {
            let fraction = match bar.value {
                Dota2Value::Health => ratio(snap.health as f32, snap.max_health as f32),
                Dota2Value::Mana => ratio(snap.mana as f32, snap.max_mana as f32),
                Dota2Value::Gold => ratio(snap.gold as f32, bar.max.max(1) as f32),
                Dota2Value::Level => ratio(snap.level.saturating_sub(1) as f32, 29.0),
                Dota2Value::Respawn => respawn_fraction,
            };
            paint_bar(&mut colors, &bar.keys, bar.reverse, fraction, bar.full, bar.empty);
        }
    }

    active.retain(|a| now < a.start + (a.effect.ms as f32 / 1000.0));
    if active.len() > 1 {
        active.drain(..active.len() - 1);
    }
    if let Some(a) = active.last() {
        let len = a.effect.ms.max(1) as f32 / 1000.0;
        let p = ((now - a.start) / len).fract();
        apply_style_overlay(&mut colors, leds, a.effect.style, a.effect.color, p);
    }

    group_colors(colors)
}

// ------------------------------------------------------------ Steam library & .cfg installer

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValveCfgStatus {
    pub installed: bool,
    pub cfg_path: Option<String>,
    pub game_dir: Option<String>,
    pub port: u16,
}

pub fn generate_cfg(game: ValveGame, port: u16) -> String {
    match game {
        ValveGame::Cs2 => format!(
            r#""Zelux75 CS2 Game State Integration"
{{
    "uri" "http://127.0.0.1:{port}/"
    "timeout" "5.0"
    "buffer" "0.05"
    "throttle" "0.05"
    "heartbeat" "10.0"
    "data"
    {{
        "provider"            "1"
        "map"                 "1"
        "round"               "1"
        "player_id"           "1"
        "player_state"        "1"
        "player_weapons"      "1"
    }}
}}
"#
        ),
        ValveGame::Dota2 => format!(
            r#""Zelux75 Dota 2 Game State Integration"
{{
    "uri" "http://127.0.0.1:{port}/"
    "timeout" "5.0"
    "buffer" "0.05"
    "throttle" "0.05"
    "heartbeat" "10.0"
    "data"
    {{
        "provider"            "1"
        "map"                 "1"
        "player"              "1"
        "hero"                "1"
        "items"               "1"
    }}
}}
"#
        ),
    }
}

/// Extract library `"path"` entries from Steam's `libraryfolders.vdf` text.
pub fn parse_library_folders_vdf(vdf: &str) -> Vec<PathBuf> {
    let mut libs = Vec::new();
    for line in vdf.lines() {
        let trimmed = line.trim();
        let mut parts = trimmed.split('"');
        let _before = parts.next();
        let Some(key) = parts.next() else { continue };
        if !key.eq_ignore_ascii_case("path") {
            continue;
        }
        let _mid = parts.next();
        let Some(val) = parts.next() else { continue };
        let normalized = val.replace("\\\\", "\\");
        if !normalized.is_empty() {
            let p = PathBuf::from(normalized);
            if !libs.contains(&p) {
                libs.push(p);
            }
        }
    }
    libs
}

#[cfg(windows)]
fn steam_root_candidates() -> Vec<PathBuf> {
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegOpenKeyExW, RegQueryValueExW, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE,
        KEY_READ, REG_SZ,
    };

    fn read_reg_sz(root: HKEY, subkey: &str, value_name: &str) -> Option<String> {
        let sk: Vec<u16> = subkey.encode_utf16().chain(Some(0)).collect();
        let vn: Vec<u16> = value_name.encode_utf16().chain(Some(0)).collect();
        unsafe {
            let mut h: HKEY = std::ptr::null_mut();
            if RegOpenKeyExW(root, sk.as_ptr(), 0, KEY_READ, &mut h) != ERROR_SUCCESS {
                return None;
            }
            let mut ty = 0u32;
            let mut buf = vec![0u16; 512];
            let mut bytes = (buf.len() * 2) as u32;
            let ok = RegQueryValueExW(h, vn.as_ptr(), std::ptr::null_mut(), &mut ty, buf.as_mut_ptr() as *mut u8, &mut bytes);
            RegCloseKey(h);
            if ok != ERROR_SUCCESS || ty != REG_SZ || bytes < 2 {
                return None;
            }
            let units = (bytes as usize / 2).min(buf.len());
            let slice = &buf[..units];
            let end = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
            Some(String::from_utf16_lossy(&slice[..end]))
        }
    }

    let mut roots = Vec::new();
    for cand in [
        read_reg_sz(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        read_reg_sz(HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Valve\Steam", "InstallPath"),
        read_reg_sz(HKEY_LOCAL_MACHINE, r"SOFTWARE\Valve\Steam", "InstallPath"),
        Some(r"C:\Program Files (x86)\Steam".to_string()),
        Some(r"C:\Program Files\Steam".to_string()),
    ]
    .into_iter()
    .flatten()
    {
        let p = PathBuf::from(cand.replace('/', "\\"));
        if p.exists() && !roots.contains(&p) {
            roots.push(p);
        }
    }
    roots
}

#[cfg(not(windows))]
fn steam_root_candidates() -> Vec<PathBuf> {
    Vec::new()
}

pub fn detect_game_cfg_dir(game: ValveGame) -> Option<PathBuf> {
    let mut libraries = Vec::new();
    for root in steam_root_candidates() {
        if !libraries.contains(&root) {
            libraries.push(root.clone());
        }
        let vdf_path = root.join("steamapps").join("libraryfolders.vdf");
        if let Ok(text) = std::fs::read_to_string(vdf_path) {
            for lib in parse_library_folders_vdf(&text) {
                if !libraries.contains(&lib) {
                    libraries.push(lib);
                }
            }
        }
    }
    for lib in libraries {
        let mut dir = lib.join("steamapps").join("common");
        for part in game.cfg_parts() {
            dir = dir.join(part);
        }
        if dir.is_dir() {
            return Some(dir);
        }
    }
    None
}

pub fn cfg_status(game: ValveGame, port: u16, custom_dir: Option<&Path>) -> ValveCfgStatus {
    let dir = custom_dir.map(PathBuf::from).or_else(|| detect_game_cfg_dir(game));
    let cfg_path = dir.as_ref().map(|d| d.join(game.cfg_filename()));
    let installed = cfg_path.as_ref().is_some_and(|p| p.is_file());
    ValveCfgStatus {
        installed,
        cfg_path: cfg_path.map(|p| p.to_string_lossy().into_owned()),
        game_dir: dir.map(|d| d.to_string_lossy().into_owned()),
        port,
    }
}

/// Resolve either a game root folder or directly its `cfg` folder into the target `cfg` folder.
pub fn resolve_cfg_dir(game: ValveGame, selected: &Path) -> Result<PathBuf, String> {
    if !selected.is_dir() {
        return Err("Selected path is not a folder".into());
    }
    if selected.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.eq_ignore_ascii_case("cfg")) {
        return Ok(selected.to_path_buf());
    }
    // Check if user picked Steam root / game root / common folder
    let direct_sub = match game {
        ValveGame::Cs2 => [
            selected.join("game").join("csgo").join("cfg"),
            selected.join("Counter-Strike Global Offensive").join("game").join("csgo").join("cfg"),
            selected.join("csgo").join("cfg"),
        ],
        ValveGame::Dota2 => [
            selected.join("game").join("dota").join("cfg"),
            selected.join("dota 2 beta").join("game").join("dota").join("cfg"),
            selected.join("dota").join("cfg"),
        ],
    };
    for cand in direct_sub {
        if cand.is_dir() {
            return Ok(cand);
        }
    }
    Err(format!(
        "Could not find the game cfg folder inside {}. Select the folder ending in \\cfg or the game's root folder.",
        selected.display()
    ))
}

pub fn install_cfg(game: ValveGame, cfg_dir: &Path, port: u16) -> Result<ValveCfgStatus, String> {
    let resolved = resolve_cfg_dir(game, cfg_dir)?;
    let target = resolved.join(game.cfg_filename());
    if std::fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("Target .cfg path cannot be a symbolic link".into());
    }
    std::fs::write(&target, generate_cfg(game, port)).map_err(|e| format!("Could not write config file: {e}"))?;
    Ok(cfg_status(game, port, Some(&resolved)))
}

// ------------------------------------------------------------ Local HTTP GSI Server & Runner

fn read_http_post_body(mut stream: TcpStream) -> Option<String> {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(250)));
    let mut buf = Vec::with_capacity(4096);
    let mut tmp = [0u8; 2048];
    let header_end = loop {
        match stream.read(&mut tmp) {
            Ok(0) => return None,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    break pos + 4;
                }
                if buf.len() > 16 * 1024 {
                    return None;
                }
            }
            Err(_) => return None,
        }
    };
    let headers = String::from_utf8_lossy(&buf[..header_end]);
    let content_len = headers
        .lines()
        .find_map(|line| {
            let (k, v) = line.split_once(':')?;
            k.trim().eq_ignore_ascii_case("content-length").then(|| v.trim().parse::<usize>().ok())?
        })
        .unwrap_or(0)
        .min(MAX_BODY_BYTES);

    while buf.len() < header_end + content_len {
        match stream.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => buf.extend_from_slice(&tmp[..n]),
        }
    }
    let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let body = &buf[header_end..(header_end + content_len).min(buf.len())];
    Some(String::from_utf8_lossy(body).into_owned())
}

#[cfg(windows)]
pub mod run {
    use super::*;
    use crate::device::Keyboard;

    pub enum Event {
        Started,
        Ended,
        Frame(Vec<(u8, Rgb)>),
        Error(String),
    }

    pub enum GameSetup {
        Cs2(Cs2Setup),
        Dota2(Dota2Setup),
    }

    impl GameSetup {
        pub fn port(&self) -> u16 {
            match self {
                GameSetup::Cs2(s) => s.port,
                GameSetup::Dota2(s) => s.port,
            }
        }
    }

    pub struct Handle {
        pub setup: Arc<Mutex<GameSetup>>,
        pub step_aside: Arc<AtomicBool>,
        stop: Arc<AtomicBool>,
        thread: Option<std::thread::JoinHandle<()>>,
    }

    impl Handle {
        pub fn stop(mut self) {
            self.stop.store(true, Ordering::Relaxed);
            if let Some(t) = self.thread.take() {
                let _ = t.join();
            }
        }
    }

    pub fn start(
        kb: Arc<Mutex<Option<Keyboard>>>,
        open: fn() -> crate::device::Result<Keyboard>,
        initial: GameSetup,
        mut on: impl FnMut(Event) -> bool + Send + 'static,
    ) -> Handle {
        let setup = Arc::new(Mutex::new(initial));
        let stop = Arc::new(AtomicBool::new(false));
        let step_aside = Arc::new(AtomicBool::new(false));
        let setup2 = setup.clone();
        let stop2 = stop.clone();
        let aside2 = step_aside.clone();

        let thread = std::thread::spawn(move || {
            let leds = crate::audio::leds();
            let mut bound_port = 0u16;
            let mut listener: Option<TcpListener> = None;

            let mut cs2_snap: Option<Cs2Snapshot> = None;
            let mut cs2_tracker = Cs2Tracker::default();
            let mut cs2_active = Vec::new();

            let mut dota_snap: Option<Dota2Snapshot> = None;
            let mut dota_tracker = Dota2Tracker::default();
            let mut dota_active = Vec::new();
            let mut respawn_fraction = 0.0f32;

            let mut live = false;
            let mut last_packet: Option<Instant> = None;
            let mut start_t = Instant::now();
            let mut next_frame = Instant::now();
            let period = Duration::from_secs_f32(1.0 / crate::audio::FPS as f32);

            while !stop2.load(Ordering::Relaxed) {
                let want_port = setup2.lock().unwrap().port();
                if want_port != bound_port || listener.is_none() {
                    listener = None;
                    bound_port = want_port;
                    match TcpListener::bind(("127.0.0.1", want_port)) {
                        Ok(l) => {
                            let _ = l.set_nonblocking(true);
                            listener = Some(l);
                        }
                        Err(e) => {
                            let _ = on(Event::Error(format!(
                                "Port {want_port} unavailable: {e}"
                            )));
                            std::thread::sleep(Duration::from_millis(1000));
                            continue;
                        }
                    }
                }

                // Drain pending GSI HTTP posts
                if let Some(l) = listener.as_ref() {
                    while let Ok((stream, _)) = l.accept() {
                        let Some(body) = read_http_post_body(stream) else {
                            continue;
                        };
                        let now_inst = Instant::now();
                        let now_f = start_t.elapsed().as_secs_f32();
                        let guard = setup2.lock().unwrap();
                        match &*guard {
                            GameSetup::Cs2(s) => {
                                if let Ok(snap) = parse_cs2_gsi(&body) {
                                    last_packet = Some(now_inst);
                                    let events = cs2_tracker.update(&snap, now_inst);
                                    for ev in events {
                                        if let Some(ef) = s.events.iter().find(|x| x.event == ev && x.on) {
                                            cs2_active.push(Cs2ActiveEffect { effect: ef.clone(), start: now_f });
                                        }
                                    }
                                    let was_in = snap.in_match;
                                    cs2_snap = if was_in { Some(snap) } else { None };
                                    if !live && was_in {
                                        start_t = now_inst;
                                        aside2.store(false, Ordering::Relaxed);
                                        live = true;
                                        if !on(Event::Started) {
                                            aside2.store(true, Ordering::Relaxed);
                                        }
                                    } else if live && !was_in {
                                        live = false;
                                        on(Event::Ended);
                                    }
                                }
                            }
                            GameSetup::Dota2(s) => {
                                if let Ok(snap) = parse_dota2_gsi(&body) {
                                    last_packet = Some(now_inst);
                                    let (events, rf) = dota_tracker.update(&snap);
                                    respawn_fraction = rf;
                                    for ev in events {
                                        if let Some(ef) = s.events.iter().find(|x| x.event == ev && x.on) {
                                            dota_active.push(Dota2ActiveEffect { effect: ef.clone(), start: now_f });
                                        }
                                    }
                                    let was_in = snap.in_match;
                                    dota_snap = if was_in { Some(snap) } else { None };
                                    if !live && was_in {
                                        start_t = now_inst;
                                        aside2.store(false, Ordering::Relaxed);
                                        live = true;
                                        if !on(Event::Started) {
                                            aside2.store(true, Ordering::Relaxed);
                                        }
                                    } else if live && !was_in {
                                        live = false;
                                        on(Event::Ended);
                                    }
                                }
                            }
                        }
                    }
                }

                if live && last_packet.is_some_and(|p| p.elapsed().as_secs_f32() >= IDLE_END_SECS) {
                    live = false;
                    cs2_snap = None;
                    dota_snap = None;
                    on(Event::Ended);
                }

                if live && !aside2.load(Ordering::Relaxed) && Instant::now() >= next_frame {
                    let now_f = start_t.elapsed().as_secs_f32();
                    let groups = {
                        let s = setup2.lock().unwrap();
                        match &*s {
                            GameSetup::Cs2(cfg) => cs2_snap.as_ref().map(|snap| {
                                let bf = cs2_tracker.bomb_remaining_fraction(Instant::now());
                                render_cs2(cfg, snap, bf, &mut cs2_active, &leds, now_f)
                            }),
                            GameSetup::Dota2(cfg) => dota_snap.as_ref().map(|snap| {
                                render_dota2(cfg, snap, respawn_fraction, &mut dota_active, &leds, now_f)
                            }),
                        }
                    };
                    if let Some(groups) = groups {
                        let groups = crate::anim::fit(groups);
                        let preview = groups.iter().flat_map(|(c, ks)| ks.iter().map(move |&i| (i, *c))).collect();
                        on(Event::Frame(preview));
                        if let Err(e) = crate::device::send_frame(&kb, open, &groups) {
                            on(Event::Error(e.to_string()));
                            std::thread::sleep(Duration::from_millis(400));
                        }
                    }
                    next_frame = Instant::now() + period;
                } else {
                    std::thread::sleep(Duration::from_millis(35));
                }
            }

            if live {
                on(Event::Ended);
            }
        });

        Handle { setup, step_aside, stop, thread: Some(thread) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::leds;

    #[test]
    fn parses_cs2_payload_and_tracks_events() {
        let json1 = r#"{
          "provider": { "steamid": "76561198000000001" },
          "map": { "phase": "live" },
          "round": { "phase": "live" },
          "player": {
            "steamid": "76561198000000001",
            "team": "CT",
            "state": { "health": 100, "armor": 100, "flashed": 0, "smoked": 0, "money": 4200, "round_kills": 0, "round_killhs": 0 },
            "weapons": {
              "weapon_1": { "state": "active", "ammo_clip": 20, "ammo_clip_max": 30 }
            }
          }
        }"#;
        let s1 = parse_cs2_gsi(json1).unwrap();
        assert!(s1.in_match);
        assert!(s1.local_player);
        assert_eq!(s1.team, Cs2Team::Ct);
        assert_eq!((s1.health, s1.armor, s1.ammo_clip, s1.ammo_clip_max, s1.money), (100, 100, 20, 30, 4200));

        let mut tracker = Cs2Tracker::default();
        let t0 = Instant::now();
        assert!(tracker.update(&s1, t0).is_empty());

        let json2 = r#"{
          "provider": { "steamid": "76561198000000001" },
          "map": { "phase": "live" },
          "round": { "phase": "live", "bomb": "planted" },
          "player": {
            "steamid": "76561198000000001",
            "team": "CT",
            "state": { "health": 72, "armor": 88, "flashed": 120, "smoked": 0, "money": 4500, "round_kills": 1, "round_killhs": 1 },
            "weapons": { "weapon_1": { "state": "active", "ammo_clip": 18, "ammo_clip_max": 30 } }
          }
        }"#;
        let s2 = parse_cs2_gsi(json2).unwrap();
        let events = tracker.update(&s2, t0 + Duration::from_secs(2));
        assert!(events.contains(&Cs2EventKind::Headshot));
        assert!(events.contains(&Cs2EventKind::BombPlanted));

        let mut active = Vec::new();
        let frame = render_cs2(&Cs2Setup::default(), &s2, 0.9, &mut active, &leds(), 1.0);
        let bytes = crate::protocol::live_frame(&frame).unwrap().len();
        assert!(bytes <= crate::protocol::LIVE_BUDGET);
    }

    #[test]
    fn parses_dota2_payload_and_tracks_events() {
        let json1 = r#"{
          "map": { "game_state": "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS", "roshan_state": "respawn_base" },
          "player": { "team_name": "radiant", "kills": 2, "deaths": 0, "gold": 1200 },
          "hero": { "health": 800, "max_health": 1000, "mana": 300, "max_mana": 400, "alive": true, "respawn_seconds": 0, "level": 8 },
          "items": { "slot0": { "name": "item_blink" } }
        }"#;
        let s1 = parse_dota2_gsi(json1).unwrap();
        assert!(s1.in_match);
        assert_eq!(s1.team, Dota2Team::Radiant);
        assert_eq!((s1.health, s1.mana, s1.gold, s1.level), (800, 300, 1200, 8));

        let mut tracker = Dota2Tracker::default();
        assert!(tracker.update(&s1).0.is_empty());

        let json2 = r#"{
          "map": { "game_state": "DOTA_GAMERULES_STATE_GAME_IN_PROGRESS", "roshan_state": "alive" },
          "player": { "team_name": "radiant", "kills": 3, "deaths": 1, "gold": 1500 },
          "hero": { "health": 0, "max_health": 1000, "mana": 0, "max_mana": 400, "alive": false, "respawn_seconds": 24, "level": 9 },
          "items": { "slot0": { "name": "item_aegis" } }
        }"#;
        let s2 = parse_dota2_gsi(json2).unwrap();
        let (events, rf) = tracker.update(&s2);
        assert!(events.contains(&Dota2EventKind::Kill));
        assert!(events.contains(&Dota2EventKind::Death));
        assert!(events.contains(&Dota2EventKind::Aegis));
        assert!(events.contains(&Dota2EventKind::Roshan));
        assert!(rf > 0.99);

        let mut active = Vec::new();
        let frame = render_dota2(&Dota2Setup::default(), &s2, rf, &mut active, &leds(), 1.0);
        let bytes = crate::protocol::live_frame(&frame).unwrap().len();
        assert!(bytes <= crate::protocol::LIVE_BUDGET);
    }

    #[test]
    fn parses_steam_library_folders_and_builds_cfg() {
        let vdf = r#"
        "libraryfolders"
        {
            "0"
            {
                "path" "C:\\Program Files (x86)\\Steam"
            }
            "1"
            {
                "path" "D:\\SteamLibrary"
            }
        }"#;
        let libs = parse_library_folders_vdf(vdf);
        assert_eq!(
            libs,
            vec![
                PathBuf::from(r"C:\Program Files (x86)\Steam"),
                PathBuf::from(r"D:\SteamLibrary")
            ]
        );
        let cfg = generate_cfg(ValveGame::Cs2, 3001);
        assert!(cfg.contains("http://127.0.0.1:3001/"));
        assert!(cfg.contains("\"player_weapons\""));
    }
}
