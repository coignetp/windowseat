//! Bridge loop dispatcher. All distances refer to the timetable's x axis.
use crate::{
    geography::Point,
    random::hash,
    rolling_stock::passenger::{AXLES, CAR_CENTERS, CAR_LENGTH, HALF_BODY},
    transport,
    world::{
        railway::{Railway, HALF_CLEARANCE},
        Landmark, LandmarkKind, World,
    },
};
use serde::Serialize;

const HALF: f64 = CAR_LENGTH * 1.5;
const SPEED: f64 = 28.;
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Car {
    pub center: Point,
    pub axles: [Point; 4],
    pub ends: [Point; 2],
}

impl Car {
    /// A rigid carriage follows the chord through its two bogie pivots.
    /// Its wheel contacts still follow the individual rails.
    pub fn bogies(&self) -> [Point; 2] {
        let mid = |a: Point, b: Point| Point {
            x: (a.x + b.x) * 0.5,
            z: (a.z + b.z) * 0.5,
        };
        [
            mid(self.axles[0], self.axles[1]),
            mid(self.axles[2], self.axles[3]),
        ]
    }

    pub fn body_at(&self, x: f64) -> Point {
        let [a, b] = self.bogies();
        Point {
            x,
            z: a.z + (b.z - a.z) * ((x - a.x) / (b.x - a.x)),
        }
    }

