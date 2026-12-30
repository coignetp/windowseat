//! Draw the same covered volume in section from the side and in perspective
//! from the cab. All ribs, lamps and sleepers are anchored to route distance.
use crate::pixels::{mix, rgb, Canvas, Color, HEIGHT, WIDTH};

use crate::projection::View;
use crate::sky::{Light, HORIZON};
use crate::world::railway::{on_rail, sleeper, Tunnel, PORTAL_HALF, ROOF};
use crate::world::smooth;

struct Lining {
    mortar: Color,
    faces: [Color; 4],
    edge: Color,
    lamp: Color,
    rock: Color,
    trim: Color,
}

impl Lining {
    fn new(light: Light, tunnel: Tunnel) -> Self {
        let stone = if tunnel.key & 4 == 0 {
            rgb(0x474150)
        } else {
            rgb(0x394252)
        };
        let face = mix(stone, rgb(0x202235), light.night * 0.63);
        Self {
            mortar: mix(face, rgb(0x121224), 0.56),
            faces: [0., 0.05, 0.10, 0.15].map(|v| mix(face, light.dusk, v)),
            edge: mix(face, light.peach, 0.20),
            lamp: mix(light.glow, rgb(0xffdf92), 0.66),
            rock: mix(rgb(0x786878), rgb(0x342e45), light.night),
            trim: mix(rgb(0xb3947a), rgb(0x555067), light.night),
        }
    }

    fn face(&self, x: f64, h: f64) -> Color {
        let rib = x.rem_euclid(12.);
        if rib < 0.33 {
            return self.mortar;
        }
        if rib < 0.44 {
            return self.edge;
        }
        let course = h.floor() as i32;
        let joint = x + f64::from(course & 1) * 1.6;
        if h.rem_euclid(1.) < 0.042 || joint.rem_euclid(3.2) < 0.04 {
            return self.mortar;
        }
        let block = (joint / 3.2).floor() as i64;
        self.faces[((block ^ i64::from(course)) & 3) as usize]
    }
}

pub fn paint(c: &mut Canvas, view: &View, light: Light, tunnel: Tunnel, x: f64) {
    let stone = Lining::new(light, tunnel);
    if view.broadside {
        side(c, view, tunnel, &stone);
    } else {
        cab(c, x, tunnel, &stone);
    }
}

fn side(c: &mut Canvas, view: &View, tunnel: Tunnel, stone: &Lining) {
    let start = view.track_x(tunnel.start);
    let end = view.track_x(tunnel.end);
    let floor = view.rail_row(0., 0.);
    // The side cutaway stretches the lining to fill the window.
    let roof = 38;
    let vertical = f64::from(floor - roof) / ROOF;
    let lamp = floor - (3.8 * vertical).round() as i32;
    let (a, b) = ((start - 80).max(0), (end + 80).min(WIDTH));
    if a >= b {
        return;
    }
    for col in a..b {
        let inside = (col - start).min(end - col);
        let x = view.track_at_column(col);
        if inside < 0 {
            // Masonry abutments and the rock cut stay outside the bore.
            let slope = f64::from(-inside) / 80.;
            let top = (40. + 152. * smooth(slope) + 6. * (x * 0.65).sin()) as i32;
            let bottom = floor - (slope * 60.) as i32;
            let color = mix(stone.rock, stone.mortar, x.rem_euclid(3.) as f32 * 0.062);
            c.rect(col, top, 1, bottom - top, color);
            for row in top..bottom {
                let v = f64::from(row);
                let seam = (x + 0.044 * v + (x * 1.7 + v * 0.13).sin() * 0.6).rem_euclid(5.5);
                if seam < 0.45 || (v - x * 2.).rem_euclid(23.) < 1.5 {
                    c.blend(col, row, stone.mortar, 0.3);
                }
            }
            c.rect(col, top, 1, 3 + (3. * (x * 1.72).sin()) as i32, stone.edge);
            if inside > -12 {
                c.rect(col, 39, 1, floor - 39, stone.trim);
                for y in (42..floor).step_by(10) {
                    c.dot(col, y, stone.rock);
                }
            }
            continue;
        }
        let rib = (x - tunnel.start).rem_euclid(12.);
        let edge = (1. - smooth(f64::from(inside) / 58.)) as f32;
        for row in 0..HEIGHT {
            let h = f64::from(floor - row) / vertical;
            let mut color = stone.face(x - tunnel.start, h);
            if row < roof || row > floor {
                color = stone.mortar;
            }
            if (117..120).contains(&row) || (floor - 22..floor - 19).contains(&row) {
                color = stone.mortar;
            }
            if row == floor - 18 || row == 120 {
                color = stone.edge;
            }
            if (rib - 6.).abs() < 3.8 && (row - lamp).abs() < 27 {
                let glow =
                    (1. - ((rib - 6.) / 3.8).powi(2) - (f64::from(row - lamp) / 27.).powi(2))
                        .max(0.);
                color = mix(color, stone.lamp, glow as f32 * 0.30);
                if (rib - 6.).abs() < 0.94 && (lamp - 2..lamp + 2).contains(&row) {
                    color = stone.lamp;
                }
            }
            c.dot(col, row, mix(color, stone.trim, edge * 0.26));
        }
    }
}

