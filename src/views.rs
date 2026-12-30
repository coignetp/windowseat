use crate::boarding::{Phase, Visit};
#[cfg(test)]
mod train_tests;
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

struct TrainDesign {
    dark: Color,
    panel: Color,
    surface: Color,
    trim: Color,
    seat: Color,
    cover: Color,
    fabric: Color,
    body: Color,
    glass: Color,
    lamp: Color,
}

fn train_design(region: Region) -> TrainDesign {
    // Shadow, panel, tabletop, trim, seat, headrest curtain, body, glazing and lamp.
    let [dark, panel, surface, trim, seat, cover, fabric, body, glass, lamp] = match region {
        Region::Komorebi => [
            0x261f2c, 0x854d41, 0xd38c60, 0xffda99, 0x365c50, 0xead2a3, 0x566879, 0x859d83,
            0x435969, 0xffcb76,
        ],
        Region::Alpine => [
            0x281e2a, 0x693c32, 0xe3b87c, 0xf3c786, 0x953846, 0xffedcd, 0x813640, 0xbd3944,
            0x364459, 0xffe6aa,
        ],
        Region::Nordlys => [
            0x192735, 0x897260, 0xe1bc91, 0xffdc9e, 0x315778, 0xdce9ec, 0x427577, 0x527aa2,
            0x273c54, 0xffad55,
        ],
        Region::Cyberpunk => [
            0x110f26, 0x36324e, 0x55516d, 0x54f5ed, 0x483565, 0x262540, 0xff579a, 0x343251,
            0x14162d, 0x54f5ed,
        ],
    }
    .map(rgb);

    TrainDesign {
        dark,
        panel,
        surface,
        trim,
        seat,
        cover,
        fabric,
        body,
        glass,
        lamp,
    }
}

fn door_signal(visit: &Visit, i: usize) -> Option<Color> {
    visit.doors[i].active.then(|| {
        rgb(match visit.phase {
            Phase::Alighting | Phase::Waiting | Phase::Boarding => 0x94e5b3,
            Phase::Opening | Phase::Closing => 0xf3a04f,
            _ => 0xdc6461,
        })
    })
}

fn stop_panel(scene: &Scene) -> Option<(&str, &'static str, Option<&Visit>)> {
    let stop = scene
        .stations
        .iter()
        .find(|s| scene.train_time < s.arrival + s.dwell)?;
    let visit = scene
        .visit
        .as_ref()
        .filter(|v| v.number == stop.number && !matches!(v.phase, Phase::Approach | Phase::Away));
    let label = match visit.map(|v| v.phase) {
        Some(Phase::Opening) => "OPENING",
        Some(Phase::Closing) => "CLOSING",
        Some(Phase::Latched) => "LATCHED",
        Some(_) => "OPEN",
        None => "NEXT",
    };
    Some((&stop.name, label, visit))
}

fn draw_panel(
    c: &mut Canvas,
    name: &str,
    label: &str,
    visit: Option<&Visit>,
    lamp: Color,
    dark: Color,
) {
    c.rect(180, 0, 120, 23, dark);
    c.rect(183, 0, 114, 21, rgb(0x101521));
    crate::sprites::lettering(c, 193, 1, label, lamp, 1.5);
    for i in 0..6 {
        let ink = visit
            .and_then(|v| door_signal(v, i))
            .unwrap_or(rgb(0x475161));
        c.rect(246 + i as i32 * 9, 3, 6, 4, ink);
    }
    crate::sprites::lettering(
        c,
        240 - name.chars().count() as i32 * 3,
        12,
        name,
        rgb(0xfff0cc),
        1.5,
    );
}

