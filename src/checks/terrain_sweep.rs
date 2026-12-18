use super::{transport, Mode, Region, World};
use crate::geography::Point;
use crate::navigation::Navigation;
use crate::scene::{District, Object, Scene};
use crate::simulation::Ride;
use crate::world::{Landmark, LandmarkKind, CHUNK, GENERATION};
use std::fmt::Display;

const SEEDS: [u64; 8] = [
    1984,
    0,
    1,
    42,
    0x5555_5555_5555_5555,
    0x8000_0000_0000_0000,
    u64::MAX - 1,
    u64::MAX,
];
const EXTENDED_SEEDS: [u64; 24] = [
    7,
    13,
    99,
    123,
    256,
    512,
    1024,
    4096,
    65535,
    1985,
    2024,
    1000003,
    0x0123_4567_89ab_cdef,
    0x0fed_cba9_8765_4321,
    0x1111_2222_3333_4444,
    0x9999_aaaa_bbbb_cccc,
    0x0123_0123_0123_0123,
    0xeeee_eeee_eeee_eeee,
    0x7fff_ffff_ffff_ffff,
    0x8000_0000_0000_0001,
    0xdead_beef_cafe_babe,
    0x1357_9bdf_2468_ace0,
    0xa5a5_5a5a_a5a5_5a5a,
    u64::MAX - 2,
];
const STEP: f64 = 0.05;

fn seeds() -> Vec<u64> {
    let mut seeds = SEEDS.to_vec();
    if std::env::var_os("WINDOWSEAT_EXTENDED_SWEEP").is_some() {
        seeds.extend(EXTENDED_SEEDS);
    }
    seeds
}

#[derive(Clone, Copy)]
struct Sample<'a> {
    world: &'a World,
    point: Point,
    boundary: &'a str,
    test: &'static str,
}

impl Sample<'_> {
    fn within(self, metric: impl Display, value: f64, low: f64, high: f64) {
        let World { seed, region, .. } = self.world;
        let Point { x, z } = self.point;
        assert!(
            (low..=high).contains(&value),
            "{region} seed={seed} generation={GENERATION} boundary={} x={x:.9} z={z:.9}: \
             {metric}={value:.9}, expected [{low:.9}, {high:.9}]\n\
             Replay check: cargo test --offline --locked --release checks::terrain_sweep::{} -- --exact\n\
             Nearby view: cargo run --offline --locked --release -- walk --world {region} \
             --seed {seed} --start {x:.9},{z:.9} --still --no-save",
            self.boundary,
            self.test,
        );
    }

    fn near_zero(self, metric: impl Display, value: f64, limit: f64) {
        self.within(metric, value, -limit, limit);
    }
}

// Use two points strictly on each side so the value exactly at the boundary
// cannot mask a step. Extrapolate both sides to compare height independently
// of the surface's longitudinal grade.
fn check_profile(
    sample: Sample<'_>,
    surface: impl Display,
    profile: impl Fn(f64) -> f64,
    step_limit: f64,
    grade_limit: f64,
    grade_change_limit: f64,
) {
    let x = sample.point.x;
    let [a, b, c, d] = [-2.0, -1.0, 1.0, 2.0].map(|i| profile(x + i * STEP));
    let before = (b - a) / STEP;
    let after = (d - c) / STEP;
    for (metric, value, limit) in [
        (
            "extrapolated step (m)",
            (c - after * STEP) - (b + before * STEP),
            step_limit,
        ),
        ("grade before boundary (m/m)", before, grade_limit),
        ("grade after boundary (m/m)", after, grade_limit),
        ("grade change (m/m)", after - before, grade_change_limit),
    ] {
        sample.near_zero(format_args!("{surface} {metric}"), value, limit);
    }
}

