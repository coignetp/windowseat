use crate::random::{hash, unit};
use crate::pixels::{mix, rgb, Canvas, Color};
use crate::presets::Region;
use crate::sky::Light;

#[derive(Clone, Copy)]
pub struct Sprite {
    x: i32,
    y: i32,
    scale: f32,
}

impl Sprite {
    pub fn new(x: i32, y: i32, scale: f32) -> Self {
        Self { x, y, scale }
    }

    fn at(self, x: i32, y: i32) -> (i32, i32) {
        (
            self.x + (x as f32 * self.scale).round() as i32,
            self.y + (y as f32 * self.scale).round() as i32,
        )
    }

    fn rect(self, c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, color: Color) {
        let (a, b) = self.at(x, y);
        let (d, e) = self.at(x + w, y + h);
        c.rect(a, b, (d - a).max(1), (e - b).max(1), color);
    }

    fn line(self, c: &mut Canvas, a: (i32, i32), b: (i32, i32), color: Color) {
        c.line(self.at(a.0, a.1), self.at(b.0, b.1), color);
    }

    fn poly(self, c: &mut Canvas, shape: &[(i32, i32)], color: Color) {
        let shape: Vec<_> = shape.iter().map(|p| self.at(p.0, p.1)).collect();
        c.polygon(&shape, color);
    }

    fn ellipse(self, c: &mut Canvas, x: i32, y: i32, w: i32, h: i32, color: Color) {
        let (a, b) = self.at(x, y);
        c.ellipse(
            a,
            b,
            (w as f32 * self.scale).round().max(1.0) as i32,
            (h as f32 * self.scale).round().max(1.0) as i32,
            color,
        );
    }

    pub fn tree(self, c: &mut Canvas, region: Region, light: Light, key: u64) {
        let (base, top, leaf) = match region {
            Region::Komorebi => (0x345044, 0x537653, 0x87a765),
            Region::Alpine | Region::Nordlys => (0x253741, 0x426158, 0x68816c),
            Region::Cyberpunk => (0x263344, 0x36505c, 0x536d78),
        };
        let tint = |color| light.haze(mix(rgb(color), rgb(0x151d31), light.night * 0.62), 0.04);
        let (base, top, leaf) = (tint(base), tint(top), tint(leaf));
        self.rect(c, -2, -33, 3, 33, tint(0x463a43));
        self.line(c, (0, -21), (1, -3), tint(0x715450));
        if region == Region::Komorebi {
            // Layer broad, rounded crowns into the slender cedar silhouette.
            // The overlapping greens give the roadside woods a softer, sunlit
            // storybook feel while keeping the tree readable at small scale.
            let shadow = tint(0x294338);
            let mid = tint(0x638851);
            let light_leaf = tint(0xa6bd70);
            let warm_leaf = mix(light_leaf, light.sun, 0.17);
            let canopy = [
                (-13, -31, 8, 8), (-7, -37, 10, 9), (1, -39, 10, 9),
                (10, -33, 8, 8), (-16, -25, 8, 7), (-7, -27, 11, 9),
                (4, -28, 12, 9), (14, -25, 7, 7), (-11, -19, 9, 7),
                (0, -20, 12, 8), (11, -18, 8, 7),
            ];
            for (index, (x, y, w, h)) in canopy.into_iter().enumerate() {
                self.ellipse(c, x, y, w, h, if index % 3 == 0 { shadow } else { base });
            }
            for (x, y, w, h) in [
                (-11, -32, 9, 7), (-3, -37, 10, 8), (6, -33, 9, 7),
                (-13, -25, 9, 6), (-4, -28, 11, 7), (7, -26, 10, 7),
                (-7, -20, 10, 6), (4, -20, 11, 6),
            ] {
                self.ellipse(c, x, y, w, h, mid);
            }
            for (x, y, w, h) in [
                (-8, -35, 6, 4), (0, -38, 6, 4), (8, -32, 5, 4),
                (-10, -27, 5, 4), (-1, -29, 6, 4), (7, -25, 6, 4),
                (-5, -21, 5, 3), (4, -21, 6, 3),
            ] {
                self.ellipse(c, x, y, w, h, light_leaf);
            }
            for (x, y) in [(-6, -36), (2, -38), (10, -31), (-9, -27), (0, -29), (7, -24)] {
                self.rect(c, x, y, 1, 1, warm_leaf);
            }
        } else if matches!(region, Region::Alpine | Region::Nordlys) {
            let slant = (key % 7) as i32 - 3;
            let peak = -43 - (key % 12) as i32;
            for step in (0..5).rev() {
                let x = slant * (5 - step) / 5;
                let top_y = peak + step * 6;
                let width = 4 + step * 2;
                self.poly(
                    c,
                    &[
                        (x, top_y),
                        (x - width, top_y + 16),
                        (x - width + 4, top_y + 15),
                        (x - 2, top_y + 18),
                        (x + width - 3, top_y + 16),
                        (x + width, top_y + 18),
                    ],
                    base,
                );
                self.poly(
                    c,
                    &[
                        (x, top_y + 1),
                        (x + width, top_y + 15),
                        (x + width - 5, top_y + 13),
                        (x + 1, top_y + 13),
                        (x - 3, top_y + 12),
                    ],
                    top,
                );
                self.line(c, (x + 1, top_y + 6), (x + width - 2, top_y + 13), leaf);
            }
        } else {
            for i in 0..10 {
                let roll = hash(key ^ i);
                let x = (roll % 27) as i32 - 13;
                let y = -25 - (roll >> 12) as i32 % 13;
                let radius = 4 + ((roll >> 22) % 7) as i32;
                self.line(c, (0, -13), (x, y), base);
                self.ellipse(c, x, y, radius, 6, base);
                self.ellipse(c, x + 2, y - 2, radius - 1, 4, top);
                self.line(c, (x + 1, y - 5), (x + radius / 2 + 1, y - 5), leaf);
            }
        }
    }

