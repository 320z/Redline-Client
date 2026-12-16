use std::sync::atomic::{AtomicU8, Ordering};

static ON: AtomicU8 = AtomicU8::new(0);
static FIRE: AtomicU8 = AtomicU8::new(100);
static BLOCK: AtomicU8 = AtomicU8::new(100);
static WATER: AtomicU8 = AtomicU8::new(100);
static PUMPKIN: AtomicU8 = AtomicU8::new(100);
static PORTAL: AtomicU8 = AtomicU8::new(100);
static VIGNETTE: AtomicU8 = AtomicU8::new(100);
static POWDER: AtomicU8 = AtomicU8::new(100);

pub fn set(on: bool, fire: u8, block: u8, water: u8, pumpkin: u8, portal: u8, vignette: u8, powder: u8) {
    let store = |slot: &AtomicU8, value: u8| slot.store(value.min(100), Ordering::Relaxed);
    ON.store(on as u8, Ordering::Relaxed);
    store(&FIRE, fire);
    store(&BLOCK, block);
    store(&WATER, water);
    store(&PUMPKIN, pumpkin);
    store(&PORTAL, portal);
    store(&VIGNETTE, vignette);
    store(&POWDER, powder);
}

pub fn strengths() -> (bool, u8, u8, u8, u8, u8, u8, u8) {
    (
        ON.load(Ordering::Relaxed) != 0,
        FIRE.load(Ordering::Relaxed),
        BLOCK.load(Ordering::Relaxed),
        WATER.load(Ordering::Relaxed),
        PUMPKIN.load(Ordering::Relaxed),
        PORTAL.load(Ordering::Relaxed),
        VIGNETTE.load(Ordering::Relaxed),
        POWDER.load(Ordering::Relaxed),
    )
}
