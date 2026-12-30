//! Camera-independent terrain and object placement for one instant of the journey.
use crate::animation::{self, AnimationContext, PedestrianPose};
use crate::atmosphere;
use crate::collision::actor_position;
use crate::geography::{Elevation, Geography, Point, Section};
use crate::navigation::Pose;
use crate::placement::{self, Candidate as PlacementCandidate, Group as PlacementGroup};
use crate::presets::{Camera, Region};
use crate::simulation::Ride;
use crate::sky::Light;
use crate::transport::{self, Station};
use crate::weather::{self, Conditions};
use crate::world::{
    noise, smooth, station_layout, CatenaryPole, Feature, FeatureKind, Landmark, LandmarkKind,
    SceneryKind, World,
};

pub const BRIDGE_RAIL_HEIGHT: f64 = crate::world::BRIDGE_RAIL_HEIGHT;

pub struct District {
    pub region: Region,
    pub map: Geography,
    pub stops: Vec<f64>,
    pub lamps: Vec<Point>,
    pub shelters: Vec<Point>,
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

    pub fn water(&self, x: f64) -> f32 {
        crate::world::water_from_landmarks(self.region, &self.landmarks, x)
    }

    /// Smooth pools follow the same two trackside lamp anchors placed at each
    /// station. Returning the strongest pool keeps adjacent stations from
    /// creating an artificial continuous wash of light.
    pub fn lamp_pool(&self, point: Point) -> f32 {
        self.lamps
            .iter()
            .map(|lamp| {
                let along = (point.x - lamp.x).abs() / 22.0;
                let across = (point.z - lamp.z).abs() / 8.0;
                (1.0 - smooth((along * along + across * across).sqrt())) as f32
            })
            .fold(0.0, f32::max)
    }

    pub fn sheltered(&self, point: Point) -> bool {
        (7.0..=15.0).contains(&point.z)
            && self.shelters.iter().any(|shelter| {
                (point.x - shelter.x).abs() < 24.0 && (point.z - shelter.z).abs() < 4.0
            })
    }

