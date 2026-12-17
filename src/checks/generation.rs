use super::{measure, transport, Mode, Region, World, CACHE_LIMIT};
use crate::world::{CHUNK, GENERATION};
use std::hint::black_box;

#[test]
fn every_registered_feature_is_emitted_by_production_generation() {
    use crate::world::FeatureKind;

    let mut emitted = std::collections::BTreeSet::new();
    for region in Region::ALL.iter().copied() {
        let mut world = World::new(1984, region);
        for chunk in -40..=40 {
            world.load_local(chunk as f64 * CHUNK);
            emitted.extend(world.features().map(|feature| feature.kind.name()));
        }
    }
    let missing: Vec<_> = FeatureKind::ALL
        .iter()
        .copied()
        .filter(|kind| !emitted.contains(kind.name()))
        .map(FeatureKind::name)
        .collect();
    assert!(
        missing.is_empty(),
        "production generation emitted no registered feature kinds: {missing:?}; \
         generation={GENERATION}, seed=1984. Replay with cargo test --locked \
         every_registered_feature_is_emitted_by_production_generation"
    );
}

#[test]
fn every_registered_landmark_is_emitted_by_production_generation() {
    use crate::world::LandmarkKind;

    let mut emitted = std::collections::BTreeSet::new();
    for region in Region::ALL.iter().copied() {
        let world = World::new(1984, region);
        for number in -128..128 {
            let from = transport::station(1984, region, number);
            let to = transport::station(1984, region, number + 1);
            emitted.extend(world.leg_landmarks(&from, &to).map(|spot| spot.kind.name()));
        }
    }
    let missing: Vec<_> = LandmarkKind::ALL
        .iter()
        .copied()
        .filter(|kind| !emitted.contains(kind.name()))
        .map(LandmarkKind::name)
        .collect();
    assert!(
        missing.is_empty(),
        "landmark catalog has no generated example for {missing:?}; \
        generation={GENERATION}, seed=1984. Replay with cargo test --locked \
        every_registered_landmark_is_emitted_by_production_generation"
    );
}

#[test]
fn geography_varies_by_seed_and_region_but_replays_by_absolute_coordinate() {
    let xs = [-12_000.0, -3_600.0, 0.0, 4_800.0, 21_600.0, 86_400.0];
    for region in Region::ALL.iter().copied() {
        let profile = |seed| {
            let map = World::new(seed, region).geography();
            xs.map(|x| {
                let section = map.section(x);
                (
                    section.shore,
                    section.opposite - section.shore,
                    section.grade,
                )
            })
        };
        let a = profile(1984);
        let b = profile(42);
        assert_ne!(a, b, "{region}: seed did not affect route geography");
        assert_eq!(
            a,
            profile(1984),
            "{region}: absolute samples changed on replay"
        );
        assert!(
            a.windows(2).any(|pair| pair[0] != pair[1]),
            "{region}: route has no regional variation"
        );
    }
    assert_ne!(
        profile_for(1984, Region::Alpine, &xs),
        profile_for(1984, Region::Nordlys, &xs)
    );
}

#[test]
fn long_landmark_progressions_are_region_specific_seeded_and_replayable() {
    let profile = |seed, region| {
        let world = World::new(seed, region);
        let mut landmarks = Vec::new();
        for number in -32..32 {
            let from = transport::station(seed, region, number);
            let to = transport::station(seed, region, number + 1);
            landmarks.extend(
                world
                    .leg_landmarks(&from, &to)
                    .map(|spot| (spot.x.to_bits(), spot.kind.name(), spot.radius.to_bits())),
            );
        }
        landmarks
    };

    for region in Region::ALL.iter().copied() {
        assert_eq!(profile(1984, region), profile(1984, region));
        assert_ne!(
            profile(1984, region),
            profile(42, region),
            "{region}: seed did not alter landmark succession"
        );
    }
    assert_ne!(
        profile(1984, Region::Alpine),
        profile(1984, Region::Nordlys)
    );
}

fn profile_for(seed: u64, region: Region, xs: &[f64; 6]) -> [(f64, f64, f64); 6] {
    let map = World::new(seed, region).geography();
    xs.map(|x| {
        let section = map.section(x);
        (
            section.shore,
            section.opposite - section.shore,
            section.grade,
        )
    })
}

// Keep a compact generation-2 reference independent of palettes and camera output.
// Include feature order because it can affect ties in placement and collisions.
#[test]
fn generation_two_layout_is_stable() {
    let mut digest = crc32fast::Hasher::new();
    for region in [Region::Komorebi, Region::Alpine, Region::Nordlys] {
        let mut world = World::new(1984, region);
        for index in [-17, 0, 9] {
            let x = f64::from(index) * CHUNK;
            world.load_local(x);
            for f in world.features() {
                digest.update(&f.key.to_le_bytes());
                digest.update(&[f.kind as u8]);
                digest.update(&f.x.to_le_bytes());
                digest.update(&f.z.to_le_bytes());
            }
            for spot in world.landmarks(x) {
                digest.update(&[spot.kind as u8]);
                digest.update(&spot.x.to_le_bytes());
                digest.update(&spot.radius.to_le_bytes());
            }
        }
    }
    assert_eq!(digest.finalize(), 2_544_977_157);
}

