//! Sidetone with no system libraries: a thread streams a sine wave (or silence)
//! into a long-lived `pw-cat` process, paced to the wall clock so keying is instant.

use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::thread::{self, sleep};
use std::time::{Duration, Instant};

const RATE: f32 = 48_000.0;
const FREQ: f32 = 600.0;
const CHUNK: usize = 240; // 5 ms of samples
const LEAD: Duration = Duration::from_millis(12); // how far ahead of real time we write
const RAMP: f32 = 1.0 / 192.0; // 4 ms fade in/out, avoids clicks

pub struct Beeper(Arc<AtomicBool>);

impl Beeper {
    pub fn new() -> Self {
        let on = Arc::new(AtomicBool::new(false));
        let flag = on.clone();
        thread::spawn(move || play(&flag));
        Self(on)
    }

    pub fn set(&self, on: bool) {
        self.0.store(on, Relaxed);
    }
}

fn play(on: &AtomicBool) {
    let args =
        ["--playback", "--raw", "--rate", "48000", "--channels", "1", "--format", "s16", "--latency", "10ms", "-"];
    let Ok(mut player) =
        Command::new("pw-cat").args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
    else {
        return eprintln!("pw-cat not found: running silent");
    };
    let mut out = player.stdin.take().unwrap();

    sleep(Duration::from_millis(400)); // let the player start, or its backlog becomes latency
    let start = Instant::now();
    let (mut phase, mut gain) = (0.0f32, 0.0f32);
    for sent in (0..).step_by(CHUNK) {
        let due = Duration::from_secs_f32(sent as f32 / RATE).saturating_sub(LEAD);
        sleep(due.saturating_sub(start.elapsed()));

        let target = if on.load(Relaxed) { 1. } else { 0. };
        let chunk: Vec<u8> = (0..CHUNK)
            .flat_map(|_| {
                gain += (target - gain).clamp(-RAMP, RAMP);
                phase = (phase + FREQ / RATE).fract();
                let sample = (phase * std::f32::consts::TAU).sin() * gain * 0.3;
                ((sample * f32::from(i16::MAX)) as i16).to_le_bytes()
            })
            .collect();
        if out.write_all(&chunk).is_err() {
            return;
        }
    }
}
