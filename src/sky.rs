use crate::random::{hash, unit};
use crate::pixels::{mix, rgb, Canvas, Color, HEIGHT, WIDTH};

pub const HORIZON: i32 = 138;

// Preserve the original generation 3 wave offsets down to pixel rounding.
#[allow(clippy::approx_constant)]
const WAVE_PHASE_RANGE: f32 = 6.283;

#[derive(Clone, Copy, PartialEq)]
pub struct Light {
    pub zenith: Color,
    pub upper: Color,
    pub peach: Color,
    pub horizon: Color,
    pub water: Color,
    pub deep: Color,
    pub dusk: Color,
    pub sun: Color,
    pub glow: Color,
    pub sunlight: f32,
    /// Horizontal direction from the world toward the sun, in world x/z axes.
    pub sun_direction: (f32, f32),
    pub sun_at: Option<(i32, i32)>,
    pub night: f32,
    pub cover: f32,
    pub fog: f32,
}

impl Light {
    pub fn sunset() -> Self {
        let sun_direction = sun_direction(328);
        Self {
            zenith: rgb(0x45496e),
            upper: rgb(0x936b8b),
            peach: rgb(0xe69991),
            horizon: rgb(0xf4b783),
            water: rgb(0x97899c),
            deep: rgb(0x3f657b),
            dusk: rgb(0x494964),
            sun: rgb(0xffecc0),
            glow: rgb(0xffae72),
            sunlight: 1.0,
            sun_direction,
            sun_at: Some((328, 94)),
            night: 0.0,
            cover: 0.38,
            fog: 0.0,
        }
    }

    pub fn haze(self, base: Color, depth: f32) -> Color {
        mix(
            base,
            mix(self.dusk, self.horizon, 0.30),
            depth + self.fog * (0.25 + 0.60 * depth),
        )
    }
}

pub fn sun_direction(screen_x: i32) -> (f32, f32) {
    let azimuth = 90.0 + ((screen_x - WIDTH / 2) as f64 / 560.0).atan().to_degrees();
    let angle = azimuth.to_radians();
    (angle.cos() as f32, angle.sin() as f32)
}

pub fn backdrop(c: &mut Canvas, light: Light, seed: u64) {
    for y in 0..HORIZON {
        let band = (y / 2 * 2) as f32;
        let color = if y < 49 {
            mix(light.zenith, light.upper, band / 49.0)
        } else if y < 104 {
            mix(light.upper, light.peach, (band - 48.0) / 55.0)
        } else {
            mix(light.peach, light.horizon, (band - 104.0) / 33.0)
        };
        c.span(0, WIDTH, y, color);
        if let Some((sx, sy)) = light.sun_at {
            if y > sy - 76 {
                let dy = (y - sy) as f32 / 82.0;
                for x in 0..WIDTH {
                    let dx = (x - sx) as f32 / 185.0;
                    let lightness = ((1.0 - dx * dx - dy * dy).max(0.0) * 12.0).floor() / 12.0;
                    if lightness > 0.0 {
                        c.blend(
                            x,
                            y,
                            light.glow,
                            lightness * light.sunlight * 0.22 * (1.0 - light.cover / 2.0),
                        );
                    }
                }
            }
        }
    }
    let stars = (light.night * (1.0 - light.cover)).clamp(0.0, 1.0);
    if stars > 0.0 {
        for i in 0..112 {
            let key = hash(seed ^ i);
            let visibility = ((stars - unit(key ^ 14)) * 8.0).clamp(0.0, 1.0);
            if visibility > 0.0 {
                let x = (key % WIDTH as u64) as i32;
                let y = ((key >> 16) % 103) as i32;
                c.blend(
                    x,
                    y,
                    rgb(0xffdfce),
                    visibility * light.night * (0.30 + unit(key ^ 22) * 0.50),
                );
            }
        }
    }
    if let Some((x, y)) = light.sun_at {
        let sun = mix(
            light.sun,
            light.horizon,
            light.cover * 0.33 + light.fog * 0.34,
        );
        c.layer((x - 13, y - 13, 27, 27), light.sunlight, |c| {
            c.ellipse(x, y, 13, 13, sun);
            for (dy, w) in [(7, 11), (9, 9), (11, 6)] {
                c.span(
                    x - w,
                    x + w + 1,
                    y + dy,
                    mix(sun, light.glow, dy as f32 / 26.0),
                );
            }
        });
    }
    for y in HORIZON..HEIGHT {
        let depth = (y - HORIZON) as f32 / (HEIGHT - HORIZON) as f32;
        c.span(
            0,
            WIDTH,
            y,
            mix(light.water, light.deep, (depth * 40.0).floor() / 40.0),
        );
    }
}

