//! Render a continuous camera switch and record projected bounds and axle positions.
use windowseat::{
    png::png,
    presets::{Camera, Region, Weather},
    render::{Renderer, View},
    scene::Scene,
    simulation::Ride,
    traffic,
    world::World,
};
fn main() -> std::io::Result<()> {
    let dir = std::path::Path::new("target/plan-review/t3");
    std::fs::create_dir_all(dir)?;
    let mut ride = Ride {
        seed: 6,
        minutes: 540.,
        weather: Weather::Clear,
        ..Ride::default()
    };
    let mut world = World::for_ride(&ride);
    let initial = traffic::sample(&world, 424.6).unwrap();
    println!(
        "Meeting at {} with reservations {:?}",
        initial.meeting, initial.reservations
    );
    let mut renderer = Renderer::new(&ride, true);
    let mut pixels = vec![];
    let mut trace = std::fs::File::create(dir.join("trace.jsonl"))?;
    use std::io::Write;
    let mut baseline = vec![];
    let mut previous_left = None;
    for frame in 0..1020 {
        let dt = frame as f64 / 30. - 30.;
        ride.elapsed = initial.meeting + dt;
        ride.camera = if dt < -1.5 {
            Camera::Driver
        } else if dt < 0.5 {
            Camera::Window
        } else {
            Camera::Exterior
        };
        let mut scene = Scene::sample(&mut world, &ride);
        let t = scene.passing_train.unwrap();
        assert_eq!(t.service, initial.service);
        let view = View::new(scene.pose, ride.mode, ride.camera, &scene.district);
        let bounds = view
            .broadside
            .then(|| view.passing_bounds(&scene.district, &t));
        if let Some([left, right]) = bounds {
            if let Some(prev) = previous_left {
                assert!(
                    (4..=6).contains(&(prev - left)),
                    "unexpected travel at frame {frame}"
                );
            }
            previous_left = Some(left);
            assert!((390..=393).contains(&(right - left)));
            for car in t.cars {
                for axle in car.axles {
                    let (x, y) = view.project_rail(&scene.district, axle).unwrap();
                    if (0..480).contains(&x) {
                        let rail = view.loop_at(&scene.district, x).expect("missing loop");
                        let (_, row) = view.project_rail(&scene.district, rail).unwrap();
                        assert!((row - y).abs() <= 1 && row < view.rail_row(0., 0.));
                    }
                }
            }
        }
        renderer.frame_scene(&ride, &scene, 480, 270, &mut pixels);
        scene.passing_train = None;
        renderer.frame_scene(&ride, &scene, 480, 270, &mut baseline);
        scene.passing_train = Some(t);
        let mut visible = None::<[usize; 2]>;
        for (i, (a, b)) in pixels
            .chunks_exact(3)
            .zip(baseline.chunks_exact(3))
            .enumerate()
        {
            if a != b {
                let x = i % 480;
                let [left, right] = visible.get_or_insert([x, x + 1]);
                *left = (*left).min(x);
                *right = (*right).max(x + 1);
            }
        }
        writeln!(
            trace,
            "{}",
            serde_json::json!({"visible":visible,"camera":ride.camera.to_string(),"train":t,"bounds":bounds,"nose":view.project(t.cars[0].ends[0],0.)})
        )?;
        assert_eq!(
            visible.is_some(),
            (56..=986).contains(&frame),
            "visibility disagreement at frame {frame}, see trace.jsonl"
        );
        if let (Some([left, right]), Some([a, b])) = (bounds, visible) {
            assert!(
                left <= a as i32 && b as i32 <= right,
                "bounds disagreement at frame {frame}, see trace.jsonl"
            );
        }
        png(&dir.join(format!("{frame}.png")), 480, 270, &pixels)?;
        if frame == 900 {
            renderer
                .draw(&scene, Camera::Carriage, 480, 270, &mut pixels)
                .unwrap();
            png(&dir.join("carriage.png"), 480, 270, &pixels)?;
        }
    }
    let market = windowseat::transport::station(1985, Region::Cyberpunk, 1);
    for (name, region, seed, elapsed) in [
        ("bay", Region::Komorebi, 1984, 414.5),
        (
            "market",
            Region::Cyberpunk,
            1985,
            market.arrival + market.dwell / 2.,
        ),
        ("canal", Region::Cyberpunk, 31, 2382.452),
        ("lake", Region::Alpine, 24, 1830.996),
    ] {
        let control = Ride {
            region,
            seed,
            elapsed,
            camera: Camera::Window,
            minutes: (540. - elapsed * 0.4).rem_euclid(1440.),
            ..ride.clone()
        };
        let mut art = Renderer::new(&control, true);
        art.frame(&control, 320, 180, &mut pixels);
        png(&dir.join(format!("{name}.png")), 320, 180, &pixels)?;
    }
    Ok(())
}