pub fn carriage(c: &mut Canvas, scene: &Scene) {
    let light = scene.light;
    let seconds = scene.seconds;
    let motion = crate::animation::carriage_response(
        seconds,
        scene.train_acceleration,
        scene.train_jerk,
        scene.pose.speed,
    );
    let region = scene.district.region;
    let TrainDesign {
        dark,
        panel,
        surface,
        trim,
        seat,
        cover,
        fabric,
        lamp,
        ..
    } = train_design(region);
    let dim = |ink, amount| mix(ink, dark, light.night * amount);
    let wood = dim(panel, 0.48);
    let warm = dim(surface, 0.42);
    let neon = region == Region::Cyberpunk;
    let gold = if neon { trim } else { dim(trim, 0.22) };
    let cloth = dim(fabric, 0.36);
    let shade = mix(wood, dark, 0.55);
    let sun = light.sunlight * (1.0 - light.cover * 0.52);

    // Recessed window. Each scanline follows the same rounded opening
    // through the rubber seal, brass trim and timber surround.
    for y in 0..HEIGHT {
        let dy = (45 - y).max(y - 159).max(0);
        let wall = mix(shade, wood, ((y - 12) as f32 / 64.0).clamp(0., 1.) * 0.68);
        if dy > 22 {
            c.span(0, WIDTH, y, wall);
        } else {
            let edge = 106 - ((484 - dy * dy) as f32).sqrt().round() as i32;
            for (offset, ink) in [
                (0, wall),
                (12, dark),
                (10, warm),
                (9, wood),
                (
                    6,
                    if region == Region::Nordlys {
                        dark
                    } else {
                        shade
                    },
                ),
                (4, dark),
                (1, mix(warm, dark, 0.6)),
            ] {
                c.span(0, edge - offset, y, ink);
                c.span(WIDTH - edge + offset, WIDTH, y, ink);
            }
        }
    }
    for (y, h, ink) in [
        (0, 9, dark),
        (9, 2, wood),
        (11, 1, warm),
        (12, 4, shade),
        (16, 2, dark),
        (18, 1, warm),
        (20, 3, dark),
        (182, 3, dark),
        (185, 2, warm),
        (187, 6, wood),
        (193, 1, gold),
        (194, 4, shade),
        (198, 5, dark),
    ] {
        c.rect(0, y, WIDTH, h, ink);
    }
    for x in (0..WIDTH).step_by(24) {
        c.rect(x, 203, 1, 67, shade);
        c.rect(x + 1, 203, 1, 67, wood);
    }
    if neon {
        for x in [68, WIDTH - 72] {
            c.rect(x, 26, 4, 110, dark);
            c.rect(x + 1, 32, 2, 70, fabric);
        }
        for x in [12, 420] {
            for y in (40..78).step_by(5) {
                c.rect(x, y, 48, 2, dark);
            }
        }
        c.rect(145, 5, 190, 2, fabric);
    } else {
        carriage_curtains(c, cloth, seconds, motion, warm, gold);
        for x in [57, 64, 71, 78, 401, 408, 415, 422] {
            c.rect(x, 19, 3, 10, shade);
            c.rect(x, 19, 1, 10, gold);
        }
    }
    // Reading lights and fittings stay clear of the glass.
    for x in [133, 347] {
        let w = if neon { 30 } else { 17 };
        c.rect(x - w, 2, 2 * w, 7, dark);
        c.rect(x - w + 1, 3, 2 * w - 2, 5, gold);
        c.rect(x - w + 3, 4, 2 * w - 6, 3, lamp);
    }
    if region == Region::Alpine {
        for x in [0, 429] {
            for y in [35, 41, 47] {
                c.rect(x, y, 51, 2, warm);
            }
            for dx in [5, 43] {
                c.rect(x + dx, 26, 3, 26, gold);
            }
            c.rect(x, 49, 51, 4, dark);
        }
    }
    if let Some((name, label, visit)) = stop_panel(scene) {
        draw_panel(c, name, label, visit, lamp, dark);
    }
    // Sliding window catch.
    c.rect(226, 181, 28, 5, dark);
    c.rect(228, 179, 24, 4, wood);
    c.rect(228, 179, 24, 1, gold);
    c.rect(234, 181, 12, 2, shade);
    carriage_seats(c, region, dim(seat, 0.4), dim(cover, 0.38), gold, dark);

    // Wall-mounted table widens towards the passenger.
    c.polygon(&[(164, 199), (316, 199), (380, 270), (100, 270)], dark);
    c.polygon(&[(163, 197), (317, 197), (384, 270), (96, 270)], wood);
    for y in 198..HEIGHT {
        let inset = 164 - (y - 197) * 67 / 73;
        let tone = mix(warm, wood, (y - 198) as f32 / 95.);
        c.span(inset, WIDTH - inset, y, tone);
        if neon {
            continue;
        }
        for i in 0..4 {
            let x = inset + ((y * 37 + i * 83) % (WIDTH - 2 * inset));
            c.span(
                x,
                (x + 6 + (y * i) % 21).min(WIDTH - inset),
                y,
                mix(tone, shade, 0.12),
            );
        }
    }
    c.layer((100, 198, 280, 72), 0.08 + sun * 0.2, |c| {
        c.polygon(
            &[(166, 198), (312, 198), (228, 270), (117, 270)],
            light.horizon,
        );
    });
    // Open paperback with a folded spine and ribbon.
    let paper = mix(rgb(0xffdfac), rgb(0xb78d7e), light.night);
    if neon {
        c.polygon(&[(157, 226), (251, 226), (257, 262), (135, 262)], dark);
        c.polygon(
            &[(160, 229), (248, 229), (252, 258), (143, 258)],
            dim(seat, 0.5),
        );
        for (start, end) in [
            ((157, 251), (176, 240)),
            ((176, 240), (202, 240)),
            ((202, 240), (216, 248)),
            ((216, 248), (241, 248)),
        ] {
            c.line(start, end, trim);
            c.ellipse(start.0, start.1, 2, 2, fabric);
        }
        c.rect(218, 233, 24, 2, trim);
        c.rect(228, 237, 14, 1, fabric);
    } else {
        c.polygon(
            &[(154, 232), (253, 228), (261, 262), (203, 269), (136, 266)],
            shade,
        );
        for (dy, ink) in [(4, wood), (3, warm), (0, paper)] {
            c.polygon(
                &[
                    (157, 229 + dy),
                    (191, 229 + dy),
                    (204, 233 + dy),
                    (216, 229 + dy),
                    (250, 225 + dy),
                    (256, 256 + dy),
                    (213, 260 + dy),
                    (200, 264 + dy),
                    (188, 260 + dy),
                    (138, 260 + dy),
                ],
                ink,
            );
        }
        c.line((204, 233), (200, 263), warm);
        c.line((201, 252), (197, 269), rgb(0xa03e42));
        for i in 0..6 {
            let y = 235 + i * 4;
            let ink = mix(paper, shade, 0.46);
            c.line((161 - i * 2, y), (193 - i % 3 * 5, y + 1), ink);
            c.line((212, y), (244 - i % 2 * 8, y - 3), ink);
        }
    }
    // Glazed coffee cup. Only the steam drifts with the carriage.
    c.ellipse(294, 230, 26, 6, shade);
    c.ellipse(285, 226, 24, 6, warm);
    c.ellipse(285, 224, 24, 6, paper);
    c.ellipse(285, 224, 17, 4, wood);
    for dx in 0..=8 {
        for dy in -8..=8 {
            if (26..=64).contains(&(dx * dx + dy * dy)) {
                c.dot(300 + dx, 210 + dy, paper);
            }
        }
    }
    c.rect(297, 202, 4, 3, paper);
    c.rect(297, 216, 4, 3, paper);
    for x in -13i32..=13 {
        let depth = 25 - x.abs() * x.abs() / 30;
        c.rect(
            285 + x,
            199,
            1,
            depth,
            mix(paper, wood, ((x + 5).abs() as f32 / 22.).powi(2)),
        );
    }
    c.ellipse(285, 199, 14, 4, paper);
    c.ellipse(285, 200, 12, 3, shade);
    c.ellipse(283, 201, 7, 1, wood);
    c.layer((270, 170, 32, 25), 0.37, |c| {
        for i in 0..18 {
            let drift = (seconds * 2.1 + i as f64 * 0.36).sin() * 2. + motion * i as f64 / 18.;
            c.dot(285 + drift.round() as i32, 193 - i, paper);
        }
    });
}