    fn verge_site(&self, point: Point) -> bool {
        let Point { x, z } = point;
        let section = self.map.section(x);
        z < section.shore - 2.0
            && (self.stops.is_empty() || z.abs() >= 3.0)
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
        // Beyond the dock reach, open water and the opposite bank have
        // neither the foreground lift nor station platforms.
        if point.z >= section.shore + 18.0 {
            return elevation;
        }
        // Lift the foreground as one broad bank. Keep the rail and station
        // platforms anchored, but let roads and paths follow the land instead
        // of cutting long low corridors through it.
        let inland_edge = smooth((point.z - section.inland + 90.0) / 90.0);
        let shoreline_edge = smooth((section.shore - point.z) / 30.0);
        // Leave the cab a broad shoulder before the new bank rises to full
        // height. The narrow old fade put the terrain wall beside the driver.
        let track_clearance = if self.stops.is_empty() {
            1.0
        } else {
            smooth((point.z.abs() - 18.0) / 42.0)
        };
        let station_clearance = if (2.8..=14.0).contains(&point.z) {
            smooth((self.station_distance(point.x) - 66.0) / 22.0)
        } else {
            1.0
        };
        let foreground = inland_edge * shoreline_edge * track_clearance * station_clearance;
        if foreground > 0.0 {
            let massif = noise(
                self.map.key ^ 0x4b1d_36e2,
                point.x / 360.0 + point.z / 220.0,
            );
            let spur = noise(
                self.map.key ^ 0x93a7_c051,
                point.x / 190.0 - point.z / 160.0,
            );
            let (base, broad_range) = match self.region {
                Region::Komorebi => (14.0, 12.0),
                Region::Alpine => (10.0, 5.0),
                Region::Nordlys => (14.0, 9.0),
                Region::Cyberpunk => (3.0, 1.0),
            };
            // Ease down the decorative bank at the water reveal. Evaluate
            // this at the terrain point, never at the camera, so reversing or
            // switching views cannot move foundations, roads or tree roots.
            let opening = if matches!(self.region, Region::Komorebi | Region::Alpine) {
                self.landmarks.iter()
                    .filter(|spot| matches!(spot.kind, LandmarkKind::Lake | LandmarkKind::Bridge))
                    .map(|spot| 1.0 - smooth(((point.x - spot.x).abs() - 115.0) / 370.0))
                    .fold(0.0, f64::max)
            } else {
                0.0
            };
            let volume = (base + (massif - 0.5) * broad_range + (spur - 0.5) * 4.0)
                * (1.0 - opening * 0.36);
            elevation.meters += foreground * volume;
            elevation.rock = elevation
                .rock
                .max((foreground * (0.10 + (spur - 0.5).abs() * 0.12)) as f32);
        }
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

#[derive(Clone, Copy, Debug)]
pub enum Object {
    Feature(Feature, Option<PedestrianPose>),
    Attachment(animation::Attachment),
    Station(usize),
    Shelter(usize),
    Planter(u64),
    BicycleRack(u64),
    Lamp,
    GroundCover(u64),
    Verge(u64, animation::PlantPose),
    Buoy(bool),
    Ferry(i32, u64),
    BridgePost {
        next: Point,
        top: f64,
    },
    WaterBridge {
        next: Point,
        deck: f64,
        arch: f64,
        pier: bool,
    },
}

pub struct Placed {
    pub point: Point,
    pub altitude: f64,
    pub object: Object,
}

/// World-space observer data shared by cameras and diagnostic consumers.
#[derive(Clone, Copy, Debug)]
pub struct Observer {
    pub pose: Pose,
    pub ground_meters: f64,
    pub eye_height_meters: f64,
}

pub struct Scene {
    pub seed: u64,
    pub seconds: f64,
    pub mode: crate::presets::Mode,
    pub pose: Pose,
    pub weather: Conditions,
    pub light: Light,
    pub district: District,
    pub stations: Vec<Station>,
    pub objects: Vec<Placed>,
    pub origin: f64,
    pub passing_train: Option<f64>,
    pub catenary_poles: Vec<CatenaryPole>,
    pub director: (Camera, Option<(Camera, f32)>),
}

impl Scene {
    pub fn observer(&self) -> Observer {
        let point = self.pose.point;
        Observer {
            pose: self.pose,
            ground_meters: self
                .district
                .elevation(point, self.district.map.section(point.x))
                .meters,
            eye_height_meters: self.mode.profile().eye_height,
        }
    }

    pub fn sample(world: &mut World, ride: &Ride) -> Self {
        Self::sample_at_pose(world, ride, ride.pose())
    }

    /// Keep the camera and animation clocks independent for isolated review.
    pub fn sample_at_pose(world: &mut World, ride: &Ride, pose: Pose) -> Self {
        if !world.matches(ride) {
            *world = World::for_ride(ride);
        }
        world.load(pose.point.x);
        let weather = weather::conditions(ride);
        let light = atmosphere::light(ride, weather);
        let seconds = ride.elapsed;
        let yielding = &ride.yielding;
        let map = world.geography();
        let stations = world.stations(pose.point.x);
        let district = District {
            region: world.region,
            map,
            stops: stations.iter().map(|s| s.x).collect(),
            lamps: stations.iter().flat_map(|station| station_layout(station).lamps).collect(),
            shelters: stations.iter().map(|station| station_layout(station).shelter).collect(),
            landmarks: world.landmarks(pose.point.x),
        };
        let catenary_poles = world.catenary_poles(pose.point.x);
        let mut director_ride = ride.clone();
        director_ride.camera = Camera::Director;
        let director = crate::director::composition(&director_ride, world);

        let animation_at =
            |id, anchor| AnimationContext::new(seconds, id, map.key, anchor, weather);
        let mut objects = Vec::with_capacity(1024);
        let mut place = |point: Point, object| {
            let section = map.section(point.x);
            let altitude = match object {
                Object::Ferry(_, _)
                | Object::Buoy(_)
                | Object::WaterBridge { .. }
                | Object::Feature(
                    Feature {
                        kind: FeatureKind::Boat,
                        ..
                    },
                    _,
                ) => 0.0,
                _ => district.elevation(point, section).meters,
            };
            objects.push(Placed {
                point,
                altitude,
                object,
            });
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

        // A small deterministic group gives each stop an arrival and boarding
        // beat. Positions are sampled from journey time, so seeking and pause
        // produce the same platform state as uninterrupted playback.
        if ride.mode == crate::presets::Mode::Train {
            for station in &stations {
                let departure = station.arrival + station.dwell;
                if seconds < station.arrival - 25.0 || seconds >= departure {
                    continue;
                }
                for passenger in 0..4_u64 {
                    let key = crate::random::hash(
                        world.seed ^ station.number as u64 ^ passenger.wrapping_mul(0x9e37),
                    );
                    let offset = (passenger as f64 - 1.5) * 7.0;
                    let mut z = 8.6 + f64::from(crate::random::unit(key ^ 8)) * 1.4;
                    if passenger < 2 && seconds >= station.arrival {
                        let progress = ((seconds - station.arrival) / 4.0).clamp(0.0, 1.0);
                        z -= progress * 4.2;
                    } else if passenger >= 2 && seconds > departure - 7.0 {
                        let progress = ((seconds - (departure - 7.0)) / 6.2).clamp(0.0, 1.0);
                        z -= progress * 4.8;
                    }
                    if passenger >= 2 && seconds >= departure - 0.8 {
                        continue;
                    }
                    let point = Point { x: station.x + offset, z };
                    let context = animation_at(key, point);
                    place(
                        point,
                        Object::Feature(
                            Feature { x: point.x, z: point.z, key, kind: FeatureKind::Person },
                            Some(animation::pedestrian(&context)),
                        ),
                    );
                }
            }
        }

        for feature in world.vegetation_patches(
            pose.point.x,
            &district.landmarks,
            &stations,
        ) {
            let point = Point { x: feature.x, z: feature.z };
            let supported = match feature.kind {
                FeatureKind::Tree => district.land_support(point, 1.8, 1.5),
                FeatureKind::Grass => district.land_support(point, 0.45, 0.7),
                _ => false,
            };
            if supported {
                place(point, Object::Feature(feature, None));
            }
        }

        world.ground_cover(pose.point, |point, id| {
            if district.verge_site(point) && district.land_support(point, 0.35, 0.45) {
                place(point, Object::GroundCover(id));
            }
        });

        let mut passing_train = None;
        for bridge in district.landmarks.iter().filter(|spot| {
            spot.kind == LandmarkKind::Bridge
                && (spot.x - pose.point.x).abs() < spot.radius + 2200.0
        }) {
            let at = transport::train_time_at(world.seed, world.region, bridge.x);
            passing_train = Some(bridge.x - (ride.train_time() - at) * 28.0);
        }

        for scenery in world.scenery(pose.point) {
            let object = match scenery.kind {
                SceneryKind::Station(number) => stations
                    .iter()
                    .position(|station| station.number == number)
                    .map(|index| {
                        let station = &stations[index];
                        let anchor = Point { x: station.x, z: 0.0 };
                        let context = animation_at(station.number as u64, anchor);
                        for (point, attachment) in animation::station_attachments(&context) {
                            place(point, Object::Attachment(attachment));
                        }
                        Object::Station(index)
                    }),
                SceneryKind::Shelter(design) => Some(Object::Shelter(design)),
                SceneryKind::Planter(id) => (district.station_distance(scenery.point.x) < 68.0
                    && scenery.point.z > 5.0
                    && district.junction_distance(
                        scenery.point.x,
                        district.station_distance(scenery.point.x),
                    ) > 5.0)
                    .then_some(Object::Planter(id)),
                SceneryKind::BicycleRack(id) => (district.station_distance(scenery.point.x) < 68.0
                    && scenery.point.z > 5.0
                    && district.junction_distance(
                        scenery.point.x,
                        district.station_distance(scenery.point.x),
                    ) > 5.0)
                    .then_some(Object::BicycleRack(id)),
                SceneryKind::Lamp => Some(Object::Lamp),
                SceneryKind::Verge(id) => (district.verge_site(scenery.point)
                    && district.land_support(scenery.point, 0.5, 0.4))
                .then_some(Object::Verge(
                    id,
                    animation::plant(
                        &animation_at(id, scenery.point),
                        map.section(scenery.point.x).shore,
                    ),
                )),
                SceneryKind::Buoy(red) => Some(Object::Buoy(red)),
                SceneryKind::BridgePost { next, top } => {
                    Some(Object::BridgePost { next, top })
                }
                SceneryKind::WaterBridge {
                    bridge_x,
                    next,
                    arch,
                    pier,
                } => {
                    let section = map.section(bridge_x);
                    let near_bank = Point {
                        x: bridge_x,
                        z: section.shore - 1.0,
                    };
                    let far_bank = Point {
                        x: bridge_x,
                        z: section.opposite + 1.0,
                    };
                    let deck = district
                        .elevation(near_bank, map.section(near_bank.x))
                        .meters
                        .max(district.elevation(far_bank, map.section(far_bank.x)).meters)
                        + 5.5;
                    Some(Object::WaterBridge {
                        next,
                        deck,
                        arch,
                        pier,
                    })
                }
            };
            if let Some(object) = object {
                place(scenery.point, object);
            }
        }
        let origin = ride.start_x();
        if world.region == Region::Komorebi && (pose.point.x - origin).abs() < 3100.0 {
            // The two opening boats follow the channel in world space.
            for (offset, fraction, direction, key) in [
                (108.0, 0.52, 1, world.seed),
                (-144.0, 0.18, -1, world.seed ^ 81),
            ] {
                let anchor = Point {
                    x: origin + offset,
                    z: 0.0,
                };
                let ferry = animation::ferry(&animation_at(key, anchor), direction);
                let x = ferry.x;
                let bank = map.section(x);
                let z = bank.shore + (bank.opposite - bank.shore) * fraction;
                place(Point { x, z }, Object::Ferry(ferry.direction, key));
            }
        }
        // A short shuttle on the approach side of each coastal bridge.
        // Leave the central span clear even at the end of the course.
        if world.region == Region::Komorebi {
            for bridge in district.landmarks.iter().filter(|spot| {
                spot.kind == LandmarkKind::Bridge && (spot.x - pose.point.x).abs() < 2100.0
            }) {
                let key = crate::random::hash(map.key ^ bridge.x.to_bits());
                let (x, direction) = animation::shuttle(bridge.x, key, seconds);
                let bank = map.section(x);
                let z = bank.shore + (bank.opposite - bank.shore) * 0.61;
                place(Point { x, z }, Object::Ferry(direction, key));
            }
        }
        let candidates: Vec<_> = objects
            .iter()
            .filter_map(|placed| match placed.object {
                Object::Verge(id, _) | Object::Planter(id) | Object::BicycleRack(id) => {
                    Some(PlacementCandidate {
                        id,
                        point: placed.point,
                        group: PlacementGroup::Verge,
                        clearance: if matches!(placed.object, Object::Verge(..)) {
                            3.6
                        } else {
                            6.0
                        },
                        priority: 0,
                    })
                }
                _ => None,
            })
            .collect();
        let accepted: std::collections::HashSet<_> = placement::resolve_spacing(&candidates)
            .into_iter()
            .collect();
        objects.retain(|placed| match placed.object {
            Object::Verge(id, _) | Object::Planter(id) | Object::BicycleRack(id) => {
                accepted.contains(&(PlacementGroup::Verge, id))
            }
            _ => true,
        });
        Self {
            seed: world.seed,
            seconds,
            mode: ride.mode,
            pose,
            weather,
            light,
            district,
            stations,
            objects,
            origin,
            passing_train,
            catenary_poles,
            director,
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
            stops: vec![0.0; 3],
            lamps: Vec::new(),
            shelters: Vec::new(),
            landmarks: world.landmarks(x),
        };
        assert!(district.land_support(Point { x, z: 0.0 }, 2.5, 0.5));
        assert!(!district.land_support(Point { x, z: shore - 1.0 }, 2.5, 0.5));
    }

    #[test]
    fn foreground_relief_raises_the_bank_while_preserving_route_anchors() {
        for region in [Region::Komorebi, Region::Alpine, Region::Nordlys] {
            let map = Geography::new(1984, region);
            let world = World::new(1984, region);
            let x = 768.0;
            let section = map.section(x);
            let district = District {
                region,
                map,
                stops: vec![0.0; 3],
                lamps: Vec::new(),
                shelters: Vec::new(),
                landmarks: world.landmarks(x),
            };
            for z in [0.0, section.shore] {
                let point = Point { x, z };
                assert_eq!(
                    district.elevation(point, section).meters,
                    section.elevation(map, point).meters,
                    "{region}: route and shoreline anchors stay connected at z={z}"
                );
            }
            let shoulder = Point { x, z: 20.0 };
            let shoulder_relief =
                district.elevation(shoulder, map.section(x)).meters - map.elevation(shoulder);
            assert!(
                shoulder_relief <= 1.0,
                "{region}: driver-side shoulder rose {shoulder_relief:.3} m beside the rail"
            );
            let mut relief = Vec::new();
            for dx in 0..20 {
                let profile: Vec<_> = (0..30)
                    .map(|step| {
                        let point = Point {
                            x: x + f64::from(dx) * 17.0,
                            z: section.road + 32.0 + f64::from(step) * 2.0,
                        };
                        let section = map.section(point.x);
                        let base = section.elevation(map, point).meters;
                        district.elevation(point, section).meters - base
                    })
                    .collect();
                let steepest_step = profile
                    .windows(2)
                    .map(|pair| (pair[1] - pair[0]).abs())
                    .fold(0.0, f64::max);
                assert!(
                    steepest_step < 2.0,
                    "{region}: raised bank step is {steepest_step:.3} m"
                );
                relief.extend(profile);
            }
            let highest = relief.iter().copied().fold(0.0, f64::max);
            let (minimum, maximum) = match region {
                Region::Komorebi => (12.0, 22.0),
                Region::Alpine => (7.0, 15.0),
                Region::Nordlys => (9.0, 21.0),
                Region::Cyberpunk => (2.0, 7.0),
            };
            assert!(
                highest > minimum,
                "{region}: near terrain should have visible rolling relief, measured {highest:.3} m"
            );
            assert!(
                highest <= maximum,
                "{region}: foreground elevation must stay bounded"
            );
        }
    }

    #[test]
    fn scenic_bridges_are_world_anchored_across_water_landmarks() {
        for region in [Region::Komorebi, Region::Alpine, Region::Nordlys] {
            let mut world = World::new(1984, region);
            let mut found = false;
            for elapsed in (0..1800).step_by(120) {
                let ride = Ride {
                    region,
                    elapsed: f64::from(elapsed),
                    ..Ride::default()
                };
                let scene = Scene::sample(&mut world, &ride);
                let expected = scene
                    .district
                    .landmarks
                    .iter()
                    .filter(|spot| {
                        spot.kind == LandmarkKind::Bridge
                            && (spot.x - scene.pose.point.x).abs() < spot.radius + 2200.0
                    })
                    .map(|spot| {
                        let section = scene.district.map.section(spot.x);
                        ((section.opposite - section.shore - 4.0) / 18.0).ceil() as usize
                    })
                    .sum::<usize>();
                if expected == 0 {
                    continue;
                }
                let bridges: Vec<_> = scene
                    .objects
                    .iter()
                    .filter_map(|placed| match placed.object {
                        Object::WaterBridge {
                            next,
                            deck,
                            arch,
                            pier,
                        } => Some((placed.point, next, deck, arch, pier)),
                        _ => None,
                    })
                    .collect();
                assert_eq!(bridges.len(), expected, "{region} at {elapsed}s");
                assert!(bridges.iter().any(|(_, _, _, _, pier)| *pier));
                for (start, end, deck, arch, _) in bridges {
                    let section = scene.district.map.section(start.x);
                    assert_eq!(start.x, end.x);
                    assert!(start.z >= section.shore && end.z <= section.opposite);
                    assert!(start.z < end.z);
                    assert!(deck > 0.0);
                    assert!(arch > 8.0);
                }
                found = true;
                break;
            }
            assert!(
                found,
                "{region} should show scenic water bridges on its route"
            );
        }
    }

    #[test]
    fn spacing_resolution_keeps_required_station_objects_at_their_anchors() {
        let mut world = World::new(1984, Region::Komorebi);
        let ride = Ride {
            elapsed: 560.0,
            ..Ride::default()
        };
        let scene = Scene::sample(&mut world, &ride);
        let mut designs = std::collections::BTreeSet::new();
        for (index, station) in scene.stations.iter().enumerate() {
            let layout = station_layout(station);
            let sign = scene
                .objects
                .iter()
                .find(|placed| matches!(placed.object, Object::Station(found) if found == index))
                .expect("every station keeps its sign");
            assert_eq!(sign.point, layout.sign);

            let design = layout.design;
            designs.insert(design);
            let shelter = scene
                .objects
                .iter()
                .find(|placed| {
                    matches!(placed.object, Object::Shelter(found) if found == design)
                        && (placed.point.x - station.x).abs() < 30.0
                })
                .expect("every station keeps its shelter");
            assert_eq!(shelter.point, layout.shelter);
            for lamp in layout.lamps {
                assert!(scene.objects.iter().any(|placed| {
                    matches!(placed.object, Object::Lamp) && placed.point == lamp
                }));
            }
        }
        assert_eq!(designs, [0, 1, 2].into_iter().collect());
        let hinode = scene
            .stations
            .iter()
            .find(|station| station.name == "Hinode Harbor")
            .unwrap();
        let kogane = scene
            .stations
            .iter()
            .find(|station| station.name == "Kogane Harbor")
            .unwrap();
        assert!(scene.objects.iter().any(|placed| {
            matches!(placed.object, Object::Planter(_))
                && (placed.point.x - (hinode.x + 12.0)).abs() < 1e-8
        }));
        assert!(scene.objects.iter().any(|placed| {
            matches!(placed.object, Object::BicycleRack(_))
                && (placed.point.x - (kogane.x + 56.0)).abs() < 1e-8
        }));
    }

    #[test]
    fn station_anchors_are_consistent_across_regions_and_reference_seeds() {
        for region in [Region::Komorebi, Region::Alpine, Region::Nordlys, Region::Cyberpunk] {
            for seed in [1984, 1985] {
                let mut world = World::new(seed, region);
                let ride = Ride { seed, region, elapsed: 560.0, ..Ride::default() };
                let scene = Scene::sample(&mut world, &ride);
                for (index, station) in scene.stations.iter().enumerate() {
                    let layout = station_layout(station);
                    assert!(scene.objects.iter().any(|placed| {
                        matches!(placed.object, Object::Station(found) if found == index)
                            && placed.point == layout.sign
                    }), "{region} seed {seed} station {} sign", station.number);
                    assert!(scene.objects.iter().any(|placed| {
                        matches!(placed.object, Object::Shelter(found) if found == layout.design)
                            && placed.point == layout.shelter
                    }), "{region} seed {seed} station {} shelter", station.number);
                    for lamp in layout.lamps {
                        assert!(scene.objects.iter().any(|placed| {
                            matches!(placed.object, Object::Lamp) && placed.point == lamp
                        }), "{region} seed {seed} station {} lamp", station.number);
                    }
                }
            }
        }
    }

    #[test]
    fn station_passengers_replay_during_dwell_and_clear_after_departure() {
        let seed = 1984;
        let region = Region::Komorebi;
        let stop = transport::station(seed, region, 1);
        let mut world = World::new(seed, region);
        let ride = Ride { seed, region, elapsed: stop.arrival + 2.0, ..Ride::default() };
        let first = Scene::sample(&mut world, &ride);
        let second = Scene::sample(&mut world, &ride);
        let passengers = |scene: &Scene| {
            scene.objects.iter().filter(|placed| {
                matches!(placed.object, Object::Feature(Feature { kind: FeatureKind::Person, .. }, Some(_)))
                    && (placed.point.x - stop.x).abs() < 24.0
                    && placed.point.z < 12.0
            }).count()
        };
        assert!(passengers(&first) >= 4);
        assert_eq!(passengers(&first), passengers(&second));

        let departed = Ride { elapsed: stop.arrival + stop.dwell, ..ride };
        let after = Scene::sample(&mut world, &departed);
        assert_eq!(passengers(&after), 0);
    }

    #[test]
    fn station_light_pools_follow_the_lamps_and_leave_gaps_between_them() {
        let mut world = World::new(1984, Region::Komorebi);
        let scene = Scene::sample(&mut world, &Ride::default());
        for &stop in &scene.district.stops {
            assert!(
                scene.district.lamp_pool(Point {
                    x: stop - 33.0,
                    z: 11.2
                }) > 0.99
            );
            assert!(
                scene.district.lamp_pool(Point {
                    x: stop + 44.0,
                    z: 11.2
                }) > 0.99
            );
            assert_eq!(
                scene.district.lamp_pool(Point {
                    x: stop + 5.5,
                    z: 11.2
                }),
                0.0
            );
            assert_eq!(
                scene.district.lamp_pool(Point {
                    x: stop + 100.0,
                    z: 11.2
                }),
                0.0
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
                Object::Ferry(_, _)
                    | Object::Buoy(_)
                    | Object::WaterBridge { .. }
                    | Object::Feature(
                        Feature {
                            kind: FeatureKind::Boat,
                            ..
                        },
                        _
                    )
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

    #[test]
    fn ground_cover_is_dense_and_stable_across_seams() {
        for &region in Region::ALL {
            let world = World::new(1984, region);
            for seam in [-768.0, 0.0, 768.0] {
                let sample = |x| {
                    let mut sites = std::collections::BTreeMap::new();
                    world.ground_cover(Point { x, z: 0.0 }, |p, id| {
                        if (p.x - seam).abs() < 90.0 && p.z.abs() < 90.0 {
                            assert!(sites.insert(id, p).is_none());
                        }
                    });
                    sites
                };
                let sites = sample(seam - 8.0);
                assert!(sites.len() > 150, "{region} at {seam}");
                assert_eq!(sites, sample(seam + 8.0));
            }
        }
    }

    #[test]
    fn foreground_decoration_is_stable_across_all_cameras() {
        let cameras = [
            crate::presets::Camera::Landscape,
            crate::presets::Camera::Window,
            crate::presets::Camera::Carriage,
            crate::presets::Camera::Driver,
            crate::presets::Camera::Exterior,
            crate::presets::Camera::Director,
        ];
        let mut ride = Ride::default();
        let mut world = World::new(ride.seed, ride.region);
        let mut reference = None;
        let mut tree_count = 0;
        let mut grass_count = 0;
        for camera in cameras {
            ride.camera = camera;
            let scene = Scene::sample(&mut world, &ride);
            let decoration: Vec<_> = scene
                .objects
                .iter()
                .filter_map(|placed| match placed.object {
                    Object::Feature(feature, _)
                        if matches!(feature.kind, FeatureKind::Tree | FeatureKind::Grass) =>
                    {
                        tree_count += usize::from(feature.kind == FeatureKind::Tree);
                        grass_count += usize::from(feature.kind == FeatureKind::Grass);
                        Some((feature.kind, feature.key, placed.point.x, placed.point.z))
                    }
                    _ => None,
                })
                .collect();
            if let Some(expected) = &reference {
                assert_eq!(&decoration, expected, "camera {camera}");
            } else {
                reference = Some(decoration);
            }
        }
        assert!(tree_count > 20, "foreground tree candidates are too sparse");
        assert!(
            grass_count > 5,
            "foreground grass candidates are too sparse"
        );
    }
}
