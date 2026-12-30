use super::{atmosphere, Camera, Mode, Region, Renderer, Ride, Weather, World};
use crate::pixels::{mix, Canvas};
use crate::{projection::View, render::LiveView, scene::Scene, sky};
use std::time::{Duration, Instant};

#[test]
fn boarding_preserves_world_time_and_replays_the_same_schedule() {
    let mut ride = Ride::default();
    ride.change_mode(Mode::Walk);
    ride.elapsed = 496.25;
    let before = ride.pose().point;
    let light = atmosphere::light(&ride, crate::weather::conditions(&ride));
    ride.change_mode(Mode::Train);
    assert_eq!(ride.elapsed, 496.25);
    assert!((ride.pose().point.x - before.x).abs() < 1e-7);
    assert!(atmosphere::light(&ride, crate::weather::conditions(&ride)) == light);
    assert_ne!(ride.train_offset, 0.0);
    let saved = serde_json::to_string(&ride).unwrap();
    let mut restored: Ride = serde_json::from_str(&saved).unwrap();
    for time in [500.0, 1000.0, 496.25] {
        ride.elapsed = time;
        restored.elapsed = time;
        assert_eq!(ride.pose().point, restored.pose().point);
        assert_eq!(ride.train().eta, restored.train().eta);
    }
}

#[test]
fn seeking_into_director_dissolve_matches_playback_and_both_live_views() {
    let mut ride = Ride {
        camera: Camera::Director,
        ..Ride::default()
    };
    let approach = ride.train().next.arrival - 49.0;
    let sample = |ride: &Ride, renderer: &mut Renderer| {
        let mut pixels = Vec::new();
        renderer.frame(ride, 160, 90, &mut pixels);
        pixels
    };
    let mut renderer = Renderer::new(&ride, true);
    for step in 0..=4 {
        ride.elapsed = approach + f64::from(step) * 0.3;
        let actual = sample(&ride, &mut renderer);
        let fresh = sample(&ride, &mut Renderer::new(&ride, false));
        assert!(actual == fresh);
        let manual = |camera| Ride {
            camera,
            ..ride.clone()
        };
        let from = sample(&manual(Camera::Window), &mut renderer);
        let to = sample(&manual(Camera::Driver), &mut renderer);
        assert!(from != to);
        let weight = crate::world::smooth(f64::from(step) / 4.0) as f32;
        for ((&a, &b), &value) in from.iter().zip(&to).zip(&actual) {
            assert_eq!(mix([a; 3], [b; 3], weight)[0], value, "step {step}");
        }
    }
}

#[test]
fn interrupted_live_changes_restart_from_the_displayed_frame_while_paused() {
    let mut ride = Ride::default();
    let mut live = LiveView::new(&ride, true);
    let mut pixels = Vec::new();
    let start = Instant::now();
    let size = (160, 90);
    live.frame(&ride, start, size, &mut pixels);
    let first = pixels.clone();
    live.change(start, Some(ride.camera));
    ride.camera = Camera::Carriage;
    let middle = start + Duration::from_millis(275);
    live.frame(&ride, middle, size, &mut pixels);
    assert!(pixels != first);
    let shown = pixels.clone();
    live.change(middle, Some(ride.camera));
    ride.camera = Camera::Exterior;
    live.frame(&ride, middle, size, &mut pixels);
    assert!(pixels == shown);
    live.frame(&ride, start + Duration::from_secs(1), size, &mut pixels);
    assert!(!live.changing());
    let mut expected = Vec::new();
    Renderer::new(&ride, true).frame(&ride, size.0, size.1, &mut expected);
    assert!(pixels == expected);
}

#[test]
fn water_and_cloud_cycles_do_not_reset_the_whole_layer() {
    let light = sky::Light::sunset();
    let mut a = Canvas::new();
    let mut b = Canvas::new();
    sky::waves(&mut a, light, 1984, 3599.9999, 0.0);
    sky::waves(&mut b, light, 1984, 3600.0001, 0.0);
    let changed = |a: &Canvas, b: &Canvas| {
        a.pixels
            .iter()
            .zip(&b.pixels)
            .filter(|(x, y)| x != y)
            .count()
    };
    let water_delta = changed(&a, &b);
    assert!(
        water_delta < 100,
        "seed 1984, water at 3600s changed {water_delta} pixels, expected <100. \
         Replay with cargo test water_and_cloud_cycles"
    );
    a.pixels.fill([0; 3]);
    b.pixels.fill([0; 3]);
    let mut clear = light;
    clear.cover = 0.0;
    let wrap = 730.0 / 0.58;
    sky::clouds(&mut a, clear, 1984, wrap - 0.001);
    sky::clouds(&mut b, clear, 1984, wrap + 0.001);
    let cloud_delta = changed(&a, &b);
    assert!(
        cloud_delta < 500,
        "seed 1984, clouds at {wrap}s changed {cloud_delta} pixels, expected <500. \
         Replay with cargo test water_and_cloud_cycles"
    );
}