fn check_boundary(world: &World, x: f64, boundary: &str) {
    let map = world.geography();
    let section = map.section(x);
    let at = |z| Sample {
        world,
        point: Point { x, z },
        boundary,
        test: "terrain_and_routes_at_boundaries",
    };

    for (surface, z, grade_limit, grade_change) in [
        ("track", 0.0, 0.04, 0.002),
        ("road", section.follow(Mode::Drive), 0.18, 0.007),
        ("path", section.follow(Mode::Walk), 0.22, 0.009),
        ("near bank", section.shore, 0.22, 0.009),
        ("far bank", section.opposite, 0.35, 0.015),
        ("near hillside", section.inland - 92.0, 0.75, 0.020),
        ("far hillside", section.opposite + 96.0, 0.75, 0.020),
    ] {
        check_profile(
            at(z),
            surface,
            |x| map.elevation(Point { x, z }),
            0.002,
            grade_limit,
            grade_change,
        );
    }

    // Route grades follow the varying centerline. The sailing offset can
    // change slope at the fixed 10 m and 41 m clearance clamps.
    for (mode, lateral_rate, grade_limit, grade_change) in [
        (Mode::Train, 0.0, 0.04, 0.002),
        (Mode::Drive, 0.11, 0.12, 0.007),
        (Mode::Walk, 0.23, 0.10, 0.007),
        (Mode::Sail, 0.26, 0.0, 0.0),
    ] {
        let route = |x| map.section(x).follow(mode);
        let sample = at(route(x));
        let lateral_grade_change = if mode == Mode::Sail { 0.035 } else { 0.002 };
        check_profile(
            sample,
            format_args!("{mode} centerline"),
            route,
            0.002,
            lateral_rate,
            lateral_grade_change,
        );
        check_profile(
            sample,
            format_args!("{mode} route elevation"),
            |x| map.elevation(Point { x, z: route(x) }),
            0.002,
            grade_limit,
            grade_change,
        );
    }

    let channel_width = |x| {
        let section = map.section(x);
        section.opposite - section.shore
    };
    let (min_width, max_width) = match world.region {
        Region::Komorebi | Region::Nordlys => (470.0, 810.0),
        Region::Alpine => (190.0, 440.0),
        Region::Cyberpunk => (260.0, 440.0),
    };
    check_profile(
        at(section.shore),
        "channel width",
        channel_width,
        0.002,
        0.28,
        0.002,
    );

    for dx in [-STEP, STEP] {
        let x = x + dx;
        let section = map.section(x);
        let sample = |z| Sample {
            point: Point { x, z },
            ..at(z)
        };
        let drive = section.follow(Mode::Drive);
        let walk = section.follow(Mode::Walk);
        let sail = section.follow(Mode::Sail);
        sample(drive).near_zero(
            "car lane offset error (m)",
            drive - section.road - 1.6,
            1e-8,
        );
        sample(walk).near_zero("path setback error (m)", section.shore - walk - 8.0, 1e-8);
        sample(sail).within(
            "clearance to near bank (m)",
            sail - section.shore,
            10.0 - 1e-8,
            41.0 + 1e-8,
        );
        sample(sail).within(
            "clearance to far bank (m)",
            section.opposite - sail,
            10.0,
            max_width,
        );
        sample(sail).within(
            "channel width (m)",
            channel_width(x),
            min_width - 1e-8,
            max_width + 1e-8,
        );
        for z in [section.shore, sail, section.opposite] {
            sample(z).near_zero("water surface elevation (m)", map.elevation(Point { x, z }), 1e-8);
        }
        for z in [section.shore, section.opposite] {
            let below = map.elevation(Point { x, z: z - STEP });
            let above = map.elevation(Point { x, z: z + STEP });
            sample(z).near_zero("transverse bank grade change (m/m)", (above + below) / STEP, 0.008);
        }
    }

    let water_step = f64::from(world.water(x + STEP)) - f64::from(world.water(x - STEP));
    at(section.shore).near_zero("land-use wetness change (fraction)", water_step, 0.001);
}

#[test]
fn terrain_and_routes_at_boundaries() {
    for region in Region::ALL.iter().copied() {
        for seed in seeds() {
            let world = World::new(seed, region);
            for chunk in -40..=40 {
                check_boundary(&world, f64::from(chunk) * CHUNK, "chunk edge");
            }
            for number in -3..3 {
                let from = transport::station(seed, region, number);
                let to = transport::station(seed, region, number + 1);
                for spot in world.leg_landmarks(&from, &to) {
                    let boundary = format!("{:?} footprint", spot.kind);
                    for side in [-1.0, 1.0] {
                        check_boundary(&world, spot.x + side * spot.radius, &boundary);
                    }
                    // Wetness blends beyond the named landmark footprint.
                    if matches!(
                        spot.kind,
                        LandmarkKind::Lake
                            | LandmarkKind::Bridge
                            | LandmarkKind::Fields
                            | LandmarkKind::Woods
                            | LandmarkKind::City
                            | LandmarkKind::Canyon
                    ) {
                        let taper = format!("{:?} wetness influence", spot.kind);
                        for side in [-1.0, 1.0] {
                            check_boundary(&world, spot.x + side * (spot.radius + 580.0), &taper);
                        }
                    }
                }
                check_boundary(&world, from.x, "station center");
                check_boundary(&world, from.x - 66.0, "station approach");
                check_boundary(&world, from.x + 66.0, "station departure");
            }
        }
    }
}

