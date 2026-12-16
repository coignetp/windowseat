use super::{measure, transport, Mode, Region, World, CACHE_LIMIT, REGIONS};
use crate::world::CHUNK;
use std::hint::black_box;

// Keep a compact generation-1 reference independent of palettes and camera output.
// Include feature order because it can affect ties in placement and collisions.
#[test]
fn generation_one_layout_is_stable() {
    let mut digest = crc32fast::Hasher::new();
    for region in REGIONS {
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
    assert_eq!(digest.finalize(), 1_337_744_135);
}

#[test]
fn local_and_full_generation_agree_across_seams_and_seeks() {
    for region in REGIONS {
        for seed in [0, 1984, u64::MAX] {
            let mut local = World::new(seed, region);
            let mut full = World::new(seed, region);
            for x in [-CHUNK - 0.01, -CHUNK, 0.0, CHUNK - 0.01, 71.0 * CHUNK, -CHUNK] {
                local.load_local(x);
                full.load(x);
                assert_eq!(local.count(), 3);
                assert_eq!(full.count(), CACHE_LIMIT);
                let expected: Vec<_> = full.features().filter(|f| (f.x - x).abs() <= CHUNK).collect();
                assert!(!expected.is_empty());
                assert!(local.nearby_features(x, CHUNK).eq(expected), "{region} {seed} {x}");
            }
        }
    }
}

#[test]
fn shuffled_chunk_visits_and_eviction_reproduce_feature_order() {
    for region in REGIONS {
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
    for region in REGIONS {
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
    for region in REGIONS {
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
    for region in [Region::Komorebi, Region::Alpine, Region::Afterglow] {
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