    pub fn sample(x: f64, point: impl Fn(f64) -> Point) -> Self {
        Self {
            center: point(x),
            axles: AXLES.map(|a| point(x + a)),
            ends: [point(x - HALF_BODY), point(x + HALF_BODY)],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Reservation {
    pub section: u64,
    pub span: [f64; 2],
    pub passenger: [f64; 2],
    pub opposing: [f64; 2],
}

pub(crate) fn overlaps([a, b]: [f64; 2], [c, d]: [f64; 2]) -> bool {
    a < b && c < d && a < d && c < b
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Encounter {
    pub service: u64,
    pub route: u64,
    pub direction: i8,
    pub time: f64,
    pub meeting: f64,
    pub reservations: [Reservation; 2],
    pub occupied: [Option<u64>; 3],
    pub cars: [Car; 3],
}

#[derive(Clone, Copy)]
struct Plan {
    route: u64,
    center: f64,
    meeting: f64,
    reservations: [Reservation; 2],
}

fn plan(site: Landmark, railway: &Railway, arrival: impl Fn(f64) -> f64) -> Option<Plan> {
    let center = site.x;
    // The two turnout tapers are monotone. Round the usable interval
    // inward to whole metres and check the whole interior as well.
    let clear = |x: f64| {
        railway
            .passing_track(x)
            .is_some_and(|z| z - railway.alignment(x).z >= 2. * HALF_CLEARANCE)
    };
    let extent = site.radius + 180.;
    let mut limit = extent.floor() as i32;
    while limit > 0 && (!clear(center - limit as f64) || !clear(center + limit as f64)) {
        limit -= 1;
    }
    let usable = f64::from(limit);
    if usable < HALF
        || (-limit..=limit)
            .step_by(5)
            .any(|i| !clear(center + f64::from(i)))
    {
        return None;
    }
    let meeting = arrival(center);
    let route = hash(center.to_bits());
    let other = |x: f64| meeting + (center - x) / SPEED;
    let outer = extent + 340.;
    let reservations = [
        [center - outer, center - usable],
        [center + usable, center + outer],
    ]
    .map(|[a, b]| Reservation {
        section: hash(a.to_bits() ^ b.to_bits().rotate_left(17)),
        span: [a, b],
        passenger: [arrival(a - HALF), arrival(b + HALF)],
        opposing: [other(b + HALF), other(a - HALF)],
    });
    Some(Plan {
        route,
        center,
        meeting,
        reservations,
    })
}

fn dispatch(mut candidates: Vec<Plan>) -> Vec<Plan> {
    candidates.sort_by_key(|p| p.route);
    let mut accepted: Vec<Plan> = Vec::new();
    for p in candidates {
        if p.reservations
            .iter()
            .any(|r| overlaps(r.passenger, r.opposing))
        {
            continue;
        }
        if accepted.iter().any(|q| {
            p.reservations.iter().any(|a| {
                q.reservations
                    .iter()
                    .any(|b| overlaps(a.span, b.span) && overlaps(a.opposing, b.opposing))
            })
        }) {
            continue;
        }
        accepted.push(p);
    }
    accepted
}

pub fn sample(world: &World, time: f64) -> Option<Encounter> {
    sample_journey(
        world,
        time,
        &transport::journey(world.seed, world.region, time),
    )
}

pub(crate) fn sample_journey(
    world: &World,
    time: f64,
    journey: &transport::Journey,
) -> Option<Encounter> {
    let x = journey.x;
    let sites = world.landmarks(x);
    let mut plans = Vec::new();
    for s in sites
        .iter()
        .filter(|s| s.kind == LandmarkKind::Bridge && (s.x - x).abs() < 2200.)
    {
        let railway = world.railway(s.x);
        if let Some(p) = plan(*s, &railway, |at| {
            transport::leg_time_at(&journey.current, &journey.next, at)
        }) {
            plans.push(p);
        }
    }
    for p in dispatch(plans) {
        let [west, east] = p.reservations;
        if time < east.opposing[0] || time >= west.opposing[1] {
            continue;
        }
        let railway = world.railway(p.center);
        let point = |x| {
            railway
                .passing_frame(x)
                .unwrap_or_else(|| railway.main(x))
                .center
        };
        let center = p.center - (time - p.meeting) * SPEED;
        let cars = CAR_CENTERS.map(|offset| Car::sample(center + offset, point));
        let active =
            |r: Reservation| (time >= r.opposing[0] && time < r.opposing[1]).then_some(r.section);
        let occupied = [
            active(west),
            (center - HALF <= east.span[0] && center + HALF > west.span[1]).then_some(p.route),
            active(east),
        ];
        return Some(Encounter {
            service: hash(world.seed ^ p.route),
            route: p.route,
            direction: -1,
            time,
            meeting: p.meeting,
            reservations: p.reservations,
            occupied,
            cars,
        });
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        presets::{Camera, Region},
        render::Renderer,
        scene::Scene,
        simulation::Ride,
        world::CHUNK,
    };

    #[test]
    fn short_loop_and_conflicting_services_are_rejected() {
        let bridge = Landmark {
            x: 1000.,
            radius: 280.,
            kind: LandmarkKind::Bridge,
        };
        // A truncated branch has enough separation for one cab only.
        let stub = Landmark {
            x: bridge.x + 350.,
            ..bridge
        };
        let rails = Railway::new(&[stub]);
        assert!(rails.passing_track(bridge.x).unwrap() >= 2. * HALF_CLEARANCE);
        assert!(plan(bridge, &rails, |x| x / 22.).is_none());
        let rails = Railway::new(&[bridge]);
        let first = plan(bridge, &rails, |x| x / 22.).unwrap();
        let second = Plan {
            route: first.route + 1,
            ..first
        };
        for candidates in [vec![first, second], vec![second, first]] {
            let accepted = dispatch(candidates);
            assert_eq!(accepted.len(), 1);
            assert_eq!(accepted[0].route, first.route);
        }
        let mut late = first;
        late.reservations[0].opposing = first.reservations[0].passenger;
        assert!(dispatch(vec![late]).is_empty());
    }

    #[test]
    fn both_turnouts_keep_the_body_on_the_bogie_chord() {
        let world = World::new(6, Region::Komorebi);
        let t = sample(&world, 424.6).unwrap();
        let rails = world.railway(t.cars[1].center.x);
        let mut headings = [false; 2];
        for tick in -1200..=1200 {
            let cars = sample(&world, t.meeting + f64::from(tick) / 60.)
                .unwrap()
                .cars;
            for car in cars {
                let [a, b] = car.bogies();
                headings[0] |= b.z - a.z > 1.;
                headings[1] |= a.z - b.z > 1.;
                for pivot in [a, b] {
                    assert!((car.body_at(pivot.x).z - pivot.z).abs() < 1e-8);
                }
                for axle in car.axles {
                    let z = rails
                        .passing_track(axle.x)
                        .unwrap_or_else(|| rails.main(axle.x).center.z);
                    assert_eq!(axle.z, z);
                    assert!((car.body_at(axle.x).z - z).abs() < 0.2);
                }
            }
        }
        assert_eq!(headings, [true, true]);
    }

    #[test]
    fn natural_meeting_reserves_both_turnouts_and_survives_eviction() {
        let mut world = World::new(6, Region::Komorebi);
        let t = sample(&world, 424.6).unwrap();
        let [west, east] = t.reservations;
        assert!(west.passenger[1] < west.opposing[0] && east.opposing[1] < east.passenger[0]);
        for r in [west, east] {
            for (at, active) in [
                (r.opposing[0], true),
                (r.opposing[1] - 0.001, true),
                (r.opposing[1], false),
            ] {
                assert_eq!(
                    sample(&world, at).is_some_and(|s| s.occupied.contains(&Some(r.section))),
                    active
                );
            }
            for (time, expected) in r
                .passenger
                .into_iter()
                .zip([r.span[0] - HALF, r.span[1] + HALF])
            {
                assert!((transport::journey(6, Region::Komorebi, time).x - expected).abs() < 1e-6);
            }
        }
        let mut chunks = std::collections::BTreeSet::new();
        for tick in -1800..=1800 {
            let current = sample(&world, t.meeting + f64::from(tick) / 60.).unwrap();
            assert_eq!(current.service, t.service);
            let x = current.cars[1].center.x;
            chunks.insert((x / CHUNK).floor() as i64);
            let rails = world.railway(x);
            for car in current.cars {
                for axle in car.axles {
                    assert_eq!(
                        axle.z,
                        rails
                            .passing_track(axle.x)
                            .unwrap_or_else(|| rails.alignment(axle.x).z)
                    );
                }
            }
        }
        assert!(chunks.len() >= 3);
        world.load(11316.);
        world.load(-100000.);
        world.load(11316.);
        assert_eq!(sample(&world, 424.6), Some(t));
    }

    #[test]
    fn camera_switch_and_stationary_observer_preserve_axles_and_visibility() {
        let mut ride = Ride {
            seed: 6,
            elapsed: 424.6,
            ..Ride::default()
        };
        let mut world = World::for_ride(&ride);
        let mut renderer = Renderer::new(&ride, true);
        let mut pose = Scene::sample(&mut world, &ride).pose;
        pose.speed = 0.;
        let mut pixels = vec![];
        let mut empty = vec![];
        for time in [424.6, 421., 424.6] {
            ride.elapsed = time;
            let expected = sample(&world, time);
            for camera in [
                Camera::Driver,
                Camera::Carriage,
                Camera::Window,
                Camera::Exterior,
            ] {
                ride.camera = camera;
                let mut scene = Scene::sample_at_pose(&mut world, &ride, pose);
                assert_eq!(scene.passing_train, expected);
                renderer.frame_scene(&ride, &scene, 320, 180, &mut pixels);
                scene.passing_train = None;
                renderer.frame_scene(&ride, &scene, 320, 180, &mut empty);
                assert_ne!(pixels, empty, "{camera} at {time}");
            }
        }
        assert!(sample(&world, 390.).is_none());
        // Same instant and light, shore route without a passing loop.
        ride.landscape = crate::presets::Landscape::Shore;
        let empty_scene = Scene::sample(&mut world, &ride);
        assert!(empty_scene.passing_train.is_none());
        renderer.frame_scene(&ride, &empty_scene, 320, 180, &mut pixels);
        Renderer::new(&ride, false).frame_scene(&ride, &empty_scene, 320, 180, &mut empty);
        assert_eq!(pixels, empty);
    }
}
