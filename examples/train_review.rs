//! Side-by-side train design controls, including worlds without natural tunnels.
use windowseat::{
    boarding::{door_x, CAR_CENTERS},
    png::png,
    presets::{Camera, Region, Weather},
    render::{Renderer, View},
    scene::Scene,
    simulation::Ride,
    world::World,
};

fn main() -> std::io::Result<()> {
    let dir = std::path::Path::new("target/plan-review/t2");
    std::fs::create_dir_all(dir)?;
    for &region in Region::ALL {
        for (case, elapsed, clock, weather) in [
            ("day", 187., 720., Weather::Clear),
            ("rain", 187., 1320., Weather::Rain),
            ("portal", 1081.1973710732093, 720., Weather::Clear),
        ] {
            for camera in [Camera::Carriage, Camera::Exterior] {
                // Use the same Nordlys portal geometry for all four finishes.
                let ride = Ride {
                    seed: 1984,
                    region: if case == "portal" {
                        Region::Nordlys
                    } else {
                        region
                    },
                    camera,
                    elapsed,
                    minutes: (clock - 0.4 * elapsed).rem_euclid(1440.),
                    weather,
                    ..Ride::default()
                };
                let mut scene = Scene::sample(&mut World::for_ride(&ride), &ride);
                scene.district.region = region;
                let mut art = Renderer::new(&ride, true);
                let mut pixels = vec![];
                art.frame_scene(&ride, &scene, 320, 180, &mut pixels);
                png(
                    &dir.join(format!("{case}-{camera}-{region}.png")),
                    320,
                    180,
                    &pixels,
                )?;
                if case == "day" && camera == Camera::Exterior {
                    art.frame_scene(&ride, &scene, 480, 270, &mut pixels);
                    let view = View::new(scene.pose, ride.mode, camera, &scene.district);
                    let x = scene.pose.point.x;
                    let mut mark = |col: i32, row: i32, color: [u8; 3]| {
                        let at = ((row * 480 + col) * 3) as usize;
                        pixels[at..at + 3].copy_from_slice(&color);
                    };
                    for col in view.train_bounds(x) {
                        for row in 156..225 {
                            mark(col, row, [255, 80, 100]);
                        }
                    }
                    for door in 0..6 {
                        for row in (174..215).step_by(2) {
                            mark(view.track_x(door_x(x, door)), row, [255, 230, 60]);
                        }
                    }
                    for car in CAR_CENTERS {
                        for axle in [-53, -41, 39, 51] {
                            for dx in -2..=2 {
                                mark(view.track_x(x + car) + axle + dx, 219, [20, 255, 255]);
                            }
                        }
                    }
                    png(
                        &dir.join(format!("overlay-{region}.png")),
                        480,
                        270,
                        &pixels,
                    )?;
                }
            }
        }
    }
    Ok(())
}
