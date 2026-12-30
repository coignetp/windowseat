//! Batch capture using the same immutable scene for both renderers.
use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path, time::Instant};
use windowseat::{
    diagnostic::DiagnosticRenderer,
    png::png,
    presets::{Camera, Landscape, Mode, Region, Weather},
    render::{Layers, Renderer, View},
    scene::{Object, Scene},
    simulation::{Engine, Ride},
    transport,
    world::{FeatureKind, World, CACHE_LIMIT, CHUNK, GENERATION},
};

const WATER_VISIBILITY_LIMIT: usize = 288;

#[derive(Deserialize)]
struct Case {
    schema: u32,
    generation: u32,
    seed: u64,
    world: Region,
    minutes: f64,
    weather: Weather,
    camera: Camera,
    mode: Mode,
    #[serde(default)]
    landscape: Landscape,
    start: f64,
    fps: u32,
    frames: u32,
    size: [u32; 2],
    stage: String,
    cache: bool,
    layers: Vec<String>,
    freeze: String,
    inputs: Vec<(u32, f64, f64)>,
    #[serde(default)]
    passes: bool,
    /// Optional exact event times. Timetable boundaries rarely fall on a video tick.
    #[serde(default)]
    times: Vec<f64>,
    #[serde(default)]
    station_masks: bool,
}

fn candidates(world: &World, x: f64) -> Value {
    let mut rows = BTreeMap::new();
    for f in world.nearby_features(x, 384.) {
        let reason = match f.kind {
            FeatureKind::Tree | FeatureKind::Grass if !world.feature_accepted(f.key) => "spacing",
            FeatureKind::Boat if f.key % 7 != 0 => "boat density",
            _ => "candidate",
        };
        let point = world.geography().feature(f, 0.);
        rows.insert(
            f.key.to_string(),
            json!([f.kind.name(), point.x, point.z, reason]),
        );
    }
    let map = world.geography();
    let scenery: Vec<_> = world
        .scenery(windowseat::geography::Point { x, z: 0. })
        .into_iter()
        .filter(|s| (s.point.x - x).abs() <= 384.)
        .map(|s| {
            json!([
                s.point.x,
                s.point.z,
                format!("{:?}", s.kind),
                map.elevation(s.point)
            ])
        })
        .collect();
    let banks: Vec<_> = (-24..=24)
        .map(|i| {
            let at = x + i as f64 * 16.;
            let b = world.geography().section(at);
            json!([at, b.shore, b.opposite, b.road])
        })
        .collect();
    json!({"scenery":scenery,"features":rows,"banks":banks,"landmarks":format!("{:?}",world.landmarks(x))})
}

fn verify(world: &mut World, x: f64) -> Value {
    world.load(x);
    let expected = candidates(world, x);
    for offset in [-CHUNK, CHUNK, CHUNK * 20.] {
        world.load(x + offset);
        world.load(x);
        assert!(world.count() <= CACHE_LIMIT);
        assert_eq!(expected, candidates(world, x), "cache history at {x}");
    }
    expected
}

