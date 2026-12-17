use crate::presets::{Camera, Mode};
use crate::random::hash;
use crate::simulation::Ride;
use crate::transport;
use crate::world::{LandmarkKind, World};

const MIN_SHOT: f64 = 45.0;
const STATION_LEAD: f64 = 49.0;

#[derive(Clone, Copy)]
pub struct Shot {
    pub camera: Camera,
    /// Train time at the beginning of this cue, including a possible dissolve.
    pub start: f64,
    pub reason: &'static str,
}

#[derive(Clone, Copy)]
struct Cue {
    shot: Shot,
    to: f64,
}

pub fn decision(ride: &Ride, world: &World) -> Shot {
    let start = ride.train_time();
    if ride.camera != Camera::Director {
        return Shot {
            camera: ride.camera,
            start,
            reason: "manual",
        };
    }
    if ride.mode != Mode::Train {
        return Shot {
            camera: ride.mode.default_camera(),
            start,
            reason: "exploration",
        };
    }
    scheduled(ride, world, start)
}

pub fn shot(ride: &Ride, world: &World) -> Camera {
    decision(ride, world).camera
}

/// Evaluate both views at the same instant, even for a seek directly into a dissolve.
pub fn composition(ride: &Ride, world: &World) -> (Camera, Option<(Camera, f32)>) {
    if ride.camera != Camera::Director || ride.mode != Mode::Train || ride.still {
        return (shot(ride, world), None);
    }
    let now = ride.train_time();
    let Shot { camera, start, .. } = scheduled(ride, world, now);
    let age = now - start;
    if !(0.0..1.2).contains(&age) {
        return (camera, None);
    }
    let previous = scheduled(ride, world, start - 0.001).camera;
    let weight = crate::world::smooth(age / 1.2) as f32;
    (camera, (previous != camera).then_some((previous, weight)))
}

fn scheduled(ride: &Ride, world: &World, elapsed: f64) -> Shot {
    let train = transport::journey(ride.seed, ride.region, elapsed);
    let station_approach = train.next.arrival - STATION_LEAD;
    let approach = |start| Shot {
        camera: Camera::Driver,
        start,
        reason: "station approach",
    };
    let departure = train.current.arrival + train.current.dwell;
    let station = approach(train.current.arrival - STATION_LEAD);
    if train.dwell_left > 0.0 {
        return station;
    }
    if elapsed >= station_approach {
        return approach(station_approach);
    }

    let mut cues = Vec::with_capacity(5);
    let at = |x| transport::leg_time_at(&train.current, &train.next, x);
    let weather_view = |at, dry| {
        if rain_at(ride, at) {
            Camera::Window
        } else {
            dry
        }
    };
    let landmarks = world.leg_landmarks(&train.current, &train.next);
    let mut lakes = 0;
    for spot in landmarks {
        let center = at(spot.x);
        let entry = at(spot.x - spot.radius);
        let exit = at(spot.x + spot.radius);
        let cue = |start, to, camera| Cue {
            shot: Shot {
                camera,
                start,
                reason: spot.kind.name(),
            },
            to,
        };
        match spot.kind {
            LandmarkKind::Bridge => cues.push(cue(entry - 19.0, exit + 19.0, Camera::Exterior)),
            LandmarkKind::Village => cues.push(cue(entry - 8.0, center + 36.0, Camera::Window)),
            LandmarkKind::Lake => {
                let dry = if lakes == 0 {
                    Camera::Landscape
                } else {
                    Camera::Exterior
                };
                // Long shores can span several ordinary shots. Finish the
                // dissolve before entry and keep the angle past the far bank.
                let start = (entry - 2.0).min(center - 28.0);
                cues.push(cue(
                    start,
                    (exit + 2.0).max(center + 37.0),
                    weather_view(start, dry),
                ));
                lakes += 1;
            }
            LandmarkKind::Woods | LandmarkKind::City => {
                cues.push(cue(center - 32.0, center + 37.0, Camera::Window));
            }
            LandmarkKind::Fields | LandmarkKind::Canyon => {
                cues.push(cue(
                    center - 33.0,
                    center + 38.0,
                    weather_view(center - 33.0, Camera::Exterior),
                ));
            }
        }
    }
    // Reserve the entire approach even when a late landmark overlaps it.
    cues.retain(|cue| station_approach - cue.shot.start >= MIN_SHOT);
    cues.push(Cue {
        shot: approach(station_approach),
        to: train.next.arrival,
    });
    cues.sort_by(|a, b| a.shot.start.total_cmp(&b.shot.start));
    let mut previous = station;
    let mut end = departure;
    for (index, mut cue) in cues.into_iter().enumerate() {
        // An overlapping cue can only start once the previous one ends.
        // Use the actual cut for dissolve age, including right after dwell.
        cue.shot.start = cue.shot.start.max(end);
        if cue.shot.camera != Camera::Driver
            && cue.to.min(station_approach) - cue.shot.start < MIN_SHOT
        {
            continue;
        }
        if elapsed < cue.shot.start {
            return filler(
                ride,
                elapsed,
                end,
                cue.shot.start,
                previous,
                cue.shot.camera,
                hash(
                    world.key()
                        ^ train.current.number as u64
                        ^ (index as u64).wrapping_mul(0x9e3779b97f4a7c15),
                ),
            );
        }
        if elapsed < cue.to {
            return cue.shot;
        }
        end = end.max(cue.to);
        previous = cue.shot;
    }
    previous
}

