//! Synchronized camera regression frames. See REVIEW.md for baseline review.
use std::{fs, path::Path};
use windowseat::{
    png::png,
    presets::{Camera, Region, Weather},
    render::{Renderer, View},
    scene::{District, Object, Placed, Scene},
    simulation::Ride,
    traffic, transport,
    world::World,
};

const W: usize = 480;
const H: usize = 270;
const SMALL_W: usize = 320;
const SMALL_H: usize = 180;

fn cases() -> Vec<(&'static str, Ride)> {
    let ride = |region, seed, elapsed, weather| Ride {
        region,
        seed,
        elapsed,
        weather,
        minutes: 540.,
        ..Ride::default()
    };
    let bridge = World::new(6, Region::Komorebi);
    let pass = traffic::sample(&bridge, 424.6).unwrap().meeting;
    let market = transport::station(1985, Region::Cyberpunk, 1);
    let alpine = World::new(24, Region::Alpine);
    let x = transport::station(24, Region::Alpine, 1).x;
    let yard = District::new(&alpine, x, &alpine.stations(x)).yard.unwrap();
    let freight = transport::train_time_at(24, Region::Alpine, yard.buffer - 75.);
    vec![
        (
            "approach",
            ride(Region::Komorebi, 6, pass - 4., Weather::Clear),
        ),
        ("meeting", ride(Region::Komorebi, 6, pass, Weather::Clear)),
        ("tail", ride(Region::Komorebi, 6, pass + 2., Weather::Clear)),
        ("yard", ride(Region::Alpine, 24, freight, Weather::Clear)),
        (
            "dissolve",
            ride(
                Region::Cyberpunk,
                1985,
                market.arrival - 48.4,
                Weather::Rain,
            ),
        ),
        (
            "market",
            Ride {
                minutes: 1074.853,
                ..ride(
                    Region::Cyberpunk,
                    1985,
                    market.arrival + market.dwell / 2.,
                    Weather::Rain,
                )
            },
        ),
        ("portal", ride(Region::Nordlys, 1984, 1075., Weather::Storm)),
        ("tunnel", ride(Region::Nordlys, 1984, 1078., Weather::Storm)),
    ]
}

// Compare projected contacts independently of sprite colors and occlusion.
fn check_track_contacts(scene: &Scene, camera: Camera) {
    let view = View::new(scene.pose, scene.mode, camera, &scene.district);
    let mut contacts = 0;
    for car in scene.passing_train.unwrap().cars {
        for axle in car.axles {
            let Some((x, y)) = view.project_rail(&scene.district, axle) else {
                continue;
            };
            if !(0..W as i32).contains(&x) {
                continue;
            }
            let rail = scene.district.railway.passing_frame(axle.x).map_or_else(
                || scene.district.railway.main(axle.x).center,
                |frame| frame.center,
            );
            assert!(
                (rail.z - axle.z).abs() < 1e-8,
                "{camera} axle at x={} is off its generated rail by {:.3} m",
                axle.x,
                (rail.z - axle.z).abs()
            );
            let Some((_, row)) = view.project_rail(&scene.district, rail) else {
                continue;
            };
            assert!((row - y).abs() <= 1, "{camera} axle {x},{y}, rail {row}");
            if view.broadside {
                assert!(row < view.rail_row(0., 0.));
            }
            contacts += 1;
        }
    }
    assert!(contacts > 0, "{camera} has no projected axles");
}

#[test]
fn seeded_passing_services_keep_projected_axles_on_their_tracks() {
    let mut services = 0;
    for seed in 0..12 {
        let world = World::new(seed, Region::Komorebi);
        for leg in -2..=8 {
            let first = transport::station(seed, Region::Komorebi, leg);
            let next = transport::station(seed, Region::Komorebi, leg + 1);
            let midpoint = (first.x + next.x) * 0.5;
            let Some(site) = world
                .landmarks(midpoint)
                .into_iter()
                .find(|site| site.kind == windowseat::world::LandmarkKind::Bridge)
            else {
                continue;
            };
            let at = transport::train_time_at(seed, Region::Komorebi, site.x);
            let Some(encounter) = traffic::sample(&world, at) else {
                continue;
            };
            let ride = Ride {
                seed,
                elapsed: encounter.time,
                ..Ride::default()
            };
            let scene = Scene::sample(&mut World::for_ride(&ride), &ride);
            assert_eq!(scene.passing_train, Some(encounter));
            for camera in [
                Camera::Window,
                Camera::Carriage,
                Camera::Driver,
                Camera::Exterior,
                Camera::Landscape,
            ] {
                check_track_contacts(&scene, camera);
            }
            services += 1;
        }
    }
    assert!(
        services >= 12,
        "only {services} seeded services were checked"
    );
}

