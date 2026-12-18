use windowseat::{
    diagnostic::DiagnosticRenderer,
    experience::{Action, Experience, Input},
    presets::{Camera, Landscape, Mode, Region, Weather},
    render::Renderer,
    scene::{Object, Scene},
    simulation::Ride,
    world::{World, CACHE_LIMIT},
};

fn shore(mode: Mode) -> Ride {
    Ride {
        mode,
        landscape: Landscape::Shore,
        camera: mode.default_camera(),
        minutes: 540.,
        weather: Weather::Clear,
        ..Ride::default()
    }
}

#[test]
fn legacy_snapshots_are_independent_of_draw_order_and_eviction() {
    for &region in Region::ALL {
        let ride = Ride {
            region,
            ..Ride::default()
        };
        let mut sampler = Experience::new(ride.clone()).prepare().unwrap();
        let scene = sampler.sample(410.741).unwrap();
        let mut art = Renderer::new(&ride, true);
        let mut map = DiagnosticRenderer::default();
        let mut expected = Vec::new();
        let mut actual = Vec::new();
        let mut reference = ride.clone();
        reference.elapsed = scene.seconds;
        art.frame(&reference, 320, 180, &mut expected);
        map.draw(&scene, 320, 180, &mut actual).unwrap();
        let original_map = actual.clone();
        sampler.sample(1800.).unwrap();
        assert!(sampler.cached_chunks() <= CACHE_LIMIT);
        art.draw(&scene, Camera::Window, 320, 180, &mut actual)
            .unwrap();
        assert_eq!(expected, actual);
        map.draw(&sampler.sample(410.741).unwrap(), 320, 180, &mut actual)
            .unwrap();
        assert_eq!(original_map, actual);
    }
}

#[test]
fn lookout_pins_ground_and_advances_world_motion() {
    let ride = shore(Mode::Lookout);
    let mut sampler = Experience::new(ride.clone()).prepare().unwrap();
    let a = sampler.sample(0.).unwrap();
    let b = sampler.sample(30.).unwrap();
    assert_eq!(a.pose.point, b.pose.point);
    assert_eq!(a.pose.speed, 0.);
    assert_ne!(ride.clock(), sampler.state_at(30.).unwrap().clock());
    assert!(a.stations.is_empty() && a.catenary_poles.is_empty() && a.passing_train.is_none());
    assert!(a.district.stops.is_empty() && a.district.lamps.is_empty());
    assert!(a.district.station_distance(0.).is_infinite());
    assert!(a.objects.iter().all(|p| !matches!(
        p.object,
        Object::Station(_) | Object::Shelter(_) | Object::BridgePost { .. }
    )));
    let ferry = |scene: &Scene| {
        scene
            .objects
            .iter()
            .find(|p| matches!(p.object, Object::Ferry(_, 1984)))
            .unwrap()
            .point
    };
    assert_ne!(ferry(&a), ferry(&b));
    let mut cycle = Experience::new(shore(Mode::Cycle)).prepare().unwrap();
    assert_eq!(ferry(&b), ferry(&cycle.sample(30.).unwrap()));
    let reeds = |scene: &Scene| {
        scene
            .objects
            .iter()
            .find_map(|p| match p.object {
                Object::Verge(id, plant) if plant.reeds => Some((id, p.point, plant.bend)),
                _ => None,
            })
            .unwrap()
    };
    assert_eq!(reeds(&a).1, reeds(&b).1);
    assert_ne!(reeds(&a).2, reeds(&b).2);
    let mut renderer = Renderer::new(&ride, true);
    let draw = |renderer: &mut Renderer, scene: &Scene| {
        let mut rgb = vec![];
        renderer
            .draw(scene, Camera::Landscape, 320, 180, &mut rgb)
            .unwrap();
        rgb
    };
    let frame = draw(&mut renderer, &b);
    assert_ne!(frame, draw(&mut renderer, &a));
    assert_eq!(frame, draw(&mut renderer, &sampler.sample(30.).unwrap()));
    let mut legacy = ride;
    legacy.still = true;
    legacy.elapsed = 30.;
    assert_eq!(legacy.clock(), 540.);
}

