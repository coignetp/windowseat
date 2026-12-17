use crate::collision::{Contact, Reaction, YIELD_LIMIT};
use crate::geography::Point;
use crate::navigation::{Course, Navigation};
use crate::output::Encoding;
use crate::persistence::{self, State};
use crate::presets::Mode;
use crate::simulation::Ride;
use crate::transport::Transfer;
use crate::world::{fresh_seed, GENERATION};
use crate::Result;
use std::path::PathBuf;

pub struct Options {
    pub ride: Ride,
    pub resolution: (u32, u32),
    pub encoding: Encoding,
    pub export: Option<PathBuf>,
    pub diagnostic: bool,
    pub benchmark: Option<usize>,
    pub simulate: Option<f64>,
    pub timeline: bool,
    pub frames: Option<usize>,
    pub state_path: PathBuf,
    pub save: bool,
    pub list: bool,
    pub share: bool,
    pub volume: f32,
    pub cache: bool,
    pub double_buffer: bool,
    pub check_graphics: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            ride: Ride::default(),
            resolution: (960, 540),
            encoding: Encoding::Zlib,
            export: None,
            diagnostic: false,
            benchmark: None,
            simulate: None,
            timeline: false,
            frames: None,
            state_path: persistence::default_path(),
            save: true,
            list: false,
            share: false,
            volume: 0.0,
            cache: true,
            double_buffer: true,
            check_graphics: true,
        }
    }
}

fn duration(v: &str) -> Result<f64> {
    let parts: Vec<_> = v.split(':').collect();
    let seconds = if let [h, m, s] = parts.as_slice() {
        let (h, m, s) = (h.parse::<u32>()?, m.parse::<u32>()?, s.parse::<f64>()?);
        if m >= 60 || !(0.0..60.0).contains(&s) {
            return Err("Invalid travel time".into());
        }
        f64::from(h) * 3600.0 + f64::from(m) * 60.0 + s
    } else {
        v.parse()?
    };
    if seconds.abs() <= 1.0e12 {
        Ok(seconds)
    } else {
        Err("Travel time is out of range".into())
    }
}

fn time(v: &str) -> Result<f64> {
    let (h, m) = v.split_once(':').ok_or("Expected HH:MM")?;
    let (h, m) = (h.parse::<u32>()?, m.parse::<u32>()?);
    if h < 24 && m < 60 {
        Ok(f64::from(h * 60 + m))
    } else {
        Err("Clock must be within 00:00 and 23:59".into())
    }
}

fn resolution(v: &str) -> Result<(u32, u32)> {
    let (w, h) = v.split_once('x').ok_or("Expected WIDTHxHEIGHT")?;
    let (w, h) = (w.parse()?, h.parse()?);
    if (32..=3840).contains(&w) && (18..=2160).contains(&h) {
        Ok((w, h))
    } else {
        Err("Resolution must fit within 32x18 and 3840x2160".into())
    }
}

fn validate_generation(generation: u32) -> Result<()> {
    if generation == GENERATION {
        Ok(())
    } else {
        Err(format!(
            "This moment requires world generation {generation}, but this build supports generation {GENERATION}."
        )
        .into())
    }
}

const HELP: &str = "\
Windowseat · An endless railway journey for Ghostty

Usage
  windowseat [train|walk|drive|sail] [options]
  --help, -h                       Show this help
  --version, -V                    Print the installed version

Scenery
  --seed N                         Choose a seed for a reproducible ride
  --world WORLD                    komorebi, alpine, nordlys, cyberpunk
  --weather WEATHER                {weather}
  --time HH:MM                     Initial local time, default 17:30
  --camera CAMERA                  window, carriage, driver, exterior
  --at SECONDS|HH:MM:SS             Seek to an elapsed travel time
  --train-offset SECONDS           Align the railway timetable after boarding
  --still                          Hold the viewpoint and clock while waves and clouds move
  --start X,Z                      Set exploration position in meters along and across the railway
  --start-at SECONDS|HH:MM:SS       Anchor the course at an earlier travel time
  --heading DEGREES                Start exploration on a manual heading
  --throttle 0..1                  Set exploration speed as a fraction of the mode's top speed

