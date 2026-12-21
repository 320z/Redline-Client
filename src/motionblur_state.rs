//! Motion Blur knobs, published for the world-drawn pass.
//!
//! The pass runs spliced into the render crate, so it cannot call back
//! into `Settings`; like `fx_state`/`hitbox_state`, the values cross as
//! atomics, refreshed once per frame from `sync_motionblur` in
//! `platform.rs`. All loads/stores are `Relaxed`: a one-frame-old value
//! is harmless, which is exactly the trade `fx_state` already makes.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

static ENABLED: AtomicBool = AtomicBool::new(false);
static NO_GUI: AtomicBool = AtomicBool::new(true);
static GUI_OPEN: AtomicBool = AtomicBool::new(false);
static INTENSITY: AtomicU8 = AtomicU8::new(100);
static MAX_BLUR: AtomicU8 = AtomicU8::new(4);
static SAMPLES_IDX: AtomicU8 = AtomicU8::new(1);
static MIN_SPEED: AtomicU8 = AtomicU8::new(2);

/// Frames of depth retention left after the last moving frame. The
/// needs hook requests `world_depth` only while this is non-zero, so
/// an idle camera pays no depth-store cost; the pass re-arms it
/// whenever the probe sees motion, and the first moving frame after
/// idle always wakes up unblurred (depth was not kept that frame).
static DEPTH_COOLDOWN: AtomicU8 = AtomicU8::new(0);
/// Whether the needs hook asked for depth on the current frame build.
/// `world_drawn` reads it to know the depth buffer it was handed is
/// this frame's, not a discarded leftover.
static DEPTH_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Frames of retention currently armed.
pub fn cooldown() -> u8 {
    DEPTH_COOLDOWN.load(Ordering::Relaxed)
}

/// Record this frame build's depth decision (needs hook writes,
/// pass reads).
pub fn request_depth(want: bool) {
    DEPTH_REQUESTED.store(want, Ordering::Relaxed);
}

/// Whether depth was requested for the current frame build.
pub fn depth_requested() -> bool {
    DEPTH_REQUESTED.load(Ordering::Relaxed)
}

/// Re-arm retention for at least `frames` more frames (the pass,
/// on seeing camera motion). Never shortens an existing arm.
pub fn arm_cooldown(frames: u8) {
    DEPTH_COOLDOWN.fetch_max(frames, Ordering::Relaxed);
}

/// Spend one frame of retention (the pass, on a still frame).
pub fn tick_cooldown() {
    let _ = DEPTH_COOLDOWN.try_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
        Some(v.saturating_sub(1))
    });
}

/// Drop retention entirely (disabled, menu-skipped, resize/teleport).
pub fn reset_cooldown() {
    DEPTH_COOLDOWN.store(0, Ordering::Relaxed);
}

/// One consistent read of every published value, for the render pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub enabled: bool,
    pub no_gui: bool,
    pub gui_open: bool,
    pub intensity: u8,
    pub max_blur: u8,
    pub samples_idx: u8,
    pub min_speed: u8,
}

/// Publish the current knobs. Numeric values clamp to their settings
/// ranges, so a stale or hand-edited value can never reach the shader.
pub fn set(
    enabled: bool,
    no_gui: bool,
    gui_open: bool,
    intensity: u8,
    max_blur: u8,
    samples_idx: u8,
    min_speed: u8,
) {
    ENABLED.store(enabled, Ordering::Relaxed);
    NO_GUI.store(no_gui, Ordering::Relaxed);
    GUI_OPEN.store(gui_open, Ordering::Relaxed);
    INTENSITY.store(intensity.clamp(10, 200), Ordering::Relaxed);
    MAX_BLUR.store(max_blur.clamp(1, 10), Ordering::Relaxed);
    SAMPLES_IDX.store(samples_idx.min(3), Ordering::Relaxed);
    MIN_SPEED.store(min_speed.min(20), Ordering::Relaxed);
}

pub fn snapshot() -> Snapshot {
    Snapshot {
        enabled: ENABLED.load(Ordering::Relaxed),
        no_gui: NO_GUI.load(Ordering::Relaxed),
        gui_open: GUI_OPEN.load(Ordering::Relaxed),
        intensity: INTENSITY.load(Ordering::Relaxed),
        max_blur: MAX_BLUR.load(Ordering::Relaxed),
        samples_idx: SAMPLES_IDX.load(Ordering::Relaxed),
        min_speed: MIN_SPEED.load(Ordering::Relaxed),
    }
}
