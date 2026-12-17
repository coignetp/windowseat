//! Stateful ambience synthesis and continuous native output.
//!
//! The callback owns all oscillator and noise state, so block boundaries do not
//! reset the sound. The main thread only publishes small parameter changes.

use crate::presets::Mode;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, Stream, StreamConfig};
use std::io;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

const TAU: f32 = std::f32::consts::TAU;

#[derive(Default)]
struct Controls {
    volume: AtomicU32,
    speed: AtomicU32,
    rain: AtomicU32,
    wind: AtomicU32,
    mode: AtomicU32,
    enabled: AtomicBool,
    failed: AtomicBool,
}

impl Controls {
    fn set(&self, mode: Mode, rain: f32, wind: f32, speed: f32, volume: f32, enabled: bool) {
        self.mode.store(mode_id(mode), Ordering::Relaxed);
        self.speed
            .store(speed.max(0.0).to_bits(), Ordering::Relaxed);
        self.rain.store(rain.max(0.0).to_bits(), Ordering::Relaxed);
        self.wind.store(wind.max(0.0).to_bits(), Ordering::Relaxed);
        self.volume
            .store(volume.clamp(0.0, 1.0).to_bits(), Ordering::Relaxed);
        self.enabled.store(enabled, Ordering::Release);
    }
}

fn mode_id(mode: Mode) -> u32 {
    match mode {
        Mode::Train => 0,
        Mode::Drive => 1,
        Mode::Sail => 2,
        Mode::Walk => 3,
    }
}

/// A persistent synthesizer used directly by the native output callback and tests.
#[derive(Clone, Debug)]
pub struct Mixer {
    sample_rate: f32,
    phase: f32,
    hum_phase: f32,
    noise: u32,
    low: f32,
    air: f32,
    gain: f32,
}

impl Mixer {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate: sample_rate.max(1) as f32,
            phase: 0.0,
            hum_phase: 0.0,
            noise: 0x6d2b_79f5,
            low: 0.0,
            air: 0.0,
            gain: 0.0,
        }
    }

    pub fn render(
        &mut self,
        out: &mut [f32],
        channels: usize,
        mode: Mode,
        rain: f32,
        wind: f32,
        speed: f32,
        volume: f32,
        enabled: bool,
    ) {
        let channels = channels.max(1);
        let (rumble, cadence) = match mode {
            // Wheel taps are spaced by traveled distance, so they slow down as
            // the train brakes and stop when it is standing at a platform.
            Mode::Train => (0.66, (speed / 14.0).clamp(0.0, 4.2)),
            Mode::Drive => (0.43, 0.64),
            Mode::Sail => (0.18, 0.34),
            Mode::Walk => (0.12, 1.56),
        };
        let target_gain = if enabled { volume.clamp(0.0, 1.0) } else { 0.0 };
        let gain_step = 1.0 / (self.sample_rate * 0.035);
        for frame in out.chunks_mut(channels) {
            self.gain += (target_gain - self.gain).clamp(-gain_step, gain_step);
            self.noise ^= self.noise << 13;
            self.noise ^= self.noise >> 17;
            self.noise ^= self.noise << 5;
            let white = (self.noise as f32 / u32::MAX as f32) * 2.0 - 1.0;
            self.low += (white - self.low) * 0.027;
            self.air += (white - self.air) * 0.196;
            let beat = 0.5 + 0.5 * (self.phase * TAU).cos();
            let wheel = rumble
                * (speed / 9.0).min(1.0)
                * (self.low * 0.46 + (self.phase * TAU * 51.7).sin() * 0.042)
                * beat.powi(3);
            let carriage_hum = if mode == Mode::Train {
                (self.hum_phase * TAU).sin() * 0.014
            } else {
                0.0
            };
            let rain_sample = (self.air * 0.16 + white * 0.039) * rain;
            let breeze =
                self.low * (0.66 + (self.phase * TAU * 0.052).sin() * 0.22) * (0.18 + wind * 0.46);
            let sample =
                ((wheel + carriage_hum + rain_sample + breeze) * self.gain * 0.32).clamp(-1.0, 1.0);
            for value in frame {
                *value = sample;
            }
            self.phase = (self.phase + cadence / self.sample_rate).fract();
            self.hum_phase = (self.hum_phase + 67.0 / self.sample_rate).fract();
        }
    }
}

pub struct Audio {
    pub volume: f32,
    controls: Arc<Controls>,
    stream: Option<Stream>,
}