fn rain_at(ride: &Ride, at: f64) -> bool {
    let mut sample = ride.clone();
    sample.elapsed = (at - ride.train_offset).max(0.0);
    crate::weather::conditions(&sample).visibility < 0.68
}

fn filler(
    ride: &Ride,
    elapsed: f64,
    start: f64,
    end: f64,
    previous: Shot,
    next: Camera,
    key: u64,
) -> Shot {
    let gap = end - start;
    if gap < MIN_SHOT {
        return previous;
    }
    let count = (gap / 105.0).ceil().max(1.0) as u64;
    let length = gap / count as f64;
    let index = ((elapsed - start) / length).floor().max(0.0) as u64;
    let cut = start + index as f64 * length;
    if start < 0.0 && cut < 0.0 && elapsed >= 0.0 {
        return Shot {
            camera: Camera::Window,
            start: cut,
            reason: "opening",
        };
    }
    if rain_at(ride, cut) {
        return Shot {
            camera: Camera::Window,
            start: cut,
            reason: "low visibility",
        };
    }
    let choices = [
        Camera::Window,
        Camera::Landscape,
        Camera::Carriage,
        Camera::Exterior,
    ];
    let choice = (hash(key) as usize).wrapping_add(index as usize) % choices.len();
    let camera = (0..choices.len())
        .map(|offset| choices[(choice + offset) % choices.len()])
        .find(|&camera| camera != previous.camera && camera != next)
        .unwrap_or(Camera::Window);
    Shot {
        camera,
        start: cut,
        reason: "between landmarks",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::{Region, Weather};

    #[test]
    fn trace_marks_the_actual_dissolve_and_holds_the_station() {
        let mut ride = Ride {
            seed: 1984,
            region: Region::Komorebi,
            camera: Camera::Director,
            elapsed: 208.0,
            ..Ride::default()
        };
        let world = World::new(ride.seed, ride.region);
        let woods = decision(&ride, &world);
        assert_eq!(woods.reason, "woods");
        assert!((woods.start - 207.907).abs() < 0.001);
        ride.elapsed = woods.start + 0.6;
        let (camera, blend) = composition(&ride, &world);
        assert_eq!(camera, Camera::Window);
        let (previous, weight) = blend.unwrap();
        assert_eq!(previous, Camera::Landscape);
        assert!((weight - 0.5).abs() < 0.001);

        let next = ride.train().next;
        for offset in [-STATION_LEAD, 0.0, next.dwell - 0.01] {
            ride.elapsed = next.arrival + offset;
            let shot = decision(&ride, &world);
            assert_eq!(shot.camera, Camera::Driver);
            assert_eq!(shot.reason, "station approach");
            assert_eq!(shot.start, next.arrival - STATION_LEAD);
        }
    }

    #[test]
    fn long_lakes_keep_one_angle_from_entry_through_exit() {
        for (seed, entry, exit) in [(1984, 676.711, 804.270), (1985, 180.087, 316.203)] {
            let mut ride = Ride {
                seed,
                elapsed: entry,
                region: Region::Alpine,
                camera: Camera::Director,
                weather: Weather::Clear,
                ..Ride::default()
            };
            let world = World::new(seed, ride.region);
            let camera = shot(&ride, &world);
            while ride.elapsed <= exit {
                assert_eq!(
                    composition(&ride, &world),
                    (camera, None),
                    "{}",
                    ride.elapsed
                );
                ride.elapsed += 0.25;
            }
        }
    }
}