    pub fn grass(self, c: &mut Canvas, light: Light, key: u64) {
        let dark = light.haze(rgb(0x303d42), 0.06);
        let gold = mix(dark, light.glow, 0.35 - light.night * 0.17);
        for i in 0..8 {
            let key = hash(key ^ i);
            let x = (key % 17) as i32 - 8;
            let y = -4 - ((key >> 15) % 12) as i32;
            self.line(c, (x / 3, 0), (x, y), dark);
            self.line(c, (x, y + 3), (x + 1, y), gold);
        }
    }

    pub fn house(self, c: &mut Canvas, region: Region, light: Light, key: u64) {
        let (wall, roof) = match region {
            Region::Alpine => (0xc8ad89, 0x6b514a),
            Region::Nordlys => (0xaf6357, 0x465564),
            Region::Komorebi => (0xd0a47c, 0x51465f),
            Region::Cyberpunk => (0x85939a, 0x465b68),
        };
        let house = |hex| light.haze(mix(rgb(hex), rgb(0x273148), light.night * 0.80), 0.22);
        let wall = house(wall);
        let tile = house(roof);
        let tint = mix(tile, light.glow, 0.26 - light.night * 0.14);
        let shadow = house(0x46364c);
        let dusk = 0.24 + unit(key ^ 972) * 0.17;
        let window = mix(
            house(0x566373),
            mix(rgb(0xd79c6f), light.sun, 0.26),
            crate::world::smooth(f64::from(light.night - dusk) / 0.12) as f32,
        );
        let peak = -25 - (key % 6) as i32;
        let roof = [
            (-25, -14),
            (-20, -16),
            (-10, peak),
            (10, peak),
            (22, -17),
            (25, -16),
            (26, -14),
        ];
        self.rect(c, -21, -15, 43, 15, wall);
        self.rect(c, -21, -15, 6, 15, mix(wall, shadow, 0.42));
        self.rect(c, -22, -2, 45, 2, shadow);
        self.poly(c, &roof, tile);
        for dy in (peak + 3..-14).step_by(3) {
            let span = 10 + (dy - peak);
            self.line(c, (-span, dy), (span, dy), tint);
            for x in (-span + 1..span).step_by(4) {
                self.rect(c, x, dy + 1, 1, 1, shadow);
            }
        }
        self.line(c, (-11, peak), (10, peak), tint);
        self.line(c, (-25, -14), (26, -14), shadow);
        self.rect(c, -5, -11, 9, 10, shadow);
        self.rect(c, -4, -10, 7, 6, window);
        self.rect(c, -1, -10, 1, 6, tile);
        for x in [-17, 9] {
            self.rect(c, x, -11, 9, 6, shadow);
            self.rect(c, x + 1, -10, 7, 4, window);
            self.rect(c, x + 4, -10, 1, 4, tile);
            self.rect(c, x - 1, -5, 11, 1, tint);
        }
        if key % 4 == 0 {
            self.rect(c, 5, peak - 7, 4, 8, shadow);
            self.rect(c, 4, peak - 8, 6, 2, tint);
        }
    }

