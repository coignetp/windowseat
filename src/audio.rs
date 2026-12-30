//! Stateful ambience synthesis and continuous native output.
//!
//! The callback owns all oscillator and noise state, so block boundaries do not
//! reset the sound. The main thread only publishes small parameter changes.

use crate::{
    presets::{Mode, Region},
    scene::Scene,
    simulation::Ride,
    transport::{station_cues, StationCue},
    world::LandmarkKind,
};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SizedSample, Stream, StreamConfig};
use std::io;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;

const TAU: f32 = std::f32::consts::TAU;

#[derive(Default)]
struct Controls {
    seed: AtomicU32,
    volume: AtomicU32,
    speed: AtomicU32,
    rain: AtomicU32,
    wind: AtomicU32,
    mode: AtomicU32,
    enabled: AtomicBool,
    failed: AtomicBool,
    // Single producer and single consumer. Only scheduled cues need slots.
    queue: [AtomicU32; 8],
    head: AtomicU32,
    tail: AtomicU32,
    dropped: AtomicU32,
    underruns: AtomicU32,
    environment: [AtomicU32; 6],
}

impl Controls {
    fn push(&self, cue: StationCue) {
        let tail = self.tail.load(Ordering::Relaxed);
        if tail.wrapping_sub(self.head.load(Ordering::Acquire)) >= 8 {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        self.queue[tail as usize % 8].store(u32::from(cue == StationCue::Latch), Ordering::Relaxed);
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
    }
    fn pop(&self) -> Option<StationCue> {
        let head = self.head.load(Ordering::Relaxed);
        if head == self.tail.load(Ordering::Acquire) {
            return None;
        }
        let latch = self.queue[head as usize % 8].load(Ordering::Relaxed) != 0;
        self.head.store(head.wrapping_add(1), Ordering::Release);
        Some(if latch {
            StationCue::Latch
        } else {
            StationCue::Release
        })
    }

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
        Mode::Drive | Mode::Cycle => 1,
        Mode::Sail => 2,
        Mode::Walk | Mode::Lookout => 3,
    }
}

/// A persistent synthesizer used directly by the native output callback and tests.
#[derive(Clone, Debug)]
pub struct Mixer {
    sample_rate: f32,
    phase: f32,
    wheel_phase: f32,
    breeze_phase: f32,
    hum_phase: f32,
    noise: u32,
    low: f32,
    air: f32,
    gain: f32,
    cue: Option<(StationCue, f32)>,
    environment: [f32; 6],
    voices: [f32; 4],
    step: f32,
}

impl Mixer {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate: sample_rate.max(1) as f32,
            phase: 0.0,
            wheel_phase: 0.0,
            breeze_phase: 0.0,
            hum_phase: 0.0,
            noise: 0x6d2b_79f5,
            low: 0.0,
            air: 0.0,
            gain: 0.0,
            cue: None,
            environment: [0., 0., 0., 0., 1., 0.],
            voices: [0.; 4],
            step: 0.,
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
        let [brake, cover, bridge, market, rate, tunnel] = self.environment;
        let cadence = (speed * rate / 14.).max(0.);
        let selected = mode_id(mode) as usize;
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
            for (i, value) in self.voices.iter_mut().enumerate() {
                *value += (f32::from(i == selected) - *value) * (8. / self.sample_rate).min(1.);
            }
            let [train, drive, sail, walk] = self.voices;
            let wheel = train
                * 0.66
                * (speed / 9.0).min(1.0)
                * (self.low * 0.46 + (self.wheel_phase * TAU).sin() * 0.042)
                * beat.powi(3);
            let hum = (self.hum_phase * TAU).sin();
            let carriage_hum = train * hum * 0.014;
            let rain_sample = ((self.air * 0.16 + white * 0.039) * (1. - cover)
                + cover * (self.air * 0.09 + white.signum() * (white.abs() - 0.94).max(0.) * 4.))
                * rain;
            let motion = (speed / 1.6).clamp(0., 1.);
            self.step = (self.step + speed * rate / (0.91 * self.sample_rate)).fract();
            let transfers = motion
                * (drive * self.air * 0.32
                    + sail * self.low * (0.62 + beat * 0.38)
                    + walk * self.air * (1. - self.step * 6.).max(0.) * 0.87);
            let location = tunnel * train * motion * (self.low * 0.39 + 0.025 * hum)
                + market * self.low * (0.23 + 0.12 * beat)
                + bridge * train * motion * (self.low * 0.32 + 0.04 * hum)
                + train * brake * (self.air * 0.32 + (self.hum_phase * TAU * 13.).sin() * 0.03);
            let mut door = 0.;
            if let Some((kind, age)) = self.cue {
                let (duration, value) = match kind {
                    StationCue::Release => (0.74, (white - self.air) * 0.22 + self.air * 0.26),
                    StationCue::Latch => (0.14, hum * 0.28 + white * 0.17),
                };
                let attack = (age / 0.012).min(1.);
                door = value * attack * (1. - age / duration).max(0.).powi(2);
                self.cue = (age < duration).then_some((kind, age + 1. / self.sample_rate));
            }
            let breeze =
                self.low * (0.66 + (self.breeze_phase * TAU).sin() * 0.22) * (0.18 + wind * 0.46);
            let sample =
                ((door + transfers + location + wheel + carriage_hum + rain_sample + breeze)
                    * self.gain
                    * 0.32)
                    .clamp(-1.0, 1.0);
            for value in frame {
                *value = sample;
            }
            // Non-integer harmonics must not restart at every wheel beat.
            let cycles = cadence / self.sample_rate;
            self.phase = (self.phase + cycles).fract();
            self.wheel_phase = (self.wheel_phase + cycles * 51.7).fract();
            self.breeze_phase = (self.breeze_phase + cycles * 0.052).fract();
            self.hum_phase = (self.hum_phase + 67.0 / self.sample_rate).fract();
        }
    }
}

