use crate::palette::Material;
use crate::pixels::{mix, rgb, Canvas, HEIGHT, WIDTH};
use crate::presets::{Camera, Region};
use crate::projection::View;
use crate::random::{hash, unit};
use crate::scene::District;
use crate::sky::{Light, HORIZON};
use crate::world::{noise, smooth, CatenaryPole, LandmarkKind};

pub fn ridges(c: &mut Canvas, district: &District, route_x: f64, panorama: f64, light: Light) {
    if district.region == Region::Cyberpunk {
        cyberpunk_skyline(c, district.map.key, panorama, light);
        return;
    }
    let lift = match district.region {
        Region::Komorebi => 6.0,
        Region::Alpine => 54.0,
        Region::Nordlys => 43.0,
        Region::Cyberpunk => 8.0,
    };
    let materials = [
        Material::MountainFar,
        Material::MountainMiddle,
        Material::MountainNear,
    ];
    let key = district.map.key;
    let land = 1.0 - f64::from(district.water(route_x));
    let canyon = district
        .landmarks
        .iter()
        .copied()
        .filter(|spot| spot.kind == LandmarkKind::Canyon)
        .map(|spot| 1.0 - smooth((route_x - spot.x).abs() / (spot.radius + 530.0)))
        .fold(0.0, f64::max);
    for (layer, material) in materials.into_iter().enumerate() {
        let layer = layer as f64;
        let depth = 0.62 - layer as f32 * 0.20;
        let base = district.region.material(material);
        let color = light.haze(
            mix(
                mix(base, rgb(0x9d665a), canyon as f32 * 0.52),
                rgb(0x273452),
                light.night * 0.52,
            ),
            depth,
        );
        let direct = light.sunlight * (1.0 - light.cover * 0.62) * (1.0 - light.fog * 0.48);
        let meters_per_pixel = 21.0 - layer * 7.0;
        let mut profile = Vec::with_capacity(WIDTH as usize);
        for px in 0..WIDTH {
            let position = panorama - (f64::from(px) - 240.0) * meters_per_pixel;
            let key = key ^ ((layer as u64 + 1) * 32467);
            let mass = noise(key, position / (1900.0 - layer * 460.0));
            let small = noise(key ^ 292, position / (420.0 - layer * 79.0));
            let rough = noise(key ^ 71, position / (60.0 - layer * 13.0));
            let base = 139.0 + layer * 2.0;
            let relief = (mass * (30.0 + lift * (1.0 - layer * 0.13))
                + small * (9.0 + lift * 0.08)
                + rough * 7.0
                + land * layer * 11.0)
                * if layer > 1.0 { 0.57 + land * 0.50 } else { 1.0 };
            let height = 18.0 - layer * 4.0 + relief * 0.72;
            // Shape the silhouette in panorama coordinates so it travels with its layer.
            let height = match district.region {
                Region::Alpine if layer < 2.0 => {
                    let crest = 1.0 - (noise(key ^ 811, position / 680.0) * 2.0 - 1.0).abs();
                    height + (crest * 24.0 - 9.0) * (1.0 - layer * 0.35)
                }
                Region::Nordlys => {
                    let inlet = smooth(noise(key ^ 921, position / 880.0));
                    height * (1.0 - inlet * (0.25 + layer * 0.24))
                }
                _ => height,
            };
            let ledges = ((mass * 44.0 + small * 12.0) / 7.0).floor() * 7.0;
            let y = base - height - canyon * ledges;
            profile.push((y, height, small));
        }
        for px in 0..WIDTH {
            let (y, height, small) = profile[px as usize];
            let y = y as i32;
            let floor = HORIZON + 8 + (layer * 2.0) as i32;
            let left = profile[px.saturating_sub(4).max(0) as usize].0;
            let right = profile[(px + 4).min(WIDTH - 1) as usize].0;
            // Screen x moves toward decreasing sample coordinates in this layered panorama.
            // Use the profile slope and world sun direction to light the face
            // that points toward the sun consistently in every camera.
            let slope = (right - left) as f32 / (8.0 * (21.0 - layer * 7.0) as f32);
            let facing = (-slope * light.sun_direction.0 * 32.0).clamp(-1.0, 1.0);
            let air = if facing >= 0.0 {
                light.horizon
            } else {
                light.dusk
            };
            let lit = mix(color, air, facing.abs() * direct * 0.24);
            let rim = mix(lit, light.peach, 0.11 + depth / 8.0);
            c.rect(px, y, 1, floor - y, lit);
            c.dot(px, y, rim);
            if lift > 30.0 && height > 55.0 && layer < 1.5 {
                let snow = light.haze(
                    district.region.material(Material::MountainSnow),
                    depth * 0.70,
                );
                let snow_depth = if district.region == Region::Alpine {
                    (height - 51.0) * (0.56 + small * 0.36)
                } else {
                    (height - 53.0) * (0.45 + small * 0.42)
                };
                c.rect(
                    px,
                    y,
                    1,
                    snow_depth as i32,
                    mix(
                        lit,
                        mix(snow, air, facing.abs() * direct * 0.16),
                        smooth((height - 55.0) / 5.0) as f32,
                    ),
                );
            }
            if (px - (panorama / meters_per_pixel).round() as i32) % 4 == 0 {
                c.dot(px, y + 3 + (small * 9.0) as i32, mix(lit, rim, 0.49));
            }
        }
    }
}

