use crate::pixels::{mix, rgb, Canvas, Color, HEIGHT, WIDTH};
use crate::presets::{Mode, Region};
use crate::random::{hash, unit};
use crate::scene::Scene;
use crate::sky::Light;

/// Faint interior lights reflected on the window after sunset. The narrow
/// strokes stay near the aperture edges so they do not obscure landmarks.
pub fn window_reflections(c: &mut Canvas, light: Light, seconds: f64, seed: u64, region: Region) {
    let night = light.night;
    if night < 0.08 || !seconds.is_finite() {
        return;
    }
    let warmth = match region {
        Region::Cyberpunk => rgb(0xd38ab0),
        Region::Nordlys => rgb(0x9eb5cd),
        Region::Komorebi | Region::Alpine => rgb(0xe4b18a),
    };
    let glow = mix(light.glow, warmth, 0.46);
    let opacity = night * (1.0 - light.fog * 0.55) * 0.22;
    c.layer((96, 42, 288, 138), opacity, |c| {
        for i in 0..9_u64 {
            let key = hash(seed ^ i.wrapping_mul(0x9e37) ^ 0x4e2d_6a11);
            let edge = if key & 1 == 0 { 0 } else { 1 };
            let x = if edge == 0 {
                101 + (key % 18) as i32
            } else {
                361 + (key % 18) as i32
            };
            let drift = (seconds * (0.12 + f64::from(unit(key ^ 17)) * 0.16)).floor() as i32;
            let y = 47 + ((key >> 13) % 120) as i32 + drift.rem_euclid(5);
            let width = 1 + (key & 1) as i32;
            let height = 5 + ((key >> 7) % 15) as i32;
            c.rect(x, y, width, height, glow);
        }
    });
}

