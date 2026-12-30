//! Station geometry in route metres. Every consumer uses these same reservations.
use super::{smooth, Scenery, SceneryKind};
use crate::geography::{Geography, Point};
use crate::presets::Region;
use crate::random::{hash, unit};
use crate::transport::Station;
use serde::Serialize;

pub const LIP: f64 = 3.15;
pub const BACK: f64 = 13.5;
pub const RISE: f64 = 0.47;
pub const RAMP: f64 = 4.;
pub const STRIP: f64 = 5.2;
pub const LEAD: f64 = 175.;

#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord, Serialize)]
pub enum Size {
    Halt,
    Village,
    Town,
    Major,
}

impl Size {
    pub const ALL: [Self; 4] = [Self::Halt, Self::Village, Self::Town, Self::Major];

    pub fn tracks(self) -> usize {
        match self {
            Self::Halt | Self::Village => 1,
            Self::Town => 2,
            Self::Major => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Footprint {
    pub center: Point,
    pub half_x: f64,
    pub half_z: f64,
}

impl Footprint {
    pub fn new(center: Point, half_x: f64, half_z: f64) -> Self {
        Self {
            center,
            half_x,
            half_z,
        }
    }

    pub fn contains(self, point: Point, margin: f64) -> bool {
        (self.center.x - point.x).abs() <= self.half_x + margin
            && (self.center.z - point.z).abs() <= self.half_z + margin
    }

    pub fn samples(self) -> [Point; 5] {
        let p = self.center;
        let (x, z) = (self.half_x, self.half_z);
        [(0., 0.), (-x, -z), (-x, z), (x, -z), (x, z)].map(|(dx, dz)| Point {
            x: p.x + dx,
            z: p.z + dz,
        })
    }

    fn overlaps(self, other: Self) -> bool {
        (self.center.x - other.center.x).abs() < self.half_x + other.half_x + 0.35
            && (self.center.z - other.center.z).abs() < self.half_z + other.half_z + 0.35
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Role {
    Sign,
    Shelter,
    WestLamp,
    EastLamp,
    Flag,
    Rack,
    Planter,
    Office,
    Concourse,
    Stairs,
    Canopy,
    Board,
    Trail,
    Gate,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Fixture {
    pub role: Role,
    pub key: u64,
    pub base: Footprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Platform {
    pub start: f64,
    pub end: f64,
    pub front: f64,
    pub back: f64,
}

impl Platform {
    pub fn contains(self, point: Point) -> bool {
        point.x >= self.start
            && point.x <= self.end
            && point.z >= self.front
            && point.z <= self.back
    }

    pub fn rise(self, x: f64) -> f64 {
        RISE * smooth((x - self.start).min(self.end - x) / RAMP)
    }

    pub fn supports(self, p: Point) -> bool {
        self.contains(p) && p.x >= self.start + RAMP && p.x <= self.end - RAMP
    }

    pub fn serves(self, door_x: f64, half_width: f64) -> bool {
        door_x - half_width >= self.start + RAMP && door_x + half_width <= self.end - RAMP
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StationLayout {
    pub number: i64,
    pub key: u64,
    pub size: Size,
    pub requested: Size,
    pub fallback: Option<&'static str>,
    pub design: usize,
    pub stop: Point,
    pub sign: Point,
    pub shelter: Point,
    pub lamps: [Point; 2],
    pub entrance: Point,
    pub platforms: Vec<Platform>,
    pub fixtures: Vec<Fixture>,
}

pub fn station_layout(station: &Station) -> StationLayout {
    let map = Geography::new(station.seed, station.region);
    let key = hash(map.key ^ (station.number as u64).rotate_left(17) ^ 0x912d_0ff1);
    // The local catchment also controls the width of the developed forecourt.
    let settlement =
        unit(key) * 0.76 + unit(map.key ^ (station.x / 900.).floor() as i64 as u64) * 0.24;
    let urban = match station.region {
        Region::Cyberpunk => 0.10,
        Region::Alpine | Region::Nordlys => -0.05,
        Region::Komorebi => 0.,
    };
    let requested = match (station.region, station.number, settlement + urban) {
        (Region::Cyberpunk, 1, _) => Size::Major,
        (Region::Komorebi, 1, _) => Size::Village,
        (_, _, n) if n < 0.26 => Size::Halt,
        (_, _, n) if n < 0.51 => Size::Village,
        (_, _, n) if n < 0.71 => Size::Town,
        _ => Size::Major,
    };
    StationLayout::plan(station, map, key, requested)
}

impl StationLayout {
    fn plan(station: &Station, map: Geography, key: u64, requested: Size) -> Self {
        let x = station.x;
        let mut size = requested;
        let mut fallback = None;
        let mut platforms;
        loop {
            let (left, right) = match size {
                Size::Halt => (40., 69.),
                Size::Village => (66., 70.),
                Size::Town => (86., 86.),
                Size::Major => (108., 108.),
            };
            let start = x - left;
            let end = x + right;
            platforms = [(LIP, BACK), (19.8, 27.), (33.3, 39.)]
                .into_iter()
                .take(size.tracks())
                .map(|(front, back)| Platform {
                    start,
                    end,
                    front,
                    back,
                })
                .collect::<Vec<_>>();
            if size < Size::Town {
                break;
            }
            let edge = platforms.last().unwrap().back;
            let slope = if size == Size::Major { 0.008 } else { 0.018 };
            let mut reason = None;
            for step in -6..=6 {
                let at = x + f64::from(step) * right / 6.;
                let section = map.section(at);
                if section.road - edge < 13. || section.shore - edge < 24. {
                    reason = Some("insufficient space between platform and street");
                    break;
                }
                if (map.section(at + 12.).grade - section.grade).abs() > 12. * slope {
                    reason = Some("grade too steep for additional tracks");
                    break;
                }
            }
            let Some(reason) = reason else { break };
            fallback = Some(reason);
            size = if size == Size::Major {
                Size::Town
            } else {
                Size::Village
            };
        }
        let design = station.number.rem_euclid(3) as usize;
        let at = |dx, z| Point { x: x + dx, z };
        let entrance = if key & 1 == 0 { -7. } else { -16. };
        let mut layout = Self {
            number: station.number,
            key,
            size,
            requested,
            fallback,
            design,
            platforms,
            stop: at(0., 0.),
            sign: at(48., 7.2),
            shelter: at([17., 21., 19.][design], 12.6),
            lamps: [-33., 44.].map(|offset| at(offset, 11.2)),
            entrance: at(entrance, map.section(x + entrance).road - 5.),
            fixtures: Vec::with_capacity(16),
        };
        layout.populate(station.region);
        layout
    }
}

impl StationLayout {
    fn populate(&mut self, region: Region) {
        use Role::*;
        let x = self.stop.x;
        let at = |dx, z| Point { x: x + dx, z };
        // Reserve the entire circulation route before placing the first prop.
        let mut add = |role: Role, center: Point, hx, hz, index: usize| {
            let key = hash(self.key ^ 0xfe82_93d1 ^ (role as u64).rotate_left(21) ^ index as u64);
            self.fixtures.push(Fixture {
                role,
                key,
                base: Footprint::new(center, hx, hz),
            });
        };
        add(Sign, self.sign, 15.8, 0.21, 0);
        add(
            Shelter,
            self.shelter,
            if self.size == Size::Halt { 6. } else { 10. },
            0.8,
            0,
        );
        add(WestLamp, self.lamps[0], 0.28, 0.28, 0);
        add(EastLamp, self.lamps[1], 0.28, 0.28, 0);
        add(Flag, at(10., 10.), 0.22, 0.22, 0);
        if self.size >= Size::Village {
            add(Board, at(-24., 9.5), 4.5, 0.35, 0);
        }
        if region == Region::Alpine {
            add(Trail, at(3., 11.6), 0.6, 0.4, 0);
        }
        if self.size >= Size::Town {
            add(Office, at(-44., 11.), 7.5, 2., 0);
            for (i, platform) in self.platforms.iter().enumerate() {
                let z = platform.back - 2.4;
                // Stairs land next to, rather than over, the through passage.
                add(
                    Stairs,
                    Point {
                        x: self.entrance.x + 4.,
                        z,
                    },
                    2.,
                    1.65,
                    i,
                );
                if i > 0 {
                    add(Canopy, at(19., z), 18., 1.2, i);
                }
            }
        }
        if self.size == Size::Major {
            add(Concourse, at(-40., 35.9), 19., 2.3, 0);
            add(Canopy, at(-41., 24.6), 18., 1.2, 0);
            add(Gate, at(56., 37.), 3., 1.3, 0);
        }
        // Separate random namespace for optional decoration. Try substitute slots
        // in a stable order and omit an object if no base can be fully supported.
        let decor = hash(self.key ^ 0x7d91);
        let (size, design) = (self.size, self.design);
        let mut optional = |role, slots: &[f64], width| {
            for dx in slots {
                let base = Footprint::new(at(*dx, 10.1), width, 0.58);
                if self.valid_slot(base) {
                    self.fixtures.push(Fixture {
                        role,
                        key: hash(decor ^ role as u64),
                        base,
                    });
                    break;
                }
            }
        };
        if size >= Size::Village || design == 2 {
            optional(Rack, &[56., 34., -29.], 2.9);
        }
        if design == 1 || region == Region::Komorebi || decor & 1 == 0 {
            optional(Planter, &[12., 29., 39., -31.], 0.84);
        }
    }

    fn valid_slot(&self, base: Footprint) -> bool {
        base.samples()
            .into_iter()
            .all(|p| self.platforms[0].supports(p) && !self.path(p, 0.4))
            && !self
                .fixtures
                .iter()
                .any(|fixture| fixture.base.overlaps(base))
    }

    pub fn path(&self, p: Point, margin: f64) -> bool {
        let main = self.platforms[0];
        let along = (self.entrance.x - p.x).abs() <= 1.4 + margin
            && p.z >= STRIP - margin
            && p.z <= self.entrance.z + margin;
        let strip = (main.start + RAMP..=main.end - RAMP).contains(&p.x)
            && p.z >= LIP - margin
            && p.z <= STRIP + 0.9 + margin;
        along || strip
    }

    pub fn platform(&self, p: Point) -> Option<Platform> {
        self.platforms
            .iter()
            .copied()
            .find(|platform| platform.contains(p))
    }

    /// The through route is straight at stops. Siding points split successively
    /// so the outer line always branches from an existing inner track.
    pub fn siding(&self, x: f64, index: usize) -> Option<f64> {
        if index == 0 || index >= self.platforms.len() {
            return None;
        }
        let main = self.platforms[0];
        let outside = (main.start - x).max(x - main.end);
        let limit = LEAD - (index - 1) as f64 * 82.;
        if outside > limit {
            return None;
        }
        let start = if index == 1 {
            0.
        } else {
            self.platforms[index - 1].front - LIP
        };
        let end = self.platforms[index].front - LIP;
        Some(start + smooth((limit - outside) / 82.) * (end - start))
    }

    pub fn reserves(&self, p: Point, radius: f64) -> bool {
        let main = self.platforms[0];
        if p.x < main.start - LEAD - radius || p.x > main.end + LEAD + radius {
            return false;
        }
        // Keep the full approach sightline even where a halt ends early.
        if (p.x - self.stop.x).abs() < 69. && (2.0..15.0).contains(&p.z) {
            return true;
        }
        if self.path(p, radius) {
            return true;
        }
        if p.x >= main.start - radius
            && p.x <= main.end + radius
            && p.z >= -2.7 - radius
            && p.z <= self.platforms.last().unwrap().back + radius
        {
            return true;
        }
        (1..self.platforms.len()).any(|i| {
            self.siding(p.x, i)
                .is_some_and(|z| (z - p.z).abs() < 3. + radius)
        })
    }

    pub fn scenery(&self) -> impl Iterator<Item = Scenery> + '_ {
        self.fixtures.iter().map(|fixture| {
            let kind = match fixture.role {
                Role::Sign => SceneryKind::Station(self.number),
                Role::Shelter => SceneryKind::Shelter(self.design),
                Role::WestLamp | Role::EastLamp => SceneryKind::Lamp,
                Role::Rack => SceneryKind::BicycleRack(fixture.key),
                Role::Planter => SceneryKind::Planter(fixture.key),
                other => SceneryKind::StationDetail(self.number, other, fixture.key),
            };
            Scenery {
                point: fixture.base.center,
                kind,
            }
        })
    }
}

impl StationLayout {
    // Flatten only the station bench and throat. Blend the grade back into
    // the existing bank beyond both the last track and the approach points.
    pub fn bank_factor(&self, p: Point) -> f64 {
        if self.size < Size::Town {
            return 1.;
        }
        let platform = *self.platforms.last().unwrap();
        let outside = (platform.start - p.x).max(p.x - platform.end);
        let rise = smooth((p.z - platform.back - 1.) / 14.);
        rise + (1. - rise) * smooth((outside - LEAD + 55.) / 55.)
    }

    pub fn validate(&self) -> Result<(), String> {
        for required in [
            Role::Sign,
            Role::WestLamp,
            Role::EastLamp,
            Role::Shelter,
            Role::Flag,
        ] {
            if self.fixtures.iter().filter(|f| f.role == required).count() != 1 {
                return Err(format!("missing or duplicated {required:?}"));
            }
        }
        for (i, fixture) in self.fixtures.iter().enumerate() {
            for p in fixture.base.samples() {
                if !self
                    .platform(p)
                    .is_some_and(|platform| platform.supports(p))
                {
                    return Err(format!("unsupported {:?} at {p:?}", fixture.role));
                }
                if self.path(p, 0.25) {
                    return Err(format!("access blocked by {:?} at {p:?}", fixture.role));
                }
            }
            for other in &self.fixtures[..i] {
                if fixture.key == other.key || fixture.base.overlaps(other.base) {
                    return Err(format!(
                        "conflict between {:?} and {:?}",
                        fixture.role, other.role
                    ));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        transport::station,
        world::{World, CHUNK},
    };
    use std::collections::BTreeMap;

    #[test]
    fn station_distribution_and_forced_designs_have_safe_foundations() {
        for &region in Region::ALL {
            let mut natural = BTreeMap::new();
            let mut fixtures = BTreeMap::new();
            let mut constrained = 0;
            for seed in 0..100 {
                let map = Geography::new(seed, region);
                for n in 1..=2 {
                    let stop = station(seed, region, n);
                    let site = station_layout(&stop);
                    site.validate()
                        .unwrap_or_else(|e| panic!("{region} {seed}/{n}: {e}"));
                    assert_eq!(site.stop.x, stop.x);
                    assert_eq!(site.size != site.requested, site.fallback.is_some());
                    constrained += usize::from(site.fallback.is_some());
                    *natural.entry(site.size).or_insert(0_u32) += 1;
                    for &size in &Size::ALL {
                        let forced = StationLayout::plan(&stop, map, site.key, size);
                        forced
                            .validate()
                            .unwrap_or_else(|e| panic!("{region} {seed}/{n} {size:?}: {e}"));
                        if forced.size == size {
                            fixtures.entry(size).or_insert((seed, n));
                        }
                    }
                }
            }
            println!(
                "{region} natural {natural:?}, fallbacks {constrained}, fixtures {fixtures:?}"
            );
            assert_eq!(fixtures.len(), 4);
            assert_eq!(natural.len(), 4);
        }
    }

    #[test]
    fn station_scenery_survives_eviction_junctions_and_reversed_queries() {
        for &region in Region::ALL {
            let mut world = World::new(1984, region);
            let mut junction = false;
            let mut seam = false;
            for n in -18..=18 {
                let stop = station(world.seed, region, n);
                let layout = station_layout(&stop);
                let dx = world.geography().nearby_junction(stop.x) - stop.x;
                junction |= dx.abs() < 60.;
                seam |= (stop.x - (stop.x / CHUNK).round() * CHUNK).abs() < 60.;
                for x in [stop.x + 49., stop.x - 49., stop.x + CHUNK * 20., stop.x] {
                    world.load(x);
                    if (x - stop.x).abs() > 100. {
                        continue;
                    }
                    let sampled = world.scenery(Point { x, z: 0. });
                    for fixture in layout.scenery() {
                        assert_eq!(sampled.iter().filter(|s| **s == fixture).count(), 1);
                    }
                }
                assert_eq!(layout, station_layout(&station(world.seed, region, n)));
                assert_eq!(layout.sign.x, stop.x + 48.);
                assert_eq!(layout.lamps.map(|p| p.x), [stop.x - 33., stop.x + 44.]);
                assert_eq!(
                    layout.shelter.x,
                    stop.x + [17., 21., 19.][n.rem_euclid(3) as usize]
                );
            }
            assert!(seam && junction);
        }
    }
}