fn cyberpunk_skyline(c: &mut Canvas, key: u64, x: f64, light: Light) {
    for y in 103..HORIZON + 12 {
        let rise = 1.0 - (y - 103) as f32 / 47.0;
        let glow = mix(rgb(0x39263f), rgb(0xc65383), light.night * 0.72 + 0.24);
        for px in 0..WIDTH {
            c.blend(px, y, glow, rise * 0.33);
        }
    }
    let layers = [
        (26.0, 174.0, 38.0, 34.0, 0x4b304a, 0.58),
        (17.0, 161.0, 58.0, 55.0, 0x3c2842, 0.72),
        (11.0, 148.0, 78.0, 72.0, 0x2d2039, 0.86),
    ];
    for (layer, (meters_per_pixel, baseline, min_height, height_span, base_color, haze)) in
        layers.into_iter().enumerate()
    {
        for px in 0..WIDTH {
            let world_x = x - (f64::from(px) - f64::from(WIDTH) / 2.0) * meters_per_pixel;
            let lot_width = 140.0 + unit(key ^ (layer as u64 * 781 + 19)) as f64 * 170.0;
            let lot = (world_x / lot_width).floor() as i64;
            let lot_key = crate::random::hash(key ^ lot as u64 ^ (layer as u64 * 0x7d31));
            let local = (world_x - lot as f64 * lot_width) / lot_width;
            let building_width = 0.68 + f64::from(unit(lot_key ^ 5)) * 0.28;
            if local > building_width {
                continue;
            }
            // Sample once per lot to keep roofs level across a district's height gradient.
            let cluster = noise(key ^ 0x917, lot as f64 / 3.5);
            let height = (min_height + f64::from(unit(lot_key ^ 14)) * height_span)
                * (0.58 + cluster * 0.48);
            let setback = (local / building_width - 0.5).abs();
            let height = if layer > 0 && lot_key & 3 == 0 {
                height
                    + if setback < 0.18 {
                        14.0
                    } else if setback < 0.34 {
                        7.0
                    } else {
                        0.0
                    }
            } else {
                height
            };
            let top = (baseline - height) as i32;
            let base = baseline as i32;
            let wall = light.haze(
                mix(rgb(base_color), rgb(0x301f38), light.night * 0.38),
                haze,
            );
            c.rect(px, top, 1, base - top, wall);
            let floor = ((f64::from(base - top) / 5.0).floor() as i32).max(1);
            for room in 0..floor {
                let room_key = crate::random::hash(lot_key ^ room as u64 * 0x9e37);
                let occupancy = unit(room_key ^ 31);
                let dusk = (light.night * 0.76 + light.cover * 0.18).clamp(0.0, 1.0);
                let column = (world_x / meters_per_pixel).floor() as i64;
                if occupancy < dusk * 0.72 && (column + i64::from(room)) % 4 != 0 {
                    let color = match room_key % 5 {
                        0 => rgb(0xe766a5),
                        1 => rgb(0xb279dc),
                        _ => rgb(0xf0b66f),
                    };
                    let intensity = smooth(f64::from(dusk * 0.72 - occupancy) / 0.045);
                    c.blend(
                        px,
                        base - room * 5 - 2,
                        light.haze(color, haze * 0.45),
                        intensity as f32,
                    );
                }
            }
            if lot_key % 7 == 0 && (0.34..0.48).contains(&local) && light.night > 0.14 {
                let sign = if lot_key & 1 == 0 { 0xf13b91 } else { 0xf58248 };
                let intensity = smooth(f64::from(light.night - 0.14) / 0.10) as f32;
                c.layer((px, top + 7, 9, 14), intensity, |c| {
                    c.rect(px, top + 7, 9, 14, light.haze(rgb(sign), haze * 0.12));
                    c.rect(px + 1, top + 9, 6, 2, rgb(0xffd894));
                    c.rect(px + 2, top + 15, 5, 2, rgb(0xffd894));
                });
            }
            if (lot_key >> 7) % 6 == 0 && local < 0.12 {
                c.rect(px, top - 4, 1, 4, light.haze(rgb(0xf078b4), haze * 0.4));
            }
        }
    }
}

