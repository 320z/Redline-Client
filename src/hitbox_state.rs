// The hitbox style, written once a frame by the client and read by the box
// hook. The gizmos live in the reusable client library, so the mod reaches
// them through these atomics rather than the other way round.

use std::sync::atomic::{AtomicU8, AtomicU32, Ordering};

static ON: AtomicU8 = AtomicU8::new(0);
static EYE: AtomicU8 = AtomicU8::new(0);
static ARROW: AtomicU8 = AtomicU8::new(0);
static COLOR: AtomicU32 = AtomicU32::new(0xFFF2F4F8);
static WIDTH: AtomicU8 = AtomicU8::new(100);

/// What the box hook draws this frame.
pub struct Style {
    pub on: bool,
    pub eye: bool,
    pub arrow: bool,
    pub color: u32,
    /// Stroke width in percent of the vanilla 2.5 px.
    pub percent: u8,
}

pub fn set(on: bool, eye: bool, arrow: bool, color: u32, percent: u8) {
    let flag = |slot: &AtomicU8, value: bool| slot.store(value as u8, Ordering::Relaxed);
    flag(&ON, on);
    flag(&EYE, eye);
    flag(&ARROW, arrow);
    COLOR.store(color, Ordering::Relaxed);
    WIDTH.store(percent.min(200), Ordering::Relaxed);
}

pub fn style() -> Style {
    Style {
        on: ON.load(Ordering::Relaxed) != 0,
        eye: EYE.load(Ordering::Relaxed) != 0,
        arrow: ARROW.load(Ordering::Relaxed) != 0,
        color: COLOR.load(Ordering::Relaxed),
        percent: WIDTH.load(Ordering::Relaxed),
    }
}