#[test]
#[should_panic(expected = "track extrapolated step")]
fn injected_height_jump_at_a_chunk_edge_is_rejected() {
    let world = World::new(1984, Region::Komorebi);
    let sample = Sample {
        world: &world,
        point: Point { x: 0.0, z: 0.0 },
        boundary: "injected chunk edge defect",
        test: "injected_height_jump_at_a_chunk_edge_is_rejected",
    };
    check_profile(
        sample,
        "track",
        |x| if x < 0.0 { 0.0 } else { 1.0 },
        0.002,
        0.04,
        0.002,
    );
}

fn district_at(world: &World, x: f64) -> District {
    let stations = transport::around(world.seed, world.region, x);
    District {
        region: world.region,
        map: world.geography(),
        stops: stations.iter().map(|s| s.x).collect(),
        lamps: stations
            .iter()
            .flat_map(|station| [-33.0, 44.0].map(|offset| crate::geography::Point {
                x: station.x + offset,
                z: 11.2,
            }))
            .collect(),
        shelters: stations
            .iter()
            .map(|station| {
                let design = station.number.rem_euclid(3) as usize;
                crate::geography::Point {
                    x: station.x + [17.0, 21.0, 19.0][design],
                    z: 12.6,
                }
            })
            .collect(),
        landmarks: world.landmarks(x),
    }
}

#[test]
fn platform_has_an_intentional_transverse_step() {
    for region in Region::ALL.iter().copied() {
        for seed in seeds() {
            let world = World::new(seed, region);
            let stop = transport::station(seed, region, 0);
            let district = district_at(&world, stop.x);
            for dx in [-36.0, 36.0] {
                let x = stop.x + dx;
                let station_distance = district.station_distance(x);
                if district.junction_distance(x, station_distance) <= 3.7 {
                    continue;
                }
                let section = district.map.section(x);
                for (z, rise) in [
                    (3.15 - 0.01, 0.0),
                    (3.15 + 0.01, 0.47),
                    (13.5 - 0.01, 0.47),
                    (13.5 + 0.01, 0.0),
                ] {
                    let point = Point { x, z };
                    let measured =
                        district.elevation(point, section).meters - district.map.elevation(point);
                    let sample = Sample {
                        world: &world,
                        point,
                        boundary: "platform lip",
                        test: "platform_has_an_intentional_transverse_step",
                    };
                    sample.near_zero("platform rise error (m)", measured - rise, 1e-8);
                }
            }
        }
    }
}

fn check_bridge(world: &mut World, bridge: Landmark) {
    let map = world.geography();
    let ride = Ride {
        seed: world.seed,
        region: world.region,
        mode: Mode::Walk,
        navigation: Some(Navigation {
            at: 0.0,
            point: Point { x: bridge.x, z: 0.0 },
            course: None,
        }),
        ..Ride::default()
    };
    let scene = Scene::sample(world, &ride);
    let start = bridge.x - bridge.radius;
    let end = bridge.x + bridge.radius;
    for z in [-2.4, 2.4] {
        let at = |x| Sample {
            world,
            point: Point { x, z },
            boundary: "bridge span",
            test: "bridge_ends_follow_track_grade",
        };
        let mut joint = start;
        let mut previous_top = None;
        for post in scene
            .objects
            .iter()
            .filter(|post| post.point.z == z && (start..end).contains(&post.point.x))
        {
            let Object::BridgePost { next, top } = post.object else {
                continue;
            };
            let sample = at(post.point.x);
            sample.near_zero("bridge joint gap (m)", post.point.x - joint, 1e-8);
            sample.near_zero("bridge rail lateral alignment error (m)", next.z - z, 1e-8);
            sample.near_zero(
                "bridge foundation elevation error (m)",
                post.altitude - map.elevation(post.point),
                1e-8,
            );
            if let Some(previous_top) = previous_top {
                sample.near_zero(
                    "bridge rail joint height error (m)",
                    previous_top - post.altitude - crate::scene::BRIDGE_RAIL_HEIGHT,
                    1e-8,
                );
            }
            joint = next.x;
            previous_top = Some(top);
        }
        let sample = at(end);
        sample.near_zero("bridge endpoint alignment error (m)", joint - end, 1e-8);
        sample.near_zero(
            "bridge endpoint height error (m)",
            previous_top.unwrap_or(f64::NAN) - map.elevation(Point { x: end, z })
                - crate::scene::BRIDGE_RAIL_HEIGHT,
            1e-8,
        );
        for x in [start, end] {
            check_profile(
                at(x),
                "bridge approach",
                |x| map.elevation(Point { x, z }),
                0.002,
                0.04,
                0.002,
            );
        }
    }
}