#[test]
fn cycling_brakes_and_resumes_from_a_replayed_course() {
    let mut recording = Experience::new(shore(Mode::Cycle));
    recording.inputs = vec![
        Input {
            at: 1.,
            action: Action::Steer {
                degrees: 0.,
                throttle: -1.,
            },
        },
        Input {
            at: 4.,
            action: Action::Follow,
        },
        Input {
            at: 5.,
            action: Action::Transfer(Mode::Walk),
        },
        Input {
            at: 5.,
            action: Action::Transfer(Mode::Lookout),
        },
    ];
    let bytes = serde_json::to_vec(&recording).unwrap();
    let mut sampler = recording.prepare().unwrap();
    assert_eq!(sampler.state_at(5.).unwrap().mode, Mode::Lookout);
    let stopped = sampler.state_at(3.).unwrap().pose();
    assert_eq!(stopped.speed, 0.);
    assert_eq!(stopped.point, sampler.state_at(3.9).unwrap().pose().point);
    let halfway = sampler.state_at(2.).unwrap();
    assert_eq!(halfway.pose().speed, 3.);
    let resumed: Ride = serde_json::from_slice(&serde_json::to_vec(&halfway).unwrap()).unwrap();
    assert_eq!(resumed.pose().point, halfway.pose().point);
    let mut second = serde_json::from_slice::<Experience>(&bytes)
        .unwrap()
        .prepare()
        .unwrap();
    for tick in 0..=330 {
        let at = tick as f64 / 60.;
        let pose = second.state_at(at).unwrap().pose();
        if tick % 2 == 0 {
            assert_eq!(
                sampler
                    .state_at((tick / 2) as f64 / 30.)
                    .unwrap()
                    .pose()
                    .point,
                pose.point
            );
        }
    }
}

#[test]
fn invalid_requests_leave_the_previous_frame_and_route_intact() {
    let mut ride = shore(Mode::Cycle);
    ride.change_mode(Mode::Train);
    assert_eq!(ride.mode, Mode::Cycle);
    let mut recording = Experience::new(ride.clone());
    recording.inputs.push(Input {
        at: 0.,
        action: Action::Transfer(Mode::Train),
    });
    assert!(recording.clone().prepare().is_err());
    recording.inputs.clear();
    recording.schema += 1;
    assert!(recording.prepare().is_err());
    let mut sampler = Experience::new(ride.clone()).prepare().unwrap();
    assert!(sampler.sample(f64::NAN).is_err());
    let mut art = Renderer::new(&ride, false);
    let scene = sampler.sample(0.).unwrap();
    let mut rgb = vec![5];
    assert!(art
        .draw(&scene, Camera::Carriage, 320, 180, &mut rgb)
        .is_err());
    assert!(art
        .draw(&scene, Camera::Driver, u32::MAX, 0, &mut rgb)
        .is_err());
    assert_eq!(rgb, [5]);
    let mut world = World::new(ride.seed, ride.region);
    assert!(Scene::sample(&mut world, &ride).stations.is_empty());
    assert!(!Scene::sample(&mut world, &Ride::default())
        .stations
        .is_empty());
}

#[test]
fn pin_a_train_position_and_keep_weather_and_actors() {
    let ride = Ride::default();
    let scene = Experience::new(ride.clone())
        .prepare()
        .unwrap()
        .sample(410.741)
        .unwrap();
    let observer = scene.observer();
    let mut fixed = Experience::lookout(ride, observer.pose.point, 90.)
        .prepare()
        .unwrap();
    let same = fixed.sample(410.741).unwrap();
    assert_eq!(same.pose.point, scene.pose.point);
    assert_eq!(same.weather, scene.weather);
    assert_eq!(same.objects.len(), scene.objects.len());
    assert_eq!(same.observer().ground_meters, observer.ground_meters);
    let later = fixed.sample(3600.).unwrap();
    assert_eq!(later.pose.point, scene.pose.point);
    assert!(same.light != later.light);
}

