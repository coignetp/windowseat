use crate::geography::{Geography, Point};
use crate::placement::{self, Candidate as PlacementCandidate, Group as PlacementGroup};
use crate::presets::{Landscape, Region};
use crate::random::{hash, unit};
use crate::simulation::Ride;
use crate::transport;
use std::collections::{hash_map::RandomState, BTreeMap};
use std::hash::BuildHasher;

pub const GENERATION: u32 = 3;
pub const BRIDGE_RAIL_HEIGHT: f64 = 1.6;
pub const CHUNK: f64 = 768.0;
const CACHE_RADIUS: i64 = 4;
pub const CACHE_LIMIT: usize = (CACHE_RADIUS * 2 + 1) as usize;

pub fn fresh_seed() -> u64 {
    RandomState::new().hash_one(())
}

macro_rules! define_kinds {
    ($name:ident { $($variant:ident => $label:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum $name { $($variant),+ }

        impl $name {
            #[cfg(test)]
            pub const ALL: &[Self] = &[$(Self::$variant),+];

            pub const fn name(self) -> &'static str {
                match self { $(Self::$variant => $label),+ }
            }
        }
    };
}

define_kinds!(LandmarkKind {
    Village => "village",
    Bridge => "bridge",
    Lake => "lake",
    Woods => "woods",
    Fields => "fields",
    City => "city",
    Canyon => "canyon",
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landmark {
    pub x: f64,
    pub radius: f64,
    pub kind: LandmarkKind,
}

pub fn water_from_landmarks(region: Region, landmarks: &[Landmark], x: f64) -> f32 {
    let base = match region {
        Region::Komorebi | Region::Nordlys => 1.0,
        Region::Alpine => 0.85,
        Region::Cyberpunk => 0.35,
    };
    let mut wet = base;
    for spot in landmarks {
        let influence = 1.0 - smooth((x - spot.x).abs() / (spot.radius + 580.0));
        match spot.kind {
            LandmarkKind::Lake | LandmarkKind::Bridge => wet += (1.0 - wet) * influence,
            LandmarkKind::Woods
            | LandmarkKind::Fields
            | LandmarkKind::City
            | LandmarkKind::Canyon => wet *= 1.0 - influence * 0.96,
            LandmarkKind::Village => {}
        }
    }
    wet as f32
}

pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn noise(seed: u64, x: f64) -> f64 {
    let left = x.floor() as i64;
    let a = unit(seed ^ left as u64) as f64;
    let b = unit(seed ^ left.wrapping_add(1) as u64) as f64;
    a + (b - a) * smooth(x - x.floor())
}

define_kinds!(FeatureKind {
    Tree => "tree",
    House => "house",
    Tower => "tower",
    Boat => "boat",
    Person => "person",
    Car => "car",
    Grass => "grass",
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feature {
    pub x: f64,
    pub z: f64,
    pub key: u64,
    pub kind: FeatureKind,
}

/// A persistent, world-anchored object selected from the seeded world.
/// Renderer-specific shape and animation state are added when sampling a scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scenery {
    pub point: Point,
    pub kind: SceneryKind,
}

/// Shared world-space anchors for the fixed parts of a station. Consumers
/// use these coordinates for drawing, ground support, shelter and lighting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StationLayout {
    pub design: usize,
    pub sign: Point,
    pub shelter: Point,
    pub lamps: [Point; 2],
}

pub fn station_layout(station: &transport::Station) -> StationLayout {
    let design = station.number.rem_euclid(3) as usize;
    StationLayout {
        design,
        sign: Point { x: station.x + 48.0, z: 7.2 },
        shelter: Point { x: station.x + [17.0, 21.0, 19.0][design], z: 12.6 },
        lamps: [-33.0, 44.0].map(|offset| Point { x: station.x + offset, z: 11.2 }),
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SceneryKind {
    Station(i64),
    Shelter(usize),
    Planter(u64),
    BicycleRack(u64),
    Lamp,
    Verge(u64),
    Buoy(bool),
    BridgePost {
        next: Point,
        top: f64,
    },
    WaterBridge {
        bridge_x: f64,
        next: Point,
        arch: f64,
        pier: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CatenaryPole {
    pub point: Point,
    pub key: u64,
}

struct Chunk {
    features: Vec<Feature>,
    accepted_features: std::collections::HashSet<u64>,
}

pub struct World {
    pub seed: u64,
    pub region: Region,
    landscape: Landscape,
    chunks: BTreeMap<i64, Chunk>,
    accepted_features: std::collections::HashSet<u64>,
}

impl World {
    pub fn new(seed: u64, region: Region) -> Self {
        Self {
            seed,
            region,
            landscape: Landscape::Corridor,
            chunks: BTreeMap::new(),
            accepted_features: std::collections::HashSet::new(),
        }
    }

    pub fn for_ride(ride: &Ride) -> Self {
        Self {
            landscape: ride.landscape,
            ..Self::new(ride.seed, ride.region)
        }
    }

    pub fn matches(&self, ride: &Ride) -> bool {
        (self.seed, self.region, self.landscape) == (ride.seed, ride.region, ride.landscape)
    }

    pub fn stations(&self, x: f64) -> Vec<transport::Station> {
        match self.landscape {
            Landscape::Corridor => Vec::from(transport::around(self.seed, self.region, x)),
            Landscape::Shore => Vec::new(),
        }
    }

    pub fn key(&self) -> u64 {
        self.geography().key
    }

    pub fn geography(&self) -> Geography {
        Geography::new(self.seed, self.region)
    }

    pub fn landmarks(&self, x: f64) -> [Landmark; 6] {
        if self.landscape == Landscape::Shore {
            // Fixed cells overlap at the query edges. Each landmark is owned
            // by one cell, independent of observer position or load order.
            let first = (x / 2304.).floor() as i64 - 2;
            return std::array::from_fn(|i| {
                let cell = first + i as i64;
                let key = hash(self.key() ^ cell as u64 ^ 0x61b8e3);
                let kind = match cell.rem_euclid(4) {
                    0 => LandmarkKind::Lake,
                    1 => LandmarkKind::Woods,
                    2 => LandmarkKind::Village,
                    _ => LandmarkKind::Fields,
                };
                Landmark {
                    x: cell as f64 * 2304. + f64::from(unit(key)) * 300.,
                    radius: 480. + f64::from(unit(key ^ 17)) * 390.,
                    kind,
                }
            });
        }
        let [before, current, next] = transport::around(self.seed, self.region, x);
        let past = self.leg_landmarks(&before, &current);
        let future = self.leg_landmarks(&current, &next);
        [past[0], past[1], past[2], future[0], future[1], future[2]]
    }

    pub fn leg_landmarks(
        &self,
        source: &transport::Station,
        end: &transport::Station,
    ) -> [Landmark; 3] {
        std::array::from_fn(|band| {
            let key = hash(self.key() ^ source.number as u64 ^ 0x1937);
            let variant = ((key >> (band * 8)) % 5) as usize;
            let options = match self.region {
                Region::Komorebi => [
                    [
                        LandmarkKind::City,
                        LandmarkKind::Fields,
                        LandmarkKind::Woods,
                        LandmarkKind::Fields,
                        LandmarkKind::Village,
                    ],
                    [
                        LandmarkKind::Bridge,
                        LandmarkKind::Woods,
                        LandmarkKind::Woods,
                        LandmarkKind::Lake,
                        LandmarkKind::Village,
                    ],
                    [
                        LandmarkKind::Bridge,
                        LandmarkKind::Lake,
                        LandmarkKind::Village,
                        LandmarkKind::Bridge,
                        LandmarkKind::Woods,
                    ],
                ],
                Region::Alpine => [
                    [
                        LandmarkKind::Village,
                        LandmarkKind::Lake,
                        LandmarkKind::Woods,
                        LandmarkKind::Woods,
                        LandmarkKind::Lake,
                    ],
                    [
                        LandmarkKind::Bridge,
                        LandmarkKind::Lake,
                        LandmarkKind::Canyon,
                        LandmarkKind::Woods,
                        LandmarkKind::Bridge,
                    ],
                    [
                        LandmarkKind::Lake,
                        LandmarkKind::Bridge,
                        LandmarkKind::Village,
                        LandmarkKind::Lake,
                        LandmarkKind::Woods,
                    ],
                ],
                Region::Nordlys => [
                    [
                        LandmarkKind::City,
                        LandmarkKind::Woods,
                        LandmarkKind::Lake,
                        LandmarkKind::Woods,
                        LandmarkKind::Village,
                    ],
                    [
                        LandmarkKind::Lake,
                        LandmarkKind::Bridge,
                        LandmarkKind::Canyon,
                        LandmarkKind::Woods,
                        LandmarkKind::Bridge,
                    ],
                    [
                        LandmarkKind::Woods,
                        LandmarkKind::Village,
                        LandmarkKind::Lake,
                        LandmarkKind::Bridge,
                        LandmarkKind::Canyon,
                    ],
                ],
                Region::Cyberpunk => [
                    [LandmarkKind::City; 5],
                    [
                        LandmarkKind::Bridge,
                        LandmarkKind::City,
                        LandmarkKind::City,
                        LandmarkKind::City,
                        LandmarkKind::Bridge,
                    ],
                    [LandmarkKind::City; 5],
                ],
            };
            let kind = if self.region == Region::Komorebi && source.number == 0 {
                [
                    LandmarkKind::Village,
                    LandmarkKind::Woods,
                    LandmarkKind::Bridge,
                ][band]
            } else {
                options[band][variant]
            };
            let fraction =
                [0.26, 0.53, 0.79][band] + (f64::from(unit(key ^ band as u64)) - 0.5) * 0.075;
            let x = source.x + (end.x - source.x) * fraction;
            let radius = match kind {
                LandmarkKind::Village => 570.0,
                LandmarkKind::City => 1440.0,
                LandmarkKind::Bridge => 280.0,
                LandmarkKind::Woods => 1150.0,
                LandmarkKind::Fields => 1250.0,
                LandmarkKind::Lake => 1480.0,
                LandmarkKind::Canyon => 1250.0,
            };
            Landmark { x, radius, kind }
        })
    }

    pub fn water(&self, x: f64) -> f32 {
        water_from_landmarks(self.region, &self.landmarks(x), x)
    }

    /// Small decorative sites, independent of collision and route generation.
    /// Keep a halo beyond the renderer's 150 m fade, including at negative x.
    pub fn ground_cover(&self, center: Point, mut emit: impl FnMut(Point, u64)) {
        const STEP: f64 = 7.0;
        let key = self.key() ^ 0xc379_04db_73a2_ba81;
        let col = (center.x / STEP).floor() as i64;
        let row = (center.z / STEP).floor() as i64;
        let mut columns = [(0_i64, 0_u64, 0.0_f64); 45];
        for (slot, i) in (col - 22..=col + 22).enumerate() {
            let column = hash(key ^ i as u64);
            // Broad seeded patches break up the old route-aligned bands.
            columns[slot] = (i, column, 0.30 + 0.58 * noise(key, i as f64 / 6.0));
        }
        for j in row - 22..=row + 22 {
            let cross_track = 0.60 + 0.58 * noise(key ^ 0x7d91_0473, j as f64 / 7.0);
            for &(i, column, along_track) in &columns {
                let id = hash(column ^ j as u64);
                let density = (along_track * cross_track).clamp(0.10, 0.88);
                if f64::from(unit(id)) >= density {
                    continue;
                }
                let point = Point {
                    x: i as f64 * STEP + 1.0 + 5.0 * f64::from(unit(id ^ 31)),
                    z: j as f64 * STEP + 1.0 + 5.0 * f64::from(unit(id ^ 73)),
                };
                if (point.x - center.x).powi(2) + (point.z - center.z).powi(2) <= 150.0_f64.powi(2)
                {
                    emit(point, id);
                }
            }
        }
    }

    /// Generate fixed station, roadside, and junction props around a sampled
    /// position. Their coordinates and identities depend only on the world.
    pub fn scenery(&self, position: Point) -> Vec<Scenery> {
        let map = self.geography();
        let stations = self.stations(position.x);
        let mut objects = Vec::new();
        for station in &stations {
            let layout = station_layout(station);
            let design = layout.design;
            objects.push(Scenery {
                point: layout.sign,
                kind: SceneryKind::Station(station.number),
            });
            objects.push(Scenery {
                point: layout.shelter,
                kind: SceneryKind::Shelter(design),
            });
            let id = hash(map.key ^ station.number as u64 ^ 0x7d91);
            let detail = match design {
                1 => Some((
                    Point { x: station.x + 12.0, z: 10.1 },
                    SceneryKind::Planter(id),
                )),
                2 => Some((
                    Point { x: station.x + 56.0, z: 10.1 },
                    SceneryKind::BicycleRack(id),
                )),
                _ => None,
            };
            if let Some((point, kind)) = detail {
                objects.push(Scenery { point, kind });
            }
            for point in layout.lamps {
                objects.push(Scenery {
                    point,
                    kind: SceneryKind::Lamp,
                });
            }
        }

        let first = (position.x / 34.0).floor() as i64;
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
            if i % 3 == 0 {
                objects.push(Scenery {
                    point: Point { x, z: road_edge },
                    kind: SceneryKind::Lamp,
                });
            }
            objects.extend([
                Scenery {
                    point: Point {
                        x: x + 2.0,
                        z: section.path - 2.6,
                    },
                    kind: SceneryKind::Verge(key),
                },
                Scenery {
                    point: Point {
                        x: x + 14.0,
                        z: section.road + 10.5,
                    },
                    kind: SceneryKind::Verge(key ^ 18),
                },
            ]);
        }

        // Narrow strips of reeds occupy sheltered bends. Absolute cells keep
        // the clusters stable as the scene crosses the chunk boundary.
        if self.region != Region::Cyberpunk {
            let center = (position.x / 48.0).floor() as i64;
            for cell in center - 29..=center + 29 {
                let key = hash(map.key ^ 0xd7b0_8b53_110e_8e47 ^ cell as u64);
                let x = cell as f64 * 48.0 + f64::from(unit(key)) * 28.0;
                let shelter = noise(map.key ^ 0x2698, x / 260.0);
                if f64::from(unit(key ^ 12)) > 0.18 + 0.55 * shelter {
                    continue;
                }
                for i in 0..4 {
                    let id = hash(key ^ (i + 47)) | 1;
                    let x = x + i as f64 * 4.0 + f64::from(unit(id)) * 1.5;
                    let z = map.section(x).shore - 3.0 - f64::from(unit(id ^ 53)) * 1.8;
                    objects.push(Scenery {
                        point: Point { x, z },
                        kind: SceneryKind::Verge(id),
                    });
                }
            }
        }

        let col = (position.x / 12.0).floor() as i64;
        let row = (position.z / 10.0).floor() as i64;
        // Keep a spacing halo outside the 150 m shore review radius, even
        // when crossing the last column of a 12 m cell.
        let radius = if self.landscape == Landscape::Shore {
            15
        } else {
            11
        };
        for i in col - radius..=col + radius {
            for j in row - 11..=row + 11 {
                let key = hash(map.key ^ (i as u64).wrapping_mul(0x9e3779b97f4a7c15) ^ j as u64);
                if key % 6 == 0 {
                    objects.push(Scenery {
                        point: Point {
                            x: i as f64 * 12.0 + f64::from(unit(key)) * 11.0,
                            z: j as f64 * 10.0 + f64::from(unit(key ^ 807)) * 9.0,
                        },
                        kind: SceneryKind::Verge(key),
                    });
                }
            }
        }

        let first = (position.x / 438.0).round() as i64;
        for i in first - 3..=first + 3 {
            let x = map.junction(i);
            let section = map.section(x);
            objects.push(Scenery {
                point: Point {
                    x,
                    z: section.path + 3.4,
                },
                kind: SceneryKind::Lamp,
            });
            for (dx, z) in [(-7.0, section.shore + 24.0), (7.0, section.shore + 24.0)] {
                objects.push(Scenery {
                    point: Point { x: x + dx, z },
                    kind: SceneryKind::Buoy(dx < 0.0),
                });
            }
        }

        let mut bridge_objects = Vec::new();
        for bridge in self.landmarks(position.x).into_iter().filter(|spot| {
            spot.kind == LandmarkKind::Bridge && (spot.x - position.x).abs() < spot.radius + 2200.0
        }) {
            let start = bridge.x - bridge.radius;
            let bays = (bridge.radius * 2.0 / 5.0).ceil() as i32;
            for side in [-2.4, 2.4] {
                for bay in 0..bays {
                    let x = start + f64::from(bay) * 5.0;
                    let next = Point {
                        x: (x + 5.0).min(bridge.x + bridge.radius),
                        z: side,
                    };
                    bridge_objects.push(Scenery {
                        point: Point { x, z: side },
                        kind: SceneryKind::BridgePost {
                            top: map.elevation(next) + BRIDGE_RAIL_HEIGHT,
                            next,
                        },
                    });
                }
            }

            let section = map.section(bridge.x);
            let start = section.shore + 2.0;
            let end = section.opposite - 2.0;
            let arch = 8.0 + (end - start) * 0.008;
            let bays = ((end - start) / 18.0).ceil() as i32;
            for bay in 0..bays {
                let z = start + f64::from(bay) * 18.0;
                let next_z = (z + 18.0).min(end);
                bridge_objects.push(Scenery {
                    point: Point { x: bridge.x, z },
                    kind: SceneryKind::WaterBridge {
                        bridge_x: bridge.x,
                        next: Point {
                            x: bridge.x,
                            z: next_z,
                        },
                        arch,
                        pier: bay % 4 == 0,
                    },
                });
            }
        }
        bridge_objects.extend(objects);
        bridge_objects
    }

    /// Generate fixed vegetation clusters by absolute world cell. The scene
    /// applies terrain-footprint support before including each candidate.
    pub fn vegetation_patches(
        &self,
        x: f64,
        landmarks: &[Landmark],
        stations: &[transport::Station],
    ) -> Vec<Feature> {
        if self.region == Region::Cyberpunk {
            return Vec::new();
        }
        let map = self.geography();
        let mut features = Vec::new();
        let patch = (x / 126.0).floor() as i64;
        for cell in patch - 15..=patch + 15 {
            let key = hash(map.key ^ cell as u64 ^ 0x62d4_8a91_0f37_b5c1);
            let center_x = cell as f64 * 126.0 + f64::from(unit(key ^ 17)) * 82.0;
            let section = map.section(center_x);
            let wooded = landmarks.iter().any(|spot| {
                spot.kind == LandmarkKind::Woods && (spot.x - center_x).abs() < spot.radius * 0.88
            });
            let station_clear = stations
                .iter()
                .all(|station| (station.x - center_x).abs() > 82.0);
            let junction_clear = (center_x - map.nearby_junction(center_x)).abs() > 18.0;
            let site_clear = station_clear && junction_clear;

            let grove_chance = if wooded { 0.91 } else { 0.72 };
            if site_clear && unit(key ^ 23) < grove_chance {
                let tree_count = (if wooded { 5 } else { 3 }) + (unit(key ^ 29) * 3.0) as usize;
                let band = (section.path - section.road - 20.0).max(0.0);
                let center_z = section.road + 10.0 + f64::from(unit(key ^ 31)) * band;
                for member in 0..tree_count {
                    let member_key = hash(key ^ 0x7d94_0397 ^ member as u64);
                    let member_x = center_x + (f64::from(unit(member_key ^ 5)) - 0.5) * 42.0;
                    let member_section = map.section(member_x);
                    let band = (member_section.path - member_section.road - 20.0).max(0.0);
                    let z = (center_z + (f64::from(unit(member_key ^ 11)) - 0.5) * 18.0).clamp(
                        member_section.road + 10.0,
                        member_section.road + 10.0 + band,
                    );
                    features.push(Feature {
                        x: member_x,
                        z,
                        key: member_key,
                        kind: FeatureKind::Tree,
                    });
                }
            }

            if site_clear && unit(key ^ 43) > 0.29 {
                let grass_count = 2 + (unit(key ^ 47) * 4.0) as usize;
                for member in 0..grass_count {
                    let member_key = hash(key ^ 0x19a6_7c43 ^ member as u64);
                    let member_x = center_x + 14.0 + (f64::from(unit(member_key ^ 7)) - 0.5) * 18.0;
                    let section = map.section(member_x);
                    let z = section.road - 10.0 - f64::from(unit(member_key ^ 13)) * 5.0;
                    features.push(Feature {
                        x: member_x,
                        z,
                        key: member_key,
                        kind: FeatureKind::Grass,
                    });
                }
            }
        }
        features
    }

    /// World-space catenary anchors; rendering chooses their screen-space shape.
    pub fn catenary_poles(&self, x: f64) -> Vec<CatenaryPole> {
        if self.landscape == Landscape::Shore {
            return Vec::new();
        }
        let first = ((x - 410.0) / 153.0).floor() as i64;
        (0..8)
            .map(|offset| {
                let index = first + offset;
                let key = self.key() ^ index as u64;
                let along = index as f64 * 153.0 + 125.0 + f64::from(unit(key)) * 15.0;
                CatenaryPole {
                    point: Point {
                        x: along,
                        // Keep the wireside poles beside the railway on the
                        // viewer-facing bank, rather than back by the road.
                        z: -12.0,
                    },
                    key,
                }
            })
            .collect()
    }

    fn chunk(&self, index: i64) -> Chunk {
        let key = hash(self.key() ^ index as u64);
        let x0 = index as f64 * CHUNK;
        let x_mid = x0 + CHUNK / 2.0;
        let spots = self.landmarks(x_mid);
        let stations = self.stations(x_mid);
        let woods = match self.region {
            Region::Alpine => 104,
            Region::Nordlys => 80,
            Region::Komorebi => 38,
            Region::Cyberpunk => 0,
        };
        // Keep the original keyed features intact, then use a separate index
        // range for denser city lots. This keeps established identities stable
        // and lets future rooftop detail use its own random inputs.
        let city_lots = if self.region == Region::Cyberpunk {
            144
        } else {
            0
        };
        let mut features = Vec::with_capacity(66 + city_lots + woods);
        for i in 0..(66 + city_lots) {
            let key = hash(key ^ i as u64);
            let x = x0 + f64::from(unit(key)) * CHUNK;
            let chance = unit(key ^ 401);
            let near = |kind| {
                spots
                    .iter()
                    .any(|spot| spot.kind == kind && (spot.x - x).abs() < spot.radius)
            };
            let settled = near(LandmarkKind::Village)
                || stations.iter().any(|station| (station.x - x).abs() < 530.0);
            let city = near(LandmarkKind::City) || chance > 0.995;
            let wet = self.water(x) > 0.7;
            let kind = if self.region == Region::Cyberpunk {
                city_feature(chance)
            } else if city {
                if chance > 0.995 {
                    FeatureKind::Tower
                } else {
                    match chance {
                        t if t < 0.58 => FeatureKind::Tower,
                        t if t < 0.68 => FeatureKind::Car,
                        t if t < 0.80 => FeatureKind::Person,
                        _ => FeatureKind::House,
                    }
                }
            } else if settled && chance < 0.62 {
                match chance {
                    t if t < 0.09 => FeatureKind::Person,
                    t if t < 0.15 => FeatureKind::Car,
                    _ => FeatureKind::House,
                }
            } else if wet && chance < 0.055 {
                FeatureKind::Boat
            } else if chance < (if wet { 0.22 } else { 0.52 }) || near(LandmarkKind::Woods) {
                FeatureKind::Tree
            } else {
                FeatureKind::Grass
            };
            let depth = f64::from(unit(key ^ 147));
            let z = match kind {
                FeatureKind::Boat => 220.0 + depth * 950.0,
                FeatureKind::Tower => 90.0 + depth * 510.0,
                FeatureKind::Person | FeatureKind::Car => 32.0 + depth * 48.0,
                FeatureKind::House => 54.0 + depth * 120.0,
                FeatureKind::Tree => 16.0 + depth * 94.0,
                FeatureKind::Grass => 6.0 + depth * 42.0,
            };
            features.push(Feature { x, z, key, kind });
        }
        let map = self.geography();
        for i in 0..woods {
            let key = hash(key ^ 0x7d940397 ^ i as u64);
            let x = x0 + f64::from(unit(key)) * CHUNK;
            let section = map.section(x);
            let from_bank = 11.0 + f64::from(unit(key ^ 43)).powi(2) * 275.0;
            let z = if key & 3 == 0 {
                section.opposite + from_bank
            } else {
                section.inland - from_bank
            };
            let altitude = section
                .elevation(map, crate::geography::Point { x, z })
                .meters;
            let limit = if self.region == Region::Alpine {
                64.0
            } else {
                43.0
            };
            if altitude < limit || key & 7 == 0 {
                features.push(Feature {
                    x,
                    z,
                    key,
                    kind: FeatureKind::Tree,
                });
            }
        }
        let map = self.geography();
        let candidates: Vec<_> = features
            .iter()
            .filter_map(|feature| feature_candidate(map, feature))
            .collect();
        let accepted_features = placement::resolve_spacing(&candidates)
            .into_iter()
            .map(|(_, id)| id)
            .collect();
        Chunk {
            features,
            accepted_features,
        }
    }

    pub fn load(&mut self, x: f64) {
        self.load_radius(x, CACHE_RADIUS);
    }

    pub fn load_local(&mut self, x: f64) {
        self.load_radius(x, 1);
    }

    fn load_radius(&mut self, x: f64, radius: i64) {
        let center = (x / CHUNK).floor() as i64;
        let limits = center - radius..=center + radius;
        let removed: Vec<_> = self
            .chunks
            .keys()
            .copied()
            .filter(|index| !limits.contains(index))
            .collect();
        let mut changed = removed.clone();
        for index in &removed {
            if let Some(chunk) = self.chunks.remove(index) {
                for id in chunk.accepted_features {
                    self.accepted_features.remove(&id);
                }
            }
        }
        for index in limits {
            if !self.chunks.contains_key(&index) {
                let chunk = self.chunk(index);
                self.accepted_features
                    .extend(chunk.accepted_features.iter().copied());
                self.chunks.insert(index, chunk);
                changed.push(index);
            }
        }
        if !changed.is_empty() {
            self.resolve_static_spacing(&changed);
        }
    }

    fn resolve_static_spacing(&mut self, changed: &[i64]) {
        let affected: std::collections::BTreeSet<_> = changed
            .iter()
            .flat_map(|index| [index - 1, *index, index + 1])
            .filter(|index| self.chunks.contains_key(index))
            .collect();
        for index in &affected {
            if let Some(chunk) = self.chunks.get(index) {
                for feature in &chunk.features {
                    if matches!(feature.kind, FeatureKind::Tree | FeatureKind::Grass) {
                        self.accepted_features.remove(&feature.key);
                    }
                }
                self.accepted_features
                    .extend(chunk.accepted_features.iter().copied());
            }
        }
        let map = self.geography();
        let boundaries: std::collections::BTreeSet<_> = affected
            .iter()
            .flat_map(|index| [index - 1, *index])
            .filter(|index| affected.contains(index) || affected.contains(&(index + 1)))
            .filter(|index| {
                self.chunks.contains_key(index) && self.chunks.contains_key(&(index + 1))
            })
            .collect();
        let mut rejected = Vec::new();
        for index in boundaries {
            let left = &self.chunks[&index];
            let right = &self.chunks[&(index + 1)];
            let boundary = (index + 1) as f64 * CHUNK;
            let left_edge: Vec<_> = left
                .features
                .iter()
                .filter_map(|feature| feature_candidate(map, feature))
                .filter(|candidate| candidate.point.x >= boundary - 4.0)
                .collect();
            let right_edge: Vec<_> = right
                .features
                .iter()
                .filter_map(|feature| feature_candidate(map, feature))
                .filter(|candidate| candidate.point.x <= boundary + 4.0)
                .collect();
            for a in &left_edge {
                for b in &right_edge {
                    if a.group != b.group {
                        continue;
                    }
                    let minimum = (a.clearance + b.clearance) * 0.5;
                    if (a.point.x - b.point.x).powi(2) + (a.point.z - b.point.z).powi(2)
                        >= minimum * minimum
                    {
                        continue;
                    }
                    let a_wins = (a.priority, a.id) < (b.priority, b.id);
                    rejected.push(if a_wins { b.id } else { a.id });
                }
            }
        }
        for id in rejected {
            self.accepted_features.remove(&id);
        }
    }

    pub fn feature_accepted(&self, key: u64) -> bool {
        self.accepted_features.contains(&key)
    }

    pub fn features(&self) -> impl Iterator<Item = &Feature> {
        self.chunks.values().flat_map(|chunk| &chunk.features)
    }

    pub fn nearby_features(&self, x: f64, radius: f64) -> impl Iterator<Item = &Feature> {
        let first = ((x - radius) / CHUNK).floor() as i64;
        let last = ((x + radius) / CHUNK).floor() as i64;
        self.chunks
            .range(first..=last)
            .flat_map(|(_, chunk)| &chunk.features)
            .filter(move |feature| (feature.x - x).abs() <= radius)
    }

    pub fn count(&self) -> usize {
        self.chunks.len()
    }
}

fn feature_candidate(map: Geography, feature: &Feature) -> Option<PlacementCandidate> {
    let (clearance, priority) = match feature.kind {
        FeatureKind::Tree => (3.4, 0),
        FeatureKind::Grass => (1.4, 1),
        _ => return None,
    };
    Some(PlacementCandidate {
        id: feature.key,
        point: map.feature(feature, 0.0),
        group: PlacementGroup::Vegetation,
        clearance,
        priority,
    })
}

fn city_feature(chance: f32) -> FeatureKind {
    match chance {
        t if t < 0.46 => FeatureKind::Tower,
        t if t < 0.64 => FeatureKind::House,
        _ => FeatureKind::Person,
    }
}

#[cfg(test)]
mod ground_cover_tests {
    use super::*;

    fn sample(world: &World, x: f64, z: f64) -> Vec<(Point, u64)> {
        let mut points = Vec::new();
        world.ground_cover(Point { x, z }, |point, id| points.push((point, id)));
        points
    }

    #[test]
    fn ground_cover_patches_are_seeded_and_stable_across_chunk_edges() {
        let world = World::new(1984, Region::Alpine);
        assert_eq!(sample(&world, 767.0, 0.0), sample(&world, 767.0, 0.0));

        let left = sample(&world, 767.0, 0.0);
        let right = sample(&world, 769.0, 0.0);
        let left_ids: std::collections::HashSet<_> = left.iter().map(|(_, id)| *id).collect();
        let shared = right.iter().filter(|(_, id)| left_ids.contains(id)).count();
        assert!(shared > 500, "overlapping queries lost stable ground cover");

        let other_seed = sample(&World::new(1985, Region::Alpine), 767.0, 0.0);
        assert_ne!(left, other_seed);
    }
}
