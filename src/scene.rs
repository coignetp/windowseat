//! Camera-independent terrain and object placement for one instant of the journey.
use crate::animation::{self, AnimationContext, PedestrianPose};
use crate::atmosphere::{self, Conditions};
use crate::collision::actor_position;
use crate::geography::{Elevation, Geography, Point, Section};
use crate::navigation::Pose;
use crate::placement::{self, Candidate as PlacementCandidate, Group as PlacementGroup};
use crate::random::{hash, unit};
use crate::presets::Region;
use crate::simulation::Ride;
use crate::sky::Light;
use crate::transport::{self, Station};
use crate::world::{Feature, FeatureKind, Landmark, LandmarkKind, World};

pub const BRIDGE_RAIL_HEIGHT: f64 = 1.6;

pub struct District {
    pub region: Region,
    pub map: Geography,
    pub stops: [f64; 3],
    pub landmarks: [Landmark; 6],
}

impl District {
    pub fn station_distance(&self, x: f64) -> f64 {
        self.stops
            .iter()
            .map(|stop| (x - stop).abs())
            .fold(f64::INFINITY, f64::min)
    }

    pub fn junction_distance(&self, x: f64, station: f64) -> f64 {
        (x - self.map.nearby_junction(x)).abs().min(station)
    }

    fn verge_site(&self, point: Point) -> bool {
        let Point { x, z } = point;
        let section = self.map.section(x);
        z < section.shore - 2.0
            && z.abs() >= 3.0
            && (z - section.road).abs() >= 6.0
            && (z - section.inland).abs() >= 5.0
            && (z - section.path).abs() >= 2.0
            && (x - self.map.nearby_junction(x)).abs() >= 5.0
            && !((2.0..15.0).contains(&z) && self.station_distance(x) < 69.0)
    }

    // Sample the footprint in world space so the same site is accepted from every view.
    fn land_support(&self, point: Point, radius: f64, max_rise: f64) -> bool {
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for dx in [-radius, 0.0, radius] {
            let x = point.x + dx;
            let section = self.map.section(x);
            for dz in [-radius, 0.0, radius] {
                let z = point.z + dz;
                if (section.shore..=section.opposite).contains(&z) {
                    return false;
                }
                let height = self.elevation(Point { x, z }, section).meters;
                low = low.min(height);
                high = high.max(height);
                if high - low > max_rise {
                    return false;
                }
            }
        }
        true
    }

    pub fn elevation(&self, point: Point, section: Section) -> Elevation {
        let mut elevation = section.elevation(self.map, point);
        if (section.shore - 9.0..section.shore + 18.0).contains(&point.z) {
            let station = self.station_distance(point.x);
            if self.junction_distance(point.x, station) < 3.2 {
                elevation.meters = elevation.meters.max(0.82);
                elevation.rock = 0.0;
            }
        }
        if (3.15..=13.5).contains(&point.z) {
            let station = self.station_distance(point.x);
            if station < 66.0 && self.junction_distance(point.x, station) > 3.7 {
                let ramp = ((66.0 - station) / 2.0).clamp(0.0, 1.0);
                elevation.meters += 0.47 * ramp;
            }
        }
        elevation
    }
}

#[derive(Clone, Copy)]
pub enum Object {
    Feature(Feature, Option<PedestrianPose>),
    Attachment(animation::Attachment),
    Station(usize),
    Shelter(usize),
    Lamp,
    Verge(u64),
    Buoy(bool),
    Ferry(i32, u64),
    BridgePost { next: Point, top: f64 },
}

pub struct Placed {
    pub point: Point,
    pub altitude: f64,
    pub object: Object,
}

pub struct Scene {
    pub pose: Pose,
    pub weather: Conditions,
    pub light: Light,
    pub district: District,
    pub stations: [Station; 3],
    pub objects: Vec<Placed>,
    pub origin: f64,
    pub passing_train: Option<f64>,
}