    pub fn person(self, c: &mut Canvas, light: Light, key: u64, pose: crate::animation::PedestrianPose) {
        let coat = light.haze(
            rgb([0x8e566d, 0x3c6973, 0xc07d61, 0x606f91][(key % 4) as usize]),
            0.19,
        );
        let dark = light.haze(rgb(0x292a40), 0.10);
        let skin = light.haze(rgb(0xe4a78a), 0.18);
        self.rect(c, -2, -13, 4, 4, skin);
        self.rect(c, -3, -14, 5, 2, dark);
        self.rect(c, -3, -9, 6, 5, coat);
        self.rect(c, -4, -8, 2, 4, mix(coat, dark, 0.30));
        let swing = (pose.stride * 2.0).round() as i32;
        let lift = pose.lift.round() as i32;
        let left = (-1 - swing, if swing < 0 { -1 - lift } else { -1 });
        let right = (1 + swing, if swing > 0 { -1 - lift } else { -1 });
        self.line(c, (-1, -4), left, dark);
        self.line(c, (1, -4), right, dark);
        if key & 3 == 0 {
            self.rect(c, 2, -7, 4, 4, light.haze(rgb(0xa8826e), 0.18));
        }
    }

    pub fn car(self, c: &mut Canvas, light: Light, key: u64) {
        let body = light.haze(
            rgb([0x679298, 0xd28572, 0x85637b, 0xedd2a1][(key % 4) as usize]),
            0.28,
        );
        let glass = light.haze(rgb(0x4a556d), 0.16);
        let dark = light.haze(rgb(0x22263b), 0.10);
        self.poly(
            c,
            &[
                (-15, -2),
                (-15, -7),
                (-8, -8),
                (-4, -13),
                (6, -13),
                (11, -8),
                (15, -7),
                (16, -2),
            ],
            body,
        );
        self.poly(c, &[(-6, -8), (-3, -12), (5, -12), (9, -8)], glass);
        self.line(c, (1, -12), (1, -8), body);
        self.rect(c, -14, -6, 3, 2, rgb(0xb94852));
        self.rect(c, 13, -6, 3, 2, light.sun);
        self.ellipse(c, -9, -2, 3, 2, dark);
        self.ellipse(c, 9, -2, 3, 2, dark);
        if light.night > 0.4 {
            self.poly(
                c,
                &[(15, -4), (40, 0), (34, 1), (14, -2)],
                mix(body, light.horizon, 0.46),
            );
        }
    }

    pub fn tower(self, c: &mut Canvas, region: Region, light: Light, key: u64) {
        if region == Region::Cyberpunk {
            self.cyberpunk_tower(c, light, key);
            return;
        }
        let w = 12 + (key % 17) as i32;
        let h = 47 + ((key >> 14) % 95) as i32;
        let f = light.haze(
            rgb([0x565971, 0x655874, 0x465c71, 0x787086][(key % 4) as usize]),
            0.26,
        );
        let dim = mix(f, rgb(0x20243e), 0.44 + light.night * 0.23);
        let glass = mix(f, light.upper, 0.28);
        self.rect(c, -w, -h, 2 * w, h, f);
        self.rect(c, w - 7, -h, 7, h, dim);
        self.rect(c, -w - 1, -h - 1, 2 * w + 2, 2, glass);
        self.rect(c, -w + 4, -h - 6, 9, 5, dim);
        self.line(c, (-w + 7, -h - 6), (-w + 7, -h - 17), glass);
        for y in (-h + 6..0).step_by(7) {
            for x in (-w + 3..w - 8).step_by(6) {
                let roll = unit(hash(key ^ x as u64) ^ y as u64);
                let glow = light.night + light.cover * 0.22;
                let window = if roll < glow * 0.69 {
                    let colors = [light.glow, rgb(0x9bbbe9), rgb(0xf0bb92)];
                    mix(glass, colors[(key % 3) as usize], 0.42 + roll * 0.55)
                } else {
                    dim
                };
                self.rect(c, x, y, 3, 3, window);
            }
        }
        if key % 4 == 0 {
            let neon = mix(
                f,
                if key & 4 == 0 {
                    rgb(0xff6fa7)
                } else {
                    rgb(0x77deed)
                },
                0.26 + light.night * 0.66,
            );
            self.rect(c, -w - 3, -h / 2, 3, 25, neon);
            for i in 0..5 {
                self.rect(c, -w - 5, -h / 2 + i * 5 + 1, 5, 1, neon);
            }
        }
    }

