use crate::presets::{Mode, Region};
use crate::random::{hash, unit};
use serde::{Deserialize, Serialize};

const LEG_SECONDS: f64 = 700.0;
const LEG_METERS: f64 = 14_500.0;
const OPENING_OFFSET: f64 = 130.0;
const RAMP_SECONDS: f64 = 25.0;

#[derive(Clone, Debug)]
pub struct Station {
    pub number: i64,
    pub name: String,
    pub x: f64,
    pub arrival: f64,
    pub dwell: f64,
}

pub fn station(seed: u64, region: Region, number: i64) -> Station {
    let names = match region {
        Region::Komorebi => (
            [
                "Shiosai", "Hinode", "Aokawa", "Minato", "Mizunoki", "Yukihama", "Kogane",
                "Tsukimi",
            ],
            ["Bay", "Harbor", "North", "River", "Pines", "Road"],
        ),
        Region::Alpine => (
            [
                "Arolla", "Stein", "Silber", "Rosen", "Rigi", "Felsen", "Tannen", "Mürren",
            ],
            ["See", "Dorf", "Tal", "Pass", "Brücke", "Berg"],
        ),
        Region::Nordlys => (
            [
                "Skagen", "Lunde", "Fjordvik", "Bakke", "Sund", "Varden", "Havn", "Lys",
            ],
            ["Kai", "Nord", "Bru", "Vika", "Holm", "Dalen"],
        ),
        Region::Cyberpunk => (
            [
                "Hinode", "Neon", "Kairo", "Shin", "Mizuki", "Akari", "Tenjin", "Sora",
            ],
            [
                "Market", "Canal", "Junction", "Heights", "Arcade", "Central",
            ],
        ),
    };
    let key = hash(seed ^ number as u64 ^ 0x9e3f);
    let name = match (region, number) {
        (Region::Komorebi, 0) => "Shiosai Bay".into(),
        (Region::Komorebi, 1) => "Hinode Harbor".into(),
        (Region::Cyberpunk, 0) => "Depot Exchange".into(),
        (Region::Cyberpunk, 1) => "Market Station".into(),
        _ => format!(
            "{} {}",
            names.0[(key % 8) as usize],
            names.1[((key >> 12) % 6) as usize]
        ),
    };
    Station {
        number,
        name,
        arrival: number as f64 * LEG_SECONDS + (unit(key ^ 12) as f64 - 0.5) * 112.0
            - OPENING_OFFSET,
        x: number as f64 * LEG_METERS + (unit(key ^ 82) as f64 - 0.5) * 1800.0,
        dwell: 15.0 + unit(key ^ 708) as f64 * 25.0,
    }
}

pub fn around(seed: u64, region: Region, x: f64) -> [Station; 3] {
    let n = (x / LEG_METERS).round() as i64;
    [
        station(seed, region, n - 1),
        station(seed, region, n),
        station(seed, region, n + 1),
    ]
}

pub struct Journey {
    pub x: f64,
    pub speed: f64,
    pub current: Station,
    pub next: Station,
    pub dwell_left: f64,
    pub eta: f64,
}

pub fn journey(seed: u64, region: Region, elapsed: f64) -> Journey {
    let mut n = ((elapsed + OPENING_OFFSET) / LEG_SECONDS).floor() as i64;
    if station(seed, region, n).arrival > elapsed {
        n -= 1;
    } else if station(seed, region, n + 1).arrival <= elapsed {
        n += 1;
    }
    let current = station(seed, region, n);
    let next = station(seed, region, n + 1);
    let depart = current.arrival + current.dwell;
    let duration = next.arrival - depart;
    let t = (elapsed - depart).clamp(0.0, duration);
    let speed = (next.x - current.x) / (duration - RAMP_SECONDS);
    let ramp = RAMP_SECONDS;
    let (offset, velocity) = if t < ramp {
        (speed * t * t / (2.0 * ramp), speed * t / ramp)
    } else if t > duration - ramp {
        let remaining = duration - t;
        (
            next.x - current.x - speed * remaining * remaining / (2.0 * ramp),
            speed * remaining / ramp,
        )
    } else {
        (speed * (t - ramp / 2.0), speed)
    };
    Journey {
        x: current.x + offset,
        speed: velocity,
        dwell_left: (depart - elapsed).max(0.0),
        eta: next.arrival - elapsed,
        current,
        next,
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Transfer {
    pub mode: Mode,
    pub x: f64,
    pub at: f64,
}

/// Invert the timetable's acceleration and braking curves on one leg.
pub fn leg_time_at(first: &Station, next: &Station, x: f64) -> f64 {
    let offset = x - first.x;
    let remaining = next.x - x;
    if offset <= 0.0 {
        return first.arrival;
    }
    if remaining <= 0.0 {
        return next.arrival;
    }
    let depart = first.arrival + first.dwell;
    let duration = next.arrival - depart;
    let speed = (next.x - first.x) / (duration - RAMP_SECONDS);
    let ramp_distance = speed * RAMP_SECONDS * 0.5;
    if offset < ramp_distance {
        depart + (offset * 2.0 * RAMP_SECONDS / speed).sqrt()
    } else if remaining < ramp_distance {
        next.arrival - (remaining * 2.0 * RAMP_SECONDS / speed).sqrt()
    } else {
        depart + offset / speed + RAMP_SECONDS * 0.5
    }
}

pub fn train_time_at(seed: u64, region: Region, x: f64) -> f64 {
    let nearby = around(seed, region, x);
    if x < nearby[1].x {
        leg_time_at(&nearby[0], &nearby[1], x)
    } else {
        leg_time_at(&nearby[1], &nearby[2], x)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StationCue {
    Release,
    Latch,
}

/// A station number uniquely identifies a visit within a seeded, non-looping
/// route. Call only for uninterrupted train travel, with an exclusive start.
pub fn station_cues(
    seed: u64,
    region: Region,
    from: f64,
    to: f64,
    mut emit: impl FnMut(i64, f64, StationCue),
) {
    if to <= from {
        return;
    }
    let mut stop = journey(seed, region, from).current;
    while stop.arrival <= to {
        for (at, cue) in [
            (stop.arrival, StationCue::Release),
            (stop.arrival + stop.dwell - 1., StationCue::Latch),
        ] {
            if from < at && at <= to {
                emit(stop.number, at, cue);
            }
        }
        stop = station(seed, region, stop.number + 1);
    }
}