#[test]
fn storm_tint_changes_gradually() {
    let mut ride = Ride {
        weather: Weather::Storm,
        ..Ride::default()
    };
    let weather = crate::weather::conditions(&ride);
    let dusk = 1136.0 + 94.0 * (0.60 - 0.45) / 0.55;
    ride.minutes = dusk - 0.01;
    let before = atmosphere::light(&ride, weather);
    ride.minutes = dusk + 0.01;
    let after = atmosphere::light(&ride, weather);
    for (a, b) in before.zenith.into_iter().zip(after.zenith) {
        assert!(a.abs_diff(b) <= 2);
    }
}

#[test]
fn station_flag_keeps_its_anchor_and_replays_its_phase() {
    use crate::scene::Object;

    let mut ride = Ride::default();
    ride.elapsed = ride.train().next.arrival;
    let mut world = World::new(ride.seed, ride.region);
    let mut flag = |ride: &Ride| {
        let scene = Scene::sample(&mut world, ride);
        scene
            .objects
            .iter()
            .find_map(|placed| {
                if let Object::Attachment(pose) = placed.object {
                    if (placed.point.x - scene.pose.point.x).abs() < 65.0 {
                        return Some((placed.point, placed.altitude, pose));
                    }
                }
                None
            })
            .expect("station flag during dwell")
    };
    let initial = flag(&ride);
    let saved = serde_json::to_string(&ride).unwrap();
    ride.camera = Camera::Driver;
    assert_eq!(flag(&ride), initial);
    ride.elapsed += 0.25;
    let later = flag(&ride);
    assert_eq!((initial.0, initial.1), (later.0, later.1));
    assert_ne!(initial.2, later.2);
    assert_eq!(flag(&serde_json::from_str(&saved).unwrap()), initial);
}

#[test]
fn bridge_moves_through_the_frame_at_both_abutments() {
    let mut world = World::new(1984, Region::Komorebi);
    let ride = Ride::default();
    let mut scene = Scene::sample(&mut world, &ride);
    let bridge = scene
        .district
        .landmarks
        .into_iter()
        .find(|spot| spot.kind == crate::world::LandmarkKind::Bridge)
        .unwrap();
    for x in [bridge.x - bridge.radius, bridge.x + bridge.radius] {
        let mut span = |position| {
            scene.pose.point.x = position;
            let view = View::new(scene.pose, Mode::Train, Camera::Exterior, &scene.district);
            view.bridge_span(&scene.district).unwrap()
        };
        let a = span(x - 0.01);
        let b = span(x + 0.01);
        assert!(a.start.abs_diff(b.start) <= 1 && a.end.abs_diff(b.end) <= 1);
        assert!(a.start == 240 || a.end == 240);
    }
}

#[test]
fn camera_switches_preserve_moving_objects_and_both_ferries_stay_on_water() {
    use crate::scene::Object;
    use crate::world::FeatureKind;

    let mut ride = Ride::default();
    let mut world = World::new(ride.seed, ride.region);
    let sample = |scene: &Scene| {
        let mut actors = Vec::new();
        let mut ferries = 0;
        for placed in &scene.objects {
            let key = match placed.object {
                Object::Ferry(_, key) => {
                    let banks = scene.district.map.section(placed.point.x);
                    assert!((banks.shore..banks.opposite).contains(&placed.point.z));
                    ferries += 1;
                    key
                }
                Object::Feature(f, _)
                    if matches!(f.kind, FeatureKind::Car | FeatureKind::Person) =>
                {
                    f.key
                }
                _ => continue,
            };
            actors.push((key, placed.point, placed.altitude));
        }
        assert_eq!(ferries, 2);
        assert!(actors.len() > ferries);
        actors
    };
    ride.still = true;
    let opening = sample(&Scene::sample(&mut world, &ride));
    for elapsed in [1.0, 60.0, 270.0, 1800.0] {
        ride.elapsed = elapsed;
        ride.camera = Camera::Window;
        let side = sample(&Scene::sample(&mut world, &ride));
        ride.camera = Camera::Driver;
        let forward = sample(&Scene::sample(&mut world, &ride));
        assert_eq!(side, forward);
        assert_ne!(side, opening);
    }
}