    fn cyberpunk_tower(self, c: &mut Canvas, light: Light, key: u64) {
        let width = 16 + (key % 9) as i32;
        let height = 58 + ((key >> 8) % 44) as i32;
        let wall = light.haze(mix(rgb(0x554056), rgb(0x241d32), light.night * 0.35), 0.18);
        let side = light.haze(rgb(0x302438), 0.12);
        let roof = light.haze(rgb(0x8a6c85), 0.18);
        self.rect(c, -width, -height, width * 2, height, wall);
        self.rect(c, -width, -height, 5, height, side);
        self.rect(c, -width + 4, -height - 5, width * 2 - 8, 5, roof);
        self.rect(c, -width - 1, -2, width * 2 + 2, 2, side);
        // Reduce window work before individual pixels begin to shimmer at
        // distance. The coarser passes retain the building silhouette.
        let floor_step = if self.scale < 0.38 { 4 } else if self.scale < 0.7 { 2 } else { 1 };
        let room_step = if self.scale < 0.38 { 3 } else if self.scale < 0.7 { 2 } else { 1 };
        for floor in (0..height / 5).step_by(floor_step) {
            for room in (0..(width * 2 - 8) / 5).step_by(room_step) {
                let id = crate::random::hash(key ^ (floor * 37 + room * 101) as u64);
                let lit = (id % 100) < 38;
                let window = if lit {
                    let color = match (id >> 9) % 7 {
                        0 => 0xf05eaa,
                        1 => 0xb577dc,
                        _ => 0xffb45f,
                    };
                    let dusk = crate::world::smooth(f64::from(light.night - 0.20) / 0.22) as f32;
                    mix(light.haze(rgb(0x342a3d), 0.08), rgb(color), dusk)
                } else {
                    light.haze(rgb(0x342a3d), 0.08)
                };
                let x = -width + 5 + room * 5;
                let y = -height + 5 + floor * 5;
                self.rect(c, x, y, 3, 2, side);
                self.rect(c, x + 1, y, 2, 1, window);
            }
        }
        if key % 2 == 0 {
            let sign = light.haze(rgb(if key & 1 == 0 { 0xf02c86 } else { 0xff7f3f }), 0.02);
            self.rect(c, width - 12, -height / 2, 10, 27, side);
            self.rect(c, width - 11, -height / 2 + 2, 8, 21, sign);
            self.rect(c, width - 10, -height / 2 + 6, 6, 2, rgb(0xffdfa0));
            self.rect(c, width - 10, -height / 2 + 14, 6, 2, rgb(0xffdfa0));
        }
        if key % 4 == 0 {
            self.rect(c, -2, -height - 12, 1, 8, side);
            self.rect(c, -2, -height - 13, 1, 1, light.haze(rgb(0xf05c9d), 0.08));
        }
    }

    pub fn ferry(self, c: &mut Canvas, direction: i32, light: Light, key: u64) {
        let at = |dx: i32, dy: i32| self.at(direction * dx, dy);
        let hull = light.haze(rgb(0x343e59), 0.29);
        let stripe = light.haze(rgb(0xad655a), 0.36);
        let cabin = light.haze(rgb(0xf4cb9b), 0.34);
        let wake = mix(light.water, light.sun, 0.44);
        let shape = [
            at(-15, -3),
            at(-3, -2),
            at(11, -2),
            at(17, -4),
            at(12, 1),
            at(-9, 1),
            at(-13, 0),
        ];
        c.polygon(&shape, hull);
        c.line(at(-13, -2), at(13, -2), stripe);
        let house = [
            at(-6, -3),
            at(-6, -6),
            at(-5, -8),
            at(3, -8),
            at(6, -5),
            at(6, -3),
        ];
        c.polygon(&house, cabin);
        c.line(at(-7, -8), at(4, -8), stripe);
        c.line(at(-4, -6), at(3, -6), hull);
        c.line(at(0, -8), at(0, -14), hull);
        c.line(at(0, -14), at(4, -14), stripe);
        c.line(at(-11, -3), at(-11, -6), hull);
        c.line(at(-11, -6), at(-4, -10), hull);
        c.line(at(8, -4), at(12, -4), cabin);
        for i in 0..7 {
            let key = hash(key ^ i);
            let dx = -17 - i as i32 * 3;
            let dy = i as i32 % 3 + 1;
            c.line(
                at(dx, dy),
                at(dx - 2 - (key % 6) as i32, dy),
                mix(light.water, wake, 1.0 - i as f32 * 0.10),
            );
        }
        for dx in [-9, -4, 3, 5, 11] {
            let (xx, yy) = at(dx, 3);
            c.blend(xx, yy, stripe, 0.45);
        }
    }