pub fn carriage(c: &mut Canvas, light: Light, seconds: f64) {
    let left = 84;
    let right = WIDTH - left;
    let aperture = right - left;
    let velvet = mix(rgb(0x754d5f), rgb(0x413449), light.night * 0.56);
    let violet = rgb(0x4c3b4e);
    let dark = rgb(0x2d2338);
    let warm = mix(rgb(0xbb8a82), rgb(0x74617a), light.night);
    let gold = mix(rgb(0xe4b194), rgb(0x947184), light.night);
    let wood = mix(rgb(0x815963), rgb(0x584656), light.night);
    c.rect(0, 0, WIDTH, 34, dark);
    for y in 7..33 {
        c.span(0, WIDTH, y, mix(violet, velvet, y as f32 / 42.0));
    }
    c.rect(0, 0, left, HEIGHT, violet);
    c.rect(right, 0, left, HEIGHT, violet);
    c.rect(0, 184, WIDTH, 86, velvet);
    c.rect(left - 12, 30, aperture + 24, 6, dark);
    c.rect(left - 13, 36, 13, 150, dark);
    c.rect(right, 36, 13, 150, dark);
    c.rect(left - 9, 181, aperture + 18, 6, dark);
    c.rect(left - 2, 36, aperture + 4, 2, gold);
    c.rect(left, 179, aperture, 2, warm);
    c.rect(left, 38, 2, 142, wood);
    c.rect(right - 2, 38, 2, 142, wood);
    for y in 38..52 {
        let w = (52 - y) * (52 - y) / 22;
        c.span(left + 2, left + 2 + w, y, dark);
        c.span(right - 2 - w, right - 2, y, dark);
        c.dot(left + 2 + w, y, warm);
        c.dot(right - 3 - w, y, warm);
    }
    for y in 187..HEIGHT {
        let tone = mix(velvet, dark, (y - 187) as f32 / 90.0);
        c.span(0, WIDTH, y, tone);
        if y % 9 == 0 {
            c.span(0, WIDTH, y, mix(tone, warm, 0.07));
        }
    }
    c.rect(0, 190, WIDTH, 6, wood);
    c.rect(61, 188, WIDTH - 122, 2, gold);
    c.rect(0, 198, WIDTH, 2, dark);
    carriage_curtains(c, light, seconds, warm, gold);
    c.span(20, 460, 17, warm);
    c.span(20, 460, 19, wood);
    for x in [119, 199, 278, 358] {
        c.rect(x, 16, 3, 7, gold);
        c.line((x + 1, 22), (x + 1, 27), wood);
        c.polygon(
            &[
                (x - 4, 27),
                (x + 6, 27),
                (x + 8, 34),
                (x + 3, 39),
                (x - 1, 39),
                (x - 6, 34),
            ],
            warm,
        );
        c.polygon(
            &[
                (x - 2, 28),
                (x + 4, 28),
                (x + 5, 33),
                (x + 1, 36),
                (x - 3, 33),
            ],
            violet,
        );
    }
    carriage_seats(c, light, warm, dark, violet);
    c.polygon(
        &[
            (113, 222),
            (255, 211),
            (285, 231),
            (277, 245),
            (126, 256),
            (110, 249),
        ],
        dark,
    );
    c.polygon(&[(114, 222), (255, 213), (280, 231), (129, 249)], wood);
    c.line((128, 248), (279, 231), gold);
    c.polygon(
        &[(151, 223), (178, 220), (192, 231), (161, 236)],
        rgb(0x624b60),
    );
    c.polygon(
        &[(150, 222), (176, 219), (190, 229), (160, 233)],
        rgb(0xe1bb98),
    );
    c.line((163, 223), (176, 221), wood);
    c.line((166, 227), (179, 225), wood);
    c.ellipse(227, 226, 11, 3, violet);
    c.polygon(&[(218, 208), (231, 208), (229, 224), (220, 224)], warm);
    c.ellipse(224, 208, 7, 2, gold);
    c.ellipse(224, 208, 5, 1, wood);
    c.line((232, 211), (236, 211), gold);
    c.line((236, 211), (234, 217), gold);
    c.line((234, 217), (230, 218), warm);
    c.polygon(
        &[(313, 241), (376, 234), (392, 244), (390, 268), (315, 270)],
        dark,
    );
    c.polygon(
        &[(317, 241), (373, 237), (387, 246), (384, 267), (319, 270)],
        mix(wood, violet, 0.26),
    );
    c.line((319, 244), (371, 241), gold);
    c.rect(332, 246, 3, 22, warm);
    c.rect(370, 244, 3, 23, warm);
    c.rect(345, 234, 17, 3, dark);
}

fn carriage_curtains(c: &mut Canvas, light: Light, seconds: f64, warm: Color, gold: Color) {
    let cloth = mix(rgb(0xa0666d), rgb(0x6a4e68), light.night);
    let shade = mix(cloth, rgb(0x2d2338), 0.41);
    let seam = mix(cloth, warm, 0.5);
    let swish = (seconds * 1.25).sin().round() as i32;
    let profile = [
        (28, 56, 80),
        (62, 54, 79),
        (116, 60, 74),
        (174, 53 + swish, 90 + swish),
    ];
    for pair in profile.windows(2) {
        let [(top, outer, inner), (bottom, hem_outer, hem_inner)] = [pair[0], pair[1]];
        for y in top..bottom {
            let a = outer + (hem_outer - outer) * (y - top) / (bottom - top);
            let b = inner + (hem_inner - inner) * (y - top) / (bottom - top);
            c.span(a, b, y, cloth);
            c.span(WIDTH - b, WIDTH - a, y, cloth);
            for (position, ink) in [(1, shade), (3, seam), (5, shade), (7, seam), (9, shade)] {
                let x = a + (b - a) * position / 10;
                c.dot(x, y, ink);
                c.dot(WIDTH - 1 - x, y, ink);
            }
        }
    }
    c.rect(59, 116, 16, 3, gold);
    c.rect(WIDTH - 75, 116, 16, 3, gold);
}

