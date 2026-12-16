use crate::simulation::Ride;
use crate::world::GENERATION;
use serde::{Deserialize, Serialize};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
pub struct State {
    generation: u32,
    pub ride: Option<Ride>,
    pub bookmarks: Vec<Ride>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            generation: GENERATION,
            ride: None,
            bookmarks: Vec::new(),
        }
    }
}

impl State {
    pub fn load(path: &Path) -> io::Result<Self> {
        Self::read(path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "Cannot load ride history at {}. {error} Use --state FILE for a separate ride history.",
                    path.display()
                ),
            )
        })
    }

    fn read(path: &Path) -> io::Result<Self> {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error),
        };
        let mut state: Self = serde_json::from_slice(&bytes).map_err(io::Error::other)?;
        if state.generation > GENERATION || state.generation == 0 {
            return Err(io::Error::other(format!(
                "State uses world generation {}. This build uses {}.",
                state.generation, GENERATION
            )));
        }
        // Earlier generations use the same ride coordinates and clock. Keep
        // their history and bookmarks usable; the next save records them under
        // the current terrain version.
        state.generation = GENERATION;
        let valid = |ride: &Ride| {
            ride.elapsed.is_finite()
                && ride.elapsed.abs() <= 1.0e12
                && ride.train_offset.abs() <= 3.0e12
                && (0.0..1440.0).contains(&ride.minutes)
                && ride.navigation.is_none_or(|n| n.valid())
                && ride.yielding.len() <= crate::collision::YIELD_LIMIT
                && ride.yielding.iter().all(|response| response.valid())
                && ride
                    .contact
                    .is_none_or(|contact| ride.navigation.is_some_and(|nav| contact.valid(nav)))
                && ride.transfer.is_none_or(|t| {
                    t.x.is_finite()
                        && t.x.abs() < 3.0e13
                        && t.at.is_finite()
                        && t.at.abs() <= 1.0e12
                })
        };
        if state
            .ride
            .iter()
            .chain(&state.bookmarks)
            .any(|ride| !valid(ride))
        {
            return Err(io::Error::other(
                "Saved ride has an invalid time or position.",
            ));
        }
        Ok(state)
    }

    pub fn record(path: &Path, ride: &Ride, bookmark: bool) -> io::Result<usize> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            std::fs::create_dir_all(parent)?;
        }
        let mut lock_path = path.as_os_str().to_os_string();
        lock_path.push(".lock");
        let lock = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        // Closing the descriptor releases the lock, including on an error path.
        if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let mut state = Self::load(path)?;
        state.ride = Some(ride.clone());
        if bookmark {
            state.bookmarks.push(ride.clone());
        }
        state.save(path)?;
        Ok(state.bookmarks.len())
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        let sequence = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temporary = path.with_extension(format!("json.tmp-{}-{sequence}", std::process::id()));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        let result = (|| {
            serde_json::to_writer_pretty(&mut file, self).map_err(io::Error::other)?;
            file.write_all(b"\n")?;
            file.sync_all()?;
            std::fs::rename(&temporary, path)
        })();
        if result.is_err() {
            let _ = std::fs::remove_file(temporary);
        }
        result
    }
}

pub fn default_path() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("windowseat/state.json")
}

pub fn moment(ride: &Ride) -> String {
    let transfer = ride
        .transfer
        .map(|t| format!(" --origin {}@{}", t.x, t.at))
        .unwrap_or_default();
    let navigation = ride.navigation.map_or_else(String::new, |n| {
        let start = format!(" --start {},{} --start-at {}", n.point.x, n.point.z, n.at);
        if let Some(course) = n.course {
            let ramp = if course.ease_in { " --ease-in" } else { "" };
            format!(
                "{start} --heading {} --initial-heading {} --throttle {}{ramp}",
                course.heading, course.start_heading, course.throttle
            )
        } else {
            start
        }
    });
    let contact = ride.contact.map_or_else(String::new, |c| {
        format!(
            " --contact {},{},{},{}",
            c.at, c.point.x, c.point.z, c.obstacle
        )
    });
    let mut yielding = String::new();
    for response in &ride.yielding {
        use std::fmt::Write as _;
        let _ = write!(
            yielding,
            " --yield {},{},{}",
            response.actor, response.at, response.side
        );
    }
    let schedule = if ride.train_offset == 0.0 {
        String::new()
    } else {
        format!(" --train-offset {}", ride.train_offset)
    };
    let still = if ride.still { " --still" } else { "" };
    format!("windowseat {} --generation {GENERATION} --seed {} --world {} --weather {} --camera {} --clock-base {} --at {}{schedule}{transfer}{navigation}{contact}{yielding}{still}",
        ride.mode,ride.seed,ride.region,ride.weather,ride.camera,ride.minutes,ride.elapsed)
}
