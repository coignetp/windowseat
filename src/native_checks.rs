use super::*;
use output::Placement;
use std::hint::black_box;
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
    for generation in [0, world::GENERATION + 1] {
        value["generation"] = serde_json::json!(generation);
        let original = serde_json::to_vec(&value).unwrap();
        std::fs::write(&path, &original).unwrap();

        let error = crate::persistence::State::load(&path).err().unwrap();
        assert!(error.to_string().contains("world generation"));
        assert_eq!(std::fs::read(&path).unwrap(), original);
    }
    std::fs::remove_file(path).unwrap();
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
#[ignore = "timing suite, run in release mode"]
fn benchmark_encoding_and_packet_write() {
    use crate::output::{Encoder, Encoding, Placement};
    use std::io::Write;

    let ride = Ride::default();
    let mut renderer = Renderer::new(&ride, true);
    let mut rgb = Vec::new();
    renderer.frame(&ride, 960, 540, &mut rgb);
    let placement = Placement::fit((960, 540), (120, 60), (960, 540));
    let mut encoder = Encoder::new(Encoding::Zlib);
    measure("zlib Kitty encode 960x540", 1, |_| {
        encoder.frame(&rgb, (960, 540), placement, 2, None).unwrap();
        black_box(&encoder.packet);
    });
    let mut sink = std::io::sink();
    measure("encoded packet write 960x540", 1, |_| {
        sink.write_all(black_box(&encoder.packet)).unwrap();
    });
}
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
    println!(
        "{label:36} median {:9.2} us/op   p95 {:9.2} us/op",
        samples[15], samples[29]
    );
}

#[test]
fn shared_and_saved_journeys_replay() {
    use scene::{Object, Scene};
    let path = std::env::temp_dir().join(format!("windowseat-replay-{}.json", std::process::id()));
    for &region in presets::Region::ALL {
        for seed in [1984, 1985] {
            let station = transport::station(seed, region, 1);
            let boundary = transport::train_time_at(seed, region, 7680.);
            for elapsed in [
                boundary - 0.01,
                boundary + 0.01,
                station.arrival - 48.4,
                station.arrival,
                station.arrival + 2.,
            ] {
                let mut ride = Ride {
                    seed,
                    region,
                    camera: Camera::Director,
                    ..Ride::default()
                };
                let mut engine = Engine::new(&ride);
                let mut direct = Ride {
                    elapsed,
                    ..ride.clone()
                };
                engine.advance(&mut ride, elapsed - 0.1);
                engine.advance(&mut ride, elapsed);
                if elapsed == station.arrival + 2. {
                    for r in [&mut ride, &mut direct] {
                        r.change_mode(Mode::Walk);
                        r.steer(0.5, 0.3);
                        r.change_mode(Mode::Train);
                        assert!(persistence::moment(r).contains(" --train-offset "));
                    }
                }
                State::record(&path, &ride, false).unwrap();
                let saved = State::load(&path).unwrap().ride.unwrap();
                let sample = |r: &Ride| {
                    let mut world = world::World::new(r.seed, r.region);
                    let scene = Scene::sample(&mut world, r);
                    let keys = scene
                        .objects
                        .iter()
                        .filter_map(|p| match p.object {
                            Object::Feature(f, _) => Some((f.key, p.point, p.altitude)),
                            _ => None,
                        })
                        .collect::<Vec<_>>();
                    let mut rgb = Vec::new();
                    Renderer::new(r, false).frame_scene(r, &scene, 320, 180, &mut rgb);
                    (scene.pose.point, r.train().eta, scene.director, keys, rgb)
                };
                let expected = sample(&direct);
                assert!(expected == sample(&ride));
                assert!(expected == sample(&saved));
            }
        }
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn freight_survives_saved_and_shared_moments() {
    let path = std::env::temp_dir().join(format!("windowseat-freight-{}.json", std::process::id()));
    let mut ride = Ride {
        seed: 1,
        region: presets::Region::Komorebi,
        ..Ride::default()
    };
    let stop = transport::station(ride.seed, ride.region, 1);
    let mut world = world::World::for_ride(&ride);
    let yard = scene::District::new(&world, stop.x, &world.stations(stop.x))
        .yard
        .unwrap();
    for t in [
        yard.request - 1.,
        yard.request,
        yard.departure + 2.,
        yard.departure + 10.,
        yard.departure + 16.,
        stop.arrival,
    ] {
        ride.elapsed = t;
        State::record(&path, &ride, false).unwrap();
        let saved = State::load(&path).unwrap().ride.unwrap();
        let link = persistence::moment(&ride);
        let shared = cli::parse_args(link.split_whitespace().skip(1).map(String::from))
            .unwrap()
            .unwrap()
            .0
            .ride;
        for replay in [saved, shared] {
            assert_eq!(persistence::moment(&replay), link);
            assert_eq!(replay.train().eta, ride.train().eta);
            let scene = scene::Scene::sample(&mut world, &replay);
            assert_eq!(scene.freight, Some(yard.sample(t)));
        }
    }
    std::fs::remove_file(path).unwrap();
}
