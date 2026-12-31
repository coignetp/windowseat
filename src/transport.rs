use crate::presets::{Mode, Region};
use crate::random::{hash, unit};
use serde::{Deserialize, Serialize};

const LEG_SECONDS: f64 = 700.0;
const LEG_METERS: f64 = 14_500.0;
const OPENING_OFFSET: f64 = 130.0;
const RAMP_SECONDS: f64 = 25.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    pub seed: u64,
    pub region: Region,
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
        seed,
        region,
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
    pub acceleration: f64,
    pub jerk: f64,
    pub current: Station,
    pub next: Station,
    pub dwell_left: f64,
    pub eta: f64,
}

// Smooth the first and last three seconds of acceleration. Symmetry gives
// exactly half the cruise distance over a ramp, preserving every timetable
// boundary and every cruise position, including existing water review pins.
const BLEND: f64 = 3.;

fn ramp(t: f64, cruise: f64) -> (f64, f64, f64, f64) {
    let a = cruise / (RAMP_SECONDS - BLEND);
    if t > RAMP_SECONDS - BLEND {
        let remaining = RAMP_SECONDS - t;
        let (x, v, acc, jerk) = ramp(remaining, cruise);
        return (
            cruise * (RAMP_SECONDS * 0.5 - remaining) + x,
            cruise - v,
            acc,
            -jerk,
        );
    }
    if t >= BLEND {
        let dt = t - BLEND;
        return (
            a * (0.15 * BLEND * BLEND + 0.5 * dt * (BLEND + dt)),
            a * (0.5 * BLEND + dt),
            a,
            0.,
        );
    }
    let u = t / BLEND;
    let u2 = u * u;
    (
        a * t * t * u2 * (0.25 - u * 0.1),
        a * t * u2 * (1. - u * 0.5),
        a * u2 * (3. - 2. * u),
        a * 6. * u * (1. - u) / BLEND,
    )
}

fn ramp_time(distance: f64, cruise: f64) -> f64 {
    // Monotone even at the zero-speed endpoint where Newton's derivative
    // vanishes. Only positions on a ramp need inversion.
    let (mut lo, mut hi) = (0., RAMP_SECONDS);
    for _ in 0..50 {
        let mid = (lo + hi) * 0.5;
        if ramp(mid, cruise).0 < distance {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) * 0.5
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
    let (x, velocity, acceleration, jerk) = if t < RAMP_SECONDS {
        let (distance, speed, a, j) = ramp(t, speed);
        (current.x + distance, speed, a, j)
    } else if t > duration - RAMP_SECONDS {
        let (distance, speed, a, j) = ramp(duration - t, speed);
        (next.x - distance, speed, -a, j)
    } else {
        (current.x + speed * (t - RAMP_SECONDS / 2.), speed, 0., 0.)
    };
    Journey {
        x,
        speed: velocity,
        acceleration,
        jerk,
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
        depart + ramp_time(offset, speed)
    } else if remaining < ramp_distance {
        next.arrival - ramp_time(remaining, speed)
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
            (
                stop.arrival + stop.dwell - crate::boarding::LATCH_LEAD,
                StationCue::Latch,
            ),
        ] {
            if from < at && at <= to {
                emit(stop.number, at, cue);
            }
        }
        stop = station(seed, region, stop.number + 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_ramps_are_monotone_invertible_and_meet_the_original_timetable() {
        for seed in [0, 1984, 1985, u64::MAX] {
            for n in -4..6 {
                let first = station(seed, Region::Alpine, n);
                let next = station(seed, Region::Alpine, n + 1);
                let depart = first.arrival + first.dwell;
                let cruise = (next.x - first.x) / (next.arrival - depart - RAMP_SECONDS);
                let sample = |t| journey(seed, Region::Alpine, t);
                for at in [depart, next.arrival - RAMP_SECONDS] {
                    let mut prior = sample(at - 1. / 60.);
                    for tick in 0..=1501 {
                        let time = at + f64::from(tick) / 60.;
                        let now = sample(time);
                        assert!((first.x..=next.x).contains(&now.x));
                        assert!((0.0..=cruise + 1e-10).contains(&now.speed));
                        assert!(now.x >= prior.x && (now.speed - prior.speed).abs() < 0.03);
                        assert!((now.acceleration - prior.acceleration).abs() < 0.02);
                        assert!(now.jerk.abs() < 0.8);
                        if tick % 23 == 0 {
                            let back = leg_time_at(&first, &next, now.x);
                            assert!((sample(back).x - now.x).abs() < 1e-8);
                        }
                        prior = now;
                    }
                }
                for at in [first.arrival, depart, next.arrival] {
                    let stopped = sample(at);
                    assert_eq!(
                        (stopped.speed, stopped.acceleration, stopped.jerk),
                        (0., 0., 0.)
                    );
                }
                let midpoint = (depart + next.arrival) / 2.;
                assert!((sample(midpoint).x - (first.x + next.x) / 2.).abs() < 1e-8);
            }
        }
    }
}
