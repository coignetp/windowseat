//! One short industrial spur per eligible station approach. No saved state.
use crate::{
    boarding::{door_x, CAR_LENGTH, HALF_DOOR},
    geography::Point,
    random::hash,
    rolling_stock::freight::HALF_LENGTH,
    scene::District,
    traffic::{overlaps, Reservation},
    transport::{self, Station},
    world::{
        smooth,
        station::{Footprint, StationLayout, STRIP},
        LandmarkKind,
    },
};
use serde::Serialize;

pub const LINE: f64 = 9.;
const LEAD: f64 = 52.;
const LENGTH: f64 = HALF_LENGTH * 6.;
const RUN: f64 = 42.;
const DURATION: f64 = 14.;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Yard {
    pub key: u64,
    pub turnout: f64,
    pub buffer: f64,
    pub apron: Footprint,
    pub warehouse: Footprint,
    pub access: Footprint,
    pub route: [Reservation; 3],
    pub request: f64,
    pub departure: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Phase {
    Parked,
    Held,
    Pulling,
    Braking,
    Loading,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Freight {
    pub phase: Phase,
    pub speed: f64,
    pub centers: [f64; 3],
    pub occupied: [bool; 3],
    pub locked: [bool; 3],
}

fn slot(route: &[Reservation], mut start: f64) -> f64 {
    // Recheck earlier sections if a later conflict shifts the whole movement.
    loop {
        let next = route
            .iter()
            .filter(|r| overlaps(r.passenger, [start, start + DURATION]))
            .map(|r| r.passenger[1])
            .fold(start, f64::max);
        if next == start {
            return start;
        }
        start = next;
    }
}

impl Yard {
    pub fn track(&self, x: f64) -> Option<f64> {
        (self.turnout..=self.buffer)
            .contains(&x)
            .then(|| LINE * smooth((x - self.turnout) / LEAD))
    }
    pub fn reserves(&self, p: Point, r: f64) -> bool {
        (p.x >= self.turnout - r
            && p.x <= self.buffer + 2. + r
            && p.z >= -r
            && p.z <= LINE + 3. + r)
            || [self.apron, self.warehouse, self.access]
                .iter()
                .any(|f| f.contains(p, r))
    }
    pub fn sample(&self, time: f64) -> Freight {
        let t = (time - self.departure).clamp(0., DURATION);
        let phase = if time < self.request {
            Phase::Parked
        } else if time < self.departure {
            Phase::Held
        } else if t < 7. {
            Phase::Pulling
        } else if t < DURATION {
            Phase::Braking
        } else {
            Phase::Loading
        };
        // Symmetric triangular speed profile, 6 m/s at the midpoint.
        let v = t.min(DURATION - t);
        let distance = RUN * 2. * (v / DURATION).powi(2);
        let nose = self.buffer - 5. - if t < 7. { RUN - distance } else { distance };
        let occupied = self.route.map(|r| overlaps(r.span, [nose - LENGTH, nose]));
        let locked = std::array::from_fn(|i| {
            occupied[i] || (time >= self.route[i].opposing[0] && time < self.route[i].opposing[1])
        });
        Freight {
            phase,
            speed: 4. * RUN * v / DURATION.powi(2),
            centers: [1., 3., 5.].map(|n| nose - n * HALF_LENGTH),
            occupied,
            locked,
        }
    }
}

pub type Audit = Vec<(u64, &'static str)>;
pub fn select(
    d: &District,
    stop: &Station,
    site: &StationLayout,
    forced: bool,
    log: &mut Audit,
) -> Option<Yard> {
    if !forced && site.key % 3 != 0 {
        return None;
    }
    let mut best = None;
    let mut rank = None;
    for (i, offset) in [310., 390., 470., 550.].into_iter().enumerate() {
        let key = hash(site.key ^ (i as u64 + 1));
        let end = stop.x - offset;
        let start = end - 164. - (key % 28) as f64;
        match candidate(d, stop, site, key, start, end) {
            Ok(y) => {
                let score = (
                    (end - start).round() as i32,
                    -(y.access.half_z * 100.).round() as i32,
                    key,
                );
                if rank.is_none_or(|old| score > old) {
                    if let Some((_, _, prior)) = rank {
                        log.push((prior, "lower rank"))
                    }
                    best = Some(y);
                    rank = Some(score);
                } else {
                    log.push((key, "lower rank"))
                }
            }
            Err(reason) => log.push((key, reason)),
        }
    }
    best
}

fn candidate(
    d: &District,
    stop: &Station,
    site: &StationLayout,
    key: u64,
    start: f64,
    end: f64,
) -> Result<Yard, &'static str> {
    if d.landmarks.iter().any(|l| {
        matches!(
            l.kind,
            LandmarkKind::Lake | LandmarkKind::Canyon | LandmarkKind::Bridge
        ) && l.x + l.radius + 550. >= start
            && l.x - l.radius - 550. <= end
    }) {
        return Err("protected view");
    }
    if d.stops
        .iter()
        .any(|x| *x >= start - 300. && *x <= end + 300.)
    {
        return Err("platform");
    }
    let junction = (start / 438.).round() as i64;
    if (junction - 1..=junction + 2)
        .any(|i| (start - 10.0..=end + 10.).contains(&d.map.junction(i)))
    {
        return Err("crossing");
    }
    let rect = |x, z, half_x, half_z| Footprint::new(Point { x, z }, half_x, half_z);
    let apron = rect(end - 35., 14.5, 31., 2.5);
    let warehouse = rect(end - 29., 21., 21., 4.);
    let gate = end - 59.;
    let road = d.map.section(gate).road;
    let access = rect(gate, (road + 17.) / 2., 3., (road - 17.) / 2.);
    let mut last = None;
    for i in 0..=((end - start).ceil() as i32) {
        let x = (start + f64::from(i)).min(end);
        let s = d.map.section(x);
        if s.shore <= s.road + 5. || s.road < 31. {
            return Err("road");
        }
        if d.railway.passing_track(x).is_some() || d.railway.alignment(x).z != 0. {
            return Err("rail");
        }
        let height = s.elevation(d.map, Point { x, z: LINE }).meters;
        if height <= 0. || last.is_some_and(|h: f64| (height - h).abs() > 0.025) {
            return Err("grade");
        }
        last = Some(height);
    }
    for f in [apron, warehouse, access] {
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for p in f.samples() {
            let h = d.elevation(p, d.map.section(p.x)).meters;
            low = low.min(h);
            high = high.max(h);
            if h <= 0. || p.z >= d.map.section(p.x).shore {
                return Err("unsupported");
            }
        }
        if high - low
            > if f == access {
                access.half_z * 0.55
            } else {
                1.6
            }
        {
            return Err("slope");
        }
    }
    let main = site.platforms[0];
    if site.validate().is_err() || !(0..6).all(|i| main.serves(door_x(stop.x, i), HALF_DOOR)) {
        return Err("boarding");
    }
    for i in 0..=(site.entrance.z - STRIP).ceil() as i32 {
        let p = Point {
            x: site.entrance.x,
            z: (STRIP + f64::from(i)).min(site.entrance.z),
        };
        if !site.path(p, 0.) || site.fixtures.iter().any(|f| f.base.contains(p, 0.3)) {
            return Err("entrance");
        }
    }
    let at = |x| transport::train_time_at(stop.seed, stop.region, x);
    let half = 1.5 * CAR_LENGTH;
    // The interlock protects the points while the passenger train passes.
    // Neither parked nor loaded vehicles foul the points.
    let passage = [at(start - half), at(start + LEAD + half)];
    let request = at(start);
    let mut route = [
        [start, start + LEAD],
        [start + LEAD, end - 60.],
        [end - 60., end],
    ]
    .map(|span| Reservation {
        section: hash(key ^ span[0].to_bits()),
        span,
        passenger: if span[0] == start { passage } else { [0., 0.] },
        opposing: [0., 0.],
    });
    let departure = slot(&route, request);
    for r in &mut route {
        r.opposing = [departure, departure + DURATION]
    }
    let yard = Yard {
        key,
        turnout: start,
        buffer: end,
        apron,
        warehouse,
        access,
        route,
        request,
        departure,
    };
    if yard.track(start) != Some(0.)
        || yard.track(end) != Some(LINE)
        || end - 5. - RUN - LENGTH < start + LEAD
        || !access.contains(Point { x: gate, z: road }, 0.001)
        || !apron.contains(Point { x: gate, z: 17. }, 0.)
    {
        return Err("disconnected");
    }
    Ok(yard)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        presets::Region,
        simulation::{Engine, Ride},
        world::World,
    };
    fn yard() -> Yard {
        let world = World::new(1, Region::Komorebi);
        let stop = transport::station(1, world.region, 1);
        let d = District::new(&world, stop.x, &world.stations(stop.x));
        let site = d.layouts.iter().find(|s| s.number == 1).unwrap();
        let mut log = vec![];
        assert_eq!(select(&d, &stop, site, false, &mut log), d.yard);
        assert!(log.contains(&(1379283498736245838, "crossing")));
        d.yard.unwrap()
    }
    #[test]
    fn all_sections_must_be_free() {
        let y = yard();
        for i in 0..3 {
            let mut route = y.route;
            route[i].passenger = [y.request, y.request + 25.];
            assert_eq!(slot(&route, y.request), y.request + 25.);
        }
        let mut route = y.route;
        route[0].passenger = [20., 40.];
        route[1].passenger = [3., 12.];
        assert_eq!(slot(&route, 0.), 40.);
    }
    #[test]
    fn playback_matches_seek_and_clears_the_points() {
        let y = yard();
        let parked = y.sample(y.request - 1.);
        assert_eq!(parked.phase, Phase::Parked);
        assert_eq!(y.sample(y.request).phase, Phase::Held);
        assert_eq!(y.sample(y.request).centers, parked.centers);
        assert_eq!(y.sample(y.departure).phase, Phase::Pulling);
        assert_eq!(y.sample(y.departure + 7.).phase, Phase::Braking);
        let loaded = y.sample(y.departure + 14.);
        assert_eq!(loaded.phase, Phase::Loading);
        assert_eq!(loaded.locked, [false, false, true]);
        assert_eq!(loaded.speed, 0.);
        assert_eq!(loaded.centers[0] + 9., y.buffer - 5.);
        for hz in [30, 60] {
            let mut ride = Ride {
                seed: 1,
                region: Region::Komorebi,
                ..Ride::default()
            };
            let mut engine = Engine::new(&ride);
            let mut previous = parked;
            for i in 0..(30 * hz) {
                let t = y.request - 2. + f64::from(i) / f64::from(hz);
                engine.advance(&mut ride, t);
                let train = y.sample(ride.train_time());
                assert_eq!(train, y.sample(t));
                assert!(!train.occupied[0]);
                assert!(train
                    .centers
                    .windows(2)
                    .all(|c| (c[0] - c[1] - 18.).abs() < 1e-8));
                for x in train.centers {
                    for dx in [-9., -6.8, -4.8, 4.8, 6.8, 9.] {
                        assert_eq!(y.track(x + dx), Some(LINE))
                    }
                }
                if matches!(train.phase, Phase::Pulling | Phase::Braking) {
                    assert_eq!(train.locked, [true; 3])
                }
                let dx = train.centers[0] - previous.centers[0];
                assert!((0.0..=6.01 / f64::from(hz)).contains(&dx));
                assert!((previous.speed - train.speed).abs() < 1. / f64::from(hz));
                previous = train;
            }
            assert_eq!(previous, loaded);
        }
    }
    #[test]
    fn failed_access_rolls_back_whole_site() {
        let world = World::new(1, Region::Komorebi);
        let stop = transport::station(1, world.region, 1);
        let mut d = District::new(&world, stop.x, &world.stations(stop.x));
        let mut site = d.layouts.iter().find(|s| s.number == 1).unwrap().clone();
        site.platforms[0].start = stop.x;
        let mut log = vec![];
        d.yard = select(&d, &stop, &site, true, &mut log);
        assert!(d.yard.is_none());
        assert_eq!(log.len(), 4);
        assert!(log.iter().any(|r| r.1 == "boarding"));
    }
}
