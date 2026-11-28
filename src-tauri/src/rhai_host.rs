//! Sandboxed Rhai effects compiled into short, validated timelines before playback.
use crate::{anim, protocol::Rgb};
use rhai::{Array, Engine, Scope};
use std::path::Path;

pub fn compile_frames(source: &str, seconds: f32, fps: u32) -> Result<Vec<anim::Frame>, String> {
    if source.len() > 256 * 1024 { return Err("Script exceeds 256 KiB".into()); }
    let fps = fps.clamp(1, 30);
    let count = (seconds.clamp(0.1, 30.0) * fps as f32).ceil() as usize;
    let mut engine = Engine::new();
    engine.set_max_operations(50_000);
    engine.set_max_call_levels(16);
    engine.set_max_string_size(4096);
    let ast = engine.compile(source).map_err(|e| format!("Script compile error: {e}"))?;
    let leds = crate::audio::leds();
    let mut frames = Vec::with_capacity(count);
    for fi in 0..count {
        let t = fi as f32 / fps as f32;
        let mut colors = vec![[0,0,0]; crate::studio::KEY_COUNT];
        for led in &leds {
            let mut scope = Scope::new();
            let result = engine.call_fn::<Array>(&mut scope, &ast, "render", (t, led.x, led.y, led.row as i64, led.index as i64))
                .map_err(|e| format!("Script render error at {t:.2}s: {e}"))?;
            if result.len() < 3 { return Err("render(t, x, y, row, key) must return [r, g, b]".into()); }
            let mut rgb: Rgb = [0; 3];
            for c in 0..3 { rgb[c] = result[c].as_int().map_err(|_| "Script render channels must be integers 0–255")?.clamp(0,255) as u8; }
            colors[led.index as usize] = rgb;
        }
        frames.push(anim::Frame { colors, hold_ms: (1000 / fps).max(20), fade_ms: 0 });
    }
    Ok(frames)
}

pub fn read_script(dir: &Path, name: &str) -> Result<String, String> {
    if name.is_empty() || name.len() > 100 || !name.chars().all(|c| c.is_ascii_alphanumeric() || "-_ ".contains(c)) { return Err("Invalid script name".into()); }
    let path = dir.join(format!("{name}.rhai"));
    let meta = std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?;
    if meta.file_type().is_symlink() || meta.len() > 256 * 1024 { return Err("Script file is a link or exceeds 256 KiB".into()); }
    std::fs::read_to_string(path).map_err(|e| e.to_string())
}