#[test]
fn cycling_after_boarding_returns_to_the_new_world_schedule() {
    let mut ride = Ride::default();
    ride.change_mode(Mode::Walk);
    ride.elapsed = 496.25;
    ride.change_mode(Mode::Train);
    assert_ne!(ride.train_offset, 0.0);
    let seed = ride.seed;
    for id in 1..=Region::ALL.len() {
        ride.cycle_world();
        assert_eq!(ride.region.id() as usize, id % Region::ALL.len());
        assert_eq!((ride.seed, ride.elapsed), (seed, 496.25));
        assert_eq!(ride.train_time(), ride.elapsed);
        assert!(ride.navigation.is_none() && ride.transfer.is_none());
    }
}

#[test]
fn sleet_crossover_keeps_falling_particles_on_course() {
    let render = |snow| {
        let mut weather = crate::weather::conditions(&Ride::default());
        weather.rain = 0.4;
        weather.snow = snow;
        let mut canvas = Canvas::new();
        atmosphere::precipitation(&mut canvas, weather, sky::Light::sunset(), 1984, 840.0);
        canvas
    };
    let before = render(0.39999);
    let after = render(0.40001);
    assert!(before.pixels.iter().filter(|p| **p != [0; 3]).count() > 400);
    assert!(before
        .pixels
        .iter()
        .flatten()
        .zip(after.pixels.iter().flatten())
        .all(|(a, b)| a.abs_diff(*b) <= 1));
}

#[test]
fn storm_light_has_no_launch_flash_or_single_frame_jump() {
    let mut weather = crate::weather::conditions(&Ride {
        weather: Weather::Storm,
        ..Ride::default()
    });
    weather.rain = 0.0;
    let mut canvas = Canvas::new();
    let mut last = 0u8;
    let mut peak = 0u8;
    for frame in 0..=60 {
        canvas.pixels.fill([0; 3]);
        atmosphere::precipitation(
            &mut canvas,
            weather,
            sky::Light::sunset(),
            1984,
            f64::from(frame) / 30.0,
        );
        let level = canvas.pixels[0][2];
        assert!(level.abs_diff(last) <= 3, "frame {frame}");
        peak = peak.max(level);
        last = level;
    }
    assert!((10..=20).contains(&peak));
    assert_eq!(last, 0);
}

#[test]
fn bay_shuttle_remains_visible_and_replays_behind_a_foreground_roof() {
    use crate::scene::Object;
    let ride = Ride {
        elapsed: 410.741,
        weather: Weather::Clear,
        ..Ride::default()
    };
    let mut world = World::new(ride.seed, ride.region);
    let mut scene = Scene::sample(&mut world, &ride);
    let mut renderer = Renderer::new(&ride, true);
    let mut expected = Vec::new();
    renderer.frame(&ride, 480, 270, &mut expected);
    let mut pixels = Vec::new();
    renderer.frame_scene(&ride, &scene, 480, 270, &mut pixels);
    assert_eq!(expected, pixels);
    let index = scene
        .objects
        .iter()
        .position(|p| matches!(p.object, Object::Ferry(..)))
        .unwrap();
    let ferry = scene.objects.remove(index);
    renderer.frame_scene(&ride, &scene, 480, 270, &mut pixels);
    let differences = |a: &[u8], b: &[u8]| {
        a.chunks_exact(3)
            .zip(b.chunks_exact(3))
            .filter(|(p, q)| p != q)
            .count()
    };
    let exposed = differences(&expected, &pixels);
    assert!(
        exposed > 32,
        "only {exposed} shuttle pixels survive terrain"
    );
    // Place a foreground house along the same ray in this fixture only.
    let view = View::new(scene.pose, scene.mode, ride.camera, &scene.district);
    let (_, u, v, _) = view.continuous(ferry.point, ferry.altitude).unwrap();
    let mut point = scene.pose.point;
    point.z = 65.0;
    let (_, center, ground, scale) = view.continuous(point, 0.0).unwrap();
    point.x += (u - center) / f64::from(scale);
    let altitude = (ground - v - 4.0) / f64::from(scale);
    scene.objects.push(crate::scene::Placed {
        point,
        altitude,
        object: Object::Feature(
            crate::world::Feature {
                key: 42,
                kind: crate::world::FeatureKind::House,
                x: point.x,
                z: point.z,
            },
            None,
        ),
    });
    renderer.frame_scene(&ride, &scene, 480, 270, &mut expected);
    scene.objects.push(ferry);
    renderer.frame_scene(&ride, &scene, 480, 270, &mut pixels);
    assert!(differences(&expected, &pixels) < exposed / 2);
    world.load(90_000.0);
    let replay = Scene::sample(&mut world, &ride);
    renderer.frame_scene(&ride, &replay, 480, 270, &mut pixels);
    renderer.frame(&ride, 480, 270, &mut expected);
    assert_eq!(expected, pixels);
}