#[test]
fn bridge_ends_follow_track_grade() {
    for region in Region::ALL.iter().copied() {
        for seed in seeds() {
            let mut world = World::new(seed, region);
            for number in -3..3 {
                let from = transport::station(seed, region, number);
                let to = transport::station(seed, region, number + 1);
                for spot in world.leg_landmarks(&from, &to) {
                    if spot.kind == LandmarkKind::Bridge {
                        check_bridge(&mut world, spot);
                    }
                }
            }
        }
    }
}

#[test]
fn verge_plants_clear_routes_and_water_at_chunk_edges() {
    for region in Region::ALL.iter().copied() {
        for seed in seeds() {
            let mut world = World::new(seed, region);
            for x in [-CHUNK, 0.0, CHUNK] {
                let ride = Ride {
                    seed,
                    region,
                    mode: Mode::Walk,
                    navigation: Some(Navigation {
                        at: 0.0,
                        point: Point { x, z: 0.0 },
                        course: None,
                    }),
                    ..Ride::default()
                };
                let scene = Scene::sample(&mut world, &ride);
                let mut vegetation: Vec<_> = world
                    .features()
                    .filter(|feature| {
                        matches!(
                            feature.kind,
                            crate::world::FeatureKind::Tree | crate::world::FeatureKind::Grass
                        )
                            && world.feature_accepted(feature.key)
                    })
                    .map(|feature| {
                        let point = scene.district.map.feature(feature, 0.0);
                        let clearance = if feature.kind == crate::world::FeatureKind::Tree {
                            3.4
                        } else {
                            1.4
                        };
                        (feature.key, point, clearance)
                    })
                    .collect();
                vegetation.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
                for (index, (id, point, clearance)) in vegetation.iter().enumerate() {
                    for (other_id, other_point, other_clearance) in
                        vegetation.iter().skip(index + 1)
                    {
                        if other_point.x - point.x >= 4.0 {
                            break;
                        }
                        let minimum = (clearance + other_clearance) * 0.5;
                        let distance = (point.x - other_point.x).hypot(point.z - other_point.z);
                        assert!(
                            distance >= minimum,
                            "{region} seed {seed} generation {GENERATION}: overlapping vegetation {id} and {other_id} at chunk edge {x}"
                        );
                    }
                }
                let mut count = 0;
                for plant in &scene.objects {
                    if !matches!(plant.object, Object::Verge(..)) {
                        continue;
                    }
                    count += 1;
                    let Point { x, z } = plant.point;
                    let ground = scene.district.elevation(plant.point, scene.district.map.section(x));
                    assert_eq!(plant.altitude, ground.meters, "{region} seed {seed} at ({x}, {z})");
                    let map = scene.district.map;
                    let section = map.section(x);
                    assert!(
                        z < section.shore - 2.0
                            && z.abs() >= 3.0
                            && (z - section.road).abs() >= 6.0
                            && (z - section.inland).abs() >= 5.0
                            && (z - section.path).abs() >= 2.0
                            && (x - map.nearby_junction(x)).abs() >= 5.0
                            && !((2.0..15.0).contains(&z)
                                && scene.district.station_distance(x) < 69.0),
                        "{region} seed {seed} generation {GENERATION}: invalid verge at ({x}, {z})"
                    );
                }
                assert!(count > 0, "{region} seed {seed}: no verges near {x}");
            }
        }
    }
}
