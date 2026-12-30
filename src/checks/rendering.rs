use super::{measure, Camera, Mode, Region, Renderer, Ride, Weather, World};
use crate::pixels::{rgb, WIDTH};
use std::hint::black_box;

const MANUAL: [Camera; 5] = [
    Camera::Landscape,
    Camera::Window,
    Camera::Carriage,
    Camera::Driver,
    Camera::Exterior,
];

fn frame(renderer: &mut Renderer, ride: &Ride) -> Vec<u8> {
    let mut pixels = Vec::new();
    renderer.frame(ride, 480, 270, &mut pixels);
    assert_eq!(pixels.len(), 480 * 270 * 3);
    pixels
}

fn pixel(pixels: &[u8], x: i32, y: i32) -> &[u8] {
    let start = ((y * WIDTH + x) * 3) as usize;
    &pixels[start..start + 3]
}

#[test]
fn manual_cameras_produce_distinct_still_views_in_each_mode() {
    let mut ride = Ride {
        still: true,
        weather: Weather::Clear,
        ..Ride::default()
    };
    let mut renderer = Renderer::new(&ride, true);
    for mode in [Mode::Train, Mode::Walk, Mode::Drive, Mode::Sail] {
        ride.mode = mode;
        let origin = ride.pose().point;
        let mut frames = Vec::new();
        for camera in MANUAL {
            ride.camera = camera;
            let pixels = frame(&mut renderer, &ride);
            assert!(!frames.contains(&pixels), "duplicate {mode} {camera}");
            assert_eq!(ride.pose().point, origin);
            frames.push(pixels);
        }
    }
}

#[test]
fn side_views_match_turning_in_place() {
    use crate::navigation::{Course, Navigation};

    let mut ride = Ride {
        mode: Mode::Walk,
        ..Ride::default()
    };
    let point = ride.pose().point;
    let facing = |heading| {
        Some(Navigation {
            at: 0.0,
            point,
            course: Some(Course {
                heading,
                start_heading: heading,
                throttle: 0.0,
                start_throttle: None,
                ease_in: false,
            }),
        })
    };
    let mut renderer = Renderer::new(&ride, true);
    for (camera, heading) in [(Camera::Window, 90.0), (Camera::Carriage, 270.0)] {
        ride.camera = camera;
        ride.navigation = facing(0.0);
        let side = frame(&mut renderer, &ride);
        ride.camera = Camera::Landscape;
        ride.navigation = facing(heading);
        assert!(side == frame(&mut renderer, &ride), "{camera}");
    }
}

#[test]
fn cab_and_tracking_shots_survive_still_mode() {
    let mut ride = Ride {
        weather: Weather::Clear,
        ..Ride::default()
    };
    let mut renderer = Renderer::new(&ride, true);
    for (still, elapsed) in [(true, 0.0), (false, 240.0)] {
        ride.still = still;
        ride.elapsed = elapsed;
        ride.camera = Camera::Driver;
        let cab = frame(&mut renderer, &ride);
        assert_eq!(pixel(&cab, 19, 100), rgb(0x282733));
        assert_ne!(pixel(&cab, 230, 100), rgb(0x282733));
        // The rails converge toward the center of the driver's view.
        for side in [-1, 1] {
            assert!(
                (8..16).any(|dx| { pixel(&cab, 240 + side * dx, 190) != pixel(&cab, 240, 190) })
            );
        }

        ride.camera = Camera::Exterior;
        let tracking = frame(&mut renderer, &ride);
        for x in [105, 240, 375] {
            assert_eq!(pixel(&tracking, x, 212), rgb(0x272838));
            assert_ne!(pixel(&tracking, x, 205), pixel(&tracking, x, 212));
        }
    }
}

#[test]
fn driver_camera_keeps_sky_open_above_the_raised_banks() {
    let mut ride = Ride {
        seed: 1984,
        elapsed: 60.0,
        weather: Weather::Clear,
        camera: Camera::Driver,
        ..Ride::default()
    };
    let mut renderer = Renderer::new(&ride, true);
    for region in Region::ALL.iter().copied() {
        ride.region = region;
        let pixels = frame(&mut renderer, &ride);
        let horizon_sky = pixel(&pixels, 240, 15);
        let open_edges = [40, 80, 400, 440]
            .into_iter()
            .filter(|&x| pixel(&pixels, x, 15) == horizon_sky)
            .count();
        assert!(
            open_edges >= 3,
            "{region}: raised banks closed the driver's upper view"
        );
    }
}

#[test]
fn director_matches_manual_frames_after_world_and_cache_changes() {
    let mut ride = Ride {
        camera: Camera::Director,
        ..Ride::default()
    };
    let mut cached = Renderer::new(&ride, true);
    for (i, region) in Region::ALL.iter().copied().enumerate() {
        ride.region = region;
        ride.seed = 1984 + i as u64;
        ride.elapsed = [240.0, 410.0, 530.0, 0.0, 125.0, 730.0, 1000.0][i];
        let world = World::new(ride.seed, region);
        let manual = Ride {
            camera: crate::director::shot(&ride, &world),
            ..ride.clone()
        };
        assert_ne!(manual.camera, Camera::Director);
        let expected = frame(&mut Renderer::new(&manual, false), &manual);
        let actual = frame(&mut cached, &ride);
        assert!(actual == expected, "{region} {}", manual.camera);
    }
}

