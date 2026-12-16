use crate::random::{hash, unit};
use crate::pixels::{mix, rgb, Canvas, Color, HEIGHT, WIDTH};
use crate::sky::{Light, HORIZON};

const FAR: &[(i32, i32)] = &[
    (-95, 106),
    (-20, 118),
    (8, 116),
    (31, 113),
    (46, 114),
    (64, 106),
    (90, 112),
    (111, 109),
    (133, 119),
    (147, 120),
    (164, 125),
    (182, 122),
    (208, 127),
    (230, 126),
    (251, 129),
    (277, 128),
    (302, 130),
    (325, 128),
    (349, 126),
    (368, 120),
    (385, 118),
    (406, 108),
    (419, 109),
    (435, 104),
    (449, 109),
    (465, 104),
    (500, 101),
    (555, 116),
];
const MIDDLE: &[(i32, i32)] = &[
    (-145, 119),
    (-68, 96),
    (-20, 106),
    (4, 101),
    (17, 103),
    (33, 99),
    (43, 101),
    (61, 110),
    (76, 110),
    (99, 120),
    (118, 121),
    (131, 127),
    (151, 129),
    (181, 135),
    (205, 139),
    (274, 141),
    (336, 140),
    (375, 138),
    (399, 133),
    (423, 133),
    (446, 125),
    (500, 119),
    (550, 108),
    (600, 117),
];
const NEAR: &[(i32, i32)] = &[
    (-215, 130),
    (-20, 115),
    (-1, 115),
    (19, 122),
    (27, 122),
    (43, 128),
    (67, 130),
    (85, 138),
    (104, 139),
    (124, 144),
    (104, 146),
    (71, 151),
    (25, 154),
    (-20, 162),
    (-215, 154),
];

fn ridge(
    c: &mut Canvas,
    shape: &[(i32, i32)],
    offset: i32,
    height: i32,
    key: u64,
    base: Color,
    edge: Color,
) {
    for pair in shape.windows(2) {
        let [(ax, ay), (bx, by)] = [pair[0], pair[1]];
        let start = (ax + offset).max(0);
        let end = (bx + offset).min(WIDTH);
        for x in start..end {
            let frac = (x - ax - offset) as f32 / (bx - ax) as f32;
            let peak = (ay as f32 + (by - ay) as f32 * frac) as i32;
            let texture = (hash(key ^ (x - offset) as u64) % 4) as i32 / 2;
            let y = peak + texture - height;
            let floor = pair
                .iter()
                .map(|p| p.1 + 29)
                .max()
                .unwrap_or(HORIZON)
                .clamp(HORIZON, HORIZON + 8);
            c.rect(x, y, 1, floor - y, base);
            c.dot(x, y, edge);
            if (x - offset).rem_euclid(9) < 5 {
                c.dot(x, y + 3 + texture * 2, mix(base, edge, 0.32));
            }
        }
    }
}

pub fn coast_ridges(c: &mut Canvas, light: Light, key: u64, distance: f64, lift: i32) {
    let offsets = [
        (-distance / 24.0).round() as i32,
        (-distance / 14.0).round() as i32,
    ];
    let far = light.haze(rgb(0x687795), 0.72);
    let mid = light.haze(rgb(0x596887), 0.52);
    let rock = light.haze(rgb(0x485e7b), 0.27);
    ridge(
        c,
        FAR,
        offsets[0],
        lift,
        key ^ 12,
        far,
        mix(far, light.peach, 0.22),
    );
    ridge(
        c,
        MIDDLE,
        offsets[1],
        lift,
        key ^ 47,
        mid,
        mix(mid, light.peach, 0.14),
    );
    let offset = (-distance / 8.0).round() as i32;
    let shape: Vec<_> = NEAR.iter().map(|&(x, y)| (x + offset, y - lift)).collect();
    c.polygon(&shape, rock);
    let high: Vec<_> = shape.iter().take(11).map(|&(x, y)| (x, y + 1)).collect();
    for pair in high.windows(2) {
        c.line(pair[0], pair[1], mix(rock, light.peach, 0.18));
    }
    for i in 0..34 {
        let n = hash(key ^ 732 ^ i);
        let x = -17 + (n % 103) as i32;
        let y = 124 + (x.max(0) as f32 * 0.19) as i32 + (n % 8) as i32 - lift;
        c.span(
            x + offset,
            x + offset + 2 + (n % 5) as i32,
            y,
            mix(rock, mid, 0.36),
        );
    }
}

pub fn frame(c: &mut Canvas, light: Light) {
    let shadow = rgb(0x211d30);
    let metal = mix(rgb(0x4b3b4e), rgb(0x2a2a3c), light.night);
    let lining = mix(rgb(0x876078), rgb(0x4d425c), light.night);
    let seam = mix(rgb(0xc89089), rgb(0x655871), light.night);
    for y in 0..HEIGHT {
        let corner = (30 - y.min(HEIGHT - 1 - y)).max(0);
        let round = (corner * corner) / 57;
        let left = 13 + round;
        let right = WIDTH - left;
        if !(12..HEIGHT - 15).contains(&y) {
            let color = match y {
                0..=4 | 266.. => shadow,
                5..=8 | 262..=265 => metal,
                9 | 259 => lining,
                10 | 258 => seam,
                _ => shadow,
            };
            c.span(0, WIDTH, y, color);
        } else {
            c.span(0, left - 5, y, metal);
            c.span(right + 5, WIDTH, y, metal);
            c.span(left - 5, left - 3, y, lining);
            c.span(right + 3, right + 5, y, lining);
            c.span(left - 3, left + 1, y, shadow);
            c.span(right - 1, right + 3, y, shadow);
            c.dot(2, y, shadow);
            c.dot(WIDTH - 3, y, shadow);
            if y % 3 == 0 {
                c.dot(right + 5, y, seam);
            }
        }
    }
    for x in [9, WIDTH - 10] {
        for y in [23, HEIGHT - 25] {
            c.ellipse(x, y, 2, 2, shadow);
            c.dot(x - 1, y - 1, seam);
        }
    }
    c.span(18, WIDTH - 18, HEIGHT - 9, mix(metal, lining, 0.45));
    c.span(44, WIDTH - 44, HEIGHT - 5, lining);
    for y in 21..107 {
        let x = 56 - (y - 21) / 2;
        c.blend(x, y, light.sun, 0.09);
        c.blend(x + 1, y, light.sun, 0.06);
        c.blend(x + 18, y, light.sun, 0.08);
    }
    for y in 31..85 {
        let x = 448 - (y - 31) / 2;
        c.blend(x, y, light.sun, 0.07);
    }
}

pub fn gulls(c: &mut Canvas, light: Light, seed: u64, x: f64, seconds: f64) {
    if light.night > 0.56 {
        return;
    }
    let drift = 3.3 + f64::from(unit(seed ^ 833)) * 0.85;
    let travel = (seconds * drift - x * 0.027).rem_euclid(760.0) - 105.0;
    let dark = light.haze(rgb(0x64536b), 0.38);
    let wing = mix(dark, light.sun, 0.42);
    for i in 0..3 {
        let px = travel as i32 + i * 11;
        let py = 104 + i * i * 2 + (seconds * 0.72 + i as f64).sin() as i32;
        let flap = ((seconds * 4.4 + i as f64 * 1.72).sin() * 2.2).round() as i32;
        c.line((px - 4, py - flap), (px - 2, py - 1), dark);
        c.line((px - 2, py - 1), (px, py), wing);
        c.line((px, py), (px + 3, py - flap), dark);
        c.dot(px, py, dark);
    }
}