fn carriage_seats(c: &mut Canvas, light: Light, warm: Color, dark: Color, violet: Color) {
    let seat = mix(rgb(0x52646c), rgb(0x354756), light.night * 0.65);
    let edge = mix(seat, rgb(0x9b9b93), 0.38);
    let weave = mix(seat, violet, 0.29);
    let headrest = mix(warm, rgb(0xceaba3), 0.32);
    let shell = [(-18, 126), (76, 126), (84, 133), (94, 250), (-18, 266)];
    let fabric = [(-18, 129), (76, 129), (81, 135), (88, 225), (-18, 238)];
    for mirror in [false, true] {
        let point = |(x, y)| (if mirror { WIDTH - x } else { x }, y);
        let pixel = |x| if mirror { WIDTH - 1 - x } else { x };
        c.polygon(&shell.map(point), dark);
        c.polygon(&fabric.map(point), seat);
        c.line((pixel(0), 131), (pixel(75), 131), edge);
        c.line((pixel(79), 135), (pixel(86), 219), edge);
        for y in (142..229).step_by(4) {
            for x in (2..76).step_by(5) {
                c.dot(pixel(x + y % 3), y, weave);
            }
        }
        let left = if mirror { WIDTH - 72 } else { 18 };
        c.rect(left, 136, 54, 24, headrest);
        c.rect(left, 159, 54, 1, warm);
    }
}

pub fn cab(c: &mut Canvas, light: Light, mode: Mode) {
    let dark = rgb(0x282733);
    let dash = mix(rgb(0x534959), rgb(0x3e3b50), light.night);
    let silver = mix(dash, light.horizon, 0.32);
    c.polygon(
        &[
            (0, 237),
            (74, 235),
            (114, 222),
            (366, 222),
            (400, 235),
            (480, 237),
            (480, 270),
            (0, 270),
        ],
        dark,
    );
    c.polygon(
        &[
            (0, 239),
            (73, 237),
            (118, 226),
            (362, 226),
            (399, 237),
            (480, 239),
            (480, 266),
            (0, 266),
        ],
        dash,
    );
    c.span(117, 364, 228, silver);
    for x in [194, 225, 256] {
        c.ellipse(x, 246, 10, 8, dark);
        c.ellipse(x, 245, 8, 6, silver);
        c.ellipse(x, 246, 7, 5, dark);
        c.line((x, 246), (x + 4, 243), rgb(0xf4af83));
    }
    c.rect(291, 238, 29, 14, dark);
    c.rect(293, 240, 25, 10, mix(dash, rgb(0x83a59c), 0.50));
    for y in [242, 245, 248] {
        c.span(295, 313, y, rgb(0xc0c7a6));
    }
    if mode == Mode::Train {
        c.line((361, 256), (370, 235), silver);
        c.ellipse(370, 234, 5, 3, dark);
        // Windshield pillars meet the dashboard and leave the track clear.
        for (x, direction) in [(12, 1), (467, -1)] {
            for y in 0..238 {
                let edge = x + direction * (y / 14);
                c.span(edge - 3, edge + 4, y, dark);
                c.dot(edge + direction * 2, y, silver);
            }
        }
        c.rect(0, 0, WIDTH, 5, dark);
    } else {
        c.ellipse(164, 255, 31, 21, dark);
        c.ellipse(164, 252, 25, 14, dash);
        c.rect(158, 250, 13, 16, dark);
    }
}

