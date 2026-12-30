use crate::geography::{Geography, Point};
use crate::navigation::{Course, Navigation};
use crate::presets::{Mode, Region};
use crate::simulation::Ride;
use crate::world::{smooth, Feature, FeatureKind, World};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

const STEP: f64 = 0.125;
const REPLAY_STEPS: u64 = 3840;
const APPROACH_STEPS: u64 = 128;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Obstacle {
    Building,
    Tree,
    Car,
    Pedestrian,
    Boat,
}

impl fmt::Display for Obstacle {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Building => "building",
            Self::Tree => "tree",
            Self::Car => "car",
            Self::Pedestrian => "pedestrian",
            Self::Boat => "boat",
        })
    }
}

impl FromStr for Obstacle {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "building" => Ok(Self::Building),
            "tree" => Ok(Self::Tree),
            "car" => Ok(Self::Car),
            "pedestrian" => Ok(Self::Pedestrian),
            "boat" => Ok(Self::Boat),
            _ => Err("Unknown obstacle"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    pub at: f64,
    pub point: Point,
    pub obstacle: Obstacle,
}

impl Contact {
    pub fn valid(self, navigation: Navigation) -> bool {
        self.at.abs() <= 1.0e12
            && self.at >= navigation.at
            && self.point.x.abs() < 5.0e13
            && self.point.z.abs() < 5.0e13
            && navigation.course.is_some_and(|course| {
                course.throttle > 0.0 || course.start_throttle.unwrap_or_default() > 0.
            })
    }
}

pub const YIELD_LIMIT: usize = 8;
const YIELD_MERGE: f64 = 1.65;
const YIELD_WAIT: f64 = 2.35;
const YIELD_HOLD: f64 = 6.0;
const YIELD_END: f64 = 9.0;
const CAR_STOP_GAP: f64 = 3.2;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reaction {
    pub actor: u64,
    pub at: f64,
    pub side: i8,
}

impl Reaction {
    pub fn valid(self) -> bool {
        self.at.abs() <= 1.0e12 && matches!(self.side, -1 | 1)
    }

    pub fn ready_at(self) -> f64 {
        self.at + YIELD_WAIT
    }

    fn amount(self, time: f64) -> f64 {
        let age = time - self.at;
        smooth(age / YIELD_MERGE) * (1.0 - smooth((age - YIELD_HOLD) / (YIELD_END - YIELD_HOLD)))
    }
}

pub fn actor_position(map: Geography, feature: &Feature, now: f64, yielding: &[Reaction]) -> Point {
    let point = map.feature(feature, now);
    if feature.kind != FeatureKind::Car {
        return point;
    }
    let Some(response) = yielding
        .iter()
        .rev()
        .find(|r| r.actor == feature.key && (r.at..r.at + YIELD_END).contains(&now))
    else {
        return point;
    };
    let amount = response.amount(now);
    let anchor = map.feature(feature, response.at);
    let x = point.x + (anchor.x - point.x) * amount * 0.68;
    let lane = map.section(x).road;
    let lane_offset = if feature.key & 1 == 0 { -2.0 } else { 2.0 };
    Point {
        x,
        z: lane + lane_offset + f64::from(response.side) * 5.8 * amount,
    }
}

struct Encounter {
    contact: Contact,
    response: Option<Reaction>,
}

pub struct Traffic {
    world: World,
    course: Option<(Mode, Navigation)>,
    checked: u64,
    contact: Option<Contact>,
}

impl Traffic {
    pub fn new(seed: u64, region: Region) -> Self {
        Self {
            world: World::new(seed, region),
            course: None,
            checked: 0,
            contact: None,
        }
    }

    pub fn update(&mut self, ride: &mut Ride) {
        if !ride.mode.steerable() || ride.still {
            return;
        }
        if !self.world.matches(ride) {
            *self = Self::new(ride.seed, ride.region);
            self.world = World::for_ride(ride);
        }
        // Sequential playback normally handles at most one transition here. Keep direct seeks bounded.
        for _ in 0..YIELD_LIMIT {
            let Some(nav) = ride.navigation else { return };
            let Some(course) = nav.course.filter(|course| {
                course.throttle > 0.0 || course.start_throttle.unwrap_or_default() > 0.
            }) else {
                return;
            };
            if self.course != Some((ride.mode, nav)) {
                self.course = Some((ride.mode, nav));
                self.checked = 0;
                self.contact = ride.contact;
            }
            let wanted = ((ride.elapsed - nav.at).max(0.0) / STEP).ceil() as u64;
            if self.contact.is_none() && wanted > self.checked {
                let first_end = wanted.min(self.checked + REPLAY_STEPS);
                let mut hit = self.scan(nav, ride.mode, self.checked, first_end, &ride.yielding);
                if hit.is_none() && first_end < wanted {
                    hit = self.scan(
                        nav,
                        ride.mode,
                        first_end.max(wanted.saturating_sub(APPROACH_STEPS)),
                        wanted,
                        &ride.yielding,
                    );
                }
                self.checked = wanted;
                if let Some(hit) = hit {
                    if let Some(response) = hit.response {
                        ride.yielding
                            .retain(|earlier| earlier.at + YIELD_END > response.at);
                        if ride.yielding.len() == YIELD_LIMIT {
                            ride.yielding.remove(0);
                        }
                        ride.yielding.push(response);
                    }
                    self.contact = Some(hit.contact);
                }
            }
            ride.contact = self.contact;
            let Some(contact) = self.contact else { return };
            let Some(ready) = ride
                .traffic_release(contact)
                .filter(|ready| *ready <= ride.elapsed)
            else {
                return;
            };
            let heading = nav.sample(self.world.geography(), ride.mode, ready).heading;
            ride.navigation = Some(Navigation {
                at: ready,
                point: contact.point,
                course: Some(Course {
                    heading,
                    start_heading: heading,
                    throttle: course.throttle,
                    start_throttle: None,
                    ease_in: true,
                }),
            });
            ride.contact = None;
        }
    }

