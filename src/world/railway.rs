//! Horizontal alignment and covered sections, in metres along the timetable.
use super::{smooth, Landmark, LandmarkKind};
use crate::geography::Point;
use crate::random::hash;
use serde::Serialize;

pub const SLEEPER_SPACING: f64 = 2.2;
pub const GAUGE_HALF: f64 = 0.77;
pub const HALF_CLEARANCE: f64 = 3.0;
pub const PORTAL_HALF: f64 = 5.2;
pub const ROOF: f64 = 8.8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Alignment {
    pub z: f64,
    pub slope: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Tunnel {
    pub start: f64,
    pub end: f64,
    pub key: u64,
}

impl Tunnel {
    pub fn from_canyon(landmark: &Landmark) -> Option<Self> {
        if landmark.kind != LandmarkKind::Canyon {
            return None;
        }
        let key = hash(landmark.x.to_bits() ^ 0xbed0_4e62);
        let half = if key & 1 == 0 { 72. } else { 360. };
        Some(Self {
            start: landmark.x - half,
            end: landmark.x + half,
            key,
        })
    }

    pub fn covered(self, point: Point) -> bool {
        (self.start..=self.end).contains(&point.x) && point.z.abs() <= PORTAL_HALF
    }

    pub fn light_loss(self, point: Point) -> f32 {
        if point.z.abs() > PORTAL_HALF {
            return 0.;
        }
        let depth = (point.x - self.start).min(self.end - point.x);
        smooth((depth + 12.) / 36.) as f32
    }

    pub fn exposure(self, point: Point) -> f32 {
        if point.z.abs() > PORTAL_HALF {
            return 1.;
        }
        smooth((self.start - point.x).max(point.x - self.end) / 9.) as f32
    }
}

#[derive(Default, Debug, Clone, PartialEq, Serialize)]
pub struct Railway {
    pub tunnels: Vec<Tunnel>,
    loops: Vec<(f64, f64)>,
}

impl Railway {
    pub fn new(landmarks: &[Landmark]) -> Self {
        Self {
            tunnels: landmarks.iter().filter_map(Tunnel::from_canyon).collect(),
            loops: landmarks
                .iter()
                .filter(|l| l.kind == LandmarkKind::Bridge)
                .map(|l| (l.x, l.radius))
                .collect(),
        }
    }

    /// Compact bend on a canyon approach. The value and first two derivatives
    /// vanish at both ends, including when a chunk seam bisects the curve.
    pub fn alignment(&self, x: f64) -> Alignment {
        for t in &self.tunnels {
            let u = (x - (t.start - 620.)) / 500.;
            if u.abs() < 1. {
                let height = if t.key & 2 == 0 { 6. } else { -6. };
                let k = 1. - u * u;
                return Alignment {
                    z: height * k * k * k,
                    slope: -6. * height * u * k * k / 500.,
                };
            }
        }
        Alignment::default()
    }

    pub fn point(&self, x: f64, offset: f64) -> Point {
        Point {
            x,
            z: self.alignment(x).z + offset,
        }
    }

    pub fn passing_track(&self, x: f64) -> Option<f64> {
        self.loops.iter().find_map(|&(center, radius)| {
            let remaining = radius + 180. - (x - center).abs();
            (remaining >= 0.).then(|| self.point(x, 6.6 * smooth(remaining / 90.)).z)
        })
    }

    pub fn tunnel(&self, p: Point) -> Option<Tunnel> {
        self.tunnels
            .iter()
            .copied()
            .find(|t| p.x >= t.start - 480. && p.x <= t.end + 140. && p.z.abs() < PORTAL_HALF + 1.)
    }

    pub fn reserves(&self, p: Point, radius: f64) -> bool {
        if p.z.abs() > 13. + radius {
            return false;
        }
        (p.z - self.alignment(p.x).z).abs() < HALF_CLEARANCE + radius
            || self
                .passing_track(p.x)
                .is_some_and(|z| (p.z - z).abs() < HALF_CLEARANCE + radius)
            || self.tunnels.iter().any(|t| {
                p.x >= t.start - 5. - radius
                    && p.x <= t.end + 5. + radius
                    && p.z.abs() < PORTAL_HALF + 4. + radius
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        presets::Region,
        simulation::Ride,
        transport,
        world::{World, CHUNK},
    };

    #[test]
    fn bends_and_turnouts_are_continuous_across_seams() {
        let w = World::new(1984, Region::Nordlys);
        let mut lengths = std::collections::BTreeSet::new();
        for n in -20..20 {
            let from = transport::station(w.seed, w.region, n);
            let to = transport::station(w.seed, w.region, n + 1);
            let layout = super::super::station_layout(&from);
            for i in 1..layout.platforms.len() {
                let p = layout.platforms[i];
                let lead = crate::world::station::LEAD - 82. * (i - 1) as f64;
                for (edge, dir) in [(p.start, -1.), (p.end, 1.)] {
                    let x = edge + lead * dir;
                    let previous = layout.siding(x, i - 1).unwrap_or(0.);
                    assert_eq!(layout.siding(x, i), Some(previous));
                    assert!((layout.siding(x - dir * 0.01, i).unwrap() - previous).abs() < 1e-5);
                    assert!(
                        (layout.siding(edge, i).unwrap() + crate::world::station::LIP - p.front)
                            .abs()
                            < 1e-10
                    );
                }
            }
            for tunnel in Railway::new(&w.leg_landmarks(&from, &to)).tunnels {
                lengths.insert((tunnel.end - tunnel.start).round() as i32);
                let center = tunnel.start - 620.;
                let seam = (center / CHUNK).round() * CHUNK;
                for x in [center - 500., center + 500., seam, center] {
                    let line = w.railway(x);
                    let a = line.alignment(x);
                    let left = w.railway(x - 0.01).alignment(x - 0.01);
                    let right = w.railway(x + 0.01).alignment(x + 0.01);
                    assert!((a.slope - (right.z - left.z) / 0.02).abs() < 1e-7);
                    assert!((left.slope - right.slope).abs() < 1e-5);
                    let ride = Ride {
                        seed: w.seed,
                        region: w.region,
                        elapsed: transport::train_time_at(w.seed, w.region, x),
                        ..Ride::default()
                    };
                    let pose = ride.pose();
                    assert!((pose.point.z - a.z).abs() < 1e-7);
                    assert!((pose.heading - a.slope.atan().to_degrees()).abs() < 1e-7);
                }
            }
        }
        assert_eq!(lengths.into_iter().collect::<Vec<_>>(), [144, 720]);
    }
}
