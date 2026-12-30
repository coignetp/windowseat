use super::{lettering, Sprite};
use crate::pixels::{mix, rgb, Canvas};
use crate::presets::Region;
use crate::scene::Scene;
use crate::sky::Light;
use crate::world::station::Role;

impl Sprite {
    pub fn station_detail(
        self,
        c: &mut Canvas,
        light: Light,
        scene: &Scene,
        index: usize,
        role: Role,
        key: u64,
    ) {
        let region = scene.district.region;
        let (trim, wall, roof) = match region {
            Region::Komorebi => (0xd59560, 0x996c59, 0x4c5c6e),
            Region::Alpine => (0xe6cc9e, 0x935e48, 0x69596a),
            Region::Nordlys => (0xc85b50, 0x92494a, 0x465b6b),
            Region::Cyberpunk => (0x78edeb, 0x53607c, 0x383148),
        };
        let night = light.night;
        let dark = light.haze(rgb(0x302a3b), 0.08);
        let wall = mix(rgb(wall), dark, night * 0.55);
        let trim = mix(rgb(trim), light.glow, night * 0.32);
        let roof = mix(rgb(roof), dark, night * 0.45);
        let glass = mix(rgb(0x748e98), light.glow, night * 0.92);
        let snow = scene.weather.accumulation;
        let top = mix(trim, rgb(0xe4eff7), snow);
        self.ellipse(c, 0, 0, 6, 1, mix(dark, wall, 0.5));
        match role {
            Role::Board => {
                self.rect(c, -1, -24, 2, 24, dark);
                self.rect(c, -17, -29, 34, 12, roof);
                self.rect(c, -16, -28, 32, 10, rgb(0x26263b));
                self.rect(c, -18, -30, 36, 1, top);
                let station = &scene.stations[index];
                let left = station.arrival + station.dwell - scene.train_time;
                let label = if (-2.0..=1.).contains(&left) {
                    "GO".into()
                } else if (1.0..60.).contains(&left) {
                    format!("{:02} S", left.ceil() as i32)
                } else {
                    let t = (f64::from(scene.clock) + left * 0.4).rem_euclid(1440.) as u32;
                    format!("{:02}:{:02}", t / 60, t % 60)
                };
                if self.scale > 0.63 {
                    let (x, y) = self.at(-13, -26);
                    lettering(c, x, y, &label, rgb(0xffda84), self.scale.max(1.));
                }
                // Independent minute and hour hands follow the simulated clock.
                self.ellipse(c, 0, -38, 7, 7, dark);
                self.ellipse(c, 0, -38, 6, 6, rgb(0xfde5ba));
                for (period, length) in [(720., 3.), (60., 5.)] {
                    let phase = f64::from(scene.clock) / period * std::f64::consts::TAU;
                    let tip = (
                        (length * phase.sin()).round() as i32,
                        -38 - (length * phase.cos()).round() as i32,
                    );
                    self.line(c, (0, -38), tip, dark);
                }
            }
            Role::Trail => {
                self.rect(c, -1, -21, 2, 21, dark);
                for (dy, dir) in [(-19, 1), (-13, -1)] {
                    self.poly(
                        c,
                        &[
                            (-3 * dir, dy),
                            (6 * dir, dy),
                            (9 * dir, dy + 2),
                            (6 * dir, dy + 4),
                            (-3 * dir, dy + 4),
                        ],
                        trim,
                    );
                    self.rect(c, -1, dy + 2, 4, 1, roof);
                }
            }
            Role::Stairs => {
                for step in 0..8 {
                    let y = -step * 3;
                    self.rect(c, -9 + step, y - 3, 10, 3, wall);
                    self.rect(c, -9 + step, y - 3, 10, 1, trim);
                }
                self.line(c, (-9, -6), (-1, -28), dark);
                self.line(c, (1, -6), (9, -28), dark);
            }
            Role::Office | Role::Concourse | Role::Gate => {
                let (half, height) = match role {
                    Role::Concourse => (70, 42),
                    Role::Office => (27, 24),
                    _ => (11, 17),
                };
                self.rect(c, -half, -height, half * 2, height, wall);
                self.rect(c, -half, -4, half * 2, 4, dark);
                for dx in (-half + 3..half - 7).step_by(11) {
                    self.rect(c, dx, -height + 3, 9, height - 9, dark);
                    self.rect(c, dx + 1, -height + 4, 7, height - 12, glass);
                    self.rect(c, dx + 4, -height + 4, 1, height - 10, wall);
                    self.rect(c, dx, -height + 8, 9, 1, wall);
                }
                self.rect(c, -4, -13, 9, 13, dark);
                self.rect(c, -3, -12, 3, 10, glass);
                self.rect(c, 1, -12, 3, 10, glass);
                let pitch = if region == Region::Alpine { 15 } else { 6 };
                self.poly(
                    c,
                    &[
                        (-half - 3, -height),
                        (-half + 7, -height - pitch),
                        (half - 7, -height - pitch),
                        (half + 3, -height),
                    ],
                    roof,
                );
                self.rect(c, -half + 7, -height - pitch, half * 2 - 14, 2, top);
                self.rect(c, -half - 3, -height, half * 2 + 6, 2, trim);
                if role == Role::Concourse {
                    for dx in [-52, -26, 0, 26, 52] {
                        self.line(c, (dx - 9, -height), (dx, -height - 9), trim);
                        self.line(c, (dx + 9, -height), (dx, -height - 9), trim);
                    }
                }
            }
            Role::Canopy => {
                for dx in [-62, -22, 22, 62] {
                    self.rect(c, dx, -23, 2, 23, dark);
                    self.line(c, (dx, -15), (dx - 7, -23), wall);
                    self.line(c, (dx, -15), (dx + 7, -23), wall);
                }
                self.rect(c, -69, -26, 138, 4, roof);
                self.rect(c, -69, -27, 138, 1, top);
                for dx in (-64..64).step_by(24) {
                    self.rect(c, dx, -22, 10, 1, glass);
                }
                if scene.weather.rain > 0.1 {
                    let drop =
                        ((scene.seconds * 23.) as i64 + (key % 24) as i64).rem_euclid(20) as i32;
                    self.rect(c, -68, -22 + drop, 1, 3, light.horizon);
                }
            }
            _ => unreachable!("dedicated station artwork"),
        }
    }
}