// 8 by 5 blocks of mean RGB tolerate isolated rounding differences.
fn signature(rgb: &[u8]) -> Vec<i32> {
    let mut sums = vec![0; 8 * 5 * 3];
    for (i, &channel) in rgb.iter().enumerate() {
        let block = i / 3 / W / 54 * 8 + i / 3 % W / 60;
        sums[block * 3 + i % 3] += i32::from(channel);
    }
    sums.into_iter().map(|n| n / (60 * 54)).collect()
}

fn changed_bounds(
    before: &[u8],
    after: &[u8],
    width: usize,
    height: usize,
) -> ([usize; 5], Vec<u8>) {
    let mut bounds = [width, height, 0, 0, 0];
    let mut mask = vec![0; before.len()];
    for (i, (a, b)) in before
        .chunks_exact(3)
        .zip(after.chunks_exact(3))
        .enumerate()
    {
        if a != b {
            let (x, y) = (i % width, i / width);
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x),
                bounds[3].max(y),
                bounds[4] + 1,
            ];
            mask[i * 3..i * 3 + 3].copy_from_slice(a);
        }
    }
    (bounds, mask)
}

fn assert_scaled_bounds(large: [usize; 5], small: [usize; 5], key: &str) {
    if large[4] == 0 {
        assert_eq!(small[4], 0, "{key} visibility changes at 320×180");
        return;
    }
    assert!(small[4] > 0, "{key} disappears at 320×180");
    for (axis, index) in [("left", 0), ("top", 1), ("right", 2), ("bottom", 3)] {
        let expected = (large[index] * 2 + 1) / 3;
        assert!(
            expected.abs_diff(small[index]) <= 2,
            "{key} {axis} edge scales from {} to {}, got {}",
            large[index],
            expected,
            small[index]
        );
    }
}

