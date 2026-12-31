use crate::presets::{Mode, Region, Route};
use crate::random::{hash, unit};
use crate::world::{noise, smooth, Feature, FeatureKind};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f64,
    pub z: f64,
}

#[derive(Clone, Copy, PartialEq)]
pub struct Geography {
    pub key: u64,
    region: Region,
}

#[derive(Clone, Copy)]
pub struct Section {
    pub shore: f64,
    pub opposite: f64,
    pub road: f64,
    pub path: f64,
    pub inland: f64,
    pub grade: f64,
    relief: f64,
    bank_run: f64,
    uplift: f64,
}

#[derive(Clone, Copy)]
pub struct Elevation {
    pub meters: f64,
    pub rock: f32,
}

impl Geography {
    pub fn new(seed: u64, region: Region) -> Self {
        let key = hash(seed ^ (region as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
        Self { key, region }
    }

    pub fn section(self, x: f64) -> Section {
        let bend = noise(self.key ^ 0x71b9, x / 780.0);
        let bay = noise(self.key ^ 0x8721, x / 1850.0);
        let inlet = noise(self.key ^ 0x2698, x / 260.0);
        let shore = 104.0 + bend * 56.0 + bay * 28.0 + inlet * 12.0;
        let width = match self.region {
            Region::Komorebi | Region::Nordlys => 470.0 + bay * 340.0,
            Region::Alpine => 190.0 + bay * 250.0,
            Region::Cyberpunk => 260.0 + bay * 180.0,
        };
        let (base, grade_span, relief, bank_run) = match self.region {
            Region::Komorebi => (2.8, 2.6, 14.0, 27.0),
            Region::Alpine => (7.5, 6.0, 75.0, 40.0),
            Region::Nordlys => (4.8, 4.0, 54.0, 22.0),
            Region::Cyberpunk => (1.2, 1.0, 2.5, 12.0),
        };
        Section {
            shore,
            opposite: shore + width,
            road: 49.0 + bend * 20.0 + inlet * 8.0,
            path: shore - 8.0,
            inland: -57.0 - bend * 19.0,
            grade: base + grade_span * (0.67 * bend + 0.33 * bay),
            relief,
            bank_run,
            uplift: 0.24 + 0.46 * bay + 0.30 * inlet,
        }
    }

    pub fn elevation(self, point: Point) -> f64 {
        self.section(point.x).elevation(self, point).meters
    }

    pub fn junction(self, index: i64) -> f64 {
        index as f64 * 438.0 + (f64::from(unit(self.key ^ index as u64 ^ 0x3692)) - 0.5) * 112.0
    }

    pub fn nearby_junction(self, x: f64) -> f64 {
        self.junction((x / 438.0).round() as i64)
    }

    pub fn feature(self, feature: &Feature, seconds: f64) -> Point {
        // Each moving feature gets a stable route direction. Keep its
        // displacement monotonic so a sampled pose never turns around.
        let speed = match feature.kind {
            FeatureKind::Person => 0.8,
            FeatureKind::Car => 3.0,
            FeatureKind::Boat => 0.45,
            _ => 0.0,
        };
        let direction = if feature.key & 1 == 0 { -1.0 } else { 1.0 };
        let movement = seconds.max(0.0) * speed * direction;
        let x = feature.x + movement;
        let section = self.section(x);
        let z = match feature.kind {
            FeatureKind::Boat => {
                let fraction = ((feature.z - 220.0) / 950.0).clamp(0.0, 1.0);
                section.shore + (section.opposite - section.shore) * (0.07 + fraction * 0.86)
            }
            FeatureKind::Car => section.road + if feature.key & 1 == 0 { -2.0 } else { 2.0 },
            FeatureKind::Person => section.road + if feature.key & 1 == 0 { -7.0 } else { 7.0 },
            FeatureKind::Tower => {
                if feature.key & 1 == 0 {
                    -feature.z * 0.85
                } else {
                    82.0 + feature.z * 0.05
                }
            }
            FeatureKind::Tree if feature.z > section.opposite => feature.z,
            _ => {
                let mut z = feature.z.min(section.shore - 16.0);
                if (z - section.road).abs() < 9.0 {
                    z = section.road + if z < section.road { -9.0 } else { 9.0 };
                }
                z
            }
        };
        Point { x, z }
    }
}

impl Section {
    pub fn elevation(self, map: Geography, point: Point) -> Elevation {
        let near = self.shore - point.z;
        let far = point.z - self.opposite;
        let bank = near.max(far);
        if bank <= 0.0 {
            return Elevation {
                meters: 0.0,
                rock: 0.0,
            };
        }

        let across = if far > 0.0 {
            far
        } else {
            (self.inland - 8.0 - point.z).max(0.0)
        };
        let ramp = (bank / self.bank_run).clamp(0.0, 1.0);
        let rise = smooth(across / if far > 0.0 { 180.0 } else { 124.0 });
        let ground = self.grade * smooth(ramp);
        let cliff = 4.0 * ramp * (1.0 - ramp) * (self.grade / self.bank_run * 2.35).min(1.0);
        // Flat banks need neither the hill profile nor its three modulation fields.
        if rise == 0.0 || self.relief <= 3.0 {
            return Elevation {
                meters: ground,
                rock: cliff.clamp(0.0, 1.0) as f32,
            };
        }
        let backbone = noise(map.key ^ 0x8de9, point.x / 266.0 + point.z / 156.0);
        let fold = noise(map.key ^ 0xd7e2, point.x / 154.0 - point.z / 63.0);
        let hill = (0.32 + 0.68 * backbone) * self.uplift;
        let rough = if far > 0.0 { 0.76 } else { 1.0 };
        // Let broad, independently keyed landforms modulate the local folds.
        // Sampling both route and cross-track coordinates gives the banks
        // connected mass instead of a repeating set of diagonal ridges.
        let massif = noise(map.key ^ 0xa2e1_690d, point.x / 1_280.0) * 0.58
            + noise(map.key ^ 0x6c83_42bf, point.z / 360.0) * 0.42;
        let spur = noise(map.key ^ 0x931a_0c57, point.x / 520.0 + point.z / 190.0);
        let landform = 0.48 + massif * 0.70 + (spur - 0.5) * 0.18;
        let hills = self.relief * rise * (hill * landform + fold * 0.27) * rough;
        let stone = (hills / 46.0).clamp(0.0, 1.0) * (0.25 + fold * 0.62);
        Elevation {
            meters: ground + hills,
            rock: (cliff + stone).clamp(0.0, 1.0) as f32,
        }
    }

    pub fn follow(self, mode: Mode) -> f64 {
        match mode.profile().route {
            Route::Rail => 0.0,
            Route::Path => self.path,
            Route::Fixed => self.shore - 13.0,
            Route::Road => self.road + 1.6,
            Route::Channel => self.shore + ((self.opposite - self.shore) * 0.092).clamp(10.0, 41.0),
        }
    }

    pub fn banks(self, mode: Mode) -> (f64, f64) {
        match mode.profile().route {
            Route::Rail => (0.0, 0.0),
            Route::Fixed => (f64::NEG_INFINITY, f64::INFINITY),
            Route::Path | Route::Road => (f64::NEG_INFINITY, self.shore - 0.8),
            Route::Channel => (self.shore + 1.2, self.opposite - 1.2),
        }
    }

    pub fn accessible(self, mode: Mode, z: f64) -> f64 {
        let (low, high) = self.banks(mode);
        z.clamp(low, high)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landforms_are_seeded_and_stable_at_absolute_coordinates() {
        for region in [Region::Komorebi, Region::Alpine, Region::Nordlys] {
            let sample = |seed| {
                let map = Geography::new(seed, region);
                [-1800.0, -420.0, 960.0, 2710.0].map(|x| map.elevation(Point { x, z: -310.0 }))
            };
            assert_ne!(sample(1984), sample(42), "{region} landforms ignore seed");
            assert_eq!(sample(1984), sample(1984), "{region} changed on replay");
        }
    }
}
