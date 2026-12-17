use crate::atmosphere;
use crate::output::{self, Placement};
use crate::presets::{Camera, Mode, Region, Weather};
use crate::render::Renderer;
use crate::simulation::Ride;
use crate::transport;
use crate::world::{World, CACHE_LIMIT};

#[test]
fn station_cycle_has_smooth_motion_and_dwell() {
    for number in 1..160 {
        let stop = transport::station(1984, Region::Komorebi, number);
        let previous = transport::station(1984, Region::Komorebi, number - 1);
        assert!((480.0..=900.0).contains(&(stop.arrival - previous.arrival)));
        assert!((15.0..=40.0).contains(&stop.dwell));
        let before = transport::journey(1984, Region::Komorebi, stop.arrival - 0.01);
        let arrival = transport::journey(1984, Region::Komorebi, stop.arrival);
        let at_departure = transport::journey(1984, Region::Komorebi, stop.arrival + stop.dwell);
        let moving = transport::journey(1984, Region::Komorebi, stop.arrival + stop.dwell + 1.0);
        assert!((before.x - stop.x).abs() < 0.001);
        assert!(before.speed < 0.02);
        assert_eq!(arrival.x, stop.x);
        assert_eq!(arrival.speed, 0.0);
        assert!((at_departure.x - stop.x).abs() < 1e-8);
        assert!(moving.x > at_departure.x);
    }
}

#[test]
fn cyberpunk_route_has_a_named_market_stop_and_replayable_city() {
    let depot = transport::station(1984, Region::Cyberpunk, 0);
    let market = transport::station(1984, Region::Cyberpunk, 1);
    assert_eq!(depot.name, "Depot Exchange");
    assert_eq!(market.name, "Market Station");
    assert!(market.x > depot.x);
    let first = transport::journey(1984, Region::Cyberpunk, market.arrival);
    let replay = transport::journey(1984, Region::Cyberpunk, market.arrival);
    assert_eq!(first.current.name, "Market Station");
    assert_eq!(first.current.x, replay.current.x);
    assert_eq!(first.speed, replay.speed);
}

#[test]
fn cyberpunk_generation_contains_only_buildings_and_crowds() {
    let mut world = World::new(1984, Region::Cyberpunk);
    world.load_local(0.0);
    let features: Vec<_> = world.features().map(|feature| feature.kind).collect();
    assert!(features.iter().any(|kind| *kind == crate::world::FeatureKind::Tower));
    assert!(features.iter().any(|kind| *kind == crate::world::FeatureKind::Person));
    assert!(features.iter().all(|kind| matches!(
        kind,
        crate::world::FeatureKind::Tower | crate::world::FeatureKind::House | crate::world::FeatureKind::Person
    )));
    let crowd = features
        .iter()
        .filter(|kind| **kind == crate::world::FeatureKind::Person)
        .count();
    assert!(crowd * 4 > features.len(), "the city lots should include dense pedestrian crowds");
    assert!(world.vegetation_patches(0.0, &[], &[]).is_empty());
}