    pub fn skiff(self, c: &mut Canvas, light: Light, key: u64) {
        let hull = light.haze(rgb(0x45495f), 0.29);
        let cabin = light.haze(rgb(0xf0c5a0), 0.33);
        let stripe = if key & 1 == 0 {
            rgb(0xb46760)
        } else {
            rgb(0x668483)
        };
        self.poly(c, &[(-17, -6), (0, -4), (18, -7), (12, 0), (-11, 0)], hull);
        self.line(c, (-14, -4), (15, -5), stripe);
        self.poly(c, &[(-5, -5), (-5, -12), (4, -12), (8, -5)], cabin);
        self.line(c, (-4, -10), (3, -10), hull);
        self.line(c, (0, -12), (0, -22), hull);
        self.line(c, (0, -21), (5, -21), stripe);
        self.line(c, (-28, 0), (-16, 1), mix(light.water, light.sun, 0.44));
    }

    pub fn buoy(self, c: &mut Canvas, light: Light, red: bool) {
        let paint = if red { rgb(0xb26263) } else { rgb(0x628f80) };
        let dark = light.haze(paint, 0.26);
        self.ellipse(c, 0, -1, 5, 2, dark);
        self.rect(c, -2, -10, 4, 10, dark);
        self.rect(c, -1, -10, 2, 2, mix(paint, light.sun, 0.57));
        self.line(c, (-4, 1), (3, 1), mix(light.water, light.sun, 0.37));
    }

    pub fn streetlamp(self, c: &mut Canvas, light: Light) {
        let pole = light.haze(rgb(0x484759), 0.17);
        let rim = mix(pole, light.horizon, 0.27);
        let bulb = mix(rgb(0xd5b28a), light.sun, 0.40);
        self.rect(c, -2, -29, 2, 29, pole);
        self.line(c, (-1, -30), (3, -34), rim);
        self.rect(c, 3, -34, 8, 2, pole);
        self.rect(c, 4, -32, 6, 1, bulb);
        self.rect(c, -3, -5, 4, 5, rim);
        let power = crate::world::smooth((f64::from(light.night) - 0.30) / 0.18) as f32;
        if power > 0.0 {
            for dx in -7..16 {
                for dy in 0..7 {
                    let (x, y) = self.at(dx, dy - 31);
                    let strength = (1.0 - (dx - 7).abs() as f32 / 15.0) * (1.0 - dy as f32 / 8.0);
                    c.blend(x, y, bulb, strength * light.night * power * 0.37);
                }
            }
        }
    }

    pub fn verge(self, c: &mut Canvas, light: Light, region: Region, key: u64) {
        let stems = light.haze(rgb(0x5f705d), 0.16);
        let petal = light.haze(rgb(if key & 1 == 0 { 0xcda77f } else { 0xbb8691 }), 0.13);
        if key % 4 == 0 {
            match region {
                Region::Komorebi => {
                    let wood = light.haze(rgb(0x826953), 0.14);
                    self.line(c, (-13, -7), (12, -7), wood);
                    self.line(c, (-13, -3), (12, -3), wood);
                    for x in [-12, -3, 6, 11] {
                        self.rect(c, x, -9, 2, 10, wood);
                    }
                    self.line(c, (-13, -8), (12, -8), mix(wood, light.horizon, 0.23));
                    return;
                }
                Region::Alpine => {
                    let stone = light.haze(rgb(0x827f79), 0.16);
                    let cap = light.haze(rgb(0xb0a897), 0.22);
                    for (x, y, w) in [(-14, -5, 8), (-7, -7, 9), (1, -5, 8), (8, -7, 7)] {
                        self.rect(c, x, y, w, 5, stone);
                        self.line(c, (x, y), (x + w - 1, y), cap);
                    }
                    self.rect(c, -11, -2, 7, 2, mix(stone, cap, 0.34));
                    self.rect(c, 2, -2, 8, 2, mix(stone, cap, 0.34));
                    return;
                }
                Region::Nordlys => {
                    let post = light.haze(rgb(0x67575b), 0.15);
                    let cap = light.haze(rgb(0xd0a47d), 0.23);
                    for x in [-10, -2, 6, 13] {
                        self.rect(c, x, -15, 2, 15, post);
                        self.rect(c, x - 1, -15, 4, 2, cap);
                    }
                    self.line(c, (-11, -8), (14, -8), mix(post, cap, 0.4));
                    return;
                }
                Region::Cyberpunk => {}
            }
        }
        for i in 0..6 {
            let hash = crate::random::hash(key ^ i);
            let x = (hash % 23) as i32 - 11;
            let y = -5 - ((hash >> 12) % 12) as i32;
            self.line(c, (x / 2, 0), (x, y), stems);
            if hash & 3 != 0 {
                self.rect(c, x, y, 2, 2, petal);
            }
        }
    }