#[test]
fn letterbox_clears_previous_frame_when_reusing_rgb_storage() {
    let ride = Ride::default();
    let mut renderer = Renderer::new(&ride, true);
    let mut pixels = frame(&mut renderer, &ride);
    for (width, height) in [(640, 270), (480, 400)] {
        renderer.frame(&ride, width, height, &mut pixels);
        let left = (width - 480) / 2;
        let top = (height - 270) / 2;
        let original = frame(&mut renderer, &ride);
        for (i, color) in pixels.chunks_exact(3).enumerate() {
            let x = i as u32 % width;
            let y = i as u32 / width;
            if (left..left + 480).contains(&x) && (top..top + 270).contains(&y) {
                assert_eq!(color, pixel(&original, (x - left) as i32, (y - top) as i32));
            } else {
                assert_eq!(color, [18; 3]);
            }
        }
    }
}

#[test]
#[ignore = "timing suite, run in release mode"]
fn benchmark_rendering() {
    let cases = MANUAL
        .into_iter()
        .chain([Camera::Director])
        .map(|camera| (Region::Komorebi, Mode::Train, camera))
        .chain([
            (Region::Alpine, Mode::Walk, Camera::Landscape),
            (Region::Alpine, Mode::Drive, Camera::Driver),
            (Region::Nordlys, Mode::Sail, Camera::Landscape),
        ]);
    for (region, mode, camera) in cases {
        let mut ride = Ride {
            region,
            mode,
            camera,
            ..Ride::default()
        };
        let mut renderer = Renderer::new(&ride, true);
        let mut pixels = Vec::new();
        measure(&format!("{region} {mode} {camera} 960x540"), 1, |i| {
            ride.elapsed = i as f64 / 30.0;
            renderer.frame(black_box(&ride), 960, 540, &mut pixels);
            black_box(&pixels);
        });
    }
}

#[test]
#[ignore = "timing suite, run in release mode"]
fn benchmark_projection_per_camera() {
    use crate::pixels::Canvas;
    use crate::projection::{self, View};
    use crate::scene::Scene;
    let ride = Ride {
        weather: Weather::Rain,
        ..Ride::default()
    };
    let mut world = World::new(ride.seed, ride.region);
    let scene = Scene::sample(&mut world, &ride);
    for camera in MANUAL.into_iter().chain([Camera::Director]) {
        let view = View::new(scene.pose, ride.mode, camera, &scene.district);
        let light = view.lighting(scene.light);
        let mut canvas = Canvas::new();
        measure(&format!("projection {camera} 960x540"), 1, |_| {
            projection::render(
                &mut canvas,
                &scene,
                &view,
                light,
                crate::render::Layers::ALL,
            );
            black_box(&canvas);
        });
    }
}

#[test]
#[ignore = "timing suite, run in release mode"]
fn benchmark_director_transition() {
    let mut ride = Ride {
        camera: Camera::Director,
        ..Ride::default()
    };
    let approach = ride.train().next.arrival - 49.0;
    let mut renderer = Renderer::new(&ride, true);
    let mut pixels = Vec::new();
    measure("window to driver dissolve 960x540", 1, |i| {
        ride.elapsed = approach + i as f64 / 30.0;
        renderer.frame(black_box(&ride), 960, 540, &mut pixels);
        black_box(&pixels);
    });
}

#[test]
fn still_and_moving_departures_use_the_same_scene() {
    let mut ride = Ride::default();
    let mut renderer = Renderer::new(&ride, true);
    for camera in MANUAL {
        ride.camera = camera;
        ride.still = false;
        let moving = frame(&mut renderer, &ride);
        ride.still = true;
        assert!(frame(&mut renderer, &ride) == moving, "{camera}");
    }
}

#[test]
#[ignore = "timing suite, run in release mode"]
fn benchmark_scene_sampling() {
    use crate::scene::Scene;
    for region in [Region::Komorebi, Region::Alpine, Region::Nordlys] {
        let mut ride = Ride {
            region,
            ..Ride::default()
        };
        let mut world = World::new(ride.seed, region);
        let arrival = ride.train().next.arrival;
        measure(&format!("{region} station scene"), 8, |i| {
            ride.elapsed = arrival + i as f64 / 30.0;
            black_box(Scene::sample(&mut world, black_box(&ride)));
        });
    }
}