    fn scan(
        &mut self,
        nav: Navigation,
        mode: Mode,
        start: u64,
        end: u64,
        yielding: &[Reaction],
    ) -> Option<Encounter> {
        let map = self.world.geography();
        let mut time = nav.at + start as f64 * STEP;
        let mut from = nav.sample(map, mode, time).point;
        for tick in start..end {
            let time_next = nav.at + (tick + 1) as f64 * STEP;
            let to = nav.sample(map, mode, time_next).point;
            if from != to {
                let center = (from.x + to.x) * 0.5;
                self.world.load_local(center);
                let sites = self
                    .world
                    .stations(center)
                    .into_iter()
                    .filter(|s| (center - s.x).abs() < 400.)
                    .map(|s| crate::world::station_layout(&s))
                    .collect::<Vec<_>>();
                if let Some((fraction, obstacle, feature, position)) = self
                    .world
                    .nearby_features(center, 103.0)
                    .filter_map(|feature| {
                        let (half, kind) = footprint(feature, mode)?;
                        let p = actor_position(map, feature, time, yielding);
                        if sites
                            .iter()
                            .any(|site| site.reserves(p, feature.clearance()))
                        {
                            return None;
                        }
                        if (p.z - from.z).abs() > half.z + (to.z - from.z).abs() + 1.2 {
                            return None;
                        }
                        let q = actor_position(map, feature, time_next, yielding);
                        let relative_from = Point {
                            x: from.x - p.x,
                            z: from.z - p.z,
                        };
                        let relative_to = Point {
                            x: to.x - q.x,
                            z: to.z - q.z,
                        };
                        sweep(relative_from, relative_to, half)
                            .map(|fraction| (fraction, kind, feature, p))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0))
                {
                    let at = time + (time_next - time) * (fraction - 0.012).max(0.0);
                    let point = nav.sample(map, mode, at).point;
                    let response =
                        (mode == Mode::Drive && obstacle == Obstacle::Car).then_some(Reaction {
                            actor: feature.key,
                            at,
                            side: if position.z < point.z { -1 } else { 1 },
                        });
                    return Some(Encounter {
                        contact: Contact {
                            at,
                            point,
                            obstacle,
                        },
                        response,
                    });
                }
            }
            from = to;
            time = time_next;
        }
        None
    }
}

fn footprint(feature: &Feature, mode: Mode) -> Option<(Point, Obstacle)> {
    let (x, z, obstacle) = match (mode, feature.kind) {
        (Mode::Sail, FeatureKind::Boat) if feature.key % 7 == 0 => (3.4, 1.3, Obstacle::Boat),
        (Mode::Sail, _) => return None,
        (_, FeatureKind::Boat | FeatureKind::Grass) => return None,
        (_, FeatureKind::Tree) => (0.65, 0.82, Obstacle::Tree),
        (_, FeatureKind::House) => (5.7, 3.8, Obstacle::Building),
        (_, FeatureKind::Tower) => (8.2, 9.3, Obstacle::Building),
        (Mode::Drive, FeatureKind::Car) => (2.35 + CAR_STOP_GAP, 0.90, Obstacle::Car),
        (_, FeatureKind::Car) => (2.35, 0.90, Obstacle::Car),
        (_, FeatureKind::Person) => (0.36, 0.36, Obstacle::Pedestrian),
    };
    let (reach_x, reach_z) = mode.profile().clearance;
    Some((
        Point {
            x: x + reach_x,
            z: z + reach_z,
        },
        obstacle,
    ))
}

pub(crate) fn sweep(from: Point, to: Point, half: Point) -> Option<f64> {
    // Let a traveler steer clear of a footprint that already overlaps their starting position.
    if from.x.abs() < half.x && from.z.abs() < half.z {
        return None;
    }
    let mut entry: f64 = 0.0;
    let mut leave: f64 = 1.0;
    for (a, b, extent) in [(from.x, to.x, half.x), (from.z, to.z, half.z)] {
        let velocity = b - a;
        if velocity.abs() < 1e-10 {
            if a.abs() >= extent {
                return None;
            }
            continue;
        }
        let near = (-extent - a) / velocity;
        let far = (extent - a) / velocity;
        entry = entry.max(near.min(far));
        leave = leave.min(near.max(far));
        if entry >= leave {
            return None;
        }
    }
    Some(entry)
}