    pub fn station_shelter(
        self,
        c: &mut Canvas,
        light: Light,
        region: Region,
        design: usize,
    ) {
        let beam = light.haze(rgb([0x534752, 0x40595f, 0x694751][design]), 0.17);
        let timber = light.haze(rgb([0xa78979, 0x8b9b8a, 0xb38d79][design]), 0.21);
        let tile = light.haze(rgb([0x655f75, 0x47727c, 0x8f6266][design]), 0.22);
        let glass = mix(
            light.haze(rgb(0x80999e), 0.36),
            rgb([0xe3aa73, 0xd3c09a, 0xe5a582][design]),
            light.night * 0.77,
        );
        let sign = mix(rgb(0xd0b391), light.sun, 0.33);
        match region {
            Region::Komorebi => {
                self.rect(c, -29, -24, 52, 22, beam);
                self.rect(c, -26, -21, 46, 16, timber);
                self.rect(c, -23, -19, 29, 11, glass);
                for x in [-23, -14, -5, 4] {
                    self.rect(c, x, -19, 1, 11, beam);
                }
                self.poly(
                    c,
                    &[(-36, -22), (-30, -29), (21, -31), (31, -24), (30, -21)],
                    tile,
                );
                self.line(c, (-30, -29), (21, -31), timber);
                self.line(c, (-35, -22), (30, -22), beam);
                self.line(c, (-29, -25), (25, -27), mix(tile, beam, 0.38));
            }
            Region::Alpine => {
                self.rect(c, -27, -24, 49, 22, beam);
                self.rect(c, -23, -20, 41, 14, timber);
                self.rect(c, -20, -19, 25, 9, glass);
                self.rect(c, -22, -5, 42, 3, mix(tile, beam, 0.44));
                self.poly(
                    c,
                    &[
                        (-39, -22),
                        (-28, -29),
                        (0, -41),
                        (29, -29),
                        (39, -22),
                        (35, -20),
                        (0, -35),
                        (-35, -20),
                    ],
                    tile,
                );
                self.line(c, (-28, -29), (0, -40), timber);
                self.line(c, (0, -40), (29, -29), timber);
                self.line(c, (-38, -22), (38, -22), beam);
            }
            Region::Nordlys => {
                self.rect(c, -29, -24, 52, 22, beam);
                self.rect(c, -26, -21, 46, 16, glass);
                self.rect(c, 5, -21, 15, 16, timber);
                self.rect(c, -23, -19, 25, 11, mix(glass, sign, light.night * 0.62));
                for x in [-23, -13, -3, 7, 17] {
                    self.rect(c, x, -20, 1, 14, beam);
                }
                self.poly(c, &[(-35, -23), (-29, -28), (23, -30), (31, -24), (30, -22)], tile);
                self.line(c, (-30, -28), (23, -30), timber);
                self.line(c, (-35, -23), (31, -23), beam);
            }
            Region::Cyberpunk => {
                self.rect(c, -29, -24, 52, 22, beam);
                self.rect(c, -26, -21, 46, 16, glass);
                self.rect(c, -23, -19, 40, 2, timber);
                self.rect(c, -23, -9, 40, 2, timber);
                self.rect(c, 9, -21, 11, 12, mix(glass, sign, light.night * 0.62));
                self.poly(c, &[(-35, -23), (-29, -29), (23, -29), (31, -23)], tile);
                self.line(c, (-35, -23), (31, -23), beam);
                let glow = light.night;
                let pink = mix(rgb(0x604253), rgb(0xf05c9d), glow);
                let amber = mix(rgb(0x6a5148), rgb(0xf3a04f), glow);
                let violet = mix(rgb(0x55435f), rgb(0xb577dc), glow);
                self.rect(c, -27, -7, 17, 7, beam);
                self.rect(c, -25, -6, 8, 4, pink);
                self.rect(c, -25, -6, 8, 1, amber);
                self.rect(c, -8, -7, 17, 7, beam);
                self.rect(c, -6, -6, 13, 4, violet);
                self.rect(c, 10, -7, 10, 7, beam);
                self.rect(c, 11, -6, 8, 4, amber);
                self.line(c, (-28, -8), (20, -8), timber);
            }
        }
        self.rect(c, 10, -20, 8, 7, sign);
        self.rect(c, 11, -18, 6, 1, beam);
        self.rect(c, 11, -16, 5, 1, beam);
        self.rect(c, -30, -24, 2, 24, beam);
        self.rect(c, 22, -24, 2, 24, beam);
        let bench_width = [11, 18, 14][design];
        self.rect(c, -23, -7, 31, 2, beam);
        self.rect(c, -21, -5, 2, 5, timber);
        self.rect(c, 5, -5, 2, 5, timber);
        self.rect(c, -bench_width / 2, -9, bench_width, 2, beam);
        self.rect(c, -bench_width / 2 + 1, -7, 2, 5, timber);
        self.rect(c, bench_width / 2 - 1, -7, 2, 5, timber);
        match (region, design) {
            (Region::Komorebi, 0) => {
                self.rect(c, -36, -5, 8, 5, beam);
                self.rect(c, -35, -8, 6, 3, mix(timber, sign, 0.30));
                self.line(c, (-33, -8), (-35, -14), mix(timber, rgb(0x68816c), 0.54));
                self.line(c, (-31, -8), (-30, -15), rgb(0x68816c));
            }
            (Region::Komorebi, 1) => {
                let rack = light.haze(rgb(0x706c70), 0.18);
                for x in [27, 35] {
                    self.line(c, (x, 0), (x, -7), rack);
                }
                self.poly(c, &[(27, -7), (29, -10), (33, -10), (35, -7)], rack);
            }
            (Region::Nordlys, 2) => {
                self.rect(c, 7, -21, 12, 14, beam);
                self.rect(c, 9, -19, 8, 10, glass);
                self.line(c, (13, -19), (13, -9), beam);
            }
            _ => {}
        }
        self.rect(c, 27, -18, 7, 18, rgb(0x87536b));
        self.rect(c, 28, -17, 5, 8, sign);
        self.rect(c, 28, -15, 4, 1, rgb(0x9d7380));
        self.rect(c, 29, -5, 3, 2, beam);
    }

