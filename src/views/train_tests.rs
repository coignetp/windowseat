use super::*;
use crate::{
    presets::Camera,
    projection::View,
    simulation::Ride,
    transport::station,
    world::{station::Size, station_layout, World},
};

#[test]
fn all_station_names_survive_panel_downsampling() {
    let mut names = std::collections::BTreeSet::new();
    for &region in Region::ALL {
        let generated = (0..2000)
            .map(|seed| station(seed, region, 2).name)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(generated.len(), 48);
        names.extend(generated);
        for number in [0, 1] {
            names.insert(station(1984, region, number).name);
        }
    }
    let mut canvas = Canvas::new();
    let mut scaled = vec![];
    for name in names {
        draw_panel(
            &mut canvas,
            &name,
            "LATCHED",
            None,
            rgb(0xffcc88),
            rgb(0x101010),
        );
        canvas.scale_into(320, 180, &mut scaled);
        let mut reference = Canvas::new();
        crate::sprites::lettering(&mut reference, 0, 2, &name, [255; 3], 1.);
        let start = 160 - name.chars().count() * 2;
        assert!(start >= 122);
        for y in 0..7 {
            for x in 0..name.chars().count() * 4 {
                let at = ((y + 6) * 320 + start + x) * 3;
                assert_eq!(
                    scaled[at..at + 3] == rgb(0xfff0cc),
                    reference.pixels[y * WIDTH as usize + x] == [255; 3],
                    "{name} {x} {y}"
                );
            }
        }
    }
}

#[test]
fn panel_tracks_hud_and_exterior_in_both_time_directions() {
    for halt in [true, false] {
        let stop = (0..1000)
            .map(|seed| station(seed, Region::Komorebi, 2))
            .find(|s| {
                if halt {
                    station_layout(s).size == Size::Halt && s.dwell < 20.
                } else {
                    s.dwell > 36. && station_layout(s).size == Size::Major
                }
            })
            .unwrap();
        let mut ride = Ride {
            seed: stop.seed,
            train_offset: 142.,
            camera: Camera::Exterior,
            ..Ride::default()
        };
        let mut world = World::for_ride(&ride);
        let a = stop.arrival;
        let d = a + stop.dwell;
        let transitions = [
            (a, Phase::Opening, "OPENING"),
            (a + 0.8, Phase::Alighting, "OPEN"),
            (a + 6., Phase::Waiting, "OPEN"),
            (d - 6.8, Phase::Boarding, "OPEN"),
            (d - 1.8, Phase::Closing, "CLOSING"),
            (d - 1., Phase::Latched, "LATCHED"),
            (d, Phase::Away, "NEXT"),
        ];
        for fps in [30., 60.] {
            let mut previous = (Phase::Approach, "NEXT");
            let mut names = vec![];
            for (t, phase, label) in transitions {
                for tick in [-1., 0., 1.] {
                    ride.elapsed = t + tick / fps - ride.train_offset;
                    let scene = Scene::sample(&mut world, &ride);
                    let hud = ride.train();
                    let (name, state, served) = stop_panel(&scene).unwrap();
                    names.push(name.to_owned());
                    assert_eq!(
                        name,
                        if hud.dwell_left > 0. {
                            &hud.current.name
                        } else {
                            &hud.next.name
                        }
                    );
                    let visit = scene.visit.as_ref().unwrap();
                    assert_eq!(
                        (visit.phase, state),
                        if tick < 0. { previous } else { (phase, label) }
                    );
                    let view = View::new(scene.pose, ride.mode, ride.camera, &scene.district);
                    let mut frame = Canvas::new();
                    let x = scene.pose.point.x;
                    train_body(&mut frame, &scene, &view, scene.light, x, 219, true);
                    draw_panel(&mut frame, name, state, served, [255; 3], [0; 3]);
                    let mut active = 0;
                    for i in 0..6 {
                        let lamp = frame.pixels[3 * WIDTH as usize + 246 + i * 9];
                        if visit.doors[i].active {
                            active += 1;
                            let col = view.track_x(crate::boarding::door_x(x, i));
                            assert_eq!(lamp, frame.pixels[(177 * WIDTH + col) as usize]);
                            assert_ne!(lamp, rgb(0x475161));
                        } else {
                            assert_eq!(lamp, rgb(0x475161));
                        }
                    }
                    assert_eq!(
                        active,
                        if served.is_none() {
                            0
                        } else if halt {
                            5
                        } else {
                            6
                        }
                    );
                }
                previous = (phase, label);
            }
            names.dedup();
            assert_eq!(names.len(), 2);
        }
        ride.elapsed = d - 2. - ride.train_offset;
        let paused = Scene::sample(&mut world, &ride);
        assert_eq!(
            stop_panel(&paused),
            stop_panel(&Scene::sample(&mut world, &ride))
        );
        assert_eq!(stop_panel(&paused).unwrap().1, "OPEN");
        ride.change_mode(Mode::Walk);
        ride.elapsed += 2.;
        ride.change_mode(Mode::Train);
        assert_ne!(ride.train_offset, 0.);
        let scene = Scene::sample(&mut world, &ride);
        let hud = ride.train();
        assert_eq!(
            stop_panel(&scene).unwrap().0,
            if hud.dwell_left > 0. {
                hud.current.name
            } else {
                hud.next.name
            }
        );
    }
}

#[test]
fn window_patterns_survive_camera_changes_and_return_visits() {
    let mut ride = Ride::default();
    let mut world = World::for_ride(&ride);
    let pattern = |scene: &Scene| {
        std::array::from_fn::<_, 3, _>(|car| {
            std::array::from_fn::<_, 5, _>(|window| occupied(scene.seed, car, window))
        })
    };
    let first = pattern(&Scene::sample(&mut world, &ride));
    assert!(first.windows(2).any(|pair| pair[0] != pair[1]));
    for &camera in Camera::ALL {
        ride.camera = camera;
        for t in [800., 0.] {
            ride.elapsed = t;
            assert_eq!(pattern(&Scene::sample(&mut world, &ride)), first);
        }
    }
}

#[test]
fn fittings_preserve_the_clear_opening_during_travel() {
    let ride = Ride::default();
    let mut scene = Scene::sample(&mut World::for_ride(&ride), &ride);
    for &region in Region::ALL {
        scene.district.region = region;
        for tick in 0..32 {
            scene.seconds = tick as f64 / 6.;
            scene.train_acceleration = if tick < 16 { -1.5 } else { 1.5 };
            let [a, b] = [[0; 3], [255; 3]].map(|background| {
                let mut c = Canvas::new();
                c.pixels.fill(background);
                carriage(&mut c, &scene);
                c.pixels
            });
            let clear = |x: usize, y: usize| a[y * 480 + x] != b[y * 480 + x];
            for y in [80, 100, 130] {
                assert_eq!(
                    (0..480).filter(|&x| clear(x, y)).collect::<Vec<_>>(),
                    (84..396).collect::<Vec<_>>()
                );
            }
            for (x, y) in [(84, 184), (395, 184), (240, 198), (285, 223), (240, 12)] {
                assert!(!clear(x, y));
            }
        }
    }
}