pub fn cyberpunk_flyers(c: &mut Canvas, key: u64, route_x: f64, seconds: f64, light: Light) {
    for index in 0..5u64 {
        let id = hash(key ^ index.wrapping_mul(0x9e37_79b9));
        let speed = 19.0 + f64::from(unit(id ^ 11)) * 27.0;
        let origin = (id % 12_000) as f64 - 6_000.0;
        let world_x = origin + seconds * speed;
        let px = (f64::from(WIDTH) / 2.0 + (world_x - route_x) * 0.075).round() as i32;
        if !(-32..WIDTH + 32).contains(&px) {
            continue;
        }
        let y = 52 + ((id >> 13) % 70) as i32;
        let pink = id % 4 != 0;
        let hull = light.haze(rgb(if pink { 0x8e476f } else { 0x624b79 }), 0.08);
        let lamp = rgb(if pink { 0xffbc70 } else { 0xff7cbd });
        c.line(
            (px - 22, y + 3),
            (px - 5, y + 1),
            light.haze(rgb(if pink { 0xe14a93 } else { 0xa66ac7 }), 0.04),
        );
        c.polygon(
            &[
                (px - 7, y + 2),
                (px - 3, y - 2),
                (px + 8, y - 1),
                (px + 13, y + 2),
                (px + 7, y + 5),
                (px - 4, y + 5),
            ],
            hull,
        );
        c.rect(px + 1, y - 1, 5, 2, rgb(0x28364a));
        c.dot(px + 10, y + 2, lamp);
        c.dot(px - 4, y + 5, light.haze(rgb(0xf05c9d), 0.05));
    }
}

