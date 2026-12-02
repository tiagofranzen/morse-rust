//! Sidetone: a background thread plays a 600 Hz beep while the key is down.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::thread;

#[cfg_attr(windows, path = "audio/wasapi.rs")]
#[cfg_attr(not(windows), path = "audio/pipewire.rs")]
mod backend;

pub struct Beeper(Arc<AtomicBool>);

impl Beeper {
    pub fn new() -> Self {
        let on = Arc::new(AtomicBool::new(false));
        let flag = on.clone();
        thread::spawn(move || backend::play(&flag));
        Self(on)
    }

    pub fn set(&self, on: bool) {
        self.0.store(on, Relaxed);
    }
}
