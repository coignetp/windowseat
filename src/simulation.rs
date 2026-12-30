use crate::collision::{Contact, Reaction, Traffic};
use crate::geography::{Geography, Point};
use crate::navigation::{Course, Navigation, Pose};
use crate::presets::{Camera, Landscape, Mode, Region, Weather};
use crate::transport::{self, Transfer};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Ride {
    pub seed: u64,
    pub region: Region,
    pub weather: Weather,
    pub camera: Camera,
    pub mode: Mode,
    #[serde(default)]
    pub landscape: Landscape,
    pub minutes: f64,
    pub elapsed: f64,
    // Boarding aligns the train schedule without rewinding weather or actors.
    #[serde(default)]
    pub train_offset: f64,
    pub transfer: Option<Transfer>,
    pub still: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub navigation: Option<Navigation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<Contact>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub yielding: Vec<Reaction>,
}

impl Default for Ride {
    fn default() -> Self {
        Self {
            seed: 1984,
            region: Region::Komorebi,
            weather: Weather::Auto,
            camera: Camera::Window,
            mode: Mode::Train,
            landscape: Landscape::Corridor,
            minutes: 1050.0,
            elapsed: 0.0,
            train_offset: 0.0,
            transfer: None,
            still: false,
            navigation: None,
            contact: None,
            yielding: Vec::new(),
        }
    }
}

impl Ride {
    pub fn valid(&self) -> bool {
        self.landscape.supports(self.mode)
            && self.elapsed.is_finite()
            && self.elapsed.abs() <= 1.0e12
            && self.train_offset.abs() <= 3.0e12
            && (0.0..1440.0).contains(&self.minutes)
            && self.navigation.is_none_or(|n| {
                n.valid()
                    && n.course.is_none_or(|c| {
                        (c.start_throttle.is_none()
                            || (self.mode.ramp_seconds() > 0. && !c.ease_in))
                            && (self.mode != Mode::Lookout || (c.throttle == 0. && !c.ease_in))
                    })
            })
            && self.yielding.len() <= crate::collision::YIELD_LIMIT
            && self.yielding.iter().all(|response| response.valid())
            && self
                .contact
                .is_none_or(|contact| self.navigation.is_some_and(|nav| contact.valid(nav)))
            && self.transfer.is_none_or(|t| {
                t.x.is_finite() && t.x.abs() < 3.0e13 && t.at.is_finite() && t.at.abs() <= 1.0e12
            })
    }

    pub fn cycle_world(&mut self) {
        self.region = Region::by_id((self.region.id() + 1) % Region::ALL.len() as u32).unwrap();
        self.reset_route();
    }

    /// Boarding offsets and manual positions belong to the previous geography.
    pub fn reset_route(&mut self) {
        self.train_offset = 0.0;
        self.transfer = None;
        self.navigation = None;
        self.contact = None;
        self.yielding.clear();
    }

    pub fn start_x(&self) -> f64 {
        match self.landscape {
            Landscape::Corridor => transport::journey(self.seed, self.region, 0.0).x,
            Landscape::Shore => 0.0,
        }
    }

    pub fn pose(&self) -> Pose {
        let time = self.travel_time();
        if self.mode == Mode::Train {
            let train = self.train();
            let line = if matches!(self.region, Region::Alpine | Region::Nordlys) {
                crate::world::World::new(self.seed, self.region)
                    .railway(train.x)
                    .alignment(train.x)
            } else {
                Default::default()
            };
            return Pose {
                point: Point {
                    x: train.x,
                    z: line.z,
                },
                heading: line.slope.atan().to_degrees(),
                speed: if self.still { 0.0 } else { train.speed },
            };
        }
        let map = self.geography();
        let navigation = self.navigation.unwrap_or_else(|| {
            let (x, at) = self
                .transfer
                .map(|t| (t.x, t.at))
                .unwrap_or_else(|| (self.start_x(), 0.0));
            Navigation {
                at,
                point: Point {
                    x,
                    z: map.section(x).follow(self.mode),
                },
                course: None,
            }
        });
        if self.mode == Mode::Lookout {
            return Pose {
                point: navigation.point,
                heading: navigation.course.map_or(48., |c| c.heading),
                speed: 0.,
            };
        }
        let mut pose = navigation.sample(map, self.mode, time);
        if self.still {
            pose.speed = 0.0;
        }
        if let Some(contact) = self.obstruction() {
            pose.point = contact.point;
            pose.speed = 0.0;
        }
        pose
    }

    pub fn obstruction(&self) -> Option<Contact> {
        self.contact
            .filter(|contact| contact.at <= self.travel_time())
    }

