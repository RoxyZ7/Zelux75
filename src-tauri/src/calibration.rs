//! Per-channel output calibration applied at the single HID frame boundary.
use crate::protocol::Rgb;
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

static RED: AtomicU8 = AtomicU8::new(100);
static GREEN: AtomicU8 = AtomicU8::new(100);
static BLUE: AtomicU8 = AtomicU8::new(100);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorCalibration {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Default for ColorCalibration {
    fn default() -> Self { Self { red: 100, green: 100, blue: 100 } }
}

impl ColorCalibration {
    pub fn set_global(self) {
        RED.store(self.red.min(100), Ordering::Relaxed);
        GREEN.store(self.green.min(100), Ordering::Relaxed);
        BLUE.store(self.blue.min(100), Ordering::Relaxed);
    }

    pub fn global() -> Self {
        Self { red: RED.load(Ordering::Relaxed), green: GREEN.load(Ordering::Relaxed), blue: BLUE.load(Ordering::Relaxed) }
    }

    pub fn apply(self, color: Rgb) -> Rgb {
        [self.red, self.green, self.blue].into_iter().zip(color)
            .map(|(factor, channel)| ((channel as u16 * factor.min(100) as u16) / 100) as u8)
            .collect::<Vec<_>>().try_into().expect("RGB has three channels")
    }
}
