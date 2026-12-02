//! Windows: a cpal output stream on the default device.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::thread;

const FREQ: f32 = 600.0;

pub fn play(on: &Arc<AtomicBool>) {
    let Some(device) = cpal::default_host().default_output_device() else {
        return eprintln!("no audio device: running silent");
    };
    let Ok(config) = device.default_output_config() else {
        return eprintln!("no audio config: running silent");
    };
    let rate = config.sample_rate() as f32;
    let channels = config.channels() as usize;
    let ramp = 1. / (0.004 * rate); // 4 ms fade in/out, avoids clicks
    let on = on.clone();
    let (mut phase, mut gain) = (0.0f32, 0.0f32);

    let stream = device.build_output_stream(
        config.config(),
        move |data: &mut [f32], _| {
            let target = if on.load(Relaxed) { 1. } else { 0. };
            for frame in data.chunks_mut(channels) {
                gain += (target - gain).clamp(-ramp, ramp);
                phase = (phase + FREQ / rate).fract();
                frame.fill((phase * std::f32::consts::TAU).sin() * gain * 0.3);
            }
        },
        |e| eprintln!("audio error: {e}"),
        None,
    );
    match stream {
        Ok(stream) if stream.play().is_ok() => thread::park(), // dropping the stream stops it
        _ => eprintln!("audio stream failed: running silent"),
    }
}
