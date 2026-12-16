use crate::geography::Geography;
use crate::random::{hash, unit};
use crate::presets::Region;
use crate::placement::{self, Candidate as PlacementCandidate, Group as PlacementGroup};
use crate::transport;
use std::collections::{hash_map::RandomState, BTreeMap};
use std::hash::BuildHasher;

pub const GENERATION: u32 = 1;
pub(crate) const CHUNK: f64 = 768.0;
const CACHE_RADIUS: i64 = 4;
pub const CACHE_LIMIT: usize = (CACHE_RADIUS * 2 + 1) as usize;

pub fn fresh_seed() -> u64 {
    RandomState::new().hash_one(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LandmarkKind {
    Village,
    Tunnel,
    Bridge,
    Lake,
    Woods,
    Fields,
    City,
    Canyon,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Landmark {
    pub x: f64,
    pub radius: f64,
    pub kind: LandmarkKind,
}

pub fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn noise(seed: u64, x: f64) -> f64 {
    let left = x.floor() as i64;
    let a = unit(seed ^ left as u64) as f64;
    let b = unit(seed ^ left.wrapping_add(1) as u64) as f64;
    a + (b - a) * smooth(x.fract().rem_euclid(1.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeatureKind {
    Tree,
    House,
    Tower,
    Boat,
    Person,
    Car,
    Grass,
    Silo,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feature {
    pub x: f64,
    pub z: f64,
    pub key: u64,
    pub kind: FeatureKind,
}

struct Chunk {
    features: Vec<Feature>,
    accepted_features: std::collections::HashSet<u64>,
}

pub struct World {
    pub seed: u64,
    pub region: Region,
    chunks: BTreeMap<i64, Chunk>,
    accepted_features: std::collections::HashSet<u64>,
}

impl World {
    pub fn new(seed: u64, region: Region) -> Self {
        Self {
            seed,
            region,
            chunks: BTreeMap::new(),
            accepted_features: std::collections::HashSet::new(),
        }
    }

    pub fn key(&self) -> u64 {
        self.geography().key
    }

    pub fn geography(&self) -> Geography {
        Geography::new(self.seed, self.region)
    }

    pub fn landmarks(&self, x: f64) -> [Landmark; 6] {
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
                        LandmarkKind::Village,
                        LandmarkKind::Fields,
                        LandmarkKind::Woods,
                        LandmarkKind::Fields,
                        LandmarkKind::Village,
                    ],
                    [
                        LandmarkKind::Tunnel,
                        LandmarkKind::Bridge,
                        LandmarkKind::Woods,
                        LandmarkKind::Tunnel,
                        LandmarkKind::Lake,
                    ],
                    [
                        LandmarkKind::Bridge,
                        LandmarkKind::Lake,
                        LandmarkKind::Village,
                        LandmarkKind::Bridge,
                        LandmarkKind::Woods,
                    ],
                ],
                Region::Alpine | Region::Nordlys => [
                    [
                        LandmarkKind::Village,
                        LandmarkKind::Lake,
                        LandmarkKind::Woods,
                        LandmarkKind::Woods,
                        LandmarkKind::Lake,
                    ],
                    [
                        LandmarkKind::Bridge,
                        LandmarkKind::Tunnel,
                        LandmarkKind::Bridge,
                        LandmarkKind::Tunnel,
                        LandmarkKind::Woods,
                    ],
                    [
                        LandmarkKind::Lake,
                        LandmarkKind::Bridge,
                        LandmarkKind::Village,
                        LandmarkKind::Lake,
                        LandmarkKind::Woods,
                    ],
                ],
                Region::Riviera | Region::Moorland => [
                    [
                        LandmarkKind::Village,
                        LandmarkKind::Village,
                        LandmarkKind::Fields,
                        LandmarkKind::Woods,
                        LandmarkKind::Lake,
                    ],
                    [
                        LandmarkKind::Tunnel,
                        LandmarkKind::Bridge,
                        LandmarkKind::Woods,
                        LandmarkKind::Tunnel,
                        LandmarkKind::Lake,
                    ],
                    [
                        LandmarkKind::Village,
                        LandmarkKind::Lake,
                        LandmarkKind::Bridge,
                        LandmarkKind::Village,
                        LandmarkKind::Fields,
                    ],
                ],
                Region::Afterglow => [
                    [
                        LandmarkKind::City,
                        LandmarkKind::City,
                        LandmarkKind::Village,
                        LandmarkKind::City,
                        LandmarkKind::City,
                    ],
                    [
                        LandmarkKind::Bridge,
                        LandmarkKind::Tunnel,
                        LandmarkKind::Bridge,
                        LandmarkKind::Tunnel,
                        LandmarkKind::City,
                    ],
                    [
                        LandmarkKind::City,
                        LandmarkKind::City,
                        LandmarkKind::Village,
                        LandmarkKind::Bridge,
                        LandmarkKind::City,
                    ],
                ],
                Region::Heartland => [
                    [
                        LandmarkKind::Fields,
                        LandmarkKind::Village,
                        LandmarkKind::Fields,
                        LandmarkKind::Fields,
                        LandmarkKind::Woods,
                    ],
                    [
                        LandmarkKind::Canyon,
                        LandmarkKind::Tunnel,
                        LandmarkKind::Bridge,
                        LandmarkKind::Canyon,
                        LandmarkKind::Woods,
                    ],
                    [
                        LandmarkKind::Fields,
                        LandmarkKind::Bridge,
                        LandmarkKind::Village,
                        LandmarkKind::Canyon,
                        LandmarkKind::Woods,
                    ],
                ],
            };
            let kind = if self.region == Region::Komorebi && source.number == 0 {
                [
                    LandmarkKind::Village,
                    LandmarkKind::Tunnel,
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
                LandmarkKind::Tunnel => 180.0,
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
        let base = match self.region {
            Region::Komorebi | Region::Riviera | Region::Nordlys => 1.0,
            Region::Moorland => smooth((noise(self.key() ^ 83, x / 5000.0) - 0.32) * 2.8),
            Region::Alpine => 0.85,
            Region::Afterglow => 0.06,
            Region::Heartland => 0.0,
        };
        let mut wet = base;
        for spot in self.landmarks(x) {
            let influence = 1.0 - smooth((x - spot.x).abs() / (spot.radius + 580.0));
            match spot.kind {
                LandmarkKind::Lake | LandmarkKind::Bridge => wet += (1.0 - wet) * influence,
                LandmarkKind::Woods
                | LandmarkKind::Fields
                | LandmarkKind::City
                | LandmarkKind::Canyon => wet *= 1.0 - influence * 0.96,
                _ => {}
            }
        }
        wet as f32
    }

    fn chunk(&self, index: i64) -> Chunk {
        let key = hash(self.key() ^ index as u64);
        let x0 = index as f64 * CHUNK;
        let x_mid = x0 + CHUNK / 2.0;
        let spots = self.landmarks(x_mid);
        let stations = transport::around(self.seed, self.region, x_mid);
        let woods = match self.region {
            Region::Alpine => 104,
            Region::Nordlys => 80,
            Region::Moorland => 55,
            Region::Komorebi => 38,
            Region::Riviera => 32,
            Region::Heartland => 8,
            Region::Afterglow => 0,
        };
        let mut features = Vec::with_capacity(66 + woods);
        for i in 0..66 {
            let key = hash(key ^ i);
            let x = x0 + f64::from(unit(key)) * CHUNK;
            let chance = unit(key ^ 401);
            let near = |kind| {
                spots
                    .iter()
                    .any(|spot| spot.kind == kind && (spot.x - x).abs() < spot.radius)
            };
            let settled = near(LandmarkKind::Village)
                || stations.iter().any(|station| (station.x - x).abs() < 530.0);
            let city = self.region == Region::Afterglow || near(LandmarkKind::City);
            let wet = self.water(x) > 0.7;
            let kind = if city {
                match chance {
                    t if t < 0.58 => FeatureKind::Tower,
                    t if t < 0.68 => FeatureKind::Car,
                    t if t < 0.80 => FeatureKind::Person,
                    _ => FeatureKind::House,
                }
            } else if settled && chance < 0.62 {
                match chance {
                    t if t < 0.09 => FeatureKind::Person,
                    t if t < 0.15 => FeatureKind::Car,
                    _ => FeatureKind::House,
                }
            } else if near(LandmarkKind::Fields)
                && self.region == Region::Heartland
                && chance < 0.13
            {
                FeatureKind::Silo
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
                FeatureKind::House | FeatureKind::Silo => 54.0 + depth * 120.0,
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
