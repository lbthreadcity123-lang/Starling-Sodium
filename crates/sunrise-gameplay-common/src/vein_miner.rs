//! Vein miner: hold middle mouse to break the whole vein. A quick tap picks the block instead.
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

static HELD: AtomicBool = AtomicBool::new(false);
static BYPASS: AtomicBool = AtomicBool::new(false);
static PRESSED_AT: Mutex<Option<Instant>> = Mutex::new(None);

pub fn button(pressed: bool) {
    HELD.store(pressed, Ordering::Relaxed);
}

pub fn active() -> bool {
    HELD.load(Ordering::Relaxed)
}

pub fn press_started() {
    if let Ok(mut t) = PRESSED_AT.lock() {
        *t = Some(Instant::now());
    }
}

/// True if the middle button was released quickly (a tap, meant as pick block).
pub fn tap_released() -> bool {
    PRESSED_AT
        .lock()
        .ok()
        .and_then(|mut t| t.take())
        .is_some_and(|t| t.elapsed() < Duration::from_millis(200))
}

pub fn bypass() -> bool {
    BYPASS.load(Ordering::Relaxed)
}

pub fn set_bypass(v: bool) {
    BYPASS.store(v, Ordering::Relaxed);
}
