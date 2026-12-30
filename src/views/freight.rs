use super::*;
use crate::rolling_stock::freight::{BOGIE, HALF_LENGTH, HALF_WIDTH};
use crate::{freight::LINE, geography::Point, projection::View};

// Paint the end and side of each vehicle in world metres. The same ground
// projection places the rails and the wheel contact patches in all lenses.
pub fn paint(
    c: &mut Canvas,
    scene: &Scene,
    view: &View,
    light: Light,
    structures: bool,
    moving: bool,
) {
    let Some(y) = scene.district.yard else { return };
    if view.broadside
        && (scene.pose.point.x < y.turnout - 140. || scene.pose.point.x > y.buffer + 140.)
    {
        return;
    }
    let shade = |hex| mix(rgb(hex), rgb(0x201e37), light.night * 0.68);
    let iron = shade(0x393042);
    let steel = shade(0x877b7c);
    let cream = shade(0xffda95);
    let lamp = mix(cream, rgb(0xffca72), light.night);
    let red = shade(0xb45441);
    let teal = shade(0x39626b);
    let wood = shade(0xbd8254);
    let mut face = |x: f64, z: f64, half: f64, depth: f64, kind: u8| {
        for end in [true, false] {
            let extent = if end { depth } else { half };
            let n = (extent * 16.).ceil() as i32;
            let mut last = None;
            for i in 0..=n {
                let u = extent * (2. * f64::from(i) / f64::from(n) - 1.);
                let p = if end {
                    Point {
                        x: x - half,
                        z: z + u,
                    }
                } else {
                    Point {
                        x: x + u,
                        z: z - depth,
                    }
                };
                let h = if kind == 3 {
                    scene
                        .district
                        .elevation(p, scene.district.map.section(p.x))
                        .meters
                } else {
                    // The vehicle and buffer stand on the centreline grade.
                    scene.district.rail_height(Point { x: p.x, z })
                };
                let Some((dist, col, row, s)) = view.project(p, h) else {
                    last = None;
                    continue;
                };
                let prev = last.replace(col).unwrap_or(col);
                if col == prev && i > 0 {
                    continue;
                }
                c.sprite_depth(Some(dist as f32));
                let mut band = |lo: f32, hi: f32, color| {
                    let top = row - (hi * s).round() as i32;
                    let base = row - (lo * s).round() as i32;
                    c.rect(
                        prev.min(col),
                        top,
                        (prev - col).abs() + 1,
                        (base - top).max(1),
                        if end { mix(color, iron, 0.27) } else { color },
                    );
                };
                let a = u.abs();
                if kind == 3 {
                    let bay = (u + 5.).rem_euclid(10.);
                    band(0., 8., if bay < 0.7 { steel } else { teal });
                    if (1.7..8.3).contains(&bay) {
                        band(
                            0.,
                            5.,
                            if (u * 2.).fract().abs() < 0.45 {
                                steel
                            } else {
                                iron
                            },
                        );
                        band(5., 5.45, lamp);
                    }
                    band(6., 7., if bay < 0.7 { iron } else { cream });
                    band(7.7, 8.5, iron);
                    band(8.5, 8.9, steel);
                    continue;
                }
                if kind == 4 {
                    if end || a < 0.35 {
                        band(0., 1.9, iron)
                    }
                    band(1.6, 2.4, if a < 0.6 { cream } else { red });
                    continue;
                }
                band(1., 1.45, iron);
                if !end && a > 8.45 {
                    continue;
                }
                if end || (a - BOGIE).abs() < 1.9 {
                    band(0.35, 1.3, iron);
                    if end || ((a - BOGIE).abs() - 1.).abs() < 0.68 {
                        band(0., 0.9, iron);
                        band(0.33, 0.62, steel)
                    }
                }
                band(1.4, 1.9, steel);
                match kind {
                    0 => {
                        band(1.8, 4.2, teal);
                        band(2.2, 2.65, cream);
                        if !end && u < 2. && u > -7. && u.rem_euclid(1.) < 0.44 {
                            band(2.9, 3.8, iron)
                        }
                        if !end && (2.5..7.5).contains(&u) {
                            band(3.9, 5.7, teal);
                            if a > 3.1 && a < 6.9 {
                                band(4.1, 5.35, iron);
                                band(5., 5.35, cream)
                            }
                            band(5.7, 6., steel)
                        }
                        if end && a > 0.85 {
                            band(2.8, 3.45, lamp)
                        }
                    }
                    1 => {
                        band(
                            1.8,
                            5.6,
                            if u.rem_euclid(1.5) < 0.3 {
                                shade(0x803e3d)
                            } else {
                                red
                            },
                        );
                        if !end && a < 2.9 {
                            band(
                                1.9,
                                5.3,
                                if a < 0.28 || a > 2.5 {
                                    iron
                                } else {
                                    shade(0x884348)
                                },
                            )
                        }
                        band(5.6, 5.95, steel)
                    }
                    _ => {
                        band(1.7, 2., cream);
                        if end || a < 7.5 {
                            let strap = u.rem_euclid(4.) < 0.42;
                            band(2., 3.2, if strap { iron } else { wood });
                            band(3.2, 3.4, if strap { iron } else { cream })
                        }
                    }
                }
            }
        }
    };
    if structures {
        let w = y.warehouse;
        face(w.center.x, w.center.z, w.half_x, w.half_z, 3);
        face(y.buffer, LINE, 0.45, 1.65, 4);
    }
    if let Some(train) = scene.freight.filter(|_| moving) {
        for (i, x) in train.centers.into_iter().enumerate() {
            face(x, LINE, HALF_LENGTH, HALF_WIDTH, i as u8)
        }
    }
    c.sprite_depth(None);
}