pub struct Audio {
    pub volume: f32,
    controls: Arc<Controls>,
    stream: Option<Stream>,
    previous: Option<(u64, Region, f64, f64)>,
}

impl Audio {
    pub fn new(volume: f32, _directory: std::path::PathBuf) -> Self {
        Self {
            volume,
            controls: Arc::new(Controls::default()),
            stream: None,
            previous: None,
        }
    }

    pub fn update(
        &mut self,
        ride: &Ride,
        scene: &Scene,
        rate: f64,
        enabled: bool,
    ) -> io::Result<()> {
        if self.volume == 0. || !enabled {
            self.stop();
            return Ok(());
        }
        self.publish(ride, scene, rate);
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

    fn publish(&mut self, ride: &Ride, scene: &Scene, rate: f64) {
        self.controls
            .seed
            .store((ride.seed ^ (ride.seed >> 32)) as u32, Ordering::Relaxed);
        let time = ride.train_time();
        let train = ride.mode == Mode::Train && !ride.still;
        let mut brake = 0.;
        if train {
            if let Some((seed, region, offset, from)) = self.previous {
                if (seed, region, offset) == (ride.seed, ride.region, ride.train_offset) {
                    station_cues(seed, region, from, time, |_, _, cue| {
                        self.controls.push(cue)
                    });
                }
            }
            self.previous = Some((ride.seed, ride.region, ride.train_offset, time));
            brake = (-ride.train().acceleration).clamp(0., 1.) as f32;
        } else {
            self.previous = None;
        }
        let point = scene.pose.point;
        let district = &scene.district;
        let tunnel = district.railway.tunnel(point);
        let loss = tunnel.map_or(0., |t| t.light_loss(point));
        let exposure = tunnel.map_or(1., |t| t.exposure(point));
        let cover = district
            .shelters
            .iter()
            .map(|s| {
                let lateral = if train { 0. } else { (s.z - point.z).abs() };
                ((26. - (point.x - s.x).abs()) / 4.).clamp(0., 1.)
                    * ((5. - lateral) / 2.).clamp(0., 1.)
            })
            .fold(0., f64::max);
        let bridge = district
            .landmarks
            .iter()
            .filter(|l| l.kind == LandmarkKind::Bridge)
            .map(|l| ((l.radius - (point.x - l.x).abs()) / 30.).clamp(0., 1.))
            .fold(0., f64::max);
        let market = if ride.region == Region::Cyberpunk {
            (1. - district.station_distance(point.x) / 180.).max(0.)
        } else {
            0.
        };
        for (slot, value) in self.controls.environment.iter().zip([
            brake,
            cover as f32,
            bridge as f32,
            market as f32,
            rate as f32,
            loss,
        ]) {
            slot.store(value.to_bits(), Ordering::Relaxed);
        }
        self.controls.set(
            ride.mode,
            scene.weather.sound_level * exposure,
            scene.weather.wind * (1. - loss),
            scene.pose.speed.abs() as f32,
            self.volume,
            true,
        );
    }

    pub fn counters(&self) -> (u32, u32) {
        (
            self.controls.dropped.load(Ordering::Relaxed),
            self.controls.underruns.load(Ordering::Relaxed),
        )
    }

    pub fn stop(&mut self) {
        self.controls.enabled.store(false, Ordering::Release);
        self.stream.take();
        self.controls.failed.store(false, Ordering::Release);
        self.previous = None;
        self.controls.head.store(
            self.controls.tail.load(Ordering::Acquire),
            Ordering::Release,
        );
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
    let err = move |error: cpal::Error| {
        if error.kind() == cpal::ErrorKind::Xrun {
            error_controls.underruns.fetch_add(1, Ordering::Relaxed);
        } else {
            error_controls.failed.store(true, Ordering::Release);
        }
    };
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
    mixer.noise = (mixer.noise ^ controls.seed.load(Ordering::Acquire)).max(1);
    device.build_output_stream::<T, _, _>(
        config,
        move |data, _| {
            let (mode, rain, wind, speed, volume, enabled) = mixer.begin_block(&controls);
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

#[cfg(test)]
mod station_tests {
    use super::*;
    #[test]
    fn offline_approach() {
        let region = Region::Komorebi;
        let station = crate::transport::station(1984, region, 1);
        for hz in [15, 30, 60] {
            let mut mixer = Mixer::new(12000);
            let mut block = vec![0.; 12000 / hz];
            let mut cues = Vec::new();
            let mut peak = 0f32;
            for step in 0..60 * hz {
                let from = 535. + step as f64 / hz as f64;
                let to = 535. + (step + 1) as f64 / hz as f64;
                station_cues(1984, region, from, to, |n, at, cue| {
                    assert_eq!(n, 1);
                    assert!(to - at <= 1. / hz as f64);
                    cues.push((at, cue));
                    mixer.cue = Some((cue, 0.));
                });
                let speed = crate::transport::journey(1984, region, to).speed;
                mixer.render(&mut block, 1, Mode::Train, 0.2, 0.4, speed as f32, 1., true);
                for sample in &block {
                    assert!(sample.is_finite());
                    peak = peak.max(sample.abs());
                }
            }
            assert_eq!(
                cues,
                [
                    (station.arrival, StationCue::Release),
                    (station.arrival + station.dwell - 1., StationCue::Latch)
                ]
            );
            assert!((0.05..1.).contains(&peak));
        }
    }
    #[test]
    fn slow_update_and_muting() {
        let mut audio = Audio::new(0., Default::default());
        station_cues(1984, Region::Komorebi, 530., 600., |_, _, cue| {
            audio.controls.push(cue)
        });
        assert_eq!(audio.controls.pop(), Some(StationCue::Release));
        assert_eq!(audio.controls.pop(), Some(StationCue::Latch));
        assert_eq!(audio.controls.pop(), None);
        for _ in 0..9 {
            audio.controls.push(StationCue::Release);
        }
        assert_eq!(audio.controls.dropped.load(Ordering::Relaxed), 1);
        audio.stop();
        assert_eq!(audio.controls.pop(), None);
        let ride = Ride::default();
        let scene = Scene::sample(&mut crate::world::World::new(ride.seed, ride.region), &ride);
        audio.update(&ride, &scene, 1., true).unwrap();
        assert!(audio.stream.is_none());
        audio.volume = 0.5;
        audio.controls.failed.store(true, Ordering::Release);
        assert!(audio.update(&ride, &scene, 1., true).is_err());
    }
}

impl Mixer {
    fn begin_block(&mut self, controls: &Controls) -> (Mode, f32, f32, f32, f32, bool) {
        let enabled = controls.enabled.load(Ordering::Acquire);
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

        self.environment = std::array::from_fn(|i| {
            f32::from_bits(controls.environment[i].load(Ordering::Relaxed))
        });
        if mode != Mode::Train || !enabled {
            self.cue = None;
            // Only the callback advances the consumer while the stream is live.
            controls
                .head
                .store(controls.tail.load(Ordering::Acquire), Ordering::Release);
        } else if self.cue.is_none() {
            self.cue = controls.pop().map(|cue| (cue, 0.));
        }

        (mode, rain, wind, speed, volume, enabled)
    }
}

#[test]
#[ignore = "write offline listening samples"]
fn listening_samples() {
    use crate::presets::Weather;
    use std::io::Write;
    std::fs::create_dir_all("target/plan-review").unwrap();
    for weather in [Weather::Clear, Weather::Drizzle] {
        let mut ride = Ride {
            seed: 1984,
            region: Region::Komorebi,
            minutes: 870.,
            weather,
            ..Ride::default()
        };
        let mut world = crate::world::World::new(ride.seed, ride.region);
        let mut audio = Audio::new(0.7, Default::default());
        let mut mixer = Mixer::new(48000);
        mixer.noise ^= ride.seed as u32;
        let mut block = [0.; 1600];
        let mut out = std::io::BufWriter::new(
            std::fs::File::create(format!("target/plan-review/{weather}.pcm")).unwrap(),
        );
        for tick in 0..1800 {
            ride.elapsed = 535. + tick as f64 / 30.;
            let scene = Scene::sample(&mut world, &ride);
            audio.publish(&ride, &scene, 1.);
            let (mode, rain, wind, speed, volume, enabled) = mixer.begin_block(&audio.controls);
            mixer.render(&mut block, 1, mode, rain, wind, speed, volume, enabled);
            for sample in block {
                assert!(sample.abs() < 1.);
                out.write_all(&((sample * 32767.) as i16).to_le_bytes())
                    .unwrap();
            }
        }
        assert_eq!(audio.counters(), (0, 0));
    }
}

#[test]
fn layers_and_wheel_distance_are_update_rate_independent() {
    fn wave(hz: usize, rate: f32, layer: Option<usize>, mode: Mode) -> Vec<f32> {
        let mut m = Mixer::new(12000);
        m.environment[4] = rate;
        if let Some(i) = layer {
            m.environment[i] = 1.;
        }
        let mut out = vec![0.; 12000];
        for block in out.chunks_mut(12000 / hz) {
            m.render(block, 1, mode, 0.6, 0.2, 10., 0.8, true);
        }
        let expected = (rate * 10. / 14.).fract();
        assert!((m.phase - expected).abs() < 0.001);
        out
    }
    for rate in [0.5, 1., 2., 8.] {
        let reference = wave(60, rate, None, Mode::Train);
        for hz in [15, 30, 60] {
            for i in 0..4 {
                let layer = wave(hz, rate, Some(i), Mode::Train);
                assert!(layer != reference);
                assert!(layer == wave(60, rate, Some(i), Mode::Train));
            }
            for mode in [Mode::Walk, Mode::Drive, Mode::Sail] {
                assert!(wave(hz, rate, None, mode) != reference);
            }
        }
    }
}

#[test]
fn camera_switch_pause_and_unscheduled_halt() {
    let mut ride = Ride::default();
    let mut world = crate::world::World::new(ride.seed, ride.region);
    let mut audio = Audio::new(0.5, Default::default());
    let stop = ride.train().next;
    let mut publish = |ride: &Ride, audio: &mut Audio| {
        audio.publish(ride, &Scene::sample(&mut world, ride), 1.);
    };
    ride.elapsed = stop.arrival - 0.1;
    publish(&ride, &mut audio);
    ride.elapsed += 0.2;
    publish(&ride, &mut audio);
    ride.camera = crate::presets::Camera::Director;
    publish(&ride, &mut audio);
    assert_eq!(audio.controls.pop(), Some(StationCue::Release));
    assert_eq!(audio.controls.pop(), None);
    audio.stop();
    ride.elapsed = stop.arrival + stop.dwell;
    publish(&ride, &mut audio);
    ride.still = true;
    ride.elapsed += 700.;
    publish(&ride, &mut audio);
    assert_eq!(audio.controls.pop(), None);
}

#[test]
fn still_views_do_not_drive_motion_layers() {
    for &mode in Mode::ALL {
        let ride = Ride {
            still: true,
            mode,
            ..Ride::default()
        };
        let scene = Scene::sample(&mut crate::world::World::new(ride.seed, ride.region), &ride);
        let mut audio = Audio::new(0.5, Default::default());
        audio.publish(&ride, &scene, 1.);
        let (_, _, _, speed, _, _) = Mixer::new(48000).begin_block(&audio.controls);
        assert_eq!(speed, 0., "{mode}");
    }
}

#[test]
fn transferring_away_cancels_pending_station_sounds() {
    let mut ride = Ride::default();
    let mut world = crate::world::World::new(ride.seed, ride.region);
    let mut audio = Audio::new(0.5, Default::default());
    let mut mixer = Mixer::new(48000);
    ride.elapsed = ride.train().next.arrival - 0.1;
    audio.publish(&ride, &Scene::sample(&mut world, &ride), 1.);
    ride.elapsed += 0.2;
    audio.publish(&ride, &Scene::sample(&mut world, &ride), 1.);
    ride.change_mode(Mode::Walk);
    audio.publish(&ride, &Scene::sample(&mut world, &ride), 1.);
    mixer.begin_block(&audio.controls);
    assert!(mixer.cue.is_none());
    assert_eq!(audio.controls.pop(), None);
}

#[test]
fn wheel_wrap_and_station_attack_are_continuous() {
    let mut mixer = Mixer::new(48000);
    mixer.gain = 1.;
    mixer.voices[0] = 1.;
    let sample = |mut m: Mixer| {
        let mut out = [0.];
        m.render(&mut out, 1, Mode::Train, 0., 0., 14., 1., true);
        out[0]
    };
    let reference = sample(mixer.clone());
    mixer.phase = 0.999999;
    assert!((sample(mixer.clone()) - reference).abs() < 0.00001);
    for kind in [StationCue::Release, StationCue::Latch] {
        mixer.cue = Some((kind, 0.));
        assert!((sample(mixer.clone()) - reference).abs() < 0.00001);
    }
}
