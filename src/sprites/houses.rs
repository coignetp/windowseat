use super::*;

impl Sprite {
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
        let alternate = key & 1 != 0;
        let trim = mix(wall, light.sun, 0.22);
        let fine = self.scale >= 0.65;
        let mut block = |x, y, w, h, color| self.rect(c, x, y, w, h, color);
        // Keep all architecture inside the original roof and foundation envelope.
        if region != Region::Nordlys || alternate {
            block(-21, -15, 42, 15, wall);
            block(-21, -15, 5, 15, mix(wall, shadow, 0.42));
            block(-21, -2, 42, 2, shadow);
        }
        // A narrow service stair and rooftop aerial break up repeated city blocks.
        if region == Region::Cyberpunk && key % 3 == 2 {
            block(-16, -29, 30, 17, tile);
            block(-14, -32, 12, 4, shadow);
            block(-8, -37, 1, 6, tint);
            block(-10, -36, 5, 1, tint);
            block(12, -23, 10, 22, shadow);
            for y in [-26, -19, -12] {
                block(-13, y, 22, 4, window);
                block(-5, y, 2, 4, tile);
                block(-16, y + 4, 29, 2, shadow);
            }
            block(-11, -6, 9, 6, shadow);
            if fine {
                for y in (-21..-2).step_by(4) {
                    block(14, y, 6, 1, tint);
                }
            }
            return;
        }
        match (region, alternate) {
            (Region::Komorebi, false) => {
                block(-18, -12, 36, 9, shadow);
                for x in [-16, -8, 4, 12] {
                    block(x, -11, 6, 7, window);
                    if fine {
                        block(x + 3, -11, 1, 7, shadow);
                    }
                }
                block(-20, -3, 40, 1, trim);
                block(-25, -16, 50, 3, shadow);
                self.poly(
                    c,
                    &[
                        (-25, -16),
                        (-18, -19),
                        (-12, -25),
                        (12, -25),
                        (18, -19),
                        (25, -16),
                    ],
                    tile,
                );
                self.line(c, (-14, -25), (14, -25), tint);
                self.line(c, (-24, -16), (24, -16), tint);
            }
            (Region::Komorebi, true) => {
                block(-17, -21, 34, 8, wall);
                block(-11, -20, 22, 4, shadow);
                block(-16, -11, 10, 10, shadow);
                block(-3, -10, 21, 6, window);
                block(7, -10, 2, 6, tile);
                let cloth = house(0xb44d42);
                block(-22, -14, 44, 4, cloth);
                for x in [-21, -13, -5, 3, 11] {
                    block(x, -11, 7, 3, cloth);
                }
                if fine {
                    for x in [-8, -3, 2, 7] {
                        block(x, -20, 1, 4, wall);
                    }
                    block(16, -12, 3, 6, mix(window, cloth, 0.42));
                    block(-18, -2, 14, 1, trim);
                }
                self.poly(c, &[(-22, -21), (-5, -33), (5, -33), (22, -21)], tile);
                self.line(c, (-22, -21), (22, -21), tint);
            }
            (Region::Alpine, false) => {
                block(-20, -24, 40, 12, wall);
                block(-18, -35, 5, 13, shadow);
                block(-21, -6, 42, 5, house(0x807876));
                block(-4, -10, 8, 10, shadow);
                for x in [-16, 8] {
                    block(x, -21, 8, 7, window);
                    block(x, -9, 8, 5, window);
                }
                block(-23, -13, 46, 3, tile);
                block(-23, -17, 46, 1, shadow);
                if fine {
                    for x in (-22..23).step_by(4) {
                        block(x, -17, 2, 5, tile);
                    }
                }
                self.poly(
                    c,
                    &[
                        (-26, -22),
                        (0, -34),
                        (26, -22),
                        (22, -21),
                        (0, -29),
                        (-22, -21),
                    ],
                    tile,
                );
                self.poly(c, &[(-17, -24), (0, -31), (17, -24)], wall);
                if fine {
                    self.rect(c, -2, -28, 4, 4, tile);
                    self.rect(c, -19, -35, 7, 2, tint);
                    for x in [-17, 7] {
                        self.rect(c, x, -5, 10, 1, trim);
                    }
                }
            }
            (Region::Alpine, true) => {
                block(-21, -21, 42, 20, tile);
                block(-12, -16, 24, 16, shadow);
                block(-1, -16, 2, 16, wall);
                block(-21, -19, 42, 2, wall);
                self.poly(c, &[(-24, -20), (-15, -32), (15, -32), (24, -20)], shadow);
                self.rect(c, 5, -28, 8, 6, window);
                self.line(c, (-15, -32), (15, -32), trim);
                if fine {
                    self.line(c, (-11, -15), (-1, -2), wall);
                    self.line(c, (11, -15), (1, -2), wall);
                }
            }
            (Region::Nordlys, false) => {
                block(-21, -20, 42, 16, wall);
                block(-21, -5, 42, 2, tile);
                for x in [-20, -3, 16] {
                    block(x, -4, 4, 4, trim);
                }
                for x in [-18, -9] {
                    block(x, -16, 8, 11, shadow);
                }
                block(5, -16, 12, 6, window);
                if fine {
                    block(1, -20, 2, 15, trim);
                    block(10, -16, 1, 6, wall);
                    block(-19, -18, 19, 2, trim);
                }
                self.poly(c, &[(-21, -20), (-9, -36), (21, -20)], tile);
                self.poly(c, &[(-21, -20), (-9, -33), (3, -20)], wall);
                self.line(c, (-22, -19), (-9, -35), trim);
                self.line(c, (-9, -35), (4, -19), trim);
            }
            (Region::Nordlys, true) => {
                block(11, -31, 5, 12, shadow);
                block(-17, -12, 8, 7, window);
                block(-4, -11, 8, 10, shadow);
                block(5, -12, 18, 11, trim);
                block(7, -10, 14, 7, window);
                block(13, -10, 2, 7, tile);
                block(3, -14, 22, 3, tile);
                if fine {
                    block(-18, -6, 10, 1, trim);
                    block(-14, -12, 1, 6, wall);
                    block(-5, -12, 10, 1, trim);
                    block(10, -31, 7, 1, trim);
                }
                self.poly(c, &[(-24, -15), (-19, -23), (18, -23), (23, -15)], tile);
                self.line(c, (-24, -15), (23, -15), trim);
            }
            (Region::Cyberpunk, false) => {
                block(-21, -23, 42, 10, tile);
                block(-18, -12, 17, 12, shadow);
                block(2, -11, 16, 8, window);
                if fine {
                    for y in [-10, -7, -4] {
                        block(-18, y, 17, 1, tile);
                    }
                }
                block(-23, -16, 46, 3, shadow);
                let neon = mix(house(0x9c456e), rgb(0xd26294), light.night * 0.75);
                block(-25, -29, 8, 19, shadow);
                block(-24, -28, 6, 16, neon);
                block(-15, -21, 30, 3, neon);
                if fine {
                    for y in [-25, -20, -15] {
                        block(-23, y, 4, 2, shadow);
                    }
                }
            }
            (Region::Cyberpunk, true) => {
                block(-21, -24, 42, 12, wall);
                block(-21, -28, 21, 5, tile);
                block(5, -34, 13, 11, shadow);
                block(4, -35, 15, 3, tint);
                block(5, -29, 13, 2, tile);
                block(-21, -24, 42, 2, shadow);
                block(-18, -20, 36, 4, window);
                block(-17, -12, 16, 12, shadow);
                for x in [-11, -2, 7] {
                    block(x, -20, 2, 4, tile);
                }
                block(4, -12, 14, 8, tile);
                if fine {
                    for y in [-11, -8, -5] {
                        block(5, y, 12, 1, shadow);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pixels::WIDTH;

    const WORLDS: [Region; 4] = [
        Region::Komorebi,
        Region::Alpine,
        Region::Nordlys,
        Region::Cyberpunk,
    ];

    fn render(region: Region, key: u64, scale: f32, night: f32) -> Vec<Color> {
        let mut c = Canvas::new();
        let light = Light {
            night,
            ..Light::sunset()
        };
        Sprite::new(120, 120, scale).house(&mut c, region, light, key);
        c.pixels
    }

    #[test]
    fn regional_houses_are_distinct_and_stable() {
        for scale in [0.5, 1.5, 2.5] {
            let mut silhouettes = std::collections::HashSet::new();
            for region in WORLDS {
                for key in 0..if region == Region::Cyberpunk { 3 } else { 2 } {
                    let day = render(region, key, scale, 0.0);
                    assert_eq!(day, render(region, key, scale, 0.0));
                    let mask = |pixels: &[Color]| {
                        pixels
                            .iter()
                            .enumerate()
                            .filter_map(|(i, p)| (*p != [0; 3]).then_some(i as i32))
                            .collect::<Vec<_>>()
                    };
                    let shape = mask(&day);
                    assert_eq!(shape, mask(&render(region, key, scale, 1.0)));
                    assert!(shape.iter().any(|i| i / WIDTH == 119));
                    for i in &shape {
                        assert!(((i % WIDTH - 120).abs() as f32) <= (26.0 * scale).ceil());
                        assert!((120 - (38.0 * scale).ceil() as i32..120).contains(&(i / WIDTH)));
                    }
                    assert!(silhouettes.insert(shape), "{region:?} {key} {scale}");
                }
            }
        }
    }

    #[test]
    #[ignore = "write regional house contact sheet"]
    fn house_sheet() {
        let mut c = Canvas::new();
        for (row, region) in WORLDS.into_iter().enumerate() {
            for (col, night) in [0.0, 1.0].into_iter().enumerate() {
                let x = col as i32 * 240;
                let y = row as i32 * 67;
                c.rect(
                    x,
                    y,
                    240,
                    67,
                    if col == 0 {
                        rgb(0xacc4ca)
                    } else {
                        rgb(0x343451)
                    },
                );
                let light = Light {
                    night,
                    ..Light::sunset()
                };
                let (count, spacing, samples) = if region == Region::Cyberpunk {
                    (3, 80, [(27, 1.0), (66, 0.5)])
                } else {
                    (2, 120, [(45, 1.5), (102, 0.5)])
                };
                for key in 0..count {
                    let left = x + key as i32 * spacing;
                    for (offset, scale) in samples {
                        Sprite::new(left + offset, y + 60, scale).house(&mut c, region, light, key);
                    }
                }
            }
        }
        std::fs::create_dir_all("target/plan-review/houses").unwrap();
        std::fs::write(
            "target/plan-review/houses/sheet.rgb",
            c.pixels.as_flattened(),
        )
        .unwrap();
    }
}