impl Scene {
    pub fn sample(world: &mut World, ride: &Ride) -> Self {
        let pose = ride.pose();
        world.load(pose.point.x);
        let weather = atmosphere::conditions(ride);
        let light = atmosphere::light(ride, weather);
        let seconds = ride.elapsed;
        let yielding = &ride.yielding;
        let map = world.geography();
        let stations = transport::around(world.seed, world.region, pose.point.x);
        let district = District {
            region: world.region,
            map,
            stops: std::array::from_fn(|i| stations[i].x),
            landmarks: world.landmarks(pose.point.x),
        };

        let animation_at = |id, anchor| {
            AnimationContext::new(seconds, id, map.key, anchor, weather)
        };
        let mut objects = Vec::with_capacity(1024);
        let mut place = |point: Point, object| {
            let section = map.section(point.x);
            let altitude = match object {
                Object::Ferry(_, _) | Object::Buoy(_)
                | Object::Feature(Feature { kind: FeatureKind::Boat, .. }, _) => 0.0,
                _ => district.elevation(point, section).meters,
            };
            objects.push(Placed { point, altitude, object });
        };
        for feature in world
            .features()
            .filter(|feature| feature.kind != FeatureKind::Boat || feature.key % 7 == 0)
            .filter(|feature| {
                !matches!(feature.kind, FeatureKind::Tree | FeatureKind::Grass)
                    || world.feature_accepted(feature.key)
            })
        {
            let point = actor_position(map, feature, seconds, yielding);
            let footprint = match feature.kind {
                FeatureKind::House => Some((2.5, 0.5)),
                FeatureKind::Silo => Some((1.5, 0.4)),
                FeatureKind::Tower => Some((4.0, 0.8)),
                _ => None,
            };
            if let Some((radius, max_rise)) = footprint {
                if !district.land_support(point, radius, max_rise) {
                    continue;
                }
            }
            let gait = (feature.kind == FeatureKind::Person)
                .then(|| animation::pedestrian(&animation_at(feature.key, point)));
            place(point, Object::Feature(*feature, gait));
        }

        let mut passing_train = None;
        for bridge in district.landmarks.iter().filter(|spot| {
            spot.kind == LandmarkKind::Bridge
                && (spot.x - pose.point.x).abs() < spot.radius + 2200.0
        }) {
            let at = transport::train_time_at(world.seed, world.region, bridge.x);
            passing_train = Some(bridge.x - (ride.train_time() - at) * 28.0);
            let start = bridge.x - bridge.radius;
            let bays = (bridge.radius * 2.0 / 5.0).ceil() as i32;
            for side in [-2.4, 2.4] {
                for bay in 0..bays {
                    let x = start + f64::from(bay) * 5.0;
                    let next = Point { x: (x + 5.0).min(bridge.x + bridge.radius), z: side };
                    let top = map.elevation(next) + BRIDGE_RAIL_HEIGHT;
                    place(Point { x, z: side }, Object::BridgePost { next, top });
                }
            }
        }

        for (index, station) in stations.iter().enumerate() {
            let design = station.number.rem_euclid(3) as usize;
            let anchor = Point { x: station.x, z: 0.0 };
            let context = animation_at(station.number as u64, anchor);
            for (point, attachment) in animation::station_attachments(&context) {
                place(point, Object::Attachment(attachment));
            }
            place(
                Point {
                    x: station.x + 48.0,
                    z: 7.2,
                },
                Object::Station(index),
            );
            place(
                Point {
                    x: station.x + [17.0, 21.0, 19.0][design],
                    z: 12.6,
                },
                Object::Shelter(design),
            );
            place(
                Point {
                    x: station.x - 33.0,
                    z: 11.2,
                },
                Object::Lamp,
            );
            place(
                Point {
                    x: station.x + 44.0,
                    z: 11.2,
                },
                Object::Lamp,
            );
        }
        let first = (pose.point.x / 34.0).floor() as i64;
        for i in first - 23..=first + 23 {
            let key = hash(map.key ^ i as u64 ^ 0x9be2);
            let x = i as f64 * 34.0 + f64::from(unit(key)) * 8.0;
            let section = map.section(x);
            if (x - map.nearby_junction(x)).abs() < 7.0 {
                continue;
            }
            let road_edge = if i % 2 == 0 {
                section.road + 6.2
            } else {
                section.road - 6.2
            };
            if world.region == Region::Afterglow || i % 3 == 0 {
                place(Point { x, z: road_edge }, Object::Lamp);
            }
            for (point, variation) in [
                (Point { x: x + 2.0, z: section.path - 2.6 }, key),
                (Point { x: x + 14.0, z: section.road + 10.5 }, key ^ 18),
            ] {
                if district.verge_site(point) && district.land_support(point, 0.5, 0.4) {
                    place(point, Object::Verge(variation));
                }
            }
        }
        if world.region != Region::Afterglow {
            let col = (pose.point.x / 12.0).floor() as i64;
            let row = (pose.point.z / 10.0).floor() as i64;
            for i in col - 11..=col + 11 {
                for j in row - 11..=row + 11 {
                    let key = hash(map.key ^ (i as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ j as u64);
                    if key % 6 != 0 {
                        continue;
                    }
                    let x = i as f64 * 12.0 + f64::from(unit(key)) * 11.0;
                    let z = j as f64 * 10.0 + f64::from(unit(key ^ 807)) * 9.0;
                    let point = Point { x, z };
                    if district.verge_site(point) && district.land_support(point, 0.5, 0.4) {
                        place(point, Object::Verge(key));
                    }
                }
            }
        }
        let first = (pose.point.x / 438.0).round() as i64;
        for i in first - 3..=first + 3 {
            let x = map.junction(i);
            let section = map.section(x);
            place(
                Point {
                    x,
                    z: section.path + 3.4,
                },
                Object::Lamp,
            );
            for (dx, z) in [(-7.0, section.shore + 24.0), (7.0, section.shore + 24.0)] {
                place(Point { x: x + dx, z }, Object::Buoy(dx < 0.0));
            }
        }

        let origin = transport::journey(world.seed, world.region, 0.0).x;
        if world.region == Region::Komorebi && (pose.point.x - origin).abs() < 3100.0 {
            // The two opening boats follow the channel in world space.
            for (offset, fraction, direction, key) in [
                (108.0, 0.52, 1, world.seed),
                (-144.0, 0.18, -1, world.seed ^ 81),
            ] {
                let anchor = Point { x: origin + offset, z: 0.0 };
                let ferry = animation::ferry(&animation_at(key, anchor), direction);
                let x = ferry.x;
                let bank = map.section(x);
                let z = bank.shore + (bank.opposite - bank.shore) * fraction;
                place(Point { x, z }, Object::Ferry(ferry.direction, key));
            }
        }
        let candidates: Vec<_> = objects
            .iter()
            .filter_map(|placed| match placed.object {
                Object::Verge(id) => Some(PlacementCandidate {
                    id,
                    point: placed.point,
                    group: PlacementGroup::Verge,
                    clearance: 3.6,
                    priority: 0,
                }),
                _ => None,
            })
            .collect();
        let accepted: std::collections::HashSet<_> =
            placement::resolve_spacing(&candidates).into_iter().collect();
        objects.retain(|placed| match placed.object {
            Object::Verge(id) => accepted.contains(&(PlacementGroup::Verge, id)),
            _ => true,
        });
        Self {
            pose,
            weather,
            light,
            district,
            stations,
            objects,
            origin,
            passing_train,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn land_support_rejects_a_footprint_that_crosses_the_bank() {
        let map = Geography::new(1984, Region::Komorebi);
        let x = 768.0;
        let shore = map.section(x).shore;
        let world = World::new(1984, Region::Komorebi);
        let district = District {
            region: world.region,
            map,
            stops: [0.0; 3],
            landmarks: world.landmarks(x),
        };
        assert!(district.land_support(Point { x, z: 0.0 }, 2.5, 0.5));
        assert!(!district.land_support(Point { x, z: shore - 1.0 }, 2.5, 0.5));
    }

    #[test]
    fn spacing_resolution_keeps_required_station_objects_at_their_anchors() {
        let mut world = World::new(1984, Region::Komorebi);
        let ride = Ride::default();
        let scene = Scene::sample(&mut world, &ride);
        for (index, station) in scene.stations.iter().enumerate() {
            let sign = scene
                .objects
                .iter()
                .find(|placed| matches!(placed.object, Object::Station(found) if found == index))
                .expect("every station keeps its sign");
            assert!((sign.point.x - (station.x + 48.0)).abs() < 1e-8);

            let design = station.number.rem_euclid(3) as usize;
            let shelter = scene
                .objects
                .iter()
                .find(|placed| {
                    matches!(placed.object, Object::Shelter(found) if found == design)
                        && (placed.point.x - station.x).abs() < 30.0
                })
                .expect("every station keeps its shelter");
            assert!(
                (shelter.point.x - (station.x + [17.0, 21.0, 19.0][design])).abs() < 1e-8
            );
        }
    }

    #[test]
    fn every_scene_object_uses_its_ground_or_water_anchor() {
        let mut world = World::new(1984, Region::Komorebi);
        let scene = Scene::sample(&mut world, &Ride::default());
        for placed in &scene.objects {
            let waterborne = matches!(
                placed.object,
                Object::Ferry(_, _) | Object::Buoy(_)
                    | Object::Feature(Feature { kind: FeatureKind::Boat, .. }, _)
            );
            let expected = if waterborne {
                0.0
            } else {
                scene
                    .district
                    .elevation(placed.point, scene.district.map.section(placed.point.x))
                    .meters
            };
            assert!(
                (placed.altitude - expected).abs() < 1e-8,
                "object at ({}, {}) floats {} m above its support",
                placed.point.x,
                placed.point.z,
                placed.altitude - expected
            );
        }
    }
}