/// The cab eye is at the spring line of the arch. For each ray use the
/// nearest intersection with floor, side wall or vaulted ceiling. Rays past
/// the exit retain the daylight scene already drawn through the far opening.
fn cab(c: &mut Canvas, camera_x: f64, tunnel: Tunnel, stone: &Lining) {
    let entry = tunnel.start - camera_x;
    let exit = tunnel.end - camera_x;
    if exit <= 0. {
        return;
    }
    let eye = ROOF - PORTAL_HALF;
    let f = crate::projection::FOCAL;
    let start = if entry > 0. {
        (f * 28. / entry).ceil().min(240.) as i32
    } else {
        240
    };
    let fade = smooth((480. - entry) / 80.) as f32;
    for row in 0..HEIGHT {
        let vertical = (f64::from(HORIZON - row) - 0.5) / f;
        let floor = if vertical < 0. {
            -eye / vertical
        } else {
            f64::INFINITY
        };
        if floor < entry {
            continue;
        }
        for col in WIDTH / 2 - start..WIDTH / 2 + start {
            let lateral = (f64::from(col - WIDTH / 2) + 0.5) / f;
            let radius = (lateral * lateral + vertical.max(0.).powi(2)).sqrt();
            let wall = PORTAL_HALF / radius;
            let distance = floor.min(wall);
            if distance > exit {
                continue;
            }
            let at = camera_x + distance;
            let into = (at - tunnel.start).min(tunnel.end - at);
            let across = (lateral * distance).abs();
            let height = eye + vertical * distance;
            let color = if distance < entry {
                let r = radius * entry;
                if r > 26. {
                    continue;
                }
                let azimuth = vertical.atan2(lateral);
                if r < PORTAL_HALF + 1.65 {
                    let joint = (azimuth * 10.).rem_euclid(1.) < 0.08 && vertical > 0.;
                    if joint || r < PORTAL_HALF + 0.23 {
                        stone.mortar
                    } else {
                        stone.trim
                    }
                } else {
                    let cliff = (26. - r) / 16.;
                    let color = mix(
                        stone.rock,
                        stone.mortar,
                        ((r * 0.7 + azimuth).sin() * 0.055 + 0.15) as f32,
                    );
                    c.blend(col, row, color, fade * smooth(cliff) as f32);
                    continue;
                }
            } else {
                let rib = (at - tunnel.start).rem_euclid(12.);
                let mut color = if floor <= wall {
                    if on_rail(across) {
                        stone.trim
                    } else if across < 1.8 && sleeper(at) {
                        stone.edge
                    } else if (across - 3.8).abs() < 0.13 {
                        stone.edge
                    } else {
                        stone.mortar
                    }
                } else if (height - 3.8).abs() < 0.17 && (rib - 6.).abs() < 0.75 {
                    stone.lamp
                } else if (height - 1.3).abs() < 0.08 {
                    stone.edge
                } else {
                    stone.face(at - tunnel.start, height)
                };
                let lamp = (1. - ((rib - 6.) / 4.).powi(2) - ((height - 3.8) / 3.).powi(2)).max(0.);
                color = mix(color, stone.lamp, 0.20 * lamp as f32);
                color = mix(
                    color,
                    rgb(0x171728),
                    0.78 * smooth((distance - 12.) / 130.) as f32,
                );
                mix(color, stone.trim, 0.40 * (1. - smooth(into / 25.)) as f32)
            };
            c.blend(col, row, color, fade);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        presets::{Camera, Region, Weather},
        render::Renderer,
        simulation::Ride,
        transport,
        world::World,
    };

    #[test]
    fn short_and_long_bores_cover_the_track_and_replay_through_both_portals() {
        let region = Region::Nordlys;
        let mut world = World::new(1984, region);
        let mut lengths = std::collections::BTreeSet::new();
        for n in 0..48 {
            let from = transport::station(world.seed, region, n);
            let to = transport::station(world.seed, region, n + 1);
            let leg = world.leg_landmarks(&from, &to);
            for t in leg.iter().filter_map(Tunnel::from_canyon) {
                if !lengths.insert((t.end - t.start).round() as i32) {
                    continue;
                }
                let mid = (t.start + t.end) / 2.;
                for x in [t.start, mid, t.end] {
                    let p = world.railway(x).point(x, 0.);
                    assert!(t.covered(p));
                    assert_eq!(t.exposure(p), 0.);
                    assert!(t.covered(crate::geography::Point { z: 3., ..p }));
                }
                for camera in [
                    Camera::Landscape,
                    Camera::Window,
                    Camera::Carriage,
                    Camera::Driver,
                    Camera::Exterior,
                    Camera::Director,
                ] {
                    for minutes in [540., 1320.] {
                        let mut ride = Ride {
                            region,
                            camera,
                            weather: Weather::Storm,
                            minutes: (minutes
                                - transport::train_time_at(world.seed, region, mid) * 0.4)
                                .rem_euclid(1440.),
                            ..Ride::default()
                        };
                        let mut renderer = Renderer::new(&ride, true);
                        let mut rgb = Vec::new();
                        let mut control = Vec::new();
                        for x in [
                            t.start - 20.,
                            t.start + 0.01,
                            mid,
                            t.end - 0.01,
                            t.end + 20.,
                            mid,
                        ] {
                            ride.elapsed = transport::train_time_at(ride.seed, region, x);
                            let mut scene = crate::scene::Scene::sample(&mut world, &ride);
                            assert!((scene.pose.point.x - x).abs() < 1e-6);
                            renderer.frame_scene(&ride, &scene, 320, 180, &mut rgb);
                            if x == mid {
                                if !control.is_empty() {
                                    assert!(control == rgb);
                                }
                                control.clone_from(&rgb);
                                scene.weather.rain = 0.;
                                scene.weather.snow = 0.;
                                scene.weather.storm = 0.;
                                renderer.frame_scene(&ride, &scene, 320, 180, &mut rgb);
                                assert!(control == rgb, "rain leaked into {camera}");
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(lengths.len(), 2);
    }
}