#[test]
fn local_and_full_generation_agree_across_seams_and_seeks() {
    for region in Region::ALL.iter().copied() {
        for seed in [0, 1984, u64::MAX] {
            let mut local = World::new(seed, region);
            let mut full = World::new(seed, region);
            for x in [
                -CHUNK - 0.01,
                -CHUNK,
                0.0,
                CHUNK - 0.01,
                71.0 * CHUNK,
                -CHUNK,
            ] {
                local.load_local(x);
                full.load(x);
                assert_eq!(local.count(), 3);
                assert_eq!(full.count(), CACHE_LIMIT);
                let expected: Vec<_> = full
                    .features()
                    .filter(|f| (f.x - x).abs() <= CHUNK)
                    .collect();
                assert!(!expected.is_empty());
                assert!(
                    local.nearby_features(x, CHUNK).eq(expected),
                    "{region} {seed} {x}"
                );
            }
        }
    }
}

#[test]
fn shuffled_chunk_visits_and_eviction_reproduce_feature_order() {
    for region in Region::ALL.iter().copied() {
        for seed in [1984, u64::MAX] {
            let mut world = World::new(seed, region);
            let mut visits: Vec<i64> = (-8..=8).collect();
            let snapshot = |world: &mut World, index: i64| {
                world.load(index as f64 * CHUNK);
                assert_eq!(world.count(), CACHE_LIMIT);
                (
                    world.features().copied().collect::<Vec<_>>(),
                    world
                        .features()
                        .filter(|feature| world.feature_accepted(feature.key))
                        .map(|feature| feature.key)
                        .collect::<std::collections::HashSet<_>>(),
                )
            };
            let reference: Vec<_> = visits.iter().map(|&i| snapshot(&mut world, i)).collect();
            visits.sort_by_key(|&i| crate::random::hash(seed ^ i as u64));
            for i in visits {
                world.load(100.0 * CHUNK);
                let actual = snapshot(&mut world, i);
                assert!(
                    reference[(i + 8) as usize] == actual,
                    "layout changed after eviction at chunk {i}, {region}, seed {seed}"
                );
            }
        }
    }
}

#[test]
fn landmarks_are_ordered_and_discoverable_from_their_coordinates() {
    for region in Region::ALL.iter().copied() {
        for seed in [0, 1984, u64::MAX] {
            let world = World::new(seed, region);
            for n in -10..10 {
                let from = transport::station(seed, region, n);
                let to = transport::station(seed, region, n + 1);
                let mut last = from.x;
                for spot in world.leg_landmarks(&from, &to) {
                    assert!(spot.x > last && spot.x < to.x && spot.radius > 0.0);
                    assert!(world.landmarks(spot.x).contains(&spot));
                    assert!((0.0..=1.0).contains(&world.water(spot.x)));
                    last = spot.x;
                }
            }
        }
    }
}

#[test]
fn travel_routes_stay_on_their_side_of_the_bank() {
    for region in Region::ALL.iter().copied() {
        let map = World::new(1984, region).geography();
        for i in -512..=512 {
            let x = f64::from(i) * 47.25;
            let section = map.section(x);
            for mode in [Mode::Train, Mode::Walk, Mode::Drive, Mode::Sail] {
                let z = section.follow(mode);
                let (min, max) = section.banks(mode);
                assert!((min..=max).contains(&z), "{region} {mode} at {x}");
                assert!(map.elevation(crate::geography::Point { x, z }).is_finite());
            }
        }
    }
}

#[test]
#[ignore = "timing suite, run in release mode"]
fn benchmark_generation() {
    for region in [Region::Komorebi, Region::Alpine, Region::Nordlys] {
        measure(&format!("{region} cold world"), 2, |i| {
            let mut world = World::new(1984, region);
            world.load(i as f64 * CHUNK);
            black_box(world);
        });
        let mut world = World::new(1984, region);
        world.load(0.0);
        measure(&format!("{region} stream one chunk"), 12, |i| {
            world.load((i + 1) as f64 * CHUNK);
            black_box(&world);
        });
        world.load(0.0);
        measure(&format!("{region} cached load + nearby"), 512, |i| {
            let x = (i as f64).rem_euclid(CHUNK);
            world.load(x);
            black_box(world.nearby_features(x, 120.0).count());
        });
    }
}
