use crate::weather::Conditions;
use crate::random::unit;
use crate::presets::Mode;
use std::fs::{File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

const HZ: u32 = 16_000;
const SAMPLES: u32 = HZ * 16;
const TAU: f32 = std::f32::consts::TAU;

pub struct Audio {
    path: PathBuf,
    player: Option<Child>,
    pub volume: f32,
    owns_file: bool,
}

impl Audio {
    pub fn new(volume: f32, directory: PathBuf) -> Self {
        let name = format!("ambience-{}.wav", std::process::id());
        Self {
            path: directory.join(name),
            player: None,
            volume,
            owns_file: false,
        }
    }

    pub fn update(&mut self, mode: Mode, weather: Conditions, speed: f32) -> io::Result<()> {
        if self.volume == 0.0 {
            self.stop();
            return Ok(());
        }
        if let Some(player) = &mut self.player {
            match player.try_wait()? {
                None => return Ok(()),
                Some(status) if !status.success() => {
                    return Err(io::Error::other(
                        "Audio player could not play the ambience.",
                    ))
                }
                Some(_) => {}
            }
        }
        if !cfg!(target_os = "macos") {
            return Err(io::Error::other(
                "Ambience playback requires afplay on macOS.",
            ));
        }
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let out: File = OpenOptions::new()
            .write(true)
            .truncate(true)
            .create_new(!self.owns_file)
            .open(&self.path)?;
        self.owns_file = true;
        let mut out = BufWriter::new(out);
        out.write_all(b"RIFF")?;
        out.write_all(&(36 + SAMPLES * 2).to_le_bytes())?;
        out.write_all(b"WAVEfmt ")?;
        out.write_all(&16u32.to_le_bytes())?;
        out.write_all(&[1, 0, 1, 0])?;
        out.write_all(&HZ.to_le_bytes())?;
        out.write_all(&(HZ * 2).to_le_bytes())?;
        out.write_all(&[2, 0, 16, 0])?;
        out.write_all(b"data")?;
        out.write_all(&(SAMPLES * 2).to_le_bytes())?;

        let (rumble, cadence) = match mode {
            Mode::Train => (0.66, (speed / 12.0).clamp(0.65, 4.2)),
            Mode::Drive => (0.43, 0.64),
            Mode::Sail => (0.18, 0.34),
            Mode::Walk => (0.12, 1.56),
        };
        let mut low = 0.0;
        let mut air = 0.0;
        for i in 0..SAMPLES {
            let time = i as f32 / HZ as f32;
            let white = unit(u64::from(i) ^ 217) * 2.0 - 1.0;
            low += (white - low) * 0.027;
            air += (white - air) * 0.196;
            let beat = 1.0 - (time * cadence).fract();
            let damp = (time * 20.0).min((16.0 - time) * 20.0).clamp(0.0, 1.0);
            let wind = 0.66 + (time * 0.52).sin() * 0.22 + (time * 1.27).sin() * 0.10;
            let wheel = rumble
                * (speed / 9.0).min(1.0)
                * (low * 0.46 + (time * TAU * 51.7).sin() * 0.042)
                * beat.powi(3);
            let weather_noise = (air * 0.16 + white * 0.039) * weather.sound_level;
            let weather_wind = low * wind * (0.18 + weather.wind * 0.46);
            let weather = weather_noise + weather_wind;
            let sample = ((wheel + weather) * damp * 30_000.0) as i16;
            out.write_all(&sample.to_le_bytes())?;
        }
        out.flush()?;
        self.player = Some(
            Command::new("afplay")
                .args(["-v", &self.volume.to_string()])
                .arg(&self.path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?,
        );
        Ok(())
    }

    pub fn stop(&mut self) {
        if let Some(mut player) = self.player.take() {
            let _ = player.kill();
            let _ = player.wait();
        }
    }
}

impl Drop for Audio {
    fn drop(&mut self) {
        self.stop();
        if self.owns_file {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}
