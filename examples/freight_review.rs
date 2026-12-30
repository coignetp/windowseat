use std::io::Write;
use windowseat::{
    freight,
    png::png,
    presets::{Camera, Region, Weather},
    render::Renderer,
    scene::{District, Scene},
    simulation::Ride,
    transport,
    world::World,
};
fn main() -> std::io::Result<()> {
    let dir = std::path::Path::new("target/plan-review/t4");
    std::fs::create_dir_all(dir)?;
    let mut trace = std::fs::File::create(dir.join("sites.jsonl"))?;
    let mut closest = f64::INFINITY;
    let mut busy = 0;
    let mut cases = vec![];
    for &region in Region::ALL {
        let mut count = 0;
        let mut repeats = 0;
        let mut reasons = std::collections::BTreeMap::new();
        for seed in 0..100 {
            let mut world = World::new(seed, region);
            let mut previous = None;
            for number in 1..=6 {
                let stop = transport::station(seed, region, number);
                let stations = world.stations(stop.x);
                let d = District::new(&world, stop.x, &stations);
                let site = d.layouts.iter().find(|s| s.number == number).unwrap();
                let mut log = vec![];
                let result = freight::select(&d, &stop, site, false, &mut log);
                assert_eq!(result, d.yard);
                for (_, reason) in &log {
                    *reasons.entry(*reason).or_insert(0) += 1;
                }
                writeln!(
                    trace,
                    "{}",
                    serde_json::json!({"region":region.to_string(),"seed":seed,"stop":number,"yard":result,"reject":log})
                )?;
                let Some(y) = result else { continue };
                count += 1;
                assert_eq!(log.len(), 3);
                assert_eq!(
                    District::new(
                        &World::new(seed, region),
                        y.turnout,
                        &world.stations(y.turnout)
                    )
                    .yard,
                    result
                );
                let mut ride = Ride {
                    seed,
                    region,
                    elapsed: y.departure,
                    ..Ride::default()
                };
                let scene = Scene::sample(&mut world, &ride);
                for i in 0..=(y.buffer - y.turnout) as i32 {
                    let x = y.turnout + f64::from(i);
                    let z = y.track(x).unwrap();
                    let p = windowseat::geography::Point { x, z };
                    assert!(d.elevation(p, d.map.section(x)).meters > 0.);
                    assert!(d.junction_distance(x, d.station_distance(x)) > 9.);
                    assert!(d.railway.passing_track(x).is_none());
                }
                for object in &scene.objects {
                    assert!(
                        !y.reserves(object.point, 0.),
                        "unexpected object {:?} at {:?}",
                        object.object,
                        object.point
                    );
                }
                for r in y.route {
                    assert!(r.passenger[1] <= r.opposing[0] || r.passenger[0] >= r.opposing[1]);
                }
                let density = scene
                    .objects
                    .iter()
                    .filter(|o| (o.point.x - y.buffer).abs() < 240. && o.point.z.abs() < 90.)
                    .count();
                if density > busy {
                    busy = density;
                    cases.push(("busy", ride.clone(), y));
                }
                if count == 1 {
                    cases.push(("first", ride.clone(), y));
                    println!("{region} {seed} stop {number} {log:?}")
                }
                if let Some((prior, prior_ride)) = previous {
                    let prior: freight::Yard = prior;
                    let gap = y.turnout - prior.buffer;
                    assert!(gap > 10000.);
                    if gap < closest {
                        closest = gap;
                        cases.push(("left", prior_ride, prior));
                        cases.push(("right", ride.clone(), y))
                    }
                    if ((y.buffer - y.turnout) - (prior.buffer - prior.turnout)).abs() < 0.01 {
                        repeats += 1
                    }
                }
                ride.elapsed = stop.arrival;
                assert!((ride.train().x - stop.x).abs() < 0.01);
                previous = Some((y, ride));
            }
        }
        println!("{region}: {count}/600 repeated lengths {repeats} {reasons:?}");
    }
    println!("closest {closest} busiest {busy}");
    for label in ["first", "left", "right", "busy"] {
        let Some((_, ride, y)) = cases.iter().rev().find(|c| c.0 == label) else {
            continue;
        };
        println!("{label} {} {} {}", ride.region, ride.seed, y.turnout);
        let mut ride = ride.clone();
        ride.weather = Weather::Clear;
        let mut world = World::new(ride.seed, ride.region);
        let mut renderer = Renderer::new(&ride, true);
        let mut control = World::new(ride.seed, ride.region);
        let stations = world.stations(y.buffer);
        let d = District::new(&world, y.buffer, &stations);
        let (stop, site) = stations
            .iter()
            .zip(&d.layouts)
            .find(|(s, _)| (s.x - y.buffer).abs() < 600.)
            .unwrap();
        let forced = freight::select(&d, stop, site, true, &mut vec![]);
        assert_eq!(forced, Some(*y));
        world.review_yard(site, forced);
        control.review_yard(site, None);
        for (name, camera, x) in [
            ("driver", Camera::Driver, y.buffer - 116.),
            ("landscape", Camera::Landscape, y.buffer - 75.),
            ("window", Camera::Window, y.buffer - 75.),
            ("carriage", Camera::Carriage, y.buffer - 75.),
            ("exterior", Camera::Exterior, y.buffer - 75.),
        ] {
            ride.camera = camera;
            ride.elapsed = transport::train_time_at(ride.seed, ride.region, x);
            ride.minutes = (540. - ride.elapsed * 0.4).rem_euclid(1440.);
            let mut scene = Scene::sample(&mut world, &ride);
            scene.freight = Some(y.sample(y.request - 1.));
            let mut pixels = vec![];
            let mut baseline = vec![];
            renderer.frame_scene(&ride, &scene, 480, 270, &mut pixels);
            scene.freight = None;
            renderer.frame_scene(&ride, &scene, 480, 270, &mut baseline);
            assert!(pixels != baseline, "invisible train {label} {name}");
            let scene = Scene::sample(&mut control, &ride);
            assert!(scene.district.yard.is_none() && scene.freight.is_none());
            renderer.frame_scene(&ride, &scene, 480, 270, &mut baseline);
            assert!(pixels != baseline, "{label} {name}");
            for (suffix, data) in [("yard", pixels), ("control", baseline)] {
                png(
                    &dir.join(format!("{label}-{name}-{suffix}.png")),
                    480,
                    270,
                    &data,
                )?;
            }
        }

        if label == "busy" {
            ride.camera = Camera::Carriage;
            let mut pose = ride.pose();
            pose.point.x = y.buffer - 53.;
            pose.speed = 0.;
            let mut trace = std::fs::File::create(dir.join("motion.jsonl"))?;
            let mut pixels = vec![];
            for frame in 0..750 {
                ride.elapsed = y.request - 2. + f64::from(frame) / 30.;
                let scene = Scene::sample_at_pose(&mut world, &ride, pose);
                renderer.frame_scene(&ride, &scene, 480, 270, &mut pixels);
                writeln!(
                    trace,
                    "{}",
                    serde_json::json!({"time":ride.elapsed,"train":scene.freight.unwrap()})
                )?;
                png(&dir.join(format!("{frame}.png")), 480, 270, &pixels)?;
            }
        }
        ride.elapsed = stop.arrival + 1.;
        ride.camera = Camera::Carriage;
        let mut a = vec![];
        let mut b = vec![];
        renderer.frame_scene(&ride, &Scene::sample(&mut world, &ride), 320, 180, &mut a);
        renderer.frame_scene(&ride, &Scene::sample(&mut control, &ride), 320, 180, &mut b);
        assert!(a == b, "station view changed {label}");
        png(&dir.join(format!("{label}-stop.png")), 320, 180, &a)?;
    }
    Ok(())
}