    pub fn station_planter(self, c: &mut Canvas, light: Light, key: u64) {
        let wood = light.haze(rgb(0x826953), 0.13);
        let soil = light.haze(rgb(0x574b45), 0.12);
        let leaf = light.haze(rgb(if key & 1 == 0 { 0x67826a } else { 0x788866 }), 0.16);
        self.rect(c, -7, -7, 14, 6, wood);
        self.rect(c, -6, -8, 12, 2, mix(wood, light.horizon, 0.2));
        self.rect(c, -5, -6, 10, 2, soil);
        for i in 0..5 {
            let dx = ((hash(key ^ i) % 9) as i32) - 4;
            let height = 4 + (hash(key ^ (i + 61)) % 6) as i32;
            self.line(c, (dx / 2, -7), (dx, -7 - height), leaf);
            self.rect(c, dx, -7 - height, 2, 2, mix(leaf, light.sun, 0.12));
        }
    }

    pub fn station_bicycle_rack(self, c: &mut Canvas, light: Light, key: u64) {
        let metal = light.haze(rgb(0x56545f), 0.16);
        let highlight = mix(metal, light.horizon, 0.27);
        self.line(c, (-16, 0), (17, 0), metal);
        for (index, x) in [-12, 0, 12].into_iter().enumerate() {
            let rise = 9 + (hash(key ^ index as u64) % 3) as i32;
            self.line(c, (x, 0), (x, -rise), metal);
            self.poly(
                c,
                &[(x - 4, -rise), (x - 3, -rise - 3), (x + 3, -rise - 3), (x + 4, -rise)],
                highlight,
            );
        }
        self.rect(c, -17, -1, 35, 2, metal);
    }

    pub fn station_flag(self, c: &mut Canvas, light: Light, offsets: [f64; 4]) {
        let pole = light.haze(rgb(0x443c50), 0.16);
        let fabric = mix(rgb(0xb04844), pole, light.night * 0.58);
        let stripe = mix(fabric, light.sun, 0.74);
        self.line(c, (0, 0), (0, -32), pole);
        self.ellipse(c, 0, -32, 1, 1, stripe);
        for (i, wave) in offsets.windows(2).enumerate() {
            let left = i as i32 * 5;
            let right = left + 5;
            let a = -30 + wave[0].round() as i32;
            let b = -30 + wave[1].round() as i32;
            self.poly(c, &[(left, a), (right, b), (right, b + 9), (left, a + 9)], fabric);
            self.line(c, (left, a + 4), (right, b + 4), stripe);
        }
    }

