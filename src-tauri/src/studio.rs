//! Editable layered lighting compositions. Playback is converted to the existing animation
//! stream, preserving the application's single HID transport and idle/key-hold guards.
use crate::{anim, protocol::Rgb};
use serde::{Deserialize, Serialize};

pub const KEY_COUNT: usize = 126;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Blend { Normal, Add, Screen, Multiply, Max }
impl Default for Blend { fn default() -> Self { Self::Normal } }

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum LayerContent {
    Static { color: Rgb },
    Frames { frames: Vec<anim::Frame> },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    #[serde(default = "visible")]
    pub visible: bool,
    #[serde(default = "opacity")]
    pub opacity: f32,
    #[serde(default)]
    pub blend: Blend,
    #[serde(default)]
    pub mask: Vec<bool>,
    pub content: LayerContent,
}
fn visible() -> bool { true }
fn opacity() -> f32 { 1.0 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Composition {
    pub version: u32,
    pub name: String,
    pub layers: Vec<Layer>,
}

/// Import the documented Keylux `.klx` JSON shape. Generator layers are rejected clearly;
/// baked Keylux keyframe compositions and their enabled/opacity/key-mask settings are kept.
pub fn import_keylux(value: serde_json::Value) -> Result<Composition, String> {
    let name = value.get("name").and_then(|v| v.as_str()).unwrap_or("Imported Keylux composition").to_string();
    let source_layers = value.get("layers").and_then(|v| v.as_array()).ok_or("Keylux .klx file has no layers")?;
    let mut layers = Vec::new();
    for source in source_layers {
        if !source.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true) { continue; }
        let content = source.get("content").ok_or("Keylux layer has no content")?;
        let kind = content.get("type").and_then(|v| v.as_str()).ok_or("Keylux layer has no content type")?;
        if kind != "keyframes" { return Err(format!("Keylux layer type '{kind}' is not baked keyframes and cannot be imported as a timeline")); }
        let anim = content;
        let kfs = anim.get("keyframes").and_then(|v| v.as_array()).ok_or("Keylux animation has no keyframes")?;
        if kfs.is_empty() || kfs.len() > 1000 { return Err("Keylux animation must contain 1–1000 keyframes".into()); }
        let mut frames = Vec::with_capacity(kfs.len());
        for (i, keyframe) in kfs.iter().enumerate() {
            let t = keyframe.get("t").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0) as f32;
            let colors = keyframe.get("colors").and_then(|v| v.as_array()).ok_or("Keylux keyframe has no color list")?;
            let mut rgb = vec![[0,0,0]; KEY_COUNT];
            for (slot, color) in colors.iter().enumerate().take(KEY_COUNT) {
                let Some(hex) = color.as_str().and_then(parse_hex) else { continue; };
                rgb[slot] = hex;
            }
            let next_t = kfs.get(i + 1).and_then(|next| next.get("t")).and_then(|v| v.as_f64()).unwrap_or(t as f64 + 0.05) as f32;
            let duration_ms = (((next_t - t).max(0.02) * 1000.0).round() as u32).clamp(20, 60_000);
            frames.push(anim::Frame { colors: rgb, hold_ms: duration_ms, fade_ms: 0 });
        }
        let mut mask = vec![false; KEY_COUNT];
        let keys = source.get("keys").and_then(|v| v.as_array());
        if let Some(keys) = keys {
            for key in keys.iter().filter_map(|k| k.as_u64()).filter(|k| (*k as usize) < KEY_COUNT) { mask[key as usize] = true; }
        }
        let blend = match source.get("blend").and_then(|v| v.as_str()).unwrap_or("normal") { "add" => Blend::Add, "screen" => Blend::Screen, "multiply" => Blend::Multiply, "max" => Blend::Max, _ => Blend::Normal };
        layers.push(Layer { name: source.get("name").and_then(|v| v.as_str()).unwrap_or("Keylux layer").to_string(), visible: true,
            opacity: source.get("opacity").and_then(|v| v.as_f64()).unwrap_or(1.0) as f32, blend, mask: if keys.is_some() { mask } else { Vec::new() }, content: LayerContent::Frames { frames } });
    }
    if layers.is_empty() { return Err("Keylux composition has no enabled keyframe layers".into()); }
    Ok(Composition { version: 1, name, layers })
}

