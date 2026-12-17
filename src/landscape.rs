use crate::projection::View;
use crate::pixels::{mix, rgb, Canvas, WIDTH};
use crate::presets::{Camera, Region};
use crate::sky::{Light, HORIZON};
use crate::palette::Material;
use crate::scene::District;
use crate::world::{noise, smooth, CatenaryPole, LandmarkKind};

pub fn ridges(c: &mut Canvas, district: &District, x: f64, light: Light) {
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
    let land = 1.0 - f64::from(district.water(x));
    let canyon = district
        .landmarks
        .iter()
        .copied()
        .filter(|spot| spot.kind == LandmarkKind::Canyon)
        .map(|spot| 1.0 - smooth((x - spot.x).abs() / (spot.radius + 530.0)))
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
        let rim = mix(color, light.peach, 0.11 + depth / 8.0);
        for px in 0..WIDTH {
            let position = x - (f64::from(px) - 240.0) * (21.0 - layer * 7.0);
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
            let ledges = ((mass * 44.0 + small * 12.0) / 7.0).floor() * 7.0;
            let y = (base - height - canyon * ledges) as i32;
            let floor = HORIZON + 8 + (layer * 2.0) as i32;
            c.rect(px, y, 1, floor - y, color);
            c.dot(px, y, rim);
            if lift > 30.0 && height > 55.0 && layer < 1.5 {
                let snow = light.haze(
                    district.region.material(Material::MountainSnow),
                    depth * 0.70,
                );
                c.rect(
                    px,
                    y,
                    1,
                    ((height - 53.0) * (0.45 + small * 0.42)) as i32,
                    snow,
                );
            }
            if px % 4 == 0 {
                c.dot(px, y + 3 + (small * 9.0) as i32, mix(color, rim, 0.49));
            }
        }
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
    if camera == Camera::Exterior {
        for pole in poles {
            supports.push((view.track_x(pole.point.x), 225, 98, 3.5));
        }
    } else if view.broadside {
        // Keep offscreen neighbours so the wires continue across the window.
        // The near bank lies in front of the panoramic terrain clipping plane.
        for pole in poles {
            let x = view.track_x(pole.point.x);
            let y = 33 + (pole.key % 9) as i32;
            supports.push((x, crate::pixels::HEIGHT + 10, y, 4.0));
        }
    } else {
        let mut previous = None;
        for pole in poles {
            let point = pole.point;
            let ground = district.elevation(point, district.map.section(point.x)).meters;
            // Clip the incoming span before projection, even when its first
            // mast has already passed behind the driver.
            let edge = view.cab_wire_start(point.z);
            if let Some((x, height)) = previous {
                if x < edge && edge <= point.x {
                    let t = (edge - x) / (point.x - x);
                    let altitude = height + (ground - height) * t + 12.0;
                    let start = crate::geography::Point { x: edge, ..point };
                    if let Some((_, _, y, _)) = view.project(start, altitude) {
                        supports.push((0, 0, y, 0.0));
                    }
                }
            }
            previous = Some((point.x, ground));
            if let Some((_, x, base, scale)) = view.project(point, ground) {
                supports.push((x, base, base - (12.0 * scale).round() as i32, scale));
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
        c.rect(x - shaft / 2, y, shaft, ground - y + 1, dark);
        c.rect(x + shaft / 2, y + 4, 1, ground - y - 3, top);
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

        let row = &canvas.pixels[219 * WIDTH as usize..220 * WIDTH as usize];
        for (x, pixel) in row.iter().enumerate() {
            let at_base = scene.catenary_poles.iter().any(|pole| {
                (view.track_x(pole.point.x) - x as i32).abs() <= 3
            });
            assert_eq!(*pixel != [0, 0, 0], at_base);
        }
    }
}

pub fn bridge(
    c: &mut Canvas,
    span: std::ops::Range<i32>,
    light: Light,
    region: Region,
) {
    let (start, end) = (span.start, span.end);
    let shade = light.haze(region.material(Material::BridgeShadow), 0.15);
    let rail = light.haze(region.material(Material::BridgeRail), 0.18);
    c.rect(start, 218, end - start, 12, shade);
    c.rect(start, 205, end - start, 2, rail);
    c.rect(start, 214, end - start, 2, rail);
    for p in (start..end).step_by(19) {
        c.rect(p, 205, 2, 15, shade);
        if (p - start) % 76 == 0 {
            c.polygon(
                &[(p - 8, 222), (p + 9, 222), (p + 6, 270), (p - 4, 270)],
                shade,
            );
            c.rect(p + 5, 229, 2, 39, rail);
        }
    }
}