#[test]
fn earlier_generation_histories_migrate_on_load_and_save() {
    let path = std::env::temp_dir().join(format!(
        "windowseat-generation-migration-{}.json",
        std::process::id()
    ));
    for generation in 1..crate::world::GENERATION {
        let mut value = serde_json::to_value(crate::persistence::State::default()).unwrap();
        value["generation"] = serde_json::json!(generation);
        value["ride"] = serde_json::to_value(Ride::default()).unwrap();
        value["bookmarks"] = serde_json::json!([Ride::default()]);
        std::fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();

        let state = crate::persistence::State::load(&path).unwrap();
        assert_eq!(state.ride.unwrap().seed, Ride::default().seed);
        assert_eq!(state.bookmarks.len(), 1);
        crate::persistence::State::record(&path, &Ride::default(), false).unwrap();
        let saved: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        assert_eq!(
            saved["generation"],
            serde_json::json!(crate::world::GENERATION)
        );
        assert_eq!(saved["bookmarks"].as_array().unwrap().len(), 1);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn future_generation_history_is_rejected_without_rewriting_it() {
    let path = std::env::temp_dir().join(format!(
        "windowseat-future-generation-{}.json",
        std::process::id()
    ));
    let mut value = serde_json::to_value(crate::persistence::State::default()).unwrap();
    value["generation"] = serde_json::json!(crate::world::GENERATION + 1);
    let original = serde_json::to_vec(&value).unwrap();
    std::fs::write(&path, &original).unwrap();

    let error = crate::persistence::State::load(&path).err().unwrap();
    assert!(error.to_string().contains("world generation"));
    assert_eq!(std::fs::read(&path).unwrap(), original);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn geography_survives_chunk_boundaries_and_eviction() {
    let mut world = World::new(1984, Region::Komorebi);
    world.load(767.99);
    let home: Vec<_> = world
        .features()
        .filter(|f| f.x >= 0.0 && f.x < 768.0)
        .copied()
        .collect();
    world.load(768.01);
    let crossed: Vec<_> = world
        .features()
        .filter(|f| f.x >= 0.0 && f.x < 768.0)
        .copied()
        .collect();
    assert_eq!(home, crossed);
    for chunk in [400.0, -71.0, 3000.0, 0.0] {
        world.load(chunk * 768.0);
        assert_eq!(world.count(), CACHE_LIMIT);
    }
    let reloaded: Vec<_> = world
        .features()
        .filter(|f| f.x >= 0.0 && f.x < 768.0)
        .copied()
        .collect();
    assert_eq!(home, reloaded);
}

#[test]
fn carriage_window_and_foreground_are_balanced() {
    use crate::pixels::{rgb, Canvas, WIDTH};

    let ride = Ride::default();
    let light = atmosphere::light(&ride, crate::weather::conditions(&ride));
    let scenery = rgb(0x20d3c4);
    let mut frame = Canvas::new();
    for seconds in [0.0, 1.25, 3.75] {
        frame.pixels.fill(scenery);
        crate::views::carriage(&mut frame, light, seconds);
        let pixel = |x, y| frame.pixels[(y * WIDTH + x) as usize];

        assert_eq!(pixel(86, 80), scenery);
        assert_eq!(pixel(WIDTH - 87, 80), scenery);
        assert_ne!(pixel(85, 80), scenery);
        assert_ne!(pixel(WIDTH - 86, 80), scenery);
        for y in 28..116 {
            for x in 50..83 {
                assert_eq!(pixel(x, y), pixel(WIDTH - 1 - x, y), "curtain {x},{y}");
            }
        }
        for x in 0..76 {
            assert_eq!(pixel(x, 146), pixel(WIDTH - 1 - x, 146), "seat {x}");
        }
        assert_ne!(pixel(17, 146), pixel(18, 146));
        assert_ne!(pixel(71, 146), pixel(72, 146));
    }
}

#[test]
fn rendering_is_independent_of_prior_frames_and_cache() {
    let mut ride = Ride {
        elapsed: 472.25,
        ..Ride::default()
    };
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    let mut renderer = Renderer::new(&ride, true);
    renderer.frame(&ride, 320, 180, &mut expected);
    for t in (0..90).rev() {
        ride.elapsed = t as f64 * 8.3;
        renderer.frame(&ride, 320, 180, &mut actual);
    }
    ride.elapsed = 472.25;
    renderer.frame(&ride, 320, 180, &mut actual);
    assert_eq!(actual, expected);
    Renderer::new(&ride, false).frame(&ride, 320, 180, &mut actual);
    assert_eq!(actual, expected);
}

#[test]
fn cameras_and_transfers_keep_the_world_location() {
    let mut ride = Ride {
        elapsed: 237.125,
        ..Ride::default()
    };
    let start = ride.pose().point.x;
    let mut world = World::new(ride.seed, ride.region);
    world.load(start);
    let initial: Vec<_> = world.features().copied().collect();
    for camera in [
        Camera::Landscape,
        Camera::Carriage,
        Camera::Driver,
        Camera::Exterior,
        Camera::Director,
    ] {
        ride.camera = camera;
        assert_eq!(ride.pose().point.x, start);
    }
    for mode in [Mode::Walk, Mode::Drive, Mode::Sail, Mode::Train] {
        ride.change_mode(mode);
        assert!((ride.pose().point.x - start).abs() < 1e-7);
        world.load(ride.pose().point.x);
        assert!(world.features().copied().eq(initial.iter().copied()));
    }
    let walk_clock = ride.clock();
    ride.change_mode(Mode::Walk);
    ride.elapsed += 7.0;
    let at = ride.pose().point.x;
    let clock = ride.clock();
    ride.change_mode(Mode::Train);
    assert!((ride.pose().point.x - at).abs() < 1e-7);
    assert!((ride.clock() - clock).abs() < 1e-4);
    assert_ne!(walk_clock, clock);
}

#[test]
fn clock_wraps_and_weather_evolves() {
    let mut ride = Ride::default();
    let start = ride.clock();
    ride.elapsed += 60.0;
    assert_eq!(ride.clock(), start + 24.0);
    ride.elapsed += 3540.0;
    assert_eq!(ride.clock(), start);
    let weather = (0..150)
        .map(|time| {
            ride.elapsed = f64::from(time) * 60.0;
            crate::weather::conditions(&ride).name
        })
        .collect::<Vec<_>>();
    assert_eq!(weather[0], Weather::PartlyCloudy);
    assert!(weather.iter().any(|w| *w != weather[0]));
    ride.weather = Weather::Snow;
    assert!(crate::weather::conditions(&ride).snow > 0.75);
}

#[test]
fn terminal_native_fit_and_nearest_scaling() {
    let p = Placement::fit((960, 540), (80, 25), (640, 400));
    assert_eq!(p.native, Some((640, 360)));
    assert_eq!(p.offset, (0, 4));
    let p = Placement::fit((960, 540), (80, 25), (0, 0));
    assert!(p.native.is_none());
    let mut scaled = Vec::new();
    output::resize_nearest(&[0, 0, 0, 255, 255, 255], (2, 1), &mut scaled, (4, 2));
    assert_eq!(
        &scaled[..12],
        &[0, 0, 0, 0, 0, 0, 255, 255, 255, 255, 255, 255]
    );
    assert_eq!(&scaled[..12], &scaled[12..]);
}

#[test]
fn director_covers_bridge_and_station() {
    let ride = Ride {
        camera: Camera::Director,
        ..Ride::default()
    };
    let world = World::new(ride.seed, ride.region);
    let at = |elapsed| {
        crate::director::shot(
            &Ride {
                elapsed,
                ..ride.clone()
            },
            &world,
        )
    };
    assert_eq!(at(414.0), Camera::Exterior);
    assert_eq!(at(530.0), Camera::Driver);
}

#[test]
fn steering_keeps_its_anchor_and_turns_smoothly() {
    use crate::geography::Point;
    use crate::navigation::{Course, Navigation};

    let mut ride = Ride {
        mode: Mode::Drive,
        elapsed: 80.0,
        ..Ride::default()
    };
    ride.navigation = Some(Navigation {
        at: 80.0,
        point: Point { x: 3470.0, z: 58.0 },
        course: Some(Course {
            heading: 0.0,
            start_heading: 0.0,
            throttle: 0.70,
            ease_in: false,
        }),
    });
    let start = ride.pose().point;
    ride.steer(24.0, -0.2);
    assert_eq!(ride.pose().point, start);
    assert_eq!(ride.pose().heading, 0.0);
    ride.elapsed += 0.18;
    assert!((ride.pose().heading - 12.0).abs() < 1e-8);
    assert!(ride.pose().point.z > start.z);
    assert!((ride.pose().speed - 7.5).abs() < 1e-8);
    ride.elapsed = 83.5;
    let end = ride.pose().point;
    for frame in 0..210 {
        ride.elapsed = 80.0 + f64::from(frame) / 60.0;
        ride.pose();
    }
    ride.elapsed = 83.5;
    assert_eq!(ride.pose().point, end);
    ride.follow();
    assert_eq!(ride.pose().point, end);
    assert!(ride.navigation.unwrap().course.is_none());
}

#[test]
fn modes_respect_water_and_share_landmark_coordinates() {
    use crate::geography::Point;
    use crate::navigation::{Course, Navigation};

    let mut ride = Ride {
        mode: Mode::Walk,
        ..Ride::default()
    };
    let mut world = World::new(ride.seed, ride.region);
    let x = 3730.0;
    let map = world.geography();
    let shore = map.section(x).shore;
    ride.navigation = Some(Navigation {
        at: 0.0,
        point: Point { x, z: shore - 1.0 },
        course: Some(Course {
            heading: 90.0,
            start_heading: 90.0,
            throttle: 1.0,
            ease_in: false,
        }),
    });
    ride.elapsed = 30.0;
    let walker = ride.pose().point;
    assert!(walker.z < shore);
    assert!(ride.pose().speed.abs() < 1e-7);
    world.load(walker.x);
    let before: Vec<_> = world
        .features()
        .map(|f| map.feature(f, ride.elapsed))
        .collect();
    ride.change_mode(Mode::Drive);
    assert_eq!(ride.pose().point, walker);
    ride.change_mode(Mode::Sail);
    let boat = ride.pose().point;
    assert!((boat.x - x).abs() < 1e-8 && boat.z > shore);
    ride.elapsed += 360.0;
    assert!(ride.pose().point.z < map.section(x).opposite);
    ride.change_mode(Mode::Walk);
    assert!((ride.pose().point.x - x).abs() < 1e-8 && ride.pose().point.z < shore);
    world.load(ride.pose().point.x);
    assert!(world.features().map(|f| map.feature(f, 30.0)).eq(before));
}

#[test]
fn older_rides_without_navigation_still_load() {
    let ride = Ride {
        mode: Mode::Walk,
        elapsed: 200.0,
        ..Ride::default()
    };
    let bytes = serde_json::to_string(&ride).unwrap();
    assert!(!bytes.contains("navigation"));
    let restored: Ride = serde_json::from_str(&bytes).unwrap();
    assert_eq!(restored.pose().point, ride.pose().point);
}

#[test]
fn collision_sweeps_the_full_interval() {
    use crate::collision::sweep;
    use crate::geography::Point;
    let face = Point { x: 2.0, z: 1.0 };
    assert_eq!(
        sweep(Point { x: -8.0, z: 0.0 }, Point { x: 8.0, z: 0.0 }, face),
        Some(0.375),
    );
    assert_eq!(
        sweep(Point { x: -8.0, z: 1.4 }, Point { x: 8.0, z: 1.4 }, face),
        None,
    );
    assert_eq!(
        sweep(Point { x: -8.0, z: -6.0 }, Point { x: 8.0, z: 6.0 }, face),
        Some(5.0 / 12.0),
    );
    assert_eq!(
        sweep(Point { x: -1.0, z: 0.0 }, Point { x: -8.0, z: 0.0 }, face),
        None,
    );
}

#[test]
fn manual_contacts_are_stable_across_frame_rates_and_save_restore() {
    use crate::collision::{actor_position, Obstacle, Traffic};
    use crate::geography::Point;
    use crate::navigation::{Course, Navigation};
    use crate::world::FeatureKind;

    let template = Ride::default();
    let mut generated = World::new(template.seed, template.region);
    let mut candidates = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for x in (0..=12_288).step_by(crate::world::CHUNK as usize) {
        generated.load(x as f64);
        for feature in generated.features() {
            if seen.insert(feature.key) {
                candidates.push(*feature);
            }
        }
    }

    for (kind, expected) in [
        (FeatureKind::House, Obstacle::Building),
        (FeatureKind::Car, Obstacle::Car),
    ] {
        let mut scenario = None;
        for feature in candidates.iter().filter(|feature| feature.kind == kind) {
            let map = generated.geography();
            for approach in [1.0, 1.5, 2.0] {
                let target = actor_position(map, feature, approach, &[]);
                let start_x = target.x - 15.0 * approach - 10.0;
                let player_x = target.x - 10.0;
                let point = Point {
                    x: start_x,
                    z: target.z - (map.section(player_x).shore - map.section(start_x).shore),
                };
                let seconds = (approach + 3.0).ceil();
                for lateral in [-5.0, -3.0, -1.0, 0.0, 1.0, 3.0, 5.0] {
                    let point = Point {
                        z: point.z + lateral,
                        ..point
                    };
                    let seed = Ride {
                        elapsed: seconds,
                        mode: Mode::Drive,
                        navigation: Some(Navigation {
                            at: 0.0,
                            point,
                            course: Some(Course {
                                heading: 0.0,
                                start_heading: 0.0,
                                throttle: 1.0,
                                ease_in: false,
                            }),
                        }),
                        ..template.clone()
                    };
                    let mut direct = seed.clone();
                    Traffic::new(seed.seed, seed.region).update(&mut direct);
                    if direct
                        .obstruction()
                        .is_some_and(|contact| contact.obstacle == expected)
                    {
                        scenario = Some((seed, point, seconds as u32));
                        break;
                    }
                }
                if scenario.is_some() {
                    break;
                }
            }
            if scenario.is_some() {
                break;
            }
        }
        let (seed, point, seconds) = scenario
            .unwrap_or_else(|| panic!("generated {kind:?} contact scenario"));
        let mut direct = seed.clone();
        let mut traffic = Traffic::new(seed.seed, seed.region);
        traffic.update(&mut direct);
        let contact = direct.obstruction().expect("seeded obstruction");
        assert_eq!(contact.obstacle, expected);
        assert!(contact.point.x > point.x);
        assert_eq!(direct.pose().speed, 0.0);
        for fps in [15, 30, 60] {
            let mut live = seed.clone();
            let mut traffic = Traffic::new(seed.seed, seed.region);
            for frame in 0..=fps * seconds {
                live.elapsed = f64::from(frame) / f64::from(fps);
                traffic.update(&mut live);
            }
            assert_eq!(live.obstruction(), Some(contact));
            assert_eq!(live.pose().point, direct.pose().point);
        }

        let saved = serde_json::to_string(&direct).unwrap();
        let mut restored: Ride = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored.pose().point, direct.pose().point);
        assert_eq!(restored.obstruction(), Some(contact));
        restored.elapsed = contact.at - 0.1;
        assert!(restored.obstruction().is_none());
        assert!(restored.pose().point.x < contact.point.x);
        restored.elapsed = f64::from(seconds);
        restored.turn_around();
        assert!(restored.obstruction().is_none());
        restored.elapsed += 0.25;
        assert!(restored.pose().point.x < contact.point.x);
    }
}

#[test]
fn banks_and_track_grades_are_continuous_across_world_chunks() {
    use crate::geography::{Geography, Point};
    for world in [
        Region::Komorebi,
        Region::Alpine,
        Region::Nordlys,
    ] {
        let map = Geography::new(1984, world);
        for x in [-768.0, 0.0, 768.0, 1536.0, 3830.0] {
            let section = map.section(x);
            let grade = map.elevation(Point { x, z: 0.0 });
            assert!(grade > 0.0);
            assert!((map.elevation(Point { x: x + 1.0, z: 0.0 }) - grade).abs() < 0.08);
            assert_eq!(
                map.elevation(Point {
                    x,
                    z: (section.shore + section.opposite) * 0.5
                }),
                0.0
            );
            for z in [
                section.shore - 0.0001,
                section.shore + 0.0001,
                section.opposite + 0.0001,
            ] {
                assert!(map.elevation(Point { x, z }).abs() < 1e-4);
            }
            for z in [
                0.0,
                section.road,
                section.inland - 80.0,
                section.opposite + 210.0,
            ] {
                let left = map.elevation(Point { x: x - 0.000001, z });
                let right = map.elevation(Point { x: x + 0.000001, z });
                assert!((left - right).abs() < 0.00001);
            }
            if world == Region::Alpine {
                assert!(
                    map.elevation(Point {
                        x,
                        z: section.inland - 180.0
                    }) > grade + 10.0
                );
            }
        }
    }
}

#[test]
fn terrain_depth_clips_only_the_hidden_parts_of_sprites() {
    use crate::pixels::{rgb, Canvas, WIDTH};
    let mut scene = Canvas::new();
    let bank = rgb(0x68745f);
    let wood = rgb(0xa19783);
    scene.begin_terrain();
    scene.terrain_column(10, 8, 17, 16.0, Some(bank));
    scene.sprite_depth(Some(50.0));
    scene.rect(9, 4, 3, 11, wood);
    assert_eq!(scene.pixels[(7 * WIDTH + 10) as usize], wood);
    assert_eq!(scene.pixels[(8 * WIDTH + 10) as usize], bank);
    assert_eq!(scene.pixels[(8 * WIDTH + 11) as usize], wood);
    scene.sprite_depth(Some(9.0));
    scene.dot(10, 8, wood);
    assert_eq!(scene.pixels[(8 * WIDTH + 10) as usize], wood);
    scene.sprite_depth(None);
    scene.blend(10, 9, wood, 1.0);
    assert_eq!(scene.pixels[(9 * WIDTH + 10) as usize], wood);
}

#[test]
fn a_saved_hillside_view_renders_identically_after_other_positions() {
    use crate::geography::Point;
    use crate::navigation::{Course, Navigation};
    let mut ride = Ride {
        region: Region::Alpine,
        mode: Mode::Walk,
        navigation: Some(Navigation {
            at: 0.0,
            point: Point {
                x: 3820.0,
                z: -92.0,
            },
            course: Some(Course {
                heading: 315.0,
                start_heading: 315.0,
                throttle: 0.35,
                ease_in: false,
            }),
        }),
        elapsed: 23.0,
        ..Ride::default()
    };
    let saved = serde_json::to_string(&ride).unwrap();
    let original = ride.pose().point;
    let mut renderer = Renderer::new(&ride, true);
    let mut expected = Vec::new();
    renderer.frame(&ride, 320, 180, &mut expected);
    ride.elapsed = 3642.0;
    let mut actual = Vec::new();
    renderer.frame(&ride, 320, 180, &mut actual);
    let restored: Ride = serde_json::from_str(&saved).unwrap();
    assert_eq!(restored.pose().point, original);
    renderer.frame(&restored, 320, 180, &mut actual);
    assert_eq!(expected, actual);
}

#[test]
fn a_yielding_car_pulls_over_and_the_drive_restarts_smoothly() {
    use crate::collision::{actor_position, Obstacle};
    use crate::geography::Point;
    use crate::navigation::{Course, Navigation};
    use crate::simulation::Engine;
    let seed = Ride {
        mode: Mode::Drive,
        navigation: Some(Navigation {
            at: 0.0,
            point: Point { x: 3356.2889862060547, z: 72.2390194212119 },
            course: Some(Course {
                heading: 0.0,
                start_heading: 0.0,
                throttle: 1.0,
                ease_in: false,
            }),
        }),
        ..Ride::default()
    };
    let mut waiting = seed.clone();
    Engine::new(&waiting).advance(&mut waiting, 4.0);
    let contact = waiting.obstruction().expect("car ahead");
    assert_eq!(contact.obstacle, Obstacle::Car);
    let response = waiting.yielding[0];
    let ready = response.ready_at();
    let mut world = World::new(seed.seed, seed.region);
    world.load(contact.point.x);
    let car = world.features().find(|f| f.key == response.actor).unwrap();
    let map = world.geography();
    let before = actor_position(map, car, ready, &[]);
    let after = actor_position(map, car, ready, &waiting.yielding);
    assert!((after.z - before.z).abs() > 4.2);

    let saved = serde_json::to_string(&waiting).unwrap();
    let mut restored: Ride = serde_json::from_str(&saved).unwrap();
    let mut engine = Engine::new(&restored);
    engine.advance(&mut restored, ready);
    assert!(restored.obstruction().is_none());
    assert_eq!(restored.pose().speed, 0.0);
    assert!((restored.pose().point.x - contact.point.x).abs() < 1e-10);
    engine.advance(&mut restored, ready + 0.5);
    assert!(restored.pose().point.x > contact.point.x);
    assert!((3.0..4.0).contains(&restored.pose().speed));
    engine.advance(&mut restored, 9.0);
    let final_position = restored.pose().point;

    for fps in [15, 30, 60] {
        let mut live = seed.clone();
        let mut engine = Engine::new(&live);
        for frame in 0..=fps * 9 {
            engine.advance(&mut live, f64::from(frame) / f64::from(fps));
        }
        assert_eq!(live.pose().point, final_position);
        assert!(live.obstruction().is_none());
        assert_eq!(live.yielding, restored.yielding);
    }
}

#[test]
fn half_hour_director_gives_established_shots_time_to_breathe() {
    let ride = Ride {
        camera: Camera::Director,
        ..Ride::default()
    };
    let world = World::new(ride.seed, ride.region);
    let mut ride = ride;
    let mut previous = crate::director::shot(&ride, &world);
    assert_eq!(previous, Camera::Window);
    let mut start = 0.0;
    let mut cuts = 0;
    for step in 1..=1800 {
        ride.elapsed = f64::from(step);
        let camera = crate::director::shot(&ride, &world);
        if camera != previous {
            assert!(
                ride.elapsed - start >= 45.0,
                "{previous} held only {}s at elapsed {}",
                ride.elapsed - start,
                ride.elapsed
            );
            cuts += 1;
            start = ride.elapsed;
            previous = camera;
        }
    }
    assert!(cuts > 10);
}

#[test]
fn analytic_leg_time_matches_the_train_pose_through_ramps() {
    for number in 0..11 {
        let a = transport::station(1984, Region::Komorebi, number);
        let b = transport::station(1984, Region::Komorebi, number + 1);
        for fraction in [0.002, 0.011, 0.34, 0.85, 0.991, 0.998] {
            let x = a.x + (b.x - a.x) * fraction;
            let at = transport::leg_time_at(&a, &b, x);
            assert!((transport::journey(1984, Region::Komorebi, at).x - x).abs() < 1e-8);
        }
    }
}

mod generation;
mod rendering;

pub(crate) const REGIONS: [Region; 4] = [
    Region::Komorebi,
    Region::Alpine,
    Region::Nordlys,
    Region::Cyberpunk,
];

/// Keep setup, warmup and reporting outside the measured batches.
fn measure(label: &str, batch: usize, mut operation: impl FnMut(usize)) {
    use std::time::Instant;

    let mut samples = [0.0; 31];
    for i in 0..batch {
        operation(i);
    }
    for (index, sample) in samples.iter_mut().enumerate() {
        let start = Instant::now();
        for i in 0..batch {
            operation((index + 1) * batch + i);
        }
        *sample = start.elapsed().as_secs_f64() * 1e6 / batch as f64;
    }
    samples.sort_unstable_by(f64::total_cmp);
    println!("{label:36} median {:9.2} us/op   p95 {:9.2} us/op", samples[15], samples[29]);
}

mod continuity;
mod terrain_sweep;