pub fn poles(
    c: &mut Canvas,
    poles: &[CatenaryPole],
    district: &crate::scene::District,
    view: &View,
    light: Light,
    camera: Camera,
) {
    let dark = mix(
        district.region.material(Material::UtilityShadow),
        rgb(0x151a2e),
        light.night,
    );
    let top = mix(dark, light.peach, 0.18);
    let mut supports = Vec::new();
    use crate::world::railway::MAST_HEIGHT;
    if view.broadside {
        // Keep both neighbours for spans crossing the edge of the frame.
        for pole in poles {
            let lateral = district.railway.main(pole.point.x).lateral(pole.point);
            let (x, base) = view.project_rail(district, pole.point).expect("broadside");
            let head = base - view.side_height(lateral, MAST_HEIGHT);
            supports.push((x, base, head, view.side_scale(lateral) as f32));
        }
    } else {
        let mut previous = None;
        for pole in poles {
            let point = pole.point;
            let ground = district
                .elevation(point, district.map.section(point.x))
                .meters;
            // Clip the incoming span before projection, even when its first
            // mast has already passed behind the driver.
            let edge = view.cab_wire_start(point.z);
            if let Some((x, height)) = previous {
                if x < edge && edge <= point.x {
                    let t = (edge - x) / (point.x - x);
                    let altitude = height + (ground - height) * t + MAST_HEIGHT;
                    let start = crate::geography::Point { x: edge, ..point };
                    if let Some((_, _, y, _)) = view.project(start, altitude) {
                        supports.push((0, 0, y, 0.0));
                    }
                }
            }
            previous = Some((point.x, ground));
            if let Some((_, x, base, scale)) = view.project(point, ground) {
                supports.push((
                    x,
                    base,
                    base - (MAST_HEIGHT as f32 * scale).round() as i32,
                    scale,
                ));
            }
        }
        supports.reverse();
    }

    // Draw the spans first so each pole cleanly covers the wire ends.
    for pair in supports.windows(2) {
        let (ax, _, ay, _) = pair[0];
        let (bx, _, by, _) = pair[1];
        let span = bx - ax;
        if span == 0 {
            continue;
        }
        let start = ax.min(bx).max(0);
        let end = ax.max(bx).min(WIDTH - 1);
        let sag_depth = (span.abs() as f32 * 0.022).min(12.0);
        for wire in [0, 5] {
            for wx in start..=end {
                let t = (wx - ax) as f32 / span as f32;
                let sag = sag_depth * 4.0 * t * (1.0 - t);
                let wy = ay as f32 + (by - ay) as f32 * t + sag;
                c.blend(wx, wy.round() as i32 + wire, dark, 0.72);
            }
        }
    }

    for (x, ground, y, scale) in supports {
        if scale == 0.0 || !(-32..WIDTH + 32).contains(&x) {
            continue;
        }
        if scale < 1.0 {
            let arm = (4.0 * scale).round().max(1.0) as i32;
            c.line((x, y), (x, ground), dark);
            c.line((x - arm, y), (x + arm, y), dark);
            continue;
        }
        let half_arm = (4.0 * scale).round().max(5.0) as i32;
        let shaft = (0.72 * scale).round().max(2.0) as i32;
        // Defocus the near bank through the glass. Keep the centre darker
        // than the edges without wiping out the shoreline behind each pole.
        if view.broadside && matches!(camera, Camera::Window | Camera::Carriage) {
            for row in y..=ground.min(crate::pixels::HEIGHT - 1) {
                c.blend(x - 1, row, dark, 0.38);
                c.blend(x, row, dark, 0.78);
                c.blend(x + 1, row, top, 0.38);
            }
        } else {
            c.rect(x - shaft / 2, y, shaft, ground - y + 1, dark);
            c.rect(x + shaft / 2, y + 4, 1, ground - y - 3, top);
        }
        c.rect(x - half_arm, y + 3, half_arm * 2, 2, dark);
        c.rect(x - half_arm + 2, y + 8, half_arm * 2 - 4, 1, top);
        for dx in [-half_arm + 2, 0, half_arm - 2] {
            c.rect(x + dx, y - 1, 2, 4, top);
            c.dot(x + dx, y - 2, mix(top, light.sun, 0.24));
        }
        c.rect(x - shaft, ground - 6, shaft * 2 + 1, 6, dark);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixels::Canvas;
    use crate::presets::{Camera, Mode};
    use crate::projection::View;
    use crate::scene::Scene;
    use crate::simulation::Ride;
    use crate::world::World;

    #[test]
    fn city_lights_fade_across_dusk_thresholds() {
        for threshold in [0.14, 0.45] {
            let frame = |night| {
                let mut light = crate::sky::Light::sunset();
                light.night = night;
                let mut c = Canvas::new();
                cyberpunk_skyline(&mut c, 1984, 420.0, light);
                cyberpunk_railway(&mut c, light, 12.0, 0.0);
                c.pixels
            };
            let before = frame(threshold - 0.0001);
            let after = frame(threshold + 0.0001);
            assert!(before
                .iter()
                .flatten()
                .zip(after.iter().flatten())
                .all(|(a, b)| a.abs_diff(*b) <= 3));
        }
    }

    #[test]
    fn cyberpunk_railway_replays_at_a_fixed_journey_time() {
        let light = crate::sky::Light::sunset();
        let mut a = Canvas::new();
        let mut b = Canvas::new();
        let mut later = Canvas::new();
        cyberpunk_railway(&mut a, light, 12.0, 0.0);
        cyberpunk_railway(&mut b, light, 12.0, 0.0);
        cyberpunk_railway(&mut later, light, 13.0, 0.0);
        assert_eq!(a.pixels, b.pixels);
        assert_ne!(a.pixels, later.pixels);
    }

    #[test]
    fn metro_and_supports_move_together_when_only_the_camera_advances() {
        let light = crate::sky::Light::sunset();
        let mut before = Canvas::new();
        let mut after = Canvas::new();
        cyberpunk_railway(&mut before, light, 20.0, 0.0);
        cyberpunk_railway(&mut after, light, 20.0, 20.0);
        for (a, b) in before
            .pixels
            .chunks(WIDTH as usize)
            .zip(after.pixels.chunks(WIDTH as usize))
        {
            assert_eq!(&a[10..], &b[..b.len() - 10]);
        }
    }

    #[test]
    fn cyberpunk_flyers_replay_from_journey_time() {
        let light = crate::sky::Light::sunset();
        let mut a = Canvas::new();
        let mut b = Canvas::new();
        let mut later = Canvas::new();
        cyberpunk_flyers(&mut a, 1984, 420.0, 12.0, light);
        cyberpunk_flyers(&mut b, 1984, 420.0, 12.0, light);
        cyberpunk_flyers(&mut later, 1984, 420.0, 13.0, light);
        assert_eq!(a.pixels, b.pixels);
        assert_ne!(a.pixels, later.pixels);
    }

    #[test]
    fn cyberpunk_skyline_is_stable_at_the_same_route_position() {
        let ride = Ride {
            region: Region::Cyberpunk,
            ..Ride::default()
        };
        let mut world = World::new(ride.seed, ride.region);
        let scene = Scene::sample(&mut world, &ride);
        let mut a = Canvas::new();
        let mut b = Canvas::new();
        ridges(&mut a, &scene.district, 420.0, 420.0, scene.light);
        ridges(&mut b, &scene.district, 420.0, 420.0, scene.light);
        assert_eq!(a.pixels, b.pixels);
    }

    #[test]
    fn bay_remains_visible_through_passing_poles() {
        for camera in [Camera::Window, Camera::Carriage] {
            let ride = Ride {
                camera,
                seed: 1984,
                elapsed: 410.741,
                region: Region::Komorebi,
                ..Ride::default()
            };
            let mut world = World::new(ride.seed, ride.region);
            let scene = Scene::sample(&mut world, &ride);
            let view = View::new(scene.pose, Mode::Train, camera, &scene.district);
            let mut a = Canvas::new();
            let mut b = Canvas::new();
            b.pixels.fill([255; 3]);
            for canvas in [&mut a, &mut b] {
                poles(
                    canvas,
                    &scene.catenary_poles,
                    &scene.district,
                    &view,
                    scene.light,
                    camera,
                );
            }
            let x = scene
                .catenary_poles
                .iter()
                .map(|p| view.project_rail(&scene.district, p.point).unwrap().0)
                .find(|x| (86..394).contains(x))
                .unwrap();
            let i = (165 * WIDTH + x) as usize;
            let transmitted = b.pixels[i][0] - a.pixels[i][0];
            assert!((45..65).contains(&transmitted));
        }
    }

    #[test]
    fn exterior_poles_follow_track_positions() {
        let ride = Ride {
            camera: Camera::Exterior,
            ..Ride::default()
        };
        let mut world = World::new(ride.seed, ride.region);
        let scene = Scene::sample(&mut world, &ride);
        let view = View::new(scene.pose, Mode::Train, Camera::Exterior, &scene.district);
        let mut canvas = Canvas::new();
        poles(
            &mut canvas,
            &scene.catenary_poles,
            &scene.district,
            &view,
            scene.light,
            ride.camera,
        );

        let mut visible = 0;
        for pole in &scene.catenary_poles {
            let (x, base) = view.project_rail(&scene.district, pole.point).unwrap();
            if !(0..WIDTH).contains(&x) {
                continue;
            }
            visible += 1;
            let at = |y| canvas.pixels[(y * WIDTH + x) as usize];
            assert_ne!(at(base), [0; 3]);
            assert_eq!(at(base + 1), [0; 3]);
            assert_ne!(
                at(base - view.side_height(-12., crate::world::railway::MAST_HEIGHT)),
                [0; 3]
            );
        }
        assert!(visible > 0);
    }
}

pub fn bridge(
    c: &mut Canvas,
    view: &crate::projection::View,
    span: std::ops::Range<i32>,
    light: Light,
    scene: &crate::scene::Scene,
) {
    use crate::world::railway::BRIDGE_SIDES;
    let region = scene.district.region;
    let shade = light.haze(region.material(Material::BridgeShadow), 0.15);
    let rail = light.haze(region.material(Material::BridgeRail), 0.18);
    let edge = |col, offset| view.side_x(view.track_at_column(col), offset).round() as i32;
    // Open maintenance grating between the outer guard and the rails.
    let near = view.rail_row(BRIDGE_SIDES[0], 0.);
    let far = view.rail_row(crate::world::railway::LOOP_OFFSET, 0.);
    let [left, right] = [span.start, span.end].map(|col| edge(col, BRIDGE_SIDES[0]));
    c.polygon(
        &[
            (left, near),
            (edge(span.start, crate::world::railway::LOOP_OFFSET), far),
            (edge(span.end, crate::world::railway::LOOP_OFFSET), far),
            (right, near),
        ],
        mix(shade, rail, 0.28),
    );
    c.rect(left, near, right - left, 2, shade);
    // Use the cab's actual post joints. Every fifth bay carries a pier.
    for placed in &scene.objects {
        let crate::scene::Object::BridgePost { next, .. } = placed.object else {
            continue;
        };
        let p = placed.point;
        let offset = scene.district.railway.main(p.x).lateral(p);
        let x = view.side_x(p.x, offset).round() as i32;
        if !(-20..WIDTH + 10).contains(&x) {
            continue;
        }
        let (_, base) = view.project_rail(&scene.district, p).unwrap();
        let (nx, ny) = view.project_rail(&scene.district, next).unwrap();
        let h = view.side_height(offset, crate::scene::BRIDGE_RAIL_HEIGHT);
        if offset > 0. {
            for row in base - h..=far {
                c.blend(x, row, shade, 0.65);
            }
            // Narrow rails only partially cover a pixel at this depth.
            for col in x..nx {
                let t = (col - x) as f32 / (nx - x) as f32;
                let row = base + (t * (ny - base) as f32).round() as i32;
                c.blend(col, row, shade, 0.6);
                c.blend(col, row - h, rail, 0.6);
            }
        } else {
            c.rect(x, base - h, 1, h + 1, shade);
            c.line((x, base - h), (nx, ny - h), rail);
        }
        if offset < 0. && ((p.x - view.track_at_column(span.start)) / 5.).round() as i64 % 5 == 0 {
            c.rect(x - 6, near + 1, 13, 3, shade);
            for dx in [-4, 4] {
                c.rect(x + dx, near + 4, 2, HEIGHT - near, shade);
                c.line((x + dx, near + 4), (x - dx, near + 24), rail);
            }
        }
    }
}

pub(crate) const METRO_PARALLAX: f64 = 0.5;

/// A separate elevated city line: viaduct, pillars and a moving metro train.
/// Its car motion follows journey time, while the infrastructure remains tied
/// to the route window rather than to individual render calls.
pub fn cyberpunk_railway(c: &mut Canvas, light: Light, seconds: f64, travel: f64) {
    let concrete = light.haze(rgb(0x463345), 0.12);
    let edge = mix(concrete, rgb(0xa17b91), 0.28);
    let rail = mix(rgb(0x332638), rgb(0xe15b9c), light.night * 0.52);
    let deck_y = 157;
    c.rect(0, deck_y, WIDTH, 9, concrete);
    c.rect(0, deck_y, WIDTH, 2, edge);
    c.rect(0, deck_y + 8, WIDTH, 2, rail);
    // The deck and cars share a depth between the skyline and near track.
    let shift = travel * METRO_PARALLAX;
    let first = (24.0 - shift).round().rem_euclid(72.0) as i32;
    for x in (first - 72..WIDTH + 3).step_by(72) {
        c.rect(x, deck_y + 9, 6, 74, concrete);
        c.rect(x - 3, 224, 12, 4, concrete);
        c.rect(x + 1, deck_y + 13, 1, 69, edge);
    }
    let car_width = 43;
    // Let the last car leave the frame before wrapping the lead car.
    let period = f64::from(WIDTH + (car_width + 3) * 4);
    let offset = (seconds * 13.0 - shift).round().rem_euclid(period) as i32 - car_width;
    for car in 0..4 {
        let x = offset - car * (car_width + 3);
        let shell = light.haze(rgb(0x87556f), 0.10);
        c.rect(x, deck_y - 15, car_width, 13, shell);
        c.rect(x + 3, deck_y - 12, car_width - 8, 5, rgb(0x243b4c));
        for window in (x + 5..x + car_width - 6).step_by(7) {
            let glow = mix(
                rgb(0xd58bad),
                rgb(0xffbd73),
                smooth((f64::from(light.night) - 0.35) / 0.20) as f32,
            );
            c.rect(window, deck_y - 11, 4, 3, glow);
        }
        c.rect(x + car_width - 2, deck_y - 8, 2, 2, rgb(0xe77db2));
    }
}