pub fn train_body(
    c: &mut Canvas,
    scene: &Scene,
    view: &crate::projection::View,
    light: Light,
    center: f64,
    y: i32,
    player: bool,
) {
    use crate::boarding::{door_x, CAR_CENTERS, HALF_DOOR};
    let region = scene.district.region;
    let key = if player { scene.seed } else { scene.seed ^ 341 };
    let wheel = center / 0.53;
    let (sin, cos) = wheel.sin_cos();
    let livery = match region {
        Region::Komorebi => rgb(0x859382),
        Region::Alpine => rgb(0x944f60),
        Region::Nordlys => rgb(0x71879a),
        Region::Cyberpunk => rgb(0x62a0ab),
    };
    let dark = rgb(0x272838);
    let roof = mix(livery, dark, 0.58);
    let body = mix(livery, dark, light.night * 0.58);
    let trim = mix(livery, light.sun, 0.38);
    let glass = mix(rgb(0x47566c), light.glow, light.night * 0.77);
    for (car, offset) in CAR_CENTERS.into_iter().enumerate() {
        let x = view.track_x(center + offset);
        c.rect(x - 67, y - 8, 134, 6, dark);
        for axle in [-53, -41, 39, 51] {
            c.ellipse(x + axle, y - 3, 4, 3, dark);
            c.ellipse(x + axle, y - 3, 2, 2, roof);
            c.dot(
                x + axle + (cos * 2.).round() as i32,
                y - 3 + (sin * 2.).round() as i32,
                trim,
            );
        }
        c.polygon(
            &[
                (x - 67, y - 8),
                (x - 67, y - 37),
                (x - 62, y - 44),
                (x + 60, y - 44),
                (x + 67, y - 37),
                (x + 67, y - 8),
            ],
            body,
        );
        c.polygon(
            &[
                (x - 64, y - 40),
                (x - 60, y - 47),
                (x + 57, y - 47),
                (x + 64, y - 41),
            ],
            roof,
        );
        c.span(x - 57, x + 56, y - 46, trim);
        if (car + 1) % 2 == 0 {
            c.line((x - 17, y - 47), (x - 8, y - 57), roof);
            c.line((x - 8, y - 57), (x + 3, y - 59), roof);
            c.line((x + 3, y - 59), (x + 15, y - 47), roof);
            c.span(x - 10, x + 6, y - 59, trim);
        }
        c.rect(x + 67, y - 14, 3, 3, dark);
        c.rect(x - 63, y - 5, 125, 1, roof);
        c.span(x - 66, x + 67, y - 17, trim);
        c.span(x - 66, x + 67, y - 15, roof);
        for (i, wx) in [-63, -27, -8, 11, 48].into_iter().enumerate() {
            c.rect(x + wx, y - 35, 15, 12, dark);
            c.rect(x + wx + 1, y - 34, 13, 10, glass);
            c.span(x + wx + 2, x + wx + 13, y - 25, trim);
            if hash(key ^ i as u64) % 3 == 0 {
                c.rect(x + wx + 7, y - 31, 3, 6, roof);
            }
            c.line(
                (x + wx + 2, y - 31),
                (x + wx + 8, y - 33),
                mix(glass, trim, 0.42),
            );
        }
        for i in [2 * car, 2 * car + 1] {
            let at = view.track_x(door_x(center, i));
            let half = (view.track_scale() * HALF_DOOR).round() as i32;
            let visit = scene.visit.as_ref().filter(|_| player);
            let open = visit.map_or(0., |v| v.doors[i].open);
            let slide = (open * f64::from(half)).round() as i32;
            c.rect(at - half - 1, y - 40, 2 * half + 2, 32, dark);
            if slide > 0 {
                c.rect(at - half, y - 38, half * 2, 27, mix(glass, light.glow, 0.5));
                c.rect(at - half, y - 14, half * 2, 4, roof);
                c.span(at - half, at + half, y - 10, trim);
                if let Some(visit) = visit {
                    for passenger in &visit.passengers {
                        if passenger.door == i && passenger.point.z < 4.65 {
                            let dy = ((passenger.point.z - 2.85) * 2.).round() as i32;
                            let gait = crate::animation::PedestrianPose {
                                stride: (passenger.point.z * 6.).sin(),
                                lift: 0.,
                            };
                            crate::sprites::Sprite::new(at, y - 11 + dy, 0.96).person(
                                c,
                                light,
                                passenger.id,
                                gait,
                            );
                        }
                    }
                }
            }
            for left in [at - half - slide, at + slide] {
                c.rect(left, y - 39, half, 30, roof);
                c.rect(left + 1, y - 38, half - 1, 28, mix(body, trim, 0.18));
                c.rect(left + 1, y - 34, half - 2, 10, glass);
                c.rect(left + 1, y - 17, half - 2, 1, trim);
            }
            if let Some(v) = visit.filter(|v| v.doors[i].active) {
                let signal = if v.doors[i].open == 1. {
                    0x94e5b3
                } else {
                    0xf3a04f
                };
                c.rect(at - 2, y - 42, 4, 2, rgb(signal));
            }
        }
        c.rect(x + 62, y - 31, 3, 3, light.sun);
        c.rect(x - 64, y - 31, 3, 3, rgb(0xa64858));
    }
}