const LARGE_CLOUD: &[(i32, i32)] = &[
    (0, 19),
    (15, 17),
    (25, 13),
    (43, 13),
    (53, 6),
    (64, 6),
    (72, 1),
    (84, 0),
    (93, 4),
    (104, 4),
    (117, 10),
    (138, 12),
    (143, 15),
    (163, 16),
    (173, 21),
    (158, 22),
    (145, 22),
    (141, 24),
    (114, 23),
    (104, 25),
    (83, 24),
    (75, 25),
    (53, 22),
    (20, 23),
    (20, 21),
];

fn cloud(c: &mut Canvas, x: i32, y: i32, size: f32, key: u64, light: Light) {
    let points: Vec<_> = LARGE_CLOUD
        .iter()
        .map(|&(dx, dy)| {
            let dx = if key & 1 == 0 { dx } else { 173 - dx };
            (x + (dx as f32 * size) as i32, y + (dy as f32 * size) as i32)
        })
        .collect();
    let dark = mix(light.dusk, light.upper, 0.54 + light.cover * 0.10);
    let rose = mix(light.peach, light.horizon, 0.32);
    let rim = mix(rose, light.dusk, light.night * 0.8);
    c.polygon(&points, dark);
    let glow = [
        (3, 19),
        (45, 17),
        (63, 18),
        (80, 14),
        (88, 16),
        (111, 14),
        (120, 17),
        (150, 17),
        (171, 21),
        (144, 22),
        (139, 23),
        (112, 22),
        (104, 24),
        (84, 23),
        (75, 24),
        (53, 21),
        (23, 22),
    ];
    let edge: Vec<_> = glow
        .iter()
        .map(|&(dx, dy)| {
            let dx = if key & 1 == 0 { dx } else { 173 - dx };
            (x + (dx as f32 * size) as i32, y + (dy as f32 * size) as i32)
        })
        .collect();
    c.polygon(&edge, mix(dark, rim, 0.42));
    for n in 0..14 {
        let key = hash(key ^ n);
        let dx = (15.0 + unit(key) * 139.0) * size;
        let dy = (16.5 + unit(key ^ 3) * 5.0) * size;
        let width = (3.0 + unit(key ^ 67) * 16.0) * size;
        let start = x + dx as i32;
        c.span(
            start,
            start + width as i32,
            y + dy as i32,
            mix(dark, rim, 0.50 + unit(key ^ 55) * 0.30),
        );
    }
}

pub fn clouds(c: &mut Canvas, light: Light, seed: u64, seconds: f64) {
    let (shift, drift) = crate::animation::cloud_drift(seconds);
    let wisps = [
        (-30, 43, 1.08),
        (116, 22, 0.79),
        (287, 36, 1.04),
        (462, 14, 0.88),
        (36, 91, 0.58),
        (205, 75, 0.46),
        (364, 101, 0.58),
        (535, 61, 0.67),
        (-19, 62, 0.88),
        (172, 49, 0.83),
        (409, 70, 0.93),
        (571, 23, 0.88),
    ];
    let count = 1.0 + light.cover.sqrt() * 11.0;
    for (i, &(x, y, size)) in wisps.iter().enumerate() {
        let key = hash(seed ^ (i as u64 + 707));
        let yo = (unit(key) * 9.0) as i32 - 4;
        let x = (x + 190 + shift).rem_euclid(730) - 190;
        let opacity = crate::world::smooth(f64::from(count - i as f32)) as f32;
        c.layer((x, y + yo, 192, 32), opacity, |c| {
            cloud(c, x, y + yo, size, key, light);
        });
    }
    for i in 0..28 {
        let key = hash(seed ^ (i + 511));
        let x = ((key % 550) as i32 + drift).rem_euclid(550) - 45;
        let y = 33 + ((key >> 12) % 94) as i32;
        let col = mix(light.peach, light.upper, 0.50 + unit(key ^ 553) * 0.32);
        c.span(x, x + 5 + ((key >> 20) % 30) as i32, y, col);
    }
}