#[test]
fn synchronized_cameras() {
    let dir = Path::new("target/plan-review/c3");
    fs::create_dir_all(dir).unwrap();
    let mut renderer = Renderer::new(&Ride::default(), true);
    let mut records = Vec::new();
    for (name, mut ride) in cases() {
        let mut scene = Scene::sample(&mut World::for_ride(&ride), &ride);
        let rows = Camera::ALL.len().div_ceil(3);
        let mut sheet = vec![0; W * H * 9 * rows];
        let mut small_sheet = vec![0; SMALL_W * SMALL_H * 9 * rows];
        let mut frames = Vec::new();
        if name == "dissolve" {
            assert!(scene.director.1.is_some());
        }
        for (index, &camera) in Camera::ALL.iter().enumerate() {
            ride.camera = camera;
            let key = format!("{name}/{camera}");
            let mut rgb = vec![];
            renderer.frame_scene(&ride, &scene, 480, 270, &mut rgb);
            // Whole-scene equality automatically includes added fields, even
            // objects hidden behind the camera or outside the aperture.
            let sampled = Scene::sample(&mut World::for_ride(&ride), &ride);
            assert!(sampled == scene, "{key} changes the sampled world");
            let mut cold = vec![];
            Renderer::new(&ride, true).frame(&ride, 480, 270, &mut cold);
            assert!(cold == rgb, "{key} differs after camera switch");
            let mut small_rgb = vec![];
            Renderer::new(&ride, true).frame_scene(
                &ride,
                &scene,
                SMALL_W as u32,
                SMALL_H as u32,
                &mut small_rgb,
            );
            for (y, row) in rgb.chunks_exact(W * 3).enumerate() {
                let start = ((index / 3 * H + y) * 3 * W + index % 3 * W) * 3;
                sheet[start..start + row.len()].copy_from_slice(row);
            }
            for (y, row) in small_rgb.chunks_exact(SMALL_W * 3).enumerate() {
                let start = ((index / 3 * SMALL_H + y) * 3 * SMALL_W + index % 3 * SMALL_W) * 3;
                small_sheet[start..start + row.len()].copy_from_slice(row);
            }
            if name == "meeting" && camera != Camera::Director {
                check_track_contacts(&scene, camera);
            }
            let mut bounds = [W, H, 0, 0, 0];
            if matches!(name, "approach" | "meeting" | "tail" | "yard") {
                let train = scene.passing_train;
                let freight = scene.freight;
                if name == "yard" {
                    scene.freight.take().unwrap();
                } else {
                    scene.passing_train.take().unwrap();
                }
                renderer.frame_scene(&ride, &scene, 480, 270, &mut cold);
                let (detected_bounds, mask) = changed_bounds(&rgb, &cold, W, H);
                bounds = detected_bounds;
                scene.passing_train = train;
                scene.freight = freight;
                // Render the same field-removed scene at both sizes. Keeping
                // the scene identical isolates output scaling and clipping.
                let mut small_scene = Scene::sample(&mut World::for_ride(&ride), &ride);
                if name == "yard" {
                    small_scene.freight.take();
                } else {
                    small_scene.passing_train.take();
                }
                let mut small_without = vec![];
                Renderer::new(&ride, true).frame_scene(
                    &ride,
                    &small_scene,
                    SMALL_W as u32,
                    SMALL_H as u32,
                    &mut small_without,
                );
                let (small_bounds, small_mask) =
                    changed_bounds(&small_rgb, &small_without, SMALL_W, SMALL_H);
                assert_scaled_bounds(bounds, small_bounds, &key);
                let lens = if camera == Camera::Director {
                    scene.director.0
                } else {
                    camera
                };
                let visible = match name {
                    "approach" => lens == Camera::Driver,
                    "tail" => lens != Camera::Driver,
                    "meeting" | "yard" => true,
                    _ => unreachable!(),
                };
                assert_eq!(bounds[4] > 0, visible, "{key} traffic visibility");
                png(
                    &dir.join(format!("{name}-{camera}-mask.png")),
                    480,
                    270,
                    &mask,
                )
                .unwrap();
                png(
                    &dir.join(format!("{name}-{camera}-320-mask.png")),
                    SMALL_W as u32,
                    SMALL_H as u32,
                    &small_mask,
                )
                .unwrap();
            }
            records.push((key, bounds, signature(&rgb)));
            frames.push((camera, rgb));
        }
        png(
            &dir.join(format!("{name}.png")),
            1440,
            (H * rows) as u32,
            &sheet,
        )
        .unwrap();
        png(
            &dir.join(format!("{name}-320.png")),
            (SMALL_W * 3) as u32,
            (SMALL_H * rows) as u32,
            &small_sheet,
        )
        .unwrap();
        let frame = |camera| &frames.iter().find(|f| f.0 == camera).unwrap().1;
        let (current, transition) = scene.director;
        let actual = frame(Camera::Director);
        if let Some((previous, weight)) = transition {
            for ((&a, &b), &pixel) in frame(previous).iter().zip(frame(current)).zip(actual) {
                let expected = f32::from(a) * (1. - weight) + f32::from(b) * weight;
                assert!(
                    (expected - f32::from(pixel)).abs() <= 1.01,
                    "{name} dissolve"
                );
            }
        } else {
            assert!(
                actual == frame(current),
                "{name} director disagrees with {current}"
            );
        }
    }
    let output = records
        .iter()
        .map(|r| serde_json::to_string(r).unwrap() + "\n")
        .collect::<String>();
    fs::write(dir.join("cameras.jsonl"), output).unwrap();
    let expected = include_str!("cameras.jsonl");
    assert_eq!(expected.lines().count(), records.len());
    for (line, (key, bounds, colors)) in expected.lines().zip(records) {
        let (id, mask, reference): (String, [usize; 5], Vec<i32>) =
            serde_json::from_str(line).unwrap();
        assert_eq!(id, key);
        assert_eq!(mask[..4], bounds[..4], "{key} train bounds");
        assert!(
            mask[4].abs_diff(bounds[4]) <= mask[4] / 100,
            "{key} visible pixels expected {}, got {}",
            mask[4],
            bounds[4]
        );
        assert_eq!(reference.len(), colors.len());
        for (i, (a, b)) in reference.iter().zip(colors).enumerate() {
            assert!(
                (a - b).abs() <= 2,
                "{key} block {} channel {} expected {a}, got {b}",
                i / 3,
                i % 3
            );
        }
    }
}

#[test]
fn trackside_signal_visibility_follows_its_anchor() {
    for region in Region::ALL {
        for seed in [6, 1984, 1985] {
            let ride = Ride {
                seed,
                region: *region,
                elapsed: 187.,
                weather: Weather::Clear,
                minutes: 540.,
                ..Ride::default()
            };
            let mut scene = Scene::sample(&mut World::for_ride(&ride), &ride);
            let mut renderer = Renderer::new(&ride, true);
            for &camera in Camera::ALL {
                let lens = if camera == Camera::Director {
                    if scene.director.1.is_some() {
                        continue;
                    }
                    scene.director.0
                } else {
                    camera
                };
                let mut clean = vec![];
                renderer.draw(&scene, camera, 480, 270, &mut clean).unwrap();
                for offset in [-3.4, 14.] {
                    let point = scene
                        .district
                        .railway
                        .point(scene.pose.point.x + 32., offset);
                    scene.objects.push(Placed {
                        point,
                        altitude: scene.district.rail_height(point),
                        object: Object::Signal(true),
                    });
                    let mut pixels = vec![];
                    renderer
                        .draw(&scene, camera, 480, 270, &mut pixels)
                        .unwrap();
                    scene.objects.pop();
                    let expected = match lens {
                        Camera::Driver | Camera::Exterior => true,
                        Camera::Landscape | Camera::Window | Camera::Carriage => offset > 0.,
                        Camera::Director => unreachable!(),
                    };
                    assert_eq!(
                        pixels != clean,
                        expected,
                        "{region} seed {seed} {camera} at lateral {offset}"
                    );
                }
            }
        }
    }
}