#[test]
fn bay_replays_after_advancing_resuming_and_revisiting() {
    for camera in MANUAL.into_iter().chain([Camera::Director]) {
        let mut ride = Ride {
            seed: 1984,
            region: Region::Komorebi,
            minutes: 540.0,
            weather: Weather::Clear,
            elapsed: 410.741,
            camera,
            ..Ride::default()
        };
        let direct = frame(&mut Renderer::new(&ride, false), &ride);
        let saved = serde_json::to_string(&ride).unwrap();
        let mut renderer = Renderer::new(&ride, true);
        for offset in (1..=3).rev() {
            ride.elapsed = 410.741 - f64::from(offset) / 30.0;
            frame(&mut renderer, &ride);
        }
        ride.elapsed = 410.741;
        assert!(frame(&mut renderer, &ride) == direct, "playback {camera}");
        ride.elapsed = 1800.0;
        frame(&mut renderer, &ride);
        ride = serde_json::from_str(&saved).unwrap();
        assert!(frame(&mut renderer, &ride) == direct, "revisit {camera}");
        assert!(
            frame(&mut Renderer::new(&ride, true), &ride) == direct,
            "resume {camera}"
        );
    }
}

#[test]
fn near_bank_leaves_water_visible_on_both_sides_of_the_passing_train() {
    // Komorebi 6 was the most obstructed coastal opening in the seed sweep.
    let mut ride = Ride {
        seed: 6,
        weather: Weather::Clear,
        minutes: 540.0,
        ..Ride::default()
    };
    let mut renderer = Renderer::new(&ride, true);
    let mut full = Vec::new();
    let mut dry = Vec::new();
    for at in [420.6, 428.6] {
        ride.elapsed = at;
        renderer.layers.water = true;
        renderer.frame(&ride, 320, 180, &mut full);
        renderer.layers.water = false;
        renderer.frame(&ride, 320, 180, &mut dry);
        let water = full
            .chunks_exact(3)
            .zip(dry.chunks_exact(3))
            .filter(|(a, b)| a != b)
            .count();
        assert!(
            water >= 288,
            "seed 6 at {at}s left only {water} water pixels"
        );
    }
}

#[test]
fn regional_water_openings_survive_foreground_and_downsampling() {
    let pins: serde_json::Value =
        serde_json::from_str(include_str!("../../tests/water_pins.json")).unwrap();
    let mut cases = vec![(Region::Alpine, 24, Camera::Window, 1830.996)];
    for &region in Region::ALL {
        for seed in [1984, 1985] {
            let at = pins[format!("{region}-{seed}")]["widest"].as_f64().unwrap();
            cases.push((region, seed, Camera::Landscape, at));
        }
    }
    for (region, seed, camera, elapsed) in cases {
        let ride = Ride {
            seed,
            region,
            camera,
            elapsed,
            minutes: 540.0,
            weather: Weather::Clear,
            ..Ride::default()
        };
        let mut renderer = Renderer::new(&ride, true);
        let mut world = World::for_ride(&ride);
        let scene = crate::scene::Scene::sample(&mut world, &ride);
        for (width, height) in [(320, 180), (480, 270)] {
            let mut full = Vec::new();
            let mut dry = Vec::new();
            renderer.layers.water = true;
            renderer.frame_scene(&ride, &scene, width, height, &mut full);
            renderer.layers.water = false;
            renderer.frame_scene(&ride, &scene, width, height, &mut dry);
            let mut visible = 0;
            let mut strong = 0;
            for (a, b) in full.chunks_exact(3).zip(dry.chunks_exact(3)) {
                visible += usize::from(a != b);
                strong += usize::from(a.iter().zip(b).any(|(l, r)| l.abs_diff(*r) >= 16));
            }
            // Same half-percent area as the obstruction sweep. Require
            // some contrast as well, so a one-level tint cannot pass.
            let area = (width * height) as usize;
            assert!(
                visible >= area / 200 && strong >= area / 2000,
                "{region} {seed} {width}: {visible} visible, {strong} strong"
            );
        }
    }
}

#[test]
fn cyberpunk_window_keeps_a_contrasting_canal_gap_after_the_train() {
    let ride = Ride {
        seed: 31,
        region: Region::Cyberpunk,
        camera: Camera::Window,
        elapsed: 2385.852,
        minutes: 540.0,
        weather: Weather::Clear,
        ..Ride::default()
    };
    let mut world = World::for_ride(&ride);
    let scene = crate::scene::Scene::sample(&mut world, &ride);
    let mut renderer = Renderer::new(&ride, true);
    for (width, height) in [(320, 180), (480, 270)] {
        let mut full = Vec::new();
        let mut dry = Vec::new();
        renderer.layers.water = true;
        renderer.frame_scene(&ride, &scene, width, height, &mut full);
        renderer.layers.water = false;
        renderer.frame_scene(&ride, &scene, width, height, &mut dry);
        let visible = full
            .chunks_exact(3)
            .zip(dry.chunks_exact(3))
            .filter(|(a, b)| a != b)
            .count();
        let strong = full
            .chunks_exact(3)
            .zip(dry.chunks_exact(3))
            .filter(|(a, b)| a.iter().zip(*b).any(|(l, r)| l.abs_diff(*r) >= 16))
            .count();
        let area = (width * height) as usize;
        assert!(
            visible >= area / 200 && strong >= area / 2000,
            "{width}: {visible} visible and {strong} strong water pixels"
        );
    }
}