fn parse_hex(value: &str) -> Option<Rgb> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    Some([u8::from_str_radix(&hex[0..2],16).ok()?,u8::from_str_radix(&hex[2..4],16).ok()?,u8::from_str_radix(&hex[4..6],16).ok()?])
}

impl Composition {
    pub fn frames(&self) -> Result<Vec<anim::Frame>, String> {
        if self.layers.len() > 32 { return Err("A composition can contain at most 32 layers".into()); }
        let count = self.layers.iter().filter_map(|l| match &l.content { LayerContent::Frames { frames } => Some(frames.len()), _ => None }).max().unwrap_or(1).clamp(1, 1000);
        let mut out = Vec::with_capacity(count);
        for n in 0..count {
            let mut frame = anim::Frame { colors: vec![[0,0,0]; KEY_COUNT], hold_ms: 50, fade_ms: 0 };
            for layer in &self.layers {
                if !layer.visible { continue; }
                let alpha = layer.opacity.clamp(0.0, 1.0);
                let (colors, hold, fade) = match &layer.content {
                    LayerContent::Static { color } => (vec![*color; KEY_COUNT], 50, 0),
                    LayerContent::Frames { frames } => {
                        if frames.is_empty() { continue; }
                        let f = &frames[n % frames.len()];
                        (f.colors.clone(), f.hold_ms, f.fade_ms)
                    }
                };
                frame.hold_ms = hold.max(20);
                frame.fade_ms = fade;
                for i in 0..KEY_COUNT {
                    if !layer.mask.is_empty() && !layer.mask.get(i).copied().unwrap_or(false) { continue; }
                    let src = colors.get(i).copied().unwrap_or([0,0,0]);
                    frame.colors[i] = std::array::from_fn(|c| {
                        let d = frame.colors[i][c] as f32; let s = src[c] as f32 * alpha;
                        let out = match layer.blend { Blend::Normal => d * (1.0-alpha) + s, Blend::Add => d+s,
                            Blend::Screen => 255.0 - (255.0-d) * (255.0-s) / 255.0,
                            Blend::Multiply => d * (s + 255.0 * (1.0-alpha)) / 255.0, Blend::Max => d.max(s) };
                        out.round().clamp(0.0,255.0) as u8
                    });
                }
            }
            out.push(frame);
        }
        Ok(out)
    }
}

pub fn settings(comp: &Composition) -> Result<anim::Settings, String> {
    Ok(anim::Settings { kind: anim::Kind::Custom, frames: comp.frames()?, ..anim::Settings::default() })
}

#[derive(Debug, Clone, Serialize)]
pub struct BootFrame {
    pub colors: Vec<Rgb>,
    pub frame_count: usize,
}

/// Composite a composition and return its first frame (t = 0) along with total frame count
/// for writing as static boot lighting in keyboard flash memory.
pub fn boot_frame(comp: &Composition) -> Result<BootFrame, String> {
    let frames = comp.frames()?;
    let frame_count = frames.len();
    let colors = frames
        .into_iter()
        .next()
        .map(|f| f.colors)
        .unwrap_or_else(|| vec![[0, 0, 0]; KEY_COUNT]);
    Ok(BootFrame { colors, frame_count })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boot_frame_takes_first_frame_and_applies_masks_and_blending() {
        let mut mask = vec![false; KEY_COUNT];
        mask[5] = true;
        let comp = Composition {
            version: 1,
            name: "test".into(),
            layers: vec![
                Layer {
                    name: "base".into(),
                    visible: true,
                    opacity: 1.0,
                    blend: Blend::Normal,
                    mask: Vec::new(),
                    content: LayerContent::Frames {
                        frames: vec![
                            anim::Frame { colors: vec![[10, 20, 30]; KEY_COUNT], hold_ms: 50, fade_ms: 0 },
                            anim::Frame { colors: vec![[200, 200, 200]; KEY_COUNT], hold_ms: 50, fade_ms: 0 },
                        ],
                    },
                },
                Layer {
                    name: "accent".into(),
                    visible: true,
                    opacity: 1.0,
                    blend: Blend::Add,
                    mask,
                    content: LayerContent::Static { color: [100, 50, 25] },
                },
            ],
        };
        let boot = boot_frame(&comp).unwrap();
        assert_eq!(boot.frame_count, 2);
        assert_eq!(boot.colors.len(), KEY_COUNT);
        assert_eq!(boot.colors[0], [10, 20, 30]);
        assert_eq!(boot.colors[5], [110, 70, 55]);
    }
}
