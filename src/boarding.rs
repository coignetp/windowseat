//! Timetable-driven train geometry, door interlocks and short passenger routes.
//! The exterior renderer and the platform use the same car and door coordinates.
use crate::geography::Point;
use crate::random::hash;
use crate::transport::Station;
use crate::world::smooth;
use crate::world::station::{Size, StationLayout, BACK, LIP, STRIP};
use serde::Serialize;

pub const CAR_LENGTH: f64 = 41.;
pub const CAR_CENTERS: [f64; 3] = [-CAR_LENGTH, 0., CAR_LENGTH];
pub const DOOR_OFFSETS: [f64; 2] = [-12., 12.];
pub const HALF_DOOR: f64 = 1.65;
pub const LATCH_LEAD: f64 = 1.;
const SLIDE: f64 = 0.8;
const THRESHOLD: f64 = LIP - 0.30;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Door {
    pub point: Point,
    pub active: bool,
    pub open: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Phase {
    Approach,
    Opening,
    Alighting,
    Waiting,
    Boarding,
    Closing,
    Latched,
    Away,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Passenger {
    pub id: u64,
    pub point: Point,
    pub door: usize,
    pub boarding: bool,
    pub walking: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Visit {
    pub number: i64,
    pub phase: Phase,
    pub doors: [Door; 6],
    pub passengers: Vec<Passenger>,
}

pub fn door_x(center: f64, door: usize) -> f64 {
    center + CAR_CENTERS[door / 2] + DOOR_OFFSETS[door % 2]
}

impl Visit {
    pub fn sample(
        site: &StationLayout,
        stop: &Station,
        time: f64,
        train_x: f64,
        speed: f64,
    ) -> Self {
        let age = time - stop.arrival;
        let left = stop.arrival + stop.dwell - time;
        let phase = if age < 0. {
            Phase::Approach
        } else if left <= 0. {
            Phase::Away
        } else if left <= LATCH_LEAD {
            Phase::Latched
        } else if time >= stop.arrival + stop.dwell - (LATCH_LEAD + SLIDE) {
            Phase::Closing
        } else if time >= stop.arrival + stop.dwell - 6.8 {
            Phase::Boarding
        } else if time < stop.arrival + SLIDE {
            Phase::Opening
        } else if age < 6. {
            Phase::Alighting
        } else {
            Phase::Waiting
        };
        let stopped = speed == 0. && (train_x - site.stop.x).abs() < 0.01 && age >= 0. && left > 0.;
        let open = smooth(age / SLIDE) * smooth((left - LATCH_LEAD) / SLIDE);
        let doors = std::array::from_fn(|i| {
            let x = door_x(train_x, i);
            let active = stopped && site.platforms[0].serves(x, HALF_DOOR);
            Door {
                point: Point { x, z: THRESHOLD },
                active,
                open: if active { open } else { 0. },
            }
        });
        let mut visit = Self {
            number: stop.number,
            phase,
            doors,
            passengers: Vec::new(),
        };
        if age >= -25. && left > 0. {
            visit.route(site, age, left);
        }
        visit
    }

    fn route(&mut self, site: &StationLayout, age: f64, left: f64) {
        let counts = match site.size {
            Size::Halt => (1, 1),
            Size::Village => (2, 2),
            Size::Town => (4, 2),
            Size::Major => (6, 3),
        };
        // One queue per served door. Keep a clear lane beside the exit.
        let actor_key = |id: u64| hash(site.key ^ 0x4abc_9df5_6721 ^ id.wrapping_mul(0x9e37_79b9));
        let exit = door_x(site.stop.x, 2);
        let side = (site.entrance.x - exit).signum();
        for index in [2, 3, 1, 4, 0, 5].into_iter().take(counts.0) {
            let x = door_x(site.stop.x, index);
            if !site.platforms[0].serves(x, HALF_DOOR) {
                continue;
            }
            let start = 6.8 - index as f64 * 0.10;
            let progress = ((start - left) / (start - 2.1)).clamp(0., 1.);
            if progress >= 1. {
                continue;
            }
            let queue = Point {
                x: x - side * 2.25,
                z: STRIP + 0.85,
            };
            let point = if progress == 0. {
                queue
            } else {
                if self.doors[index].open != 1. {
                    continue;
                }
                along(
                    &[queue, Point { x, z: STRIP }, self.doors[index].point],
                    progress,
                )
            };
            self.passengers.push(Passenger {
                id: actor_key(index as u64),
                point,
                door: index,
                boarding: true,
                walking: progress > 0.,
            });
        }
        // Alighters take the door nearest the entrance, then turn along the free
        // strip and leave at the back gate. Even the shortest dwell permits
        // the last passenger to leave the door lane before boarding starts.
        for i in 0..counts.1 {
            let start = 0.9 + f64::from(i) * 0.92;
            let t = (age - start) / 9.5;
            if !(0.0..1.0).contains(&t) || !self.doors[2].active {
                continue;
            }
            let point = along(
                &[
                    self.doors[2].point,
                    Point { x: exit, z: STRIP },
                    Point {
                        x: site.entrance.x,
                        z: STRIP,
                    },
                    Point {
                        x: site.entrance.x,
                        z: BACK,
                    },
                ],
                t,
            );
            if point.z < LIP && self.doors[2].open != 1. {
                continue;
            }
            self.passengers.push(Passenger {
                id: actor_key(16 + i as u64),
                point,
                door: 2,
                boarding: false,
                walking: true,
            });
        }
    }
}

/// Constant speed along a polyline, independent of the frame step.
fn along(path: &[Point], t: f64) -> Point {
    let length = |pair: &[Point]| (pair[1].x - pair[0].x).hypot(pair[1].z - pair[0].z);
    let mut distance = t * path.windows(2).map(length).sum::<f64>();
    for pair in path.windows(2) {
        let segment = length(pair);
        if distance < segment {
            let u = distance / segment;
            return Point {
                x: pair[0].x + (pair[1].x - pair[0].x) * u,
                z: pair[0].z + (pair[1].z - pair[0].z) * u,
            };
        }
        distance -= segment;
    }
    *path.last().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        presets::{Camera, Mode, Region},
        scene::Scene,
        simulation::{Engine, Ride},
        transport::{station, station_cues, StationCue},
        world::{station_layout, World},
    };

    #[test]
    fn short_and_long_stops_only_board_through_active_open_doors() {
        for &region in Region::ALL {
            for size in Size::ALL {
                let mut stop = (0..1000)
                    .map(|seed| station(seed, region, 2))
                    .find(|s| station_layout(s).size == size)
                    .expect("naturally generated size");
                let site = station_layout(&stop);
                for dwell in [15., 40.] {
                    stop.dwell = dwell;
                    let a = stop.arrival;
                    let d = a + dwell;
                    let sample = |t| Visit::sample(&site, &stop, t, stop.x, 0.);
                    let mid = sample(a + 3.);
                    let count = mid
                        .doors
                        .iter()
                        .filter(|door| door.active && door.open == 1.)
                        .count();
                    assert_eq!(count, if size == Size::Halt { 5 } else { 6 });
                    assert!(!sample(d - LATCH_LEAD)
                        .doors
                        .iter()
                        .any(|door| door.open > 0.));
                    assert!(sample(d).passengers.is_empty());
                    assert!(Visit::sample(&site, &stop, a + 1., stop.x, 0.01)
                        .doors
                        .iter()
                        .all(|door| !door.active && door.open == 0.));
                    let mut boarded = false;
                    let mut alighted = false;
                    for tick in -30..=(dwell as i32 * 60 + 30) {
                        let time = a + f64::from(tick) / 60.;
                        let visit = sample(time);
                        if tick % 2 == 0 {
                            assert_eq!(visit, sample(a + f64::from(tick / 2) / 30.));
                        }
                        for (i, actor) in visit.passengers.iter().enumerate() {
                            let p = actor.point;
                            let door = visit.doors[actor.door];
                            if p.z < LIP {
                                assert_eq!(door.open, 1.);
                                assert!(door.active && (p.x - door.point.x).abs() < HALF_DOOR);
                                if actor.boarding {
                                    boarded = true
                                } else {
                                    alighted = true
                                }
                            } else {
                                assert!(site.platforms[0].supports(p));
                            }
                            assert!(
                                !site.fixtures.iter().any(|f| f.base.contains(p, 0.29)),
                                "{region} {size:?} {actor:?} at {time}"
                            );
                            assert!(visit.passengers[..i]
                                .iter()
                                .all(
                                    |other| (p.x - other.point.x).hypot(p.z - other.point.z) > 0.55
                                ));
                            if actor.boarding && actor.walking {
                                assert!(!visit
                                    .passengers
                                    .iter()
                                    .any(|a| !a.boarding && a.point.z < STRIP));
                            }
                        }
                    }
                    assert!(boarded && alighted);
                }
            }
        }
    }

    #[test]
    fn reboard_offset_seek_pause_and_camera_changes_preserve_passengers_and_cues() {
        let mut ride = Ride::default();
        let stop = ride.train().next;
        let mut world = World::for_ride(&ride);
        let mut engine = Engine::new(&ride);
        let offset = 142.;
        ride.train_offset = offset;
        let at = stop.arrival + stop.dwell - 4. - offset;
        engine.advance(&mut ride, at);
        let first = Scene::sample(&mut world, &ride);
        assert_eq!(first.visit.as_ref().unwrap().phase, Phase::Boarding);
        let mut cues = vec![];
        let mut from = stop.arrival - 1.;
        for tick in 0..=2700 {
            let time = stop.arrival - 1. + f64::from(tick) / 60.;
            engine.advance(&mut ride, time - offset);
            station_cues(
                ride.seed,
                ride.region,
                from,
                ride.train_time(),
                |_, _, cue| cues.push(cue),
            );
            from = ride.train_time();
        }
        assert_eq!(cues, [StationCue::Release, StationCue::Latch]);
        let mut single = vec![];
        station_cues(
            ride.seed,
            ride.region,
            stop.arrival - 1.,
            from,
            |_, _, cue| single.push(cue),
        );
        assert_eq!(single, cues);
        for &camera in Camera::ALL {
            ride.camera = camera;
            engine.advance(&mut ride, at);
            let scene = Scene::sample(&mut world, &ride);
            assert_eq!(scene.visit, first.visit);
            assert_eq!(scene.district.layouts, first.district.layouts);
        }
        ride.change_mode(Mode::Walk);
        ride.elapsed += 2.;
        let on_foot = Scene::sample(&mut world, &ride);
        assert_eq!(on_foot.district.layouts, first.district.layouts);
        ride.change_mode(Mode::Train);
        let boarded = Scene::sample(&mut world, &ride);
        assert_eq!(boarded.district.layouts, first.district.layouts);
        let replay = Scene::sample(&mut World::for_ride(&ride), &ride);
        assert_eq!(boarded.visit, replay.visit);
    }
}