#[test]
fn shore_chunk_edges_and_reboarding_are_repeatable() {
    let mut ride = shore(Mode::Cycle);
    let mut sampler = Experience::new(ride.clone()).prepare().unwrap();
    let before = sampler.sample(127.99).unwrap();
    let after = sampler.sample(128.01).unwrap();
    assert!(before.pose.point.x < 768. && after.pose.point.x > 768.);
    let nearby = |scene: &Scene| {
        let mut keys = std::collections::BTreeMap::new();
        for p in &scene.objects {
            if (p.point.x - 768.).abs() < 150. {
                if let Object::Verge(id, _) = p.object {
                    assert!(keys.insert(id, p.point).is_none());
                }
            }
        }
        assert!(!keys.is_empty());
        keys
    };
    assert_eq!(nearby(&before), nearby(&after));
    sampler.sample(7200.).unwrap();
    assert_eq!(nearby(&before), nearby(&sampler.sample(127.99).unwrap()));
    ride.landscape = Landscape::Corridor;
    let mut record = Experience::new(ride);
    record.inputs.push(Input {
        at: 20.,
        action: Action::Transfer(Mode::Train),
    });
    let mut sampler = record.prepare().unwrap();
    let train = sampler.state_at(20.).unwrap();
    assert_eq!(train.mode, Mode::Train);
    assert!((train.pose().point.x - sampler.state_at(19.999).unwrap().pose().point.x).abs() < 0.01);
}

#[test]
fn cycling_contact_survives_seek_and_braking() {
    use windowseat::{geography::Point, navigation::Navigation, world::FeatureKind};
    let mut ride = shore(Mode::Cycle);
    let mut world = World::for_ride(&ride);
    world.load(0.);
    let map = world.geography();
    let tree = world
        .features()
        .find(|f| {
            f.kind == FeatureKind::Tree
                && world.feature_accepted(f.key)
                && map.feature(f, 0.).z < map.section(f.x).shore
        })
        .unwrap();
    let tree = map.feature(tree, 0.);
    let x = tree.x - 6.;
    let start = Point {
        x,
        z: tree.z + map.section(x).shore - map.section(tree.x).shore,
    };
    ride.navigation = Some(Navigation {
        at: 0.,
        point: start,
        course: None,
    });
    ride.steer(-ride.pose().heading, 0.);
    let mut recording = Experience::new(ride);
    recording.inputs.push(Input {
        at: 0.,
        action: Action::Steer {
            degrees: 0.,
            throttle: -1.,
        },
    });
    let mut sampler = recording.prepare().unwrap();
    let hit = sampler.state_at(3.).unwrap();
    assert!(hit.obstruction().is_some());
    assert_eq!(hit.pose().speed, 0.);
    assert!(hit.pose().point.x < tree.x);
    assert_eq!(sampler.state_at(0.).unwrap().pose().point, start);
    assert_eq!(sampler.state_at(3.).unwrap().pose().point, hit.pose().point);
}

#[test]
fn wasm_recordings_are_independent_and_reject_invalid_updates() {
    use windowseat::*;
    let ride = Ride {
        seed: u64::MAX,
        minutes: 1050.,
        weather: Weather::Auto,
        ..shore(Mode::Lookout)
    };
    let bytes = serde_json::to_vec(&Experience::new(ride.clone())).unwrap();
    let mut expected = Vec::new();
    Renderer::default().frame(&ride, 480, 270, &mut expected);
    unsafe {
        let a = windowseat_new();
        let b = windowseat_new();
        assert_eq!(windowseat_preset_v1(a, u64::MAX, 0, 1, 5), 1);
        assert!(windowseat_frame_v1(b, 0., 4).is_null());
        let addr = windowseat_buffer_v1(b, bytes.len());
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), addr, bytes.len());
        assert_eq!(windowseat_load_v1(b), 0.);
        assert_eq!(windowseat_preset_v1(a, 0, 0, 1, 0), 0);
        *windowseat_buffer_v1(b, 1) = b'?';
        assert_eq!(windowseat_load_v1(b), -1.);
        for engine in [a, b] {
            let frame = windowseat_frame_v1(engine, 0., u32::MAX);
            assert!(!frame.is_null());
            assert!(std::slice::from_raw_parts(frame, expected.len()) == expected);
            assert!(windowseat_frame_v1(engine, 0., 97).is_null());
            windowseat_free(engine);
        }
    }
}