pub fn waves(c: &mut Canvas, light: Light, seed: u64, seconds: f64, distance: f64) {
    // Reduce each oscillator by its own period. A shared hourly reset jumps.
    let phase_at = |frequency: f32| {
        (seconds * f64::from(frequency)).rem_euclid(std::f64::consts::TAU) as f32
    };
    for row in HORIZON..HEIGHT {
        let depth = (row - HORIZON) as f32 / 132.0;
        let water = mix(light.water, light.deep, depth);
        let motion = (distance * f64::from(0.016 + depth * 0.085)).rem_euclid(536.0) as f32;
        let wave = phase_at(0.57 + depth * 0.47);
        let count = 22 - (depth * 13.0) as u64;
        for i in 0..count {
            let key = hash(seed ^ (row as u64).wrapping_mul(65537) ^ i);
            let phase = wave + unit(key ^ 55) * WAVE_PHASE_RANGE;
            let x = (unit(key) * 536.0 - motion + phase.sin() * (1.0 + depth * 6.0))
                .rem_euclid(536.0) as i32
                - 28;
            let width =
                (2.0 + unit(key ^ 34) * (9.0 + depth * 32.0) * (0.80 + 0.20 * phase.cos())) as i32;
            let tint = if key & 3 == 0 {
                light.dusk
            } else {
                light.peach
            };
            let ink = mix(water, tint, 0.12 + unit(key ^ 9) * 0.27);
            c.span(x, x + width, row, ink);
            if row & 1 == 0 && width > 7 {
                let edge = mix(ink, light.horizon, 0.21);
                c.span(x + width / 4, x + width / 2 + 2, row, edge);
            }
        }
        if let Some((sun_x, sun_y)) = light.sun_at {
            c.layer((sun_x - 140, row, 310, 1), light.sunlight, |c| {
                let reflection = phase_at(0.48 + depth * 0.53);
                let strength = (1.0 - light.cover * 0.68 - light.fog * 0.66)
                    * (sun_y as f32 / 116.0).clamp(0.15, 1.0);
                let spread = 8.0 + depth * 61.0;
                for i in 0..(2 + (depth * 4.0) as u64) {
                    let key = hash(seed ^ 0xabba ^ (row as u64) * 251 ^ i);
                    let phase = reflection + unit(key ^ 28) * WAVE_PHASE_RANGE;
                    let offset = (unit(key) + unit(key ^ 13) - 1.0) * spread * 2.0
                        + phase.sin() * (1.0 + depth * 10.0);
                    let width = 2 + (unit(key ^ 45) * (5.0 + depth * 23.0)) as i32;
                    let x = sun_x + offset as i32;
                    let brightness = (1.0 - offset.abs() / (spread * 2.0)).max(0.0) * strength;
                    c.span(
                        x,
                        x + width,
                        row,
                        mix(
                            water,
                            light.glow,
                            brightness * (0.43 + unit(key ^ 554) * 0.41),
                        ),
                    );
                    if key & 3 == 0 {
                        c.span(
                            x + 1,
                            x + width / 2 + 2,
                            row,
                            mix(water, light.sun, brightness * 0.85),
                        );
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::sun_direction;

    #[test]
    fn sun_direction_tracks_the_daily_arc_in_world_space() {
        let morning = sun_direction(82);
        let evening = sun_direction(355);
        for (x, z) in [morning, evening] {
            assert!((x.hypot(z) - 1.0).abs() < 1e-6);
            assert!(z > 0.0, "the sun stays on the shore-facing side");
        }
        assert!(morning.0 > 0.0);
        assert!(evening.0 < 0.0);
    }
}