pub fn bow(c: &mut Canvas, light: Light, seconds: f64) {
    let y = 218 + (seconds * (1.3)).sin() as i32;
    let deck = mix(rgb(0xa1786c), rgb(0x574758), light.night);
    let rim = mix(deck, light.glow, 0.42);
    c.polygon(
        &[
            (240, y),
            (267, y + 26),
            (291, 270),
            (191, 270),
            (212, y + 26),
        ],
        rgb(0x353248),
    );
    c.polygon(
        &[
            (240, y + 4),
            (263, y + 29),
            (280, 270),
            (202, 270),
            (218, y + 29),
        ],
        deck,
    );
    c.line((242, y + 5), (242, 270), rim);
    for dy in [25, 31, 37, 44, 51] {
        c.span(217 - dy / 5, 264 + dy / 5, y + dy, mix(deck, rim, 0.58));
    }
    c.rect(239, y - 7, 3, 15, rim);
    c.rect(240, y - 8, 10, 4, rgb(0xd88486));
}

pub fn side_track(c: &mut Canvas, scene: &Scene, view: &crate::projection::View, light: Light) {
    let shift = (-scene.pose.point.x * view.track_scale()).round() as i64;
    let brick = mix(rgb(0x625766), rgb(0x37364a), light.night);
    let edge = mix(brick, light.peach, 0.22);
    let steel = mix(brick, light.horizon, 0.33);
    c.rect(0, 214, WIDTH, 15, brick);
    for y in 219..229 {
        let first = (shift + i64::from(y % 7)).rem_euclid(5) as i32;
        for px in (first..WIDTH).step_by(5) {
            let world_px = (i64::from(px) - shift) as u64;
            c.dot(
                px,
                y,
                mix(
                    brick,
                    edge,
                    unit(scene.district.map.key ^ world_px.wrapping_mul(277) ^ y as u64),
                ),
            );
        }
    }
    c.span(0, WIDTH, 219, steel);
    c.span(0, WIDTH, 223, steel);
    let phase = shift.rem_euclid(13) as i32;
    for px in (phase - 13..WIDTH).step_by(13) {
        c.line((px, 217), (px + 7, 226), edge);
    }
    c.span(0, WIDTH, 221, steel);
}

#[cfg(test)]
mod reflection_tests {
    use super::*;

    #[test]
    fn glass_reflections_only_change_dark_window_frames() {
        let mut canvas = Canvas::new();
        canvas.pixels.fill(rgb(0x20202a));
        let original = canvas.pixels.clone();
        window_reflections(&mut canvas, Light::sunset(), 120.0, 1984, Region::Komorebi);
        assert_eq!(canvas.pixels, original);

        let mut night = Light::sunset();
        night.night = 1.0;
        window_reflections(&mut canvas, night, 120.0, 1984, Region::Komorebi);
        assert_ne!(canvas.pixels, original);
        assert_eq!(canvas.pixels[0], original[0]);
        assert_eq!(
            canvas.pixels[(HEIGHT as usize - 1) * WIDTH as usize],
            original[(HEIGHT as usize - 1) * WIDTH as usize]
        );

        let mut nordlys = Canvas::new();
        nordlys.pixels.fill(rgb(0x20202a));
        window_reflections(&mut nordlys, night, 120.0, 1984, Region::Nordlys);
        assert_ne!(canvas.pixels, nordlys.pixels);
    }
}