Playback
  --resolution WxH                 Default 960x540, also 640x360, 320x180 or custom
  --ambience                       Enable local ambience on macOS
  --volume 0..1                     Set ambience volume directly
  --resume                         Resume the previous ride
  --bookmark N                     Resume a numbered bookmark
  --list-bookmarks                  Print saved bookmarks and launch commands
  --share                          Print a launch command that recreates this moment
  --state FILE                     Override the state file
  --no-save                        Leave the state file alone on exit
  --skip-graphics-check            Start on a known graphics-capable terminal without probing it

Review
  --export FILE.png                 Save a deterministic frame and exit
  --diagnostic                      Render the sampled scene as a route map; requires --export
  --benchmark N                    Time CPU rendering and Kitty encoding without a terminal
  --simulate SECONDS|HH:MM:SS       Run the timed route without rendering
  --timeline                       Print camera, weather, landmark and station changes with --simulate
  --frames N                       Play N terminal frames and report throughput
  --encoding raw|zlib              Default zlib
  --replacement single|double      Default double
  --uncached                       Rebuild the sky on every frame

Controls
  1–4 choose a camera. Tab shows the route, Space pauses, Q exits.
  While exploring, 1 looks ahead, 2 right, 3 left, 4 low, 5 high and 6 resets the view.
  Left and Right seek 30s. Up and Down change rate.
  G cycles worlds, N starts a new seed, B bookmarks, S exports a PNG.
  T, W, D and A transfer to train, walking, driving and sailing.
  In exploration modes, J and L steer, I and K adjust throttle, R turns around and F switches route following.
  M toggles ambience, - and + adjust its volume.
";