fn carriage_curtains(
    c: &mut Canvas,
    cloth: Color,
    seconds: f64,
    motion: f64,
    warm: Color,
    gold: Color,
) {
    let shade = mix(cloth, rgb(0x2d2338), 0.41);
    let seam = mix(cloth, warm, 0.5);
    let swish = ((seconds * 1.25).sin() * 0.3 + motion * 0.08).round() as i32;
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

fn carriage_seats(
    c: &mut Canvas,
    region: Region,
    seat: Color,
    linen: Color,
    gold: Color,
    dark: Color,
) {
    let rim = mix(seat, gold, 0.34);
    // Opposing benches share a vanishing point at the centre of the pane.
    for y in 92..HEIGHT {
        let rise = (108 - y).max(0);
        let edge = 77 + (y - 108) / 6 - rise * rise / 16;
        let slope = (y - 108).max(0) / 7;
        for x in 0..=edge {
            let u = x - slope;
            let v = y - x / 6;
            let d = edge - x;
            let ink = if v < 92 {
                continue;
            } else if d < 3 || v < 95 {
                dark
            } else if d < 7 {
                mix(seat, dark, 0.56)
            } else if d == 8 || v == 97 {
                rim
            } else if u < 51 && v < 134 {
                // Embroidery follows the slope of each headrest.
                let dx = (u - 24).abs();
                let dy = v - 115;
                let motif = match region {
                    Region::Komorebi => {
                        ((dx - 4).abs() + dy.abs() == 4) || (dx == 0 && dy.abs() < 7)
                    }
                    Region::Alpine => {
                        dy == dx - 7 && dx <= 13 || dy == (dx - 9).abs() - 1 && dx <= 16
                    }
                    Region::Nordlys => (u % 12 - 6).abs() + dy.abs() == 5,
                    Region::Cyberpunk => (dy + 4..=dy + 7).contains(&dx) && dy.abs() < 5,
                };
                match (u, v) {
                    _ if motif => {
                        if region == Region::Cyberpunk {
                            gold
                        } else {
                            seat
                        }
                    }
                    (_, 132..) => dark,
                    (49.., _) | (_, 129..) => mix(linen, seat, 0.4),
                    (_, 96..=99) => gold,
                    _ => mix(linen, seat, (u % 13) as f32 * 0.009),
                }
            } else {
                let fold = (u + 42) % 14;
                mix(
                    seat,
                    if fold < 3 { dark } else { rim },
                    match fold {
                        0 => 0.6,
                        1 | 2 => 0.3,
                        4 => 0.65,
                        _ => 0.15,
                    },
                )
            };
            c.dot(x, y, ink);
            c.dot(WIDTH - 1 - x, y, ink);
        }
        if y >= 210 {
            for x in 0..145 {
                let v = y - 210 - (96 - x).max(0) / 7;
                if v < 0 || x > 96 + v * 3 {
                    continue;
                }
                let ink = match v {
                    0..=2 | 40.. => dark,
                    3..=4 => rim,
                    5..=18 => mix(seat, rim, (18 - v) as f32 / 30.),
                    19..=21 => rim,
                    23 => dark,
                    _ => mix(seat, dark, (v - 22) as f32 / 19.),
                };
                c.dot(x, y, ink);
                c.dot(WIDTH - 1 - x, y, ink);
            }
        }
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

const BODY_HALF: i32 = 67;
const COUPLER: i32 = 3;

impl crate::projection::View {
    /// Half-open horizontal pixel interval. Wheels, lamps and roof gear
    /// are inset from the body. Each car carries a right-hand coupler.
    pub fn train_bounds(&self, center: f64) -> [i32; 2] {
        let cars = crate::boarding::CAR_CENTERS.map(|offset| self.track_x(center + offset));
        cars.into_iter()
            .fold([i32::MAX, i32::MIN], |[left, right], x| {
                [
                    left.min(x.saturating_sub(BODY_HALF)),
                    right.max(x.saturating_add(BODY_HALF + COUPLER)),
                ]
            })
    }

    pub fn train_visible(&self, center: f64) -> bool {
        let [left, right] = self.train_bounds(center);
        right > 0 && left < WIDTH
    }
}

fn occupied(key: u64, car: usize, window: usize) -> bool {
    hash(key ^ ((car as u64) << 32) ^ window as u64) % 3 == 0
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
    // The local timetable runs toward increasing track coordinates,
    // including at a dwell. Bridge services run in the opposite direction.
    let forward = player && scene.pose.speed >= 0.;
    let wheel = center / 0.53;
    let (sin, cos) = wheel.sin_cos();
    let TrainDesign {
        body: livery,
        trim,
        glass,
        lamp,
        dark,
        ..
    } = train_design(region);
    let roof = mix(livery, dark, 0.58);
    let body = mix(livery, dark, light.night * 0.58);
    let trim = mix(trim, dark, light.night * 0.24);
    let glass = mix(glass, lamp, light.night * 0.77);
    for (car, offset) in CAR_CENTERS.into_iter().enumerate() {
        let x = view.track_x(center + offset);
        c.rect(x - BODY_HALF, y - 8, BODY_HALF * 2, 6, dark);
        for axle in [-53, -41, 39, 51] {
            c.ellipse(x + axle, y - 3, 4, 3, dark);
            c.ellipse(x + axle, y - 3, 2, 2, roof);
            c.dot(
                x + axle + (cos * 2.).round() as i32,
                y - 3 + (sin * 2.).round() as i32,
                trim,
            );
        }
        // Insets measured from the exposed end. Keep the lamp mounts
        // and wheelbase fixed even on the sloping cab.
        let left = car == 0;
        let right = car + 1 == CAR_CENTERS.len();
        for h in 9..=47 {
            let rise = (h - 35i32).max(0);
            let inset = match region {
                Region::Komorebi => 12 - ((144 - rise * rise) as f32).sqrt().round() as i32,
                Region::Cyberpunk => rise * 2,
                Region::Alpine => rise / 2,
                Region::Nordlys => rise / 4,
            };
            let inner = (h - 42).max(0);
            let start = x - BODY_HALF + if left { inset } else { inner };
            let end = x + BODY_HALF - if right { inset } else { inner };
            let ink = match h {
                46 => trim,
                41.. => roof,
                36..=40 if region == Region::Cyberpunk => dark,
                18..=20 if region == Region::Komorebi => trim,
                9..=13 if region == Region::Alpine => trim,
                _ => body,
            };
            c.span(start, end, y - h, ink);
        }
        match region {
            Region::Alpine => {
                for dx in [-40, 21] {
                    c.rect(x + dx, y - 53, 19, 6, roof);
                    c.rect(x + dx + 2, y - 53, 15, 1, trim);
                    for vent in (3..17).step_by(3) {
                        c.rect(x + dx + vent, y - 51, 1, 3, dark);
                    }
                }
            }
            Region::Nordlys => c.rect(x - 53, y - 50, 106, 3, roof),
            Region::Cyberpunk => c.polygon(
                &[
                    (x - 41, y - 47),
                    (x - 31, y - 51),
                    (x + 31, y - 51),
                    (x + 41, y - 47),
                ],
                dark,
            ),
            Region::Komorebi => {}
        }
        if (car + 1) % 2 == 0 {
            c.line((x - 17, y - 47), (x - 8, y - 57), roof);
            c.line((x - 8, y - 57), (x + 3, y - 59), roof);
            c.line((x + 3, y - 59), (x + 15, y - 47), roof);
            c.span(x - 10, x + 6, y - 59, trim);
        }
        c.rect(x + BODY_HALF, y - 14, COUPLER, 3, dark);
        c.rect(x - 63, y - 5, 125, 1, roof);
        c.span(x - 66, x + 67, y - 17, trim);
        c.span(x - 66, x + 67, y - 15, roof);
        for (i, wx) in [-63, -27, -8, 11, 48].into_iter().enumerate() {
            if region == Region::Nordlys {
                c.rect(x + wx - 1, y - 36, 17, 14, trim);
            }
            c.rect(x + wx, y - 35, 15, 12, dark);
            c.rect(x + wx + 1, y - 34, 13, 10, glass);
            c.span(x + wx + 2, x + wx + 13, y - 25, trim);
            if occupied(key, car, i) {
                c.ellipse(x + wx + 8, y - 32, 2, 2, roof);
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
            if let Some(signal) = visit.and_then(|v| door_signal(v, i)) {
                c.rect(at - 2, y - 42, 4, 2, signal);
            }
        }
        if car == 0 || car + 1 == CAR_CENTERS.len() {
            let right = car != 0;
            let end = if right { x + 62 } else { x - 64 };
            if right == forward {
                let white = mix(light.sun, rgb(0xffffff), 0.85);
                c.rect(end, y - 31, 3, 3, white);
                c.rect(end, y - 35, 3, 2, white);
            } else {
                c.rect(end, y - 31, 3, 3, rgb(0xe85259));
            }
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
    fn passing_train_matches_unculled_at_every_pixel() {
        use crate::{projection::View, simulation::Ride, world::World};
        let ride = Ride {
            seed: 6,
            elapsed: 424.6,
            camera: crate::presets::Camera::Exterior,
            ..Ride::default()
        };
        let scene = Scene::sample(&mut World::for_ride(&ride), &ride);
        let view = View::new(scene.pose, ride.mode, ride.camera, &scene.district);
        let mut reference = Canvas::new();
        let mut actual = Canvas::new();
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for px in -220..=700 {
            let center = scene.pose.point.x + f64::from(px - WIDTH / 2) / view.track_scale();
            assert_eq!(view.track_x(center), px);
            reference.pixels.fill([0; 3]);
            actual.pixels.fill([0; 3]);
            train_body(
                &mut reference,
                &scene,
                &view,
                scene.light,
                center,
                196,
                false,
            );
            let visible = view.train_visible(center);
            assert_eq!(visible, (-204..=681).contains(&px), "center {px}");
            if visible {
                train_body(&mut actual, &scene, &view, scene.light, center, 196, false);
            }
            if matches!(px, -204 | -191 | 681) {
                assert!(reference.pixels.iter().any(|p| *p != [0; 3]));
            }
            for masked in [false, true] {
                if masked {
                    carriage(&mut reference, &scene);
                    carriage(&mut actual, &scene);
                }
                assert!(
                    actual.pixels == reference.pixels,
                    "center {px}, masked {masked}"
                );
                reference.scale_into(320, 180, &mut a);
                actual.scale_into(320, 180, &mut b);
                assert!(a == b, "scaled center {px}, masked {masked}");
            }
        }
    }

    #[test]
    fn reversing_service_only_swaps_exposed_lamps() {
        use crate::{projection::View, simulation::Ride, world::World};
        for minutes in [0., 720.] {
            let mut ride = Ride {
                minutes,
                camera: crate::presets::Camera::Exterior,
                ..Ride::default()
            };
            let stop = crate::transport::station(ride.seed, ride.region, 1);
            ride.elapsed = stop.arrival + 5.;
            let mut scene = Scene::sample(&mut World::for_ride(&ride), &ride);
            assert!(scene.visit.is_some());
            let view = View::new(scene.pose, ride.mode, ride.camera, &scene.district);
            let center = scene.pose.point.x;
            let white = mix(scene.light.sun, rgb(0xffffff), 0.85);
            let red = rgb(0xe85259);
            let draw = |scene: &Scene, player| {
                let mut c = Canvas::new();
                train_body(&mut c, scene, &view, scene.light, center, 196, player);
                c.pixels
            };
            let stopped = draw(&scene, true);
            for speed in [0., 20., -20.] {
                scene.pose.speed = speed;
                for player in [true, false] {
                    let pixels = draw(&scene, player);
                    let forward = player && speed >= 0.;
                    let mut changed = 0;
                    for (i, pixel) in pixels.iter().enumerate() {
                        let x = i as i32 % WIDTH;
                        let y = i as i32 / WIDTH;
                        let right = (437..440).contains(&x);
                        let lamp = right || (41..44).contains(&x);
                        if lamp && (165..168).contains(&y) {
                            assert_eq!(*pixel, if right == forward { white } else { red });
                        }
                        if player && *pixel != stopped[i] {
                            assert!(lamp && matches!(y,161..=162 | 165..=167));
                            changed += 1;
                        }
                    }
                    if player {
                        assert_eq!(changed, if forward { 0 } else { 30 });
                    }
                }
            }
        }
    }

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