    pub fn station_sign(self, c: &mut Canvas, light: Light, name: &str) {
        let dark = light.haze(rgb(0x534553), 0.18);
        let white = mix(light.horizon, rgb(0xe4caa7), 0.60);
        let text_width = (name.chars().count().min(24) * 4) as i32;
        let width = (text_width + 6).max(28);
        let left = -width / 2;
        self.rect(c, left + 4, -26, 2, 26, dark);
        self.rect(c, left + width - 6, -26, 2, 26, dark);
        self.rect(c, left, -32, width, 10, dark);
        self.rect(c, left + 1, -31, width - 2, 8, white);
        let (x, y) = self.at(-text_width / 2, -30);
        if self.scale > 0.88 {
            lettering(c, x, y, name, dark, self.scale);
        }
        self.rect(c, left + 1, -24, width - 2, 1, rgb(0x826173));
    }

}

pub fn lettering(c: &mut Canvas, x: i32, y: i32, name: &str, color: Color, scale: f32) {
    for (i, ch) in name.chars().take(24).enumerate() {
        let bits = match ch.to_ascii_uppercase() {
            'A' => [2, 5, 7, 5, 5],
            'B' => [6, 5, 6, 5, 6],
            'C' => [3, 4, 4, 4, 3],
            'D' => [6, 5, 5, 5, 6],
            'E' => [7, 4, 6, 4, 7],
            'F' => [7, 4, 6, 4, 4],
            'G' => [3, 4, 5, 5, 3],
            'H' => [5, 5, 7, 5, 5],
            'I' => [7, 2, 2, 2, 7],
            'J' => [1, 1, 1, 5, 2],
            'K' => [5, 5, 6, 5, 5],
            'L' => [4, 4, 4, 4, 7],
            'M' => [5, 7, 7, 5, 5],
            'N' => [5, 7, 7, 7, 5],
            'O' => [2, 5, 5, 5, 2],
            'P' => [6, 5, 6, 4, 4],
            'Q' => [2, 5, 5, 6, 3],
            'R' => [6, 5, 6, 5, 5],
            'S' => [3, 4, 2, 1, 6],
            'T' => [7, 2, 2, 2, 2],
            'U' | 'ü' => [5, 5, 5, 5, 7],
            'V' => [5, 5, 5, 5, 2],
            'W' => [5, 5, 7, 7, 5],
            'X' => [5, 5, 2, 5, 5],
            'Y' => [5, 5, 2, 2, 2],
            'Z' => [7, 1, 2, 4, 7],
            ' ' => [0; 5],
            _ => [7, 1, 2, 0, 2],
        };
        for (row, value) in bits.into_iter().enumerate() {
            for column in 0..3 {
                if value & (4 >> column) != 0 {
                    let dx = ((i as i32 * 4 + column) as f32 * scale).round() as i32;
                    let dy = (row as f32 * scale).round() as i32;
                    c.dot(x + dx, y + dy, color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixels::{HEIGHT, WIDTH};

    #[test]
    fn long_station_names_fit_and_letters_start_above_the_scale_threshold() {
        let names = (0..3)
            .flat_map(|seed| {
                (-12..=12).map(move |number| {
                    crate::transport::station(seed, Region::Komorebi, number).name
                })
            })
            .collect::<Vec<_>>();
        let longest = names
            .iter()
            .max_by_key(|name| name.chars().count())
            .unwrap();
        assert!(longest.chars().count() <= 24);
        let name = "ABCDEFGHIJKLMNOPQRSTUVWX";
        let blank = "                        ";
        let background = [1, 2, 3];
        let light = Light::sunset();
        let render = |scale, label| {
            let mut canvas = Canvas::new();
            canvas.pixels.fill(background);
            Sprite::new(80, 60, scale).station_sign(&mut canvas, light, label);
            canvas
        };
        let below_name = render(0.88, name);
        let below_blank = render(0.88, blank);
        let above_name = render(0.89, name);
        let above_blank = render(0.89, blank);
        assert_eq!(below_name.pixels, below_blank.pixels);
        assert_ne!(above_name.pixels, above_blank.pixels);

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let index = (y * WIDTH + x) as usize;
                if above_name.pixels[index] != above_blank.pixels[index] {
                    assert!((34..=126).contains(&x));
                    assert!((31..=40).contains(&y));
                }
            }
        }
    }
}