pub fn parse() -> Result<Option<(Options, State)>> {
    let mut opt = Options::default();
    let mut mode = None;
    let mut seed = None;
    let mut region = None;
    let mut weather = None;
    let mut camera = None;
    let mut minutes = None;
    let mut elapsed = None;
    let mut train_offset = None;
    let mut origin = None;
    let mut start = None;
    let mut start_at = None;
    let mut heading: Option<f64> = None;
    let mut start_heading: Option<f64> = None;
    let mut throttle: Option<f64> = None;
    let mut contact = None;
    let mut yielding = Vec::new();
    let mut ease_in = false;
    let mut resume = false;
    let mut bookmark: Option<usize> = None;
    let mut still = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = || args.next().ok_or_else(|| format!("{arg} needs a value"));
        match arg.as_str() {
            "--version" | "-V" => {
                println!("windowseat {}", env!("CARGO_PKG_VERSION"));
                return Ok(None);
            }
            "--help" | "-h" => {
                let weather = crate::weather::catalog()
                    .iter()
                    .map(|entry| entry.id.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                print!("{}", HELP.replace("{weather}", &weather));
                return Ok(None);
            }
            "train" | "walk" | "drive" | "sail" => mode = Some(arg.parse()?),
            "--seed" => seed = Some(value()?.parse()?),
            "--world" => region = Some(value()?.parse()?),
            "--weather" => weather = Some(value()?.parse()?),
            "--camera" => camera = Some(value()?.parse()?),
            "--time" => minutes = Some(time(&value()?)?),
            "--clock-base" => {
                let base = value()?.parse()?;
                if !(0.0..1440.0).contains(&base) {
                    return Err("Clock base must be within 0..1440 minutes".into());
                }
                minutes = Some(base);
            }
            "--at" => elapsed = Some(duration(&value()?)?),
            "--train-offset" => {
                let offset: f64 = value()?.parse()?;
                if !offset.is_finite() || offset.abs() > 3.0e12 {
                    return Err("Invalid train timetable offset".into());
                }
                train_offset = Some(offset);
            }
            "--origin" => {
                let v = value()?;
                let (x, at) = v
                    .split_once('@')
                    .ok_or("Expected a transfer origin of METERS@SECONDS")?;
                let x: f64 = x.parse()?;
                if x.abs() >= 3.0e13 || !x.is_finite() {
                    return Err("Transfer origin is out of range".into());
                }
                origin = Some((x, duration(at)?));
            }
            "--start" => {
                let v = value()?;
                let (x, z) = v
                    .split_once(',')
                    .ok_or("Expected a position of X,Z in meters")?;
                start = Some(Point {
                    x: x.parse()?,
                    z: z.parse()?,
                });
            }
            "--start-at" => start_at = Some(duration(&value()?)?),
            "--heading" => heading = Some(value()?.parse()?),
            "--initial-heading" => start_heading = Some(value()?.parse()?),
            "--throttle" => throttle = Some(value()?.parse()?),
            "--contact" => {
                let v = value()?;
                let fields: Vec<_> = v.split(',').collect();
                let [at, x, z, kind] = fields.as_slice() else {
                    return Err("Invalid saved contact".into());
                };
                contact = Some(Contact {
                    at: duration(at)?,
                    point: Point {
                        x: x.parse()?,
                        z: z.parse()?,
                    },
                    obstacle: kind.parse()?,
                });
            }
            "--ease-in" => ease_in = true,
            "--yield" => {
                let v = value()?;
                let fields: Vec<_> = v.split(',').collect();
                let [actor, at, side] = fields.as_slice() else {
                    return Err("Invalid saved traffic response".into());
                };
                let response = Reaction {
                    actor: actor.parse()?,
                    at: duration(at)?,
                    side: side.parse()?,
                };
                if !response.valid() || yielding.len() == YIELD_LIMIT {
                    return Err("Saved traffic response is out of range".into());
                }
                yielding.push(response);
            }
            "--generation" => {
                validate_generation(value()?.parse()?)?;
            }
            "--resolution" => opt.resolution = resolution(&value()?)?,
            "--still" => still = true,
            "--ambience" => opt.volume = 0.26,
            "--volume" => {
                opt.volume = value()?.parse()?;
                if !(0.0..=1.0).contains(&opt.volume) {
                    return Err("Volume must be within 0..1".into());
                }
            }
            "--resume" => resume = true,
            "--bookmark" => bookmark = Some(value()?.parse()?),
            "--list-bookmarks" => opt.list = true,
            "--share" => opt.share = true,
            "--state" => opt.state_path = value()?.into(),
            "--no-save" => opt.save = false,
            "--skip-graphics-check" => opt.check_graphics = false,
            "--uncached" => opt.cache = false,
            "--export" => opt.export = Some(value()?.into()),
            "--diagnostic" => opt.diagnostic = true,
            "--benchmark" => opt.benchmark = Some(value()?.parse::<usize>()?.max(1)),
            "--timeline" => opt.timeline = true,
            "--simulate" => {
                let seconds = duration(&value()?)?;
                if !(1.0..=31_536_000.0).contains(&seconds) {
                    return Err("Simulation duration must be from one second to one year".into());
                }
                opt.simulate = Some(seconds);
            }
            "--frames" => opt.frames = Some(value()?.parse::<usize>()?.max(1)),
            "--encoding" => {
                opt.encoding = match value()?.as_str() {
                    "zlib" => Encoding::Zlib,
                    "raw" => Encoding::Raw,
                    _ => return Err("Encoding must be raw or zlib".into()),
                }
            }
            "--replacement" => {
                opt.double_buffer = match value()?.as_str() {
                    "single" => false,
                    "double" => true,
                    _ => return Err("Replacement must be single or double".into()),
                }
            }
            _ => return Err(format!("Unknown option {arg}. See --help.").into()),
        }
    }
    let headless = opt.export.is_some()
        || opt.benchmark.is_some()
        || opt.simulate.is_some()
        || opt.share
        || opt.list;
    let state = if resume
        || bookmark.is_some()
        || opt.list
        || (opt.save && !headless && opt.frames.is_none())
    {
        State::load(&opt.state_path)?
    } else {
        State::default()
    };
    let saved = resume || bookmark.is_some();
    let mut ride = if let Some(bookmark) = bookmark {
        state
            .bookmarks
            .get(bookmark.wrapping_sub(1))
            .cloned()
            .ok_or("Bookmark number does not exist")?
    } else if resume {
        state
            .ride
            .clone()
            .ok_or("No saved ride. Start a trip before using --resume.")?
    } else {
        Ride::default()
    };
    if let Some(seed) = seed.or_else(|| (!saved).then(fresh_seed)) {
        if ride.seed != seed {
            ride.train_offset = 0.0;
            ride.transfer = None;
            ride.navigation = None;
            ride.contact = None;
            ride.yielding.clear();
        }
        ride.seed = seed;
    }
    if let Some(region) = region {
        if ride.region != region {
            ride.train_offset = 0.0;
            ride.transfer = None;
            ride.navigation = None;
            ride.contact = None;
            ride.yielding.clear();
        }
        ride.region = region;
    }
    if let Some(weather) = weather {
        ride.weather = weather;
    }
    if still {
        ride.still = true;
    }
    if let Some(mode) = mode {
        if saved {
            ride.change_mode(mode);
        } else {
            ride.mode = mode;
        }
        if camera.is_none() && !saved {
            ride.camera = mode.default_camera();
        }
    }
    if let Some(camera) = camera {
        ride.camera = camera;
    }
    if let Some(minutes) = minutes {
        ride.minutes = minutes;
    }
    if let Some(elapsed) = elapsed {
        ride.elapsed = elapsed;
    }
    if let Some(offset) = train_offset {
        ride.train_offset = offset;
    }
    if let Some((x, at)) = origin {
        ride.navigation = None;
        ride.contact = None;
        ride.yielding.clear();
        ride.transfer = Some(Transfer {
            mode: ride.mode,
            x,
            at,
        });
    }
    if start.is_some()
        || start_at.is_some()
        || heading.is_some()
        || start_heading.is_some()
        || throttle.is_some()
        || ease_in
    {
        if ride.mode == Mode::Train {
            return Err("Starting position and heading apply to walk, drive and sail".into());
        }
        let pose = ride.pose();
        let course =
            if heading.is_some() || start_heading.is_some() || throttle.is_some() || ease_in {
                let heading = heading.unwrap_or(pose.heading);
                Some(Course {
                    heading,
                    start_heading: start_heading.unwrap_or(heading),
                    throttle: throttle.unwrap_or(1.0),
                    ease_in,
                })
            } else {
                None
            };
        let navigation = Navigation {
            at: start_at.unwrap_or(ride.elapsed),
            point: start.unwrap_or(pose.point),
            course,
        };
        if !navigation.valid() {
            return Err("Exploration position or course is out of range".into());
        }
        ride.navigation = Some(navigation);
        ride.contact = None;
        ride.yielding.clear();
        ride.transfer = None;
    }
    if let Some(contact) = contact {
        if ride.mode == Mode::Train || ride.navigation.is_none_or(|nav| !contact.valid(nav)) {
            return Err("Saved contact requires a valid exploration course".into());
        }
        ride.contact = Some(contact);
    }
    if !yielding.is_empty() {
        ride.yielding = yielding;
    }
    if opt.timeline && (opt.simulate.is_none() || ride.mode != Mode::Train) {
        return Err("--timeline requires a train simulation".into());
    }
    if opt.diagnostic && opt.export.is_none() {
        return Err("--diagnostic requires --export".into());
    }
    opt.ride = ride;
    Ok(Some((opt, state)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_moments_require_their_original_generation() {
        assert!(validate_generation(GENERATION).is_ok());
        for generation in [0, GENERATION - 1, GENERATION + 1] {
            let error = validate_generation(generation).unwrap_err().to_string();
            assert!(error.contains(&format!("generation {generation}")));
            assert!(error.contains(&format!("supports generation {GENERATION}")));
        }
    }
}