#[test]
fn wake_is_clipped_to_water_and_covered_by_nearer_sprites() {
    let ride = Ride::default();
    let light = atmosphere::light(&ride, crate::weather::conditions(&ride));
    let mut canvas = Canvas::new();
    canvas.begin_terrain();
    for x in 0..100 {
        canvas.terrain_column(x, 0, 100, 50.0, (x < 32).then_some([7; 3]));
    }
    let before = canvas.pixels.clone();
    crate::sprites::Sprite::new(50, 50, 1.0).reflection(&mut canvas, 1, light, 12, 4.0);
    assert_ne!(canvas.pixels, before);
    for (i, pixel) in canvas.pixels.iter().enumerate() {
        if i % 480 < 32 {
            assert_eq!(pixel, &before[i]);
        }
    }
    canvas.sprite_depth(Some(12.0));
    canvas.rect(0, 50, 100, 10, [17; 3]);
    assert_eq!(canvas.pixels[53 * 480 + 50], [17; 3]);
}

#[test]
fn ferry_foam_narrows_behind_the_stern_in_both_directions() {
    let ride = Ride::default();
    let light = atmosphere::light(&ride, crate::weather::conditions(&ride));
    for direction in [-1, 1] {
        let mut canvas = Canvas::new();
        canvas.begin_terrain();
        for x in 0..100 {
            canvas.terrain_column(x, 0, 100, 50.0, None);
        }
        let before = canvas.pixels.clone();
        crate::sprites::Sprite::new(50, 50, 1.0).reflection(&mut canvas, direction, light, 12, 4.0);
        let foam = |from: i32, to: i32| {
            (from..to)
                .filter(|&distance| {
                    let x = 50 - distance * direction;
                    (51..54).any(|y| {
                        let i = (y * 480 + x) as usize;
                        canvas.pixels[i] != before[i]
                    })
                })
                .count()
        };
        assert_eq!(foam(-45, -17), 0);
        assert!(foam(35, 44) > 0);
        assert!(foam(35, 44) < foam(17, 26));
    }
}

#[test]
fn bridge_and_service_survive_a_round_trip_through_every_camera() {
    let ride = Ride {
        seed: 6,
        elapsed: 424.6,
        weather: Weather::Clear,
        ..Ride::default()
    };
    let mut world = World::for_ride(&ride);
    let scene = Scene::sample(&mut world, &ride);
    let train = scene.passing_train.as_ref().unwrap();
    let mut renderer = Renderer::new(&ride, true);
    let mut frames = Vec::new();
    let mut reference = None;
    for camera in [
        Camera::Window,
        Camera::Carriage,
        Camera::Exterior,
        Camera::Landscape,
        Camera::Driver,
        Camera::Director,
    ] {
        let view = View::new(scene.pose, ride.mode, camera, &scene.district);
        if view.broadside && camera != Camera::Director {
            let geometry = (
                view.bridge_span(&scene.district).unwrap(),
                view.passing_bounds(&scene.district, train),
            );
            assert_eq!(reference.get_or_insert(geometry.clone()), &geometry);
        }
        let mut pixels = vec![];
        renderer
            .draw(&scene, camera, 320, 180, &mut pixels)
            .unwrap();
        frames.push((camera, pixels));
    }
    let mut pixels = vec![];
    for (camera, expected) in frames.into_iter().rev() {
        renderer
            .draw(&scene, camera, 320, 180, &mut pixels)
            .unwrap();
        assert!(pixels == expected, "changed on return to {camera}");
    }
}