fn trace(scene: &Scene, camera: Camera) -> Value {
    let active = if camera == Camera::Director {
        scene.director.0
    } else {
        camera
    };
    let view = View::new(scene.pose, scene.mode, active, &scene.district);
    let mut tracks = BTreeMap::new();
    for p in &scene.objects {
        let bank = scene.district.map.section(p.point.x);
        match p.object {
            Object::Feature(f, _) if f.kind == FeatureKind::Boat => {
                assert!(
                    (bank.shore..bank.opposite).contains(&p.point.z),
                    "stranded skiff {}",
                    f.key
                );
            }
            Object::Feature(f, _) if matches!(f.kind, FeatureKind::House | FeatureKind::Tower) => {
                let ground = scene.district.elevation(p.point, bank);
                assert_eq!(p.altitude, ground.meters, "foundation {}", f.key);
                assert!(!(bank.shore..bank.opposite).contains(&p.point.z));
            }
            Object::WaterBridge { next, .. } => {
                assert_eq!(p.point.x, next.x);
                assert!(next.z > p.point.z && next.z <= bank.opposite);
            }
            _ => {}
        }
        let (id, kind) = match p.object {
            Object::Feature(f, _) => (f.key.to_string(), f.kind.name()),
            Object::Ferry(_, k) => {
                let b = scene.district.map.section(p.point.x);
                assert!(
                    (b.shore..b.opposite).contains(&p.point.z),
                    "stranded ferry {k}"
                );
                (format!("ferry-{k}"), "ferry")
            }
            Object::Planter(id) => (format!("planter-{id}"), "planter"),
            Object::BicycleRack(id) => (format!("rack-{id}"), "rack"),
            Object::GroundCover(id) => (format!("cover-{id}"), "cover"),
            Object::Verge(id, _) => (format!("verge-{id}"), "verge"),
            Object::StationDetail(_, role, key) => (format!("{role:?}-{key}"), "station-detail"),
            Object::Station(i) => (format!("station-{}", scene.stations[i].number), "station"),
            other => {
                let name = match other {
                    Object::Attachment(_) => "flag",
                    Object::Lamp => "lamp",
                    Object::Signal(_) => "signal",
                    Object::WaterBridge { .. } => "span",
                    Object::BridgePost { .. } => "post",
                    Object::Buoy(_) => "buoy",
                    Object::Shelter(_) => "shelter",
                    _ => unreachable!(),
                };
                (format!("{name}@{},{}", p.point.x, p.point.z), name)
            }
        };
        if let Some((depth, u, v, _)) = view.continuous(p.point, p.altitude) {
            let (_, sx, sy, _) = view.project(p.point, p.altitude).unwrap();
            assert!(
                (u - f64::from(sx)).abs() < 1.0 && (v - f64::from(sy)).abs() < 1.0,
                "snap {id}"
            );
            let point = json!({
                "kind":kind, "xyz":[p.point.x,p.point.z,p.altitude], "uv":[u,v],
                "pixel":[sx,sy], "depth":depth, "pose":format!("{:?}",p.object)
            });
            assert!(
                tracks.insert(id.clone(), point).is_none(),
                "duplicate anchor {id}"
            );
        }
    }
    let landmarks: Vec<_> = scene
        .district
        .landmarks
        .iter()
        .map(|spot| {
            json!({
                "kind": spot.kind.name(),
                "x": spot.x,
                "radius": spot.radius,
                "distance": (spot.x - scene.pose.point.x).abs()
            })
        })
        .collect();
    json!({
        "tracks":tracks,"layouts":scene.district.layouts,"visit":scene.visit,"railway":scene.district.railway,"camera":scene.director,"active":active,
        "weather":format!("{:?}",scene.weather),"light":[scene.light.horizon,scene.light.water],
        "encounter":scene.passing_train,
        "passing_bounds":scene.passing_train.filter(|_| view.broadside && scene.mode == Mode::Train).map(|x| view.passing_bounds(&scene.district,&x)),
        "train_x":scene.pose.point.x,"landmarks":landmarks,
        "observer":{"x":scene.pose.point.x,"z":scene.pose.point.z,
            "heading":scene.pose.heading,"ground":scene.observer().ground_meters,
            "speed":scene.pose.speed,"mode":scene.mode},
        "pose":format!("{:?}",scene.pose)
    })
}

// Inclusive output coordinates after all foreground passes and scaling.
// Count strong RGB differences separately from barely visible contributions.
fn footprint(full: &[u8], omitted: &[u8], width: usize) -> Value {
    assert_eq!(full.len(), omitted.len());
    let mut bounds: Option<[usize; 4]> = None;
    let mut pixels = 0;
    let mut strong = 0;
    for (i, (a, b)) in full
        .chunks_exact(3)
        .zip(omitted.chunks_exact(3))
        .enumerate()
    {
        if a == b {
            continue;
        }
        let (x, y) = (i % width, i / width);
        let edge = bounds.get_or_insert([x, y, x, y]);
        edge[0] = edge[0].min(x);
        edge[1] = edge[1].min(y);
        edge[2] = edge[2].max(x);
        edge[3] = edge[3].max(y);
        pixels += 1;
        if a.iter().zip(b).any(|(l, r)| l.abs_diff(*r) >= 16) {
            strong += 1;
        }
    }
    json!({"bounds":bounds,"pixels":pixels,"strong":strong})
}

