//! Vein miner switch: hold middle mouse, or double-press it to lock.
use std::sync::Mutex;
use std::time::{Duration, Instant};

struct State {
    held: bool,
    locked: bool,
    last: Option<Instant>,
}

static STATE: Mutex<State> = Mutex::new(State { held: false, locked: false, last: None });

pub fn button(pressed: bool) {
    let Ok(mut s) = STATE.lock() else { return };
    if pressed && !s.held {
        let now = Instant::now();
        if s.last.is_some_and(|t| now.duration_since(t) < Duration::from_millis(400)) {
            s.locked = !s.locked;
            s.last = None;
        } else {
            s.last = Some(now);
        }
    }
    s.held = pressed;
}

pub fn active() -> bool {
    STATE.lock().is_ok_and(|s| s.held || s.locked)
}