    pub fn traffic_release(&self, contact: Contact) -> Option<f64> {
        (contact.obstacle == crate::collision::Obstacle::Car)
            .then(|| {
                self.yielding
                    .iter()
                    .find(|response| response.at == contact.at)
            })
            .flatten()
            .map(|response| response.ready_at())
    }

    fn keep_started_yields(&mut self) {
        let now = self.travel_time();
        self.yielding.retain(|response| response.at <= now);
    }

    fn geography(&self) -> Geography {
        Geography::new(self.seed, self.region)
    }

    pub fn train_time(&self) -> f64 {
        self.travel_time() + self.train_offset
    }

    pub fn train(&self) -> transport::Journey {
        transport::journey(self.seed, self.region, self.train_time())
    }

    fn travel_time(&self) -> f64 {
        if self.still {
            0.0
        } else {
            self.elapsed
        }
    }

    fn clock_minutes(&self) -> f64 {
        (self.minutes + self.travel_time() * 0.4).rem_euclid(1440.0)
    }

    pub fn clock(&self) -> f32 {
        self.clock_minutes() as f32
    }

    pub fn change_mode(&mut self, mode: Mode) {
        if self.mode == mode || !self.landscape.supports(mode) {
            return;
        }
        let pose = self.pose();
        self.unfreeze();
        let was_manual = self
            .navigation
            .filter(|_| self.mode.steerable())
            .and_then(|n| n.course);
        self.mode = mode;
        if self.camera != Camera::Director {
            self.camera = mode.default_camera();
        }
        self.transfer = None;
        self.contact = None;
        self.keep_started_yields();
        if mode == Mode::Train {
            self.train_offset =
                transport::train_time_at(self.seed, self.region, pose.point.x) - self.elapsed;
            self.navigation = None;
        } else {
            self.train_offset = 0.0;
            let z = self
                .geography()
                .section(pose.point.x)
                .accessible(mode, pose.point.z);
            self.navigation = Some(Navigation {
                at: self.travel_time(),
                point: Point { x: pose.point.x, z },
                course: if mode == Mode::Lookout {
                    Some(Course {
                        heading: pose.heading,
                        start_heading: pose.heading,
                        throttle: 0.,
                        start_throttle: None,
                        ease_in: false,
                    })
                } else {
                    was_manual.map(|course| Course {
                        heading: pose.heading,
                        start_heading: pose.heading,
                        throttle: course.throttle,
                        start_throttle: None,
                        ease_in: false,
                    })
                },
            });
        }
    }

    fn unfreeze(&mut self) {
        if self.still {
            self.minutes = (self.minutes - self.elapsed * 0.4).rem_euclid(1440.0);
            self.still = false;
        }
    }

    pub fn turn_around(&mut self) {
        if !self.mode.steerable() {
            return;
        }
        let heading = (self.pose().heading + 180.0).rem_euclid(360.0);
        self.steer(0.0, 0.0);
        if let Some(course) = self.navigation.as_mut().and_then(|nav| nav.course.as_mut()) {
            course.heading = heading;
            course.start_heading = heading;
        }
    }

    pub fn follow(&mut self) {
        if !self.mode.steerable() {
            return;
        }
        let point = self.pose().point;
        self.unfreeze();
        self.navigation = Some(Navigation {
            at: self.elapsed,
            point,
            course: None,
        });
        self.transfer = None;
        self.contact = None;
        self.keep_started_yields();
    }

    pub fn steer(&mut self, turn: f64, throttle: f64) {
        if !self.mode.steerable() {
            return;
        }
        let pose = self.pose();
        let course = self.navigation.and_then(|n| n.course);
        let target = course.map_or(pose.heading, |course| course.heading);
        let speed = course.map_or(1.0, |course| course.throttle);
        self.unfreeze();
        self.navigation = Some(Navigation {
            at: self.elapsed,
            point: pose.point,
            course: Some(Course {
                heading: (target + turn).rem_euclid(360.0),
                start_heading: pose.heading.rem_euclid(360.0),
                throttle: (speed + throttle).clamp(0.0, 1.0),
                start_throttle: (self.mode.ramp_seconds() > 0.)
                    .then(|| (pose.speed / self.mode.speed()).clamp(0., 1.)),
                ease_in: false,
            }),
        });
        self.transfer = None;
        self.contact = None;
        self.keep_started_yields();
    }
}

pub struct Engine {
    traffic: Traffic,
}

impl Engine {
    pub fn new(ride: &Ride) -> Self {
        Self {
            traffic: Traffic::new(ride.seed, ride.region),
        }
    }

    /// The caller supplies journey time, either from the terminal clock or from a replay.
    pub fn advance(&mut self, ride: &mut Ride, elapsed: f64) {
        ride.elapsed = elapsed;
        self.traffic.update(ride);
    }
}