// Inspect a 31-second interval at one-second spacing. Compare the full
// composite to the same scene without its water pass, including occluders.
fn opening(world: &mut World) -> Value {
    use windowseat::world::LandmarkKind;
    let seed = world.seed;
    let region = world.region;
    let mut ride = Ride {
        seed,
        region,
        camera: Camera::Window,
        minutes: 540.,
        weather: Weather::Clear,
        ..Ride::default()
    };
    let spot = (0..32)
        .flat_map(|n| {
            world.leg_landmarks(
                &transport::station(seed, region, n),
                &transport::station(seed, region, n + 1),
            )
        })
        .find(|l| matches!(l.kind, LandmarkKind::Bridge | LandmarkKind::Lake));
    let Some(spot) = spot else { return Value::Null };
    let center = transport::train_time_at(seed, region, spot.x);
    let mut renderer = Renderer::new(&ride, true);
    let (mut full, mut dry) = (Vec::new(), Vec::new());
    let mut streak = 0;
    let mut longest = 0;
    let mut streak_start = 0;
    let mut longest_start = 0;
    let mut counts = Vec::new();
    let mut water = Vec::new();
    for offset in -15..=15 {
        ride.elapsed = center + f64::from(offset);
        let scene = Scene::sample(world, &ride);
        renderer.layers.water = true;
        renderer.frame_scene(&ride, &scene, 320, 180, &mut full);
        renderer.layers.water = false;
        renderer.frame_scene(&ride, &scene, 320, 180, &mut dry);
        let visible = footprint(&full, &dry, 320);
        let count = visible["pixels"].as_u64().unwrap() as usize;
        water.push(visible);
        counts.push(count);
        if count < WATER_VISIBILITY_LIMIT {
            if streak == 0 {
                streak_start = offset;
            }
            streak += 1;
            if streak > longest {
                longest = streak;
                longest_start = streak_start;
            }
        } else {
            streak = 0;
        }
    }
    json!({"at":center,"camera":"window","threshold_pixels":WATER_VISIBILITY_LIMIT,
        "blocked_samples":longest,"blocked_start":center+f64::from(longest_start),
        "blocked_end":center+f64::from(longest_start+longest),"sample_seconds":1,"water_pixels":counts,"water_footprints":water})
}

// Replay each Shore observer after eviction and a backward seek. Compare
// complete frames as well as anchors, including one intermediate 60 Hz tick.
fn shore(seed: u64, region: Region, mode: Mode) -> Value {
    let mut ride = Ride {
        seed,
        region,
        mode,
        landscape: Landscape::Shore,
        camera: Camera::Landscape,
        elapsed: 14.0,
        minutes: 540.0,
        weather: Weather::Clear,
        ..Ride::default()
    };
    let mut world = World::for_ride(&ride);
    let mut renderer = Renderer::new(&ride, true);
    let scene = Scene::sample(&mut world, &ride);
    let x = scene.pose.point.x;
    verify(&mut world, x);
    let anchors = trace(&scene, ride.camera);
    let mut first = Vec::new();
    renderer.frame_scene(&ride, &scene, 320, 180, &mut first);
    let mut rgb = Vec::new();
    let mut changes = Vec::new();
    for tick in [1, 2, 0] {
        ride.elapsed = 14.0 + f64::from(tick) / 60.0;
        if tick == 0 {
            world.load(x + 20.0 * CHUNK);
        }
        let next = Scene::sample(&mut world, &ride);
        renderer.frame_scene(&ride, &next, 320, 180, &mut rgb);
        if tick == 0 {
            assert_eq!(anchors, trace(&next, ride.camera));
            assert!(first == rgb, "Shore replay {region} {seed} {mode}");
        } else {
            changes.push(footprint(&first, &rgb, 320));
        }
    }
    json!({"at":14,"changes_from_start":changes})
}

