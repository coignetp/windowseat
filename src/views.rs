use crate::random::{hash, unit};
use crate::pixels::{mix, rgb, Canvas, Color, HEIGHT, WIDTH};
use crate::presets::{Mode, Region};
use crate::sky::Light;
use crate::scene::Scene;
use crate::world::LandmarkKind;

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
    x: i32,
    y: i32,
    cars: i32,
    region: Region,
    light: Light,
    key: u64,
) {
    let livery = match region {
        Region::Komorebi => rgb(0x859382),
        Region::Alpine => rgb(0x944f60),
        Region::Afterglow => rgb(0x8c719c),
        Region::Heartland => rgb(0xb08559),
        _ => rgb(0x71879a),
    };
    let dark = rgb(0x272838);
    let roof = mix(livery, dark, 0.58);
    let body = mix(livery, dark, light.night * 0.58);
    let trim = mix(livery, light.sun, 0.38);
    let glass = mix(rgb(0x47566c), light.glow, light.night * 0.77);
    for car in 0..cars {
        let x = x + car * 135;
        c.rect(x - 67, y - 8, 134, 6, dark);
        c.ellipse(x - 47, y - 3, 10, 4, dark);
        c.ellipse(x + 45, y - 3, 10, 4, dark);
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
        for (i, wx) in [-58, -39, -18, 4, 25, 47].into_iter().enumerate() {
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
        c.rect(x - 46, y - 43, 2, 34, roof);
        c.rect(x - 26, y - 43, 2, 34, roof);
        c.rect(x + 40, y - 43, 2, 34, roof);
        c.rect(x + 58, y - 43, 2, 34, roof);
        c.rect(x + 62, y - 31, 3, 3, light.sun);
        c.rect(x - 64, y - 31, 3, 3, rgb(0xa64858));
    }
}

pub fn tunnel(
    scene: &mut Canvas,
    lining: &mut Canvas,
    spatial: &Scene,
    light: Light,
    forward: bool,
) -> bool {
    for spot in spatial.district.landmarks {
        if spot.kind != LandmarkKind::Tunnel {
            continue;
        }
        let dx = spatial.pose.point.x - spot.x;
        let shade = ((spot.radius - dx.abs()) / 34.0).clamp(0.0, 1.0) as f32;
        if shade <= 0.0 {
            continue;
        }
        lining.pixels.fill(rgb(0x242233));
        if forward {
            tunnel_track(lining, dx, light);
        } else {
            for y in (0..HEIGHT).step_by(19) {
                lining.rect(0, y, WIDTH, 2, rgb(0x363043));
            }
            let phase = (dx * 2.4).rem_euclid(155.0) as i32;
            for lx in (phase - 155..WIDTH).step_by(155) {
                lining.rect(lx, 57, 9, 3, light.glow);
                lining.rect(lx - 5, 61, 19, 2, mix(light.glow, rgb(0x26263b), 0.66));
                lining.rect(lx + 18, 0, 3, HEIGHT, rgb(0x292638));
            }
        }
        for (pixel, &rock) in scene.pixels.iter_mut().zip(&lining.pixels) {
            *pixel = mix(*pixel, rock, shade);
        }
        return shade > 0.7;
    }
    false
}

fn tunnel_track(c: &mut Canvas, dx: f64, light: Light) {
    let h = crate::sky::HORIZON;
    let rail = mix(rgb(0x454052), light.glow, 0.42);
    c.polygon(&[(240, h), (0, 228), (0, HEIGHT), (WIDTH, HEIGHT), (WIDTH, 228)], rgb(0x171728));
    for i in 0..48 {
        let depth = 4.0 + (-dx).rem_euclid(1.0) + f64::from(i);
        let y = (640.0 / depth) as i32;
        c.rect(240 - y / 3, h + y, 2 * y / 3, (y / 24).max(1), rgb(0x403849));
    }
    for side in [-1, 1] {
        c.line((240, h), (240 + side * 31, HEIGHT), rail);
        c.line((240, h), (240 + side * 27, HEIGHT), rail);
        for i in (0..16).rev() {
            let depth = 2.0 + (-dx).rem_euclid(6.0) + f64::from(i) * 6.0;
            let r = (730.0 / depth) as i32;
            let x = 240 + side * r;
            let y = h - r / 2;
            let edge = rgb(0x494052);
            c.line((x, h + r * 3 / 8), (x, y), edge);
            c.line((x, y), (x - side * r / 3, y - r / 3), edge);
            c.line((x - side * r / 3, y - r / 3), (240, y - r / 3), edge);
            let lamp = (r / 30).max(1);
            c.rect(x - lamp, y, 2 * lamp, lamp, light.glow);
        }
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
    let x = scene.pose.point.x * view.track_scale();
    let brick = mix(rgb(0x625766), rgb(0x37364a), light.night);
    let edge = mix(brick, light.peach, 0.22);
    let steel = mix(brick, light.horizon, 0.33);
    if scene.district.region == Region::Afterglow {
        c.rect(0, 216, WIDTH, 9, edge);
        c.rect(0, 225, WIDTH, 7, brick);
        let step = x.rem_euclid(101.0) as i32;
        for px in (-101 + step..WIDTH + 20).step_by(101) {
            c.polygon(
                &[(px - 13, 232), (px + 13, 232), (px + 7, 270), (px - 6, 270)],
                brick,
            );
            c.rect(px + 3, 235, 2, 35, edge);
        }
    } else {
        c.rect(0, 214, WIDTH, 15, brick);
        for y in 219..229 {
            for px in (y % 7..WIDTH).step_by(5) {
                c.dot(
                    px,
                    y,
                    mix(brick, edge, unit(scene.district.map.key ^ (px as u64 * 277) ^ y as u64)),
                );
            }
        }
    }
    c.span(0, WIDTH, 219, steel);
    c.span(0, WIDTH, 223, steel);
    let phase = x.rem_euclid(13.0) as i32;
    for px in (phase - 13..WIDTH).step_by(13) {
        c.line((px, 217), (px + 7, 226), edge);
    }
    c.span(0, WIDTH, 221, steel);
}