impl Audio {
    pub fn new(volume: f32, _directory: std::path::PathBuf) -> Self {
        Self {
            volume,
            controls: Arc::new(Controls::default()),
            stream: None,
        }
    }

    pub fn update(
        &mut self,
        mode: Mode,
        rain: f32,
        wind: f32,
        speed: f32,
        enabled: bool,
    ) -> io::Result<()> {
        self.controls.set(
            mode,
            rain,
            wind,
            speed,
            self.volume,
            enabled && self.volume > 0.0,
        );
        if self.volume == 0.0 || !enabled {
            return Ok(());
        }
        if self.controls.failed.load(Ordering::Acquire) {
            return Err(io::Error::other(
                "Native audio output stopped unexpectedly.",
            ));
        }
        if self.stream.is_none() {
            self.stream = Some(open_stream(self.controls.clone())?);
        }
        Ok(())
    }

    pub fn stop(&mut self) {
        self.controls.enabled.store(false, Ordering::Release);
        self.stream.take();
    }
}

fn open_stream(controls: Arc<Controls>) -> io::Result<Stream> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| io::Error::other("No audio output device is available."))?;
    let supported = device.default_output_config().map_err(io::Error::other)?;
    let sample_format = supported.sample_format();
    let config: StreamConfig = supported.into();
    let rate = config.sample_rate;
    let channels = config.channels as usize;
    let error_controls = controls.clone();
    let err = move |_error| error_controls.failed.store(true, Ordering::Release);
    let stream = match sample_format {
        SampleFormat::F32 => make_stream::<f32>(&device, config, controls, channels, rate, err),
        SampleFormat::I16 => make_stream::<i16>(&device, config, controls, channels, rate, err),
        SampleFormat::U16 => make_stream::<u16>(&device, config, controls, channels, rate, err),
        format => {
            return Err(io::Error::other(format!(
                "Unsupported audio sample format: {format:?}"
            )))
        }
    }
    .map_err(io::Error::other)?;
    stream.play().map_err(io::Error::other)?;
    Ok(stream)
}

fn make_stream<T: SizedSample + cpal::FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    controls: Arc<Controls>,
    channels: usize,
    rate: u32,
    error: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<Stream, cpal::Error> {
    let mut mixer = Mixer::new(rate);
    device.build_output_stream::<T, _, _>(
        config,
        move |data, _| {
            let mode = match controls.mode.load(Ordering::Relaxed) {
                1 => Mode::Drive,
                2 => Mode::Sail,
                3 => Mode::Walk,
                _ => Mode::Train,
            };
            let rain = f32::from_bits(controls.rain.load(Ordering::Relaxed));
            let wind = f32::from_bits(controls.wind.load(Ordering::Relaxed));
            let speed = f32::from_bits(controls.speed.load(Ordering::Relaxed));
            let volume = f32::from_bits(controls.volume.load(Ordering::Relaxed));
            let enabled = controls.enabled.load(Ordering::Acquire);
            let mut frame = [0.0f32; 1];
            for out in data.chunks_mut(channels) {
                mixer.render(&mut frame, 1, mode, rain, wind, speed, volume, enabled);
                let sample = T::from_sample(frame[0]);
                for value in out {
                    *value = sample;
                }
            }
        },
        error,
        None,
    )
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesis_is_identical_across_render_block_sizes() {
        let mut whole = Mixer::new(48_000);
        let mut split = Mixer::new(48_000);
        let mut a = vec![0.0; 48_000];
        let mut b = vec![0.0; 48_000];
        whole.render(&mut a, 1, Mode::Train, 0.3, 0.4, 8.0, 0.5, true);
        for block in b.chunks_mut(257) {
            split.render(block, 1, Mode::Train, 0.3, 0.4, 8.0, 0.5, true);
        }
        assert_eq!(a, b);
        assert!(a.iter().any(|sample| sample.abs() > 0.001));
    }

    #[test]
    fn gain_ramps_to_silence_without_resetting_phase() {
        let mut mixer = Mixer::new(48_000);
        let mut warm = vec![0.0; 2_000];
        mixer.render(&mut warm, 1, Mode::Train, 0.2, 0.2, 8.0, 0.5, true);
        let phase = mixer.phase;
        let mut fade = vec![0.0; 4_000];
        mixer.render(&mut fade, 1, Mode::Train, 0.2, 0.2, 8.0, 0.5, false);
        assert!(fade.first().unwrap().abs() > 0.0);
        assert!(fade.last().unwrap().abs() < 1e-6);
        assert_ne!(phase, mixer.phase);
    }
}