fn sweep(n: u64) {
    for &region in Region::ALL {
        for seed in 0..n {
            let mut w = World::new(seed, region);
            let mut samples = Vec::new();
            for i in 1..=12 {
                let at = i as f64 * 85.;
                let x = transport::journey(seed, region, at).x;
                let x = (x / CHUNK).round() * CHUNK;
                let data = verify(&mut w, x);
                let b = w.geography().section(x);
                assert!(b.opposite > b.shore);
                let scene = Scene::sample(
                    &mut w,
                    &Ride {
                        region,
                        seed,
                        elapsed: at,
                        ..Ride::default()
                    },
                );
                let a = trace(&scene, Camera::Landscape);
                w.load(x + CHUNK * 20.);
                let other = Scene::sample(
                    &mut w,
                    &Ride {
                        region,
                        seed,
                        elapsed: at,
                        ..Ride::default()
                    },
                );
                assert_eq!(a, trace(&other, Camera::Landscape));
                let next = Scene::sample(
                    &mut w,
                    &Ride {
                        region,
                        seed,
                        elapsed: at + 1. / 30.,
                        ..Ride::default()
                    },
                );
                let after = trace(&next, Camera::Landscape);
                let mut silhouettes = BTreeMap::new();
                let mut blocked = [false; 48];
                let mut peak = 0.0_f64;
                let mut count = 0;
                for (id, v) in a["tracks"].as_object().unwrap() {
                    let u = v["uv"][0].as_f64().unwrap();
                    let y = v["uv"][1].as_f64().unwrap();
                    if !(0.0..480.).contains(&u) || !(0.0..270.).contains(&y) {
                        continue;
                    }
                    count += 1;
                    let kind = v["kind"].as_str().unwrap();
                    if matches!(kind, "house" | "tower" | "tree") {
                        *silhouettes.entry(kind).or_insert(0) += 1;
                        if v["depth"].as_f64().unwrap() < 350. {
                            blocked[(u / 10.) as usize] = true;
                        }
                    }
                    if let Some(new) = after["tracks"].get(id) {
                        let projected = new["uv"][0].as_f64().unwrap() - u;
                        let snapped =
                            new["pixel"][0].as_f64().unwrap() - v["pixel"][0].as_f64().unwrap();
                        let residual = (projected - snapped).abs();
                        assert!(residual <= 1.0, "motion {id}");
                        peak = peak.max(residual);
                    }
                }
                samples.push(json!({"at":at,"anchors":count,"repeat":silhouettes.values().max().copied().unwrap_or(0),
                    "blocked_bins":blocked.iter().filter(|b|**b).count(),"snap_error":peak,
                    "candidates":data["features"].as_object().unwrap().len()}));
            }
            println!(
                "{}",
                json!({"seed":seed,"world":region,"samples":samples,"opening":opening(&mut w),
                    "shore":{"cycle":shore(seed,region,Mode::Cycle),"lookout":shore(seed,region,Mode::Lookout)}})
            );
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let arg = std::env::args().nth(1).unwrap();
    if arg == "events" {
        let seed = std::env::args().nth(2).unwrap().parse()?;
        let region = std::env::args().nth(3).unwrap().parse().unwrap();
        let world = World::new(seed, region);
        let mut ride = Ride {
            seed,
            region,
            weather: std::env::args()
                .nth(4)
                .unwrap_or_else(|| "clear".to_string())
                .parse()
                .unwrap(),
            camera: Camera::Director,
            ..Ride::default()
        };
        let number = std::env::args()
            .nth(5)
            .map(|s| s.parse())
            .transpose()?
            .unwrap_or(1);
        let stop = transport::station(seed, region, number);
        let mut events = json!({"arrival":stop.arrival,"departure":stop.arrival+stop.dwell,
            "station":stop.arrival+stop.dwell/2., "number":number,"name":stop.name,
            "x":stop.x,"generation":GENERATION});
        for i in 1..1800 {
            ride.elapsed = i as f64;
            let shot = windowseat::director::decision(&ride, &world);
            if shot.start > 0.
                && events["dissolve"].is_null()
                && windowseat::director::composition(&ride, &world).1.is_some()
            {
                events["dissolve"] = json!(shot.start + 0.25);
            }
            if i % 187 == 15 {
                let mut climate = ride.clone();
                climate.weather = Weather::Auto;
                let a = windowseat::weather::conditions(&climate);
                climate.elapsed += 1.;
                if a != windowseat::weather::conditions(&climate) && events["weather"].is_null() {
                    events["weather"] = json!(climate.elapsed);
                }
            }
            if !events["weather"].is_null() && !events["dissolve"].is_null() {
                break;
            }
        }
        let mut tunnels = BTreeMap::new();
        for n in 0..48 {
            let a = transport::station(seed, region, n);
            let b = transport::station(seed, region, n + 1);
            for spot in world.leg_landmarks(&a, &b) {
                if let Some(t) = windowseat::world::railway::Tunnel::from_canyon(&spot) {
                    let size = if t.end - t.start < 200. {
                        "short"
                    } else {
                        "long"
                    };
                    tunnels.entry(size).or_insert_with(|| {
                        json!({
                            "geometry": t,
                            "entry": transport::leg_time_at(&a, &b, t.start),
                            "exit": transport::leg_time_at(&a, &b, t.end),
                            "bend": transport::leg_time_at(&a, &b, t.start - 620.)
                        })
                    });
                }
            }
            if tunnels.len() == 2 {
                break;
            }
        }
        events["tunnels"] = json!(tunnels);
        println!("{events}");
        return Ok(());
    }
    if arg == "sweep" {
        sweep(std::env::args().nth(2).unwrap().parse()?);
        return Ok(());
    }
    let dir = Path::new(&arg);
    let c: Case = serde_json::from_slice(&fs::read(dir.join("manifest.json"))?)?;
    assert!(c.schema == 1 && c.generation == GENERATION);
    let [width, height] = c.size;
    assert!(matches!(c.size, [320, 180] | [480, 270]) && c.fps > 0 && c.frames > 0);
    assert!(
        c.times.is_empty()
            || (c.times.len() == c.frames as usize
                && c.times.iter().all(|t| t.is_finite() && t.abs() <= 1e12))
    );
    let mut ride = Ride {
        seed: c.seed,
        region: c.world,
        camera: c.camera,
        mode: c.mode,
        landscape: c.landscape,
        weather: c.weather,
        minutes: c.minutes,
        elapsed: c.start,
        ..Ride::default()
    };
    let mut engine = Engine::new(&ride);
    let mut world = World::for_ride(&ride);
    let mut art = Renderer::new(&ride, c.cache);
    let on = |name: &str| c.layers.iter().any(|s| s == name);
    art.layers = Layers {
        terrain: on("terrain"),
        water: on("water"),
        vegetation: on("vegetation"),
        structures: on("structures"),
        moving: on("moving"),
        atmosphere: on("atmosphere"),
        carriage: on("carriage"),
    };
    let mut map = DiagnosticRenderer::default();
    let mut rgb = Vec::new();
    let mut last: Vec<u8> = Vec::new();
    let initial = ride.pose();
    for tick in 0..c.frames {
        let t = c
            .times
            .get(tick as usize)
            .copied()
            .unwrap_or(c.start + tick as f64 / c.fps as f64);
        engine.advance(&mut ride, t);
        for &(at, turn, gas) in &c.inputs {
            if at == tick {
                ride.steer(turn, gas);
            }
        }
        let pose = if c.freeze == "camera" {
            initial
        } else {
            ride.pose()
        };
        let x = pose.point.x;
        let start = Instant::now();
        if !c.cache {
            world = World::for_ride(&ride);
        }
        world.load(x);
        let load_elapsed = start.elapsed();
        let load = load_elapsed.as_micros();
        let mut row = json!({"tick":tick,"time":t,"x":x,"speed":pose.speed});
        if c.mode == Mode::Train {
            let train = ride.train();
            row["acceleration"] = json!(train.acceleration);
            row["jerk"] = json!(train.jerk);
            row["inverse"] = json!(transport::train_time_at(c.seed, c.world, x));
        }
        let mut timing =
            json!({"load_us":load,"load_ns":load_elapsed.as_nanos(),"chunks":world.count()});
        assert!(world.count() <= CACHE_LIMIT);
        if c.stage == "world" {
            row["world"] = verify(&mut world, x);
        } else {
            let mut sample = ride.clone();
            if c.freeze == "animation" {
                sample.elapsed = c.start;
            }
            let start = Instant::now();
            let mut scene = Scene::sample_at_pose(&mut world, &sample, pose);
            timing["sample_us"] = json!(start.elapsed().as_micros());
            timing["sample_ns"] = json!(start.elapsed().as_nanos());
            row["scene"] = trace(&scene, c.camera);
            if c.stage == "pixels" || c.stage == "motion" {
                if c.passes {
                    art.capture_passes();
                }
                let start = Instant::now();
                art.frame_scene(&ride, &scene, width, height, &mut rgb);
                timing["draw_us"] = json!(start.elapsed().as_micros());
                timing["draw_ns"] = json!(start.elapsed().as_nanos());
                if c.stage == "motion" && !last.is_empty() {
                    let delta: u64 = rgb
                        .iter()
                        .zip(&last)
                        .map(|(a, b)| u64::from(a.abs_diff(*b)))
                        .sum();
                    row["mean_delta"] = json!(delta as f64 / rgb.len() as f64);
                }
                row["changed"] = json!(rgb
                    .chunks_exact(3)
                    .zip(last.chunks_exact(3))
                    .filter(|(a, b)| a != b)
                    .count());
                last.clone_from(&rgb);
                png(&dir.join(format!("{tick}.png")), width, height, &rgb)?;
                if c.passes {
                    let mut passes = Vec::new();
                    for (i, (name, bytes)) in art.take_passes().into_iter().enumerate() {
                        let label = format!("{i:02}-{name}");
                        png(&dir.join(format!("{tick}-{label}.png")), 480, 270, &bytes)?;
                        passes.push(label);
                    }
                    row["passes"] = json!(passes);
                    let original = art.layers;
                    let mut coverage = BTreeMap::new();
                    for name in &c.layers {
                        art.layers = original;
                        match name.as_str() {
                            "terrain" => art.layers.terrain = false,
                            "water" => art.layers.water = false,
                            "vegetation" => art.layers.vegetation = false,
                            "structures" => art.layers.structures = false,
                            "moving" => art.layers.moving = false,
                            "atmosphere" => art.layers.atmosphere = false,
                            "carriage" => art.layers.carriage = false,
                            _ => panic!("invalid layer"),
                        }
                        art.frame_scene(&ride, &scene, width, height, &mut rgb);
                        let mut count = 0;
                        for (pixel, full) in rgb.chunks_exact_mut(3).zip(last.chunks_exact(3)) {
                            if pixel != full {
                                count += 1;
                                pixel.fill(255);
                            } else {
                                pixel.fill(0);
                            }
                        }
                        coverage.insert(name, count);
                        png(&dir.join(format!("{tick}-{name}.png")), width, height, &rgb)?;
                    }
                    row["coverage"] = json!(coverage);
                    art.layers = original;
                }
                if c.stage == "motion" {
                    // Restore the exact ordering before measuring the next subject.
                    // A zero footprint distinguishes full occlusion from no actor.
                    let mut subjects = BTreeMap::new();
                    for i in 0..scene.objects.len() {
                        let id = match scene.objects[i].object {
                            Object::Ferry(_, key) => format!("ferry-{key}"),
                            Object::Station(j) => format!("station-{}", scene.stations[j].number),
                            _ => continue,
                        };
                        if row["scene"]["tracks"].get(&id).is_none() {
                            continue;
                        }
                        if c.station_masks {
                            if let Object::Station(j) = scene.objects[i].object {
                                // Keep post, panel and spacing. Only the ink changes, so rain,
                                // foreground objects, glass and frame all affect the final mask.
                                let blank = " ".repeat(scene.stations[j].name.chars().count());
                                let name = std::mem::replace(&mut scene.stations[j].name, blank);
                                art.frame_scene(&ride, &scene, width, height, &mut rgb);
                                scene.stations[j].name = name;
                                row["lettering"][&id] = footprint(&last, &rgb, width as usize);
                                for (p, q) in rgb.chunks_exact_mut(3).zip(last.chunks_exact(3)) {
                                    p.fill(if p != q { 255 } else { 0 });
                                }
                                png(
                                    &dir.join(format!("{tick}-{id}-ink.png")),
                                    width,
                                    height,
                                    &rgb,
                                )?;
                            }
                        }
                        let subject = scene.objects.remove(i);
                        art.frame_scene(&ride, &scene, width, height, &mut rgb);
                        scene.objects.insert(i, subject);
                        subjects.insert(id.clone(), footprint(&last, &rgb, width as usize));
                        if c.station_masks && id.starts_with("station-") {
                            for (p, q) in rgb.chunks_exact_mut(3).zip(last.chunks_exact(3)) {
                                p.fill(if p != q { 255 } else { 0 });
                            }
                            png(&dir.join(format!("{tick}-{id}.png")), width, height, &rgb)?;
                        }
                    }
                    row["subjects"] = json!(subjects);
                }
                map.frame(&scene, width, height, &mut rgb);
                png(&dir.join(format!("{tick}-map.png")), width, height, &rgb)?;
            }
        }
        fs::write(dir.join(format!("{tick}.json")), serde_json::to_vec(&row)?)?;
        println!("{timing}");
    }
    Ok(())
}
