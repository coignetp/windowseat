mod texture;
use crate::geography::{Point, Section};
use crate::navigation::Pose;
use crate::pixels::{mix, rgb, Canvas, Color, HEIGHT, WIDTH};
use crate::presets::{Camera, Mode, Region};
use crate::random::{hash, unit};
use crate::scene::{District, Layer, Object, Scene, Support};
use crate::sky::{Light, HORIZON};
use crate::sprites::Sprite;
use crate::weather::Conditions;
use crate::world::{noise, smooth, Feature, FeatureKind, LandmarkKind};
use texture::Texture;

pub(crate) const FOCAL: f64 = 183.0;
const SIDE_FOCAL: f64 = 560.0;
const SIDE_SETBACK: f64 = 170.;
pub(crate) const SIDE_SCALE: f64 = SIDE_FOCAL / SIDE_SETBACK;

/// World-space camera basis. Heading is measured from +X toward +Z.
/// Broadside art looks coastward and reflects the horizontal axis so
/// increasing timetable distance always moves toward screen right.
struct CameraPose {
    eye: Point,
    altitude: f64,
    heading: f64,
    forward: Point,
    right: Point,
    mirror: f64,
}

impl CameraPose {
    fn new(eye: Point, altitude: f64, heading: f64, broadside: bool) -> Self {
        let (sin, cos) = heading.to_radians().sin_cos();
        let mirror = if broadside { -1. } else { 1. };
        Self {
            eye,
            altitude,
            heading,
            forward: Point { x: cos, z: sin },
            right: Point {
                x: -sin * mirror,
                z: cos * mirror,
            },
            mirror,
        }
    }
}

pub struct View {
    camera: CameraPose,
    pub broadside: bool,
    coastward_only: bool,
    focal: f64,
    setback: f64,
    height: f64,
    near: f64,
}

impl View {
    pub fn new(pose: Pose, mode: Mode, camera: Camera, district: &District) -> Self {
        // Director is resolved to its source shots before rendering. Direct
        // geometry queries retain its panoramic fallback.
        let (broadside, coastward_only) = match camera {
            Camera::Driver => (false, false),
            Camera::Exterior => (mode == Mode::Train, false),
            Camera::Window | Camera::Carriage | Camera::Landscape | Camera::Director => {
                (mode == Mode::Train, mode == Mode::Train)
            }
        };
        let turn = match camera {
            _ if broadside => 90.0,
            Camera::Window => 90.0,
            Camera::Carriage => -90.0,
            Camera::Exterior => 37.0,
            _ => 0.0,
        };
        let heading = if broadside {
            90.
        } else {
            (pose.heading + turn).rem_euclid(360.0)
        };
        let (sin, cos) = heading.to_radians().sin_cos();
        // Pull the panoramic lens back while clipping everything behind the track.
        let setback: f64 = if broadside { SIDE_SETBACK } else { 0.0 };
        let focal = if broadside { SIDE_FOCAL } else { FOCAL };
        // Settle into a low platform view before the first ramp enters the
        // aperture. The fixed carriage masks most of the lower half of the lens.
        let stop = 1. - smooth((district.station_distance(pose.point.x) - 155.) / 360.);
        let look_ahead = if broadside && camera == Camera::Carriage {
            21. * stop
        } else {
            0.
        };
        let yard = district.yard.as_ref().map_or(0., |y| {
            let outside = (y.turnout - pose.point.x).max(pose.point.x - y.buffer);
            1. - smooth(outside / 210.)
        });
        let height = match (camera, mode) {
            (Camera::Carriage, Mode::Train) => 41. - 30. * stop.max(yard),
            (Camera::Exterior, Mode::Train) => {
                // At stops the platform meets the illustrated main rail.
                // Lift the yard into view above the foreground train.
                let datum = f64::from(HEIGHT - 51 - HORIZON) / SIDE_SCALE;
                41. - ((41. - datum) * stop).max(32. * yard)
            }
            // Leave room above the sill for the platform sign and shelter.
            (Camera::Window, Mode::Train) => 36.0 - (4.0 * stop).max(7. * yard),
            // Keep the outside train shot above the raised near-bank relief.
            _ if broadside => 41.0 - 12. * yard,
            (Camera::Exterior, _) => 7.5,
            (Camera::Driver, _) => mode.profile().eye_height,
            _ => mode.profile().landscape_height,
        };
        let eye = Point {
            x: pose.point.x - cos * setback + look_ahead,
            z: pose.point.z - sin * setback,
        };
        let ground = if mode == Mode::Train {
            district.rail_height(pose.point)
        } else {
            district
                .elevation(pose.point, district.map.section(pose.point.x))
                .meters
        };
        Self {
            camera: CameraPose::new(eye, height + ground, heading, broadside),
            broadside,
            coastward_only,
            focal,
            height,
            setback,
            near: if camera == Camera::Exterior && broadside {
                // Include the foreground below the train.
                setback * (0.56 + 0.41 * stop.max(yard))
            } else if broadside && camera != Camera::Carriage {
                // Sample foreground terrain below the yard instead of
                // stretching the first row of ballast to the bottom edge.
                setback * (1. - 0.51 * yard)
            } else {
                setback.max(1.85)
            },
        }
    }

    /// The panoramic lens is pulled back for composition. Its artificial
    /// setback must not bring the bank behind a passenger into view.
    pub(crate) fn sees_rail_side(&self, lateral: f64) -> bool {
        !self.coastward_only || lateral >= 0.
    }

    /// Sun positions in the original artwork are relative to the coast (+Z).
    pub fn lighting(&self, mut light: Light) -> Light {
        if let Some((x, y)) = light.sun_at {
            let azimuth = 90.0 + (f64::from(x - WIDTH / 2) / SIDE_FOCAL).atan().to_degrees();
            let angle = (azimuth - self.camera.heading + 180.0).rem_euclid(360.0) - 180.0;
            let limit = (f64::from(WIDTH / 2 + 190) / self.focal)
                .atan()
                .to_degrees();
            light.sun_at = (angle.abs() < limit).then(|| {
                let position = WIDTH / 2 + (angle.to_radians().tan() * self.focal).round() as i32;
                (
                    if self.camera.mirror < 0.0 {
                        WIDTH - 1 - position
                    } else {
                        position
                    },
                    y,
                )
            });
        }
        light
    }

    pub fn lateral(&self) -> f64 {
        self.camera.forward.z
    }

    /// Camera displacement along screen-right, in metres. Use the same
    /// basis as project() so forward travel has no sideways component.
    pub fn screen_travel(&self, point: Point, origin: f64) -> f64 {
        point.z * self.camera.right.z + (point.x - origin) * self.camera.right.x
    }

    /// Along-track projection used by the illustrated foreground of a side shot.
    pub fn track_x(&self, x: f64) -> i32 {
        debug_assert!(self.broadside);
        (f64::from(WIDTH) / 2.0
            + self.camera.right.x * (x - self.camera.eye.x) * self.track_scale())
        .round() as i32
    }

    pub fn track_at_column(&self, column: i32) -> f64 {
        self.camera.eye.x
            + f64::from(column - WIDTH / 2) / (self.camera.right.x * self.track_scale())
    }

    /// The illustrated foreground follows the main bed through bends and
    /// grades. Keep its composition fixed relative to the bottom of the art.
    pub fn rail_row(&self, lateral: f64, rise: f64) -> i32 {
        HEIGHT - 51 - ((lateral + rise) * self.track_scale()).round() as i32
    }

    /// Vertical exaggeration of the broadside passenger artwork.
    pub fn side_height(&self, lateral: f64, metres: f64) -> i32 {
        let scale = self.side_scale(lateral) / SIDE_SCALE;
        (metres * scale * 47. / f64::from(crate::rolling_stock::passenger::HEIGHT)).round() as i32
    }

    pub fn side_scale(&self, lateral: f64) -> f64 {
        debug_assert!(self.broadside);
        self.focal / (self.setback + lateral)
    }

    pub fn side_x(&self, x: f64, lateral: f64) -> f64 {
        f64::from(WIDTH / 2)
            + self.camera.right.x * (x - self.camera.eye.x) * self.side_scale(lateral)
    }

    /// Invert the projected turnout at this column. The loop taper is
    /// shallow enough for fixed-point iteration even at the frame edges.
    pub fn loop_at(&self, district: &District, col: i32) -> Option<Point> {
        let x0 = self.track_at_column(col);
        let mut x = x0;
        for _ in 0..4 {
            let frame = district.railway.passing_frame(x)?;
            let lateral = district.railway.main(x).lateral(frame.center);
            let next = x0 + (x0 - self.camera.eye.x) * lateral / self.setback;
            if (next - x).abs() < 0.001 {
                return Some(frame.center);
            }
            x = next;
        }
        district.railway.passing_frame(x).map(|f| f.center)
    }

    pub fn project_rail(&self, district: &District, point: Point) -> Option<(i32, i32)> {
        let h = district.rail_height(point);
        if !self.broadside {
            return self.project(point, h).map(|(_, x, y, _)| (x, y));
        }
        let main = district.railway.main(point.x);
        let offset = main.lateral(point);
        Some((
            self.side_x(point.x, offset).round() as i32,
            self.rail_row(offset, h - district.rail_height(main.center)),
        ))
    }

    // A ferry follows a fixed fraction of the channel. Project its tangent
    // with the camera held still, so a passing observer cannot reverse the bow.
    fn ferry_direction(&self, point: Point, direction: i32, district: &District) -> i32 {
        let bank = district.map.section(point.x);
        let fraction = (point.z - bank.shore) / (bank.opposite - bank.shore);
        let channel = |x| {
            let b = district.map.section(x);
            b.shore + fraction * (b.opposite - b.shore)
        };
        let slope = (channel(point.x + 1.0) - channel(point.x - 1.0)) * 0.5;
        // Sign of d(across / depth)/dx. The denominator is depth squared.
        let lateral = (point.x - self.camera.eye.x) * slope - (point.z - self.camera.eye.z);
        if lateral * self.camera.mirror < 0.0 {
            -direction
        } else {
            direction
        }
    }

    pub fn track_scale(&self) -> f64 {
        debug_assert!(self.broadside);
        self.focal / self.setback
    }

    pub fn bridge_span(&self, district: &District) -> Option<std::ops::Range<i32>> {
        district.landmarks.iter().find_map(|spot| {
            if spot.kind != LandmarkKind::Bridge {
                return None;
            }
            let a = self.track_x(spot.x + spot.radius);
            let b = self.track_x(spot.x - spot.radius);
            let start = a.min(b);
            let end = a.max(b);
            (start < WIDTH + 10 && end > -10).then_some(start..end)
        })
    }

    fn ray(&self, depth: f64, column: i32) -> Point {
        let side = (f64::from(column - WIDTH / 2) + 0.5) * depth / self.focal;
        Point {
            x: self.camera.eye.x + depth * self.camera.forward.x + side * self.camera.right.x,
            z: self.camera.eye.z + depth * self.camera.forward.z + side * self.camera.right.z,
        }
    }

    fn project_height(&self, altitude: f64, depth: f64) -> i32 {
        (f64::from(HORIZON) + (self.camera.altitude - altitude) * self.focal / depth).floor() as i32
    }

    /// Where the left edge of the forward cab view meets the pole line.
    pub(crate) fn cab_wire_start(&self, z: f64) -> f64 {
        self.camera.eye.x + (self.camera.eye.z - z) * self.focal / f64::from(WIDTH / 2)
    }

    pub fn project(&self, p: Point, altitude: f64) -> Option<(f64, i32, i32, f32)> {
        let (depth, px, py, scale) = self.continuous(p, altitude)?;
        Some((depth, px.floor() as i32, py.floor() as i32, scale))
    }

    pub fn continuous(&self, p: Point, altitude: f64) -> Option<(f64, f64, f64, f32)> {
        let dx = p.x - self.camera.eye.x;
        let dz = p.z - self.camera.eye.z;
        let depth = dx * self.camera.forward.x + dz * self.camera.forward.z;
        if !(self.near.max(2.1)..1280.0).contains(&depth) {
            return None;
        }
        let across = dz * self.camera.right.z + dx * self.camera.right.x;
        let px = f64::from(WIDTH) / 2.0 + across * self.focal / depth;
        if !(-100.0..f64::from(WIDTH) + 100.0).contains(&px) {
            return None;
        }
        let y = f64::from(HORIZON) + (self.camera.altitude - altitude) * self.focal / depth;
        Some((depth, px, y, (self.focal / depth) as f32))
    }
}

struct GroundColors {
    grass: Color,
    grass_light: Color,
    gravel: Color,
    road: Color,
    line: Color,
    rail: Color,
    bank: Color,
    wood: Color,
    soil: Color,
    crop: Color,
    reflect: Color,
    platform: Color,
    boundary: Color,
    night_rain: f32,
    night: f32,
    wetness: f32,
    accumulation: f32,
    stone: Color,
    snow: Color,
}

impl GroundColors {
    fn new(region: Region, light: Light, weather: Conditions) -> Self {
        let natural = match region {
            Region::Komorebi => 0x5f8057,
            Region::Alpine => 0x628471,
            Region::Nordlys => 0x566e64,
            Region::Cyberpunk => 0x465b68,
        };
        // Give every ground material the same broad ambient response before
        // terrain normals add local sun and shade. Cloud and fog attenuation
        // lower direct light without changing the authored world palette.
        let direct = light.sunlight * (1.0 - light.cover * 0.62) * (1.0 - light.fog * 0.48);
        let shade = |hex| {
            let base = mix(rgb(hex), rgb(0x282f43), light.night * 0.68);
            mix(base, mix(light.horizon, light.sun, 0.24), direct * 0.10)
        };
        let grass = mix(shade(natural), shade(0xc0c7ca), weather.accumulation * 0.68);
        Self {
            grass,
            grass_light: mix(grass, light.horizon, 0.26),
            gravel: shade(0x918174),
            road: shade(if weather.wetness > 0.5 {
                0x545365
            } else {
                0x67636a
            }),
            line: shade(0xc5ac85),
            rail: shade(0xc7b29f),
            bank: shade(0xa89876),
            wood: shade(0x94766b),
            soil: shade(0x756b56),
            crop: mix(
                shade(if region == Region::Komorebi {
                    0x8da75f
                } else {
                    0x7d9262
                }),
                grass,
                0.24,
            ),
            reflect: mix(light.water, light.horizon, 0.26 + weather.wetness * 0.18),
            platform: mix(
                shade(0xa6a09a),
                shade(0xd0d0cc),
                weather.accumulation * 0.54,
            ),
            boundary: shade(0xd1ad6e),
            night_rain: light.night * weather.rain,
            night: light.night,
            wetness: weather.wetness,
            accumulation: weather.accumulation,
            snow: shade(0xd0d0ce),
            stone: shade(match region {
                Region::Alpine | Region::Nordlys => 0x818893,
                Region::Komorebi => 0x847978,
                Region::Cyberpunk => 0x566374,
            }),
        }
    }

    fn at(
        &self,
        point: Point,
        section: Section,
        district: &District,
        texture: Texture,
    ) -> Option<Color> {
        let Point { x, z } = point;
        let station = district.station_distance(x);
        let junction = district.junction_distance(x, station);
        let from_shore = z - section.shore;
        let from_bank = section.opposite - z;
        if junction < 3.2 && (-9.0..18.0).contains(&from_shore) {
            let slats = if z.rem_euclid(1.05) < 0.21 { 0.35 } else { 0.0 };
            return Some(mix(self.wood, self.gravel, slats));
        }
        if from_shore > 0.0 && from_bank > 0.0 {
            return if from_shore.min(from_bank) < 1.05 {
                Some(self.bank)
            } else {
                None
            };
        }
        let grain = texture.grain(district.map.key ^ 0x81d9, point, district.region);
        let rough = |color: Color, strength: f32| {
            let offset = (grain * strength * (1.0 - self.accumulation * 0.7)).round() as i16;
            color.map(|channel| (i16::from(channel) + offset).clamp(0, 255) as u8)
        };
        let main = (z - section.road).abs();
        let inland = (z - section.inland).abs();
        let crossing = junction < 3.7 && z >= section.inland - 2.8 && z <= section.path;
        let far_road = (z - (section.opposite + 9.0)).abs() < 3.0;
        let site = if station < 285. && (-3.0..80.).contains(&z) {
            district.site(x)
        } else {
            None
        };
        if let Some(deck) = site.and_then(|site| site.platform(point)) {
            let yellow = (0.35..0.85).contains(&(z - deck.front));
            let edge = z < deck.front + 0.35 || z > deck.back - 0.45;
            let joint = x.rem_euclid(5.5) < 0.17 || z.rem_euclid(2.4) < 0.10;
            if station < 0.5 && (deck.front + 0.9..deck.front + 1.9).contains(&z) {
                return Some(self.line);
            }
            let pool = district.lamp_pool(point);
            let power = ((f64::from(self.night) - 0.27) / 0.30).clamp(0.0, 1.0) as f32;
            let covered = district.sheltered(point);
            let lit = pool * power;
            let paved = mix(self.platform, rgb(0xc39668), lit * 0.52);
            let cell = hash(
                district.map.key
                    ^ (x * 1.7).floor() as i64 as u64
                    ^ ((z * 4.0).floor() as i64 as u64).rotate_left(17),
            );
            let streak = if !covered
                && self.accumulation < self.wetness + 0.08
                && cell % 5 < 2
                && (z * 5.0).rem_euclid(2.8) < 0.62
            {
                self.wetness * lit * (0.18 + unit(cell) * 0.16)
            } else {
                0.0
            };
            let paved = mix(paved, mix(rgb(0xd0a47d), self.reflect, 0.30), streak);
            return Some(if yellow {
                self.boundary
            } else if edge || joint {
                mix(paved, self.road, 0.40)
            } else {
                paved
            });
        }
        if let Some(yard) = &district.yard {
            if yard.access.contains(point, 0.) || yard.apron.contains(point, 0.) {
                return Some(if (z - 12.).abs() < 0.3 {
                    self.boundary
                } else {
                    self.road
                });
            }
        }
        if let Some(surface) = district.track_surface(point, site) {
            return Some(if surface == crate::scene::TrackSurface::Steel {
                self.rail
            } else if crossing && site.is_none() {
                self.road
            } else if crate::world::railway::sleeper(x) {
                mix(self.road, self.wood, 0.49)
            } else {
                rough(self.gravel, 34.0)
            });
        }
        if let Some(site) = site {
            let back = site.platforms.last().unwrap().back;
            let approach = (x - site.entrance.x).abs();
            let forecourt = [1.6, 6., 10., 17.][site.size as usize];
            if z >= back
                && z < section.road - 4.6
                && (approach < 1.5
                    || (approach < forecourt && z < back + 6.)
                    || (site.size == crate::world::station::Size::Major
                        && (x - site.stop.x - 56.).abs() < 2.))
            {
                let curb = approach > 1.25 && approach < 1.5;
                return Some(rough(if curb { self.line } else { self.platform }, 15.));
            }
        }
        if main < 4.6 || inland < 3.8 || crossing || far_road {
            let crosswalk = station < 5.2
                && main < 4.5
                && (1.0..5.2).contains(&station)
                && x.rem_euclid(1.45) < 0.56;
            let stripe = main < 0.13 && x.rem_euclid(13.0) < 4.5;
            let edge = (4.28..4.53).contains(&main);
            if stripe || edge || crosswalk {
                return Some(self.line);
            }
            let mut road = rough(self.road, 14.0);
            if self.night_rain > 0.25 && main < 4.6 {
                let lamp = (x / 34.0).floor() as i64;
                let key = hash(district.map.key ^ lamp as u64 ^ 0x9be2);
                let from_lamp = x - (lamp as f64 * 34.0 + f64::from(unit(key)) * 8.0);
                if (0.0..18.0).contains(&from_lamp) && from_lamp.rem_euclid(1.7) < 0.7 {
                    let reflection = (1.0 - from_lamp as f32 / 18.0)
                        * (f32::from((z * 3.0).rem_euclid(4.0) < 1.9) * 0.20 + 0.07);
                    let hue = if lamp & 1 == 0 {
                        self.boundary
                    } else {
                        mix(self.reflect, rgb(0xcd80a0), 0.50)
                    };
                    road = mix(road, hue, reflection * self.night_rain);
                }
            }
            return Some(road);
        }
        // A broad patch, individual clumps and fine aggregate. Mix the axes
        // independently so neighboring diagonal cells don't repeat.
        let sample = |u: f64, v: f64| {
            let col = (u.floor() as i64 as u64).wrapping_mul(0x9e3779b97f4a7c15);
            unit(district.map.key ^ col ^ v.floor() as i64 as u64)
        };
        let fine = (0.5 + grain).clamp(0.0, 1.0);
        let path = (z - section.path).abs();
        if path < 1.65 {
            let worn = (path - 0.85).abs() < 0.29;
            return Some(rough(
                mix(
                    self.gravel,
                    if worn { self.platform } else { self.soil },
                    0.08 + fine * 0.23,
                ),
                32.0,
            ));
        }
        let edge = from_shore.abs().min(from_bank.abs());
        if edge < 2.55 {
            let wet = edge < 0.68 + f64::from(fine) * 0.48;
            return Some(mix(
                self.bank,
                if wet { self.reflect } else { self.stone },
                0.12 + fine * 0.34,
            ));
        }
        let warp = f64::from(grain) * 0.55;
        let patch = sample((x + warp) / 8.0, (z - warp) / 5.0);
        let (x, z) = if district.region == Region::Cyberpunk {
            (x, z)
        } else {
            (x + warp * 0.65, z - warp * 0.45)
        };
        let clump = match district.region {
            Region::Komorebi => sample((x + z * 0.28) / 2.4, z / 0.85),
            Region::Alpine => sample((x - z * 0.55) / 1.8, z / 1.45),
            Region::Nordlys => sample(x / 3.6, (z + x * 0.18) / 0.95),
            Region::Cyberpunk => sample(x / 2.8, z / 2.3),
        };
        let grain = (patch * 0.24 + clump * 0.32 + fine * 0.44).clamp(0.0, 1.0);
        if let Some(color) = self.parcel(point, section, district, station, grain) {
            return Some(rough(color, 14.0));
        }
        let hedge = point.z < section.inland - 8.0 && point.z.rem_euclid(23.0) < 1.15;
        Some(if hedge {
            mix(self.grass, self.road, 0.31)
        } else {
            let ground = rough(mix(self.grass, self.grass_light, grain), 19.0);
            let material = match district.region {
                Region::Komorebi => self.crop,
                Region::Alpine => self.stone,
                Region::Nordlys => self.soil,
                Region::Cyberpunk => {
                    let joint = x.rem_euclid(2.8) < 0.14 || z.rem_euclid(2.3) < 0.14;
                    return Some(mix(
                        ground,
                        if joint { self.road } else { self.platform },
                        if joint { 0.68 } else { 0.15 + clump * 0.34 },
                    ));
                }
            };
            mix(
                ground,
                material,
                (clump - 0.63).max(0.0) * (1.0 - self.accumulation),
            )
        })
    }

    fn parcel(
        &self,
        point: Point,
        section: Section,
        district: &District,
        station: f64,
        grain: f32,
    ) -> Option<Color> {
        let Point { x, z } = point;
        if z > section.shore {
            return None;
        }
        // Let the paving thin out over several lots at the edge of town.
        let edge = district
            .landmarks
            .iter()
            .filter(|spot| matches!(spot.kind, LandmarkKind::Village | LandmarkKind::City))
            .map(|spot| spot.radius * 0.76 - (x - spot.x).abs())
            .fold(355.0 - station, f64::max);
        let town = edge > 0.0;
        if town {
            let paved =
                (z - section.road).abs() < 15.0 || (z - 11.0).abs() < 4.5 && station < 112.0;
            if paved {
                let slab = x.rem_euclid(2.8) < 0.13 || z.rem_euclid(2.3) < 0.13;
                let paving = mix(
                    self.platform,
                    self.road,
                    if slab { 0.55 } else { 0.29 + grain * 0.21 },
                );
                return Some(mix(
                    mix(self.grass, self.grass_light, grain),
                    paving,
                    smooth(edge / 68.0) as f32,
                ));
            }
        }
        let fields = district
            .landmarks
            .iter()
            .any(|spot| spot.kind == LandmarkKind::Fields && (x - spot.x).abs() < spot.radius);
        let inland = z < section.inland - 5.0;
        if district.region == Region::Komorebi
            && !town
            && z > 9.0
            && z < section.path - 5.0
            && (fields || (x / 910.0).floor().rem_euclid(3.0) == 1.0)
        {
            let bank = x.rem_euclid(34.0) < 1.20 || z.rem_euclid(18.9) < 1.40;
            let seedlings = z.rem_euclid(1.7) < 0.53 && (x + z * 0.23).rem_euclid(1.9) < 1.08;
            let ripple = (x * 0.8 + z * 2.7).rem_euclid(11.0) < 0.80;
            return Some(if bank {
                mix(self.grass, self.soil, 0.46)
            } else if seedlings {
                mix(self.crop, self.grass_light, grain * 0.34)
            } else {
                mix(
                    self.reflect,
                    self.grass,
                    if ripple { 0.17 } else { 0.39 + grain * 0.32 },
                )
            });
        }
        if inland && fields {
            let headland = x.rem_euclid(81.0) < 1.35 || z.rem_euclid(55.0) < 1.3;
            let row = (z + x * 0.096).rem_euclid(3.7);
            return Some(if headland {
                self.gravel
            } else if row < 2.45 {
                mix(self.crop, self.grass_light, grain * 0.35)
            } else {
                mix(self.soil, self.grass, grain * 0.54)
            });
        }
        None
    }
}

fn paint_terrain(
    c: &mut Canvas,
    view: &View,
    district: &District,
    colors: &GroundColors,
    light: Light,
    layers: crate::render::Layers,
    seconds: f64,
) {
    c.begin_terrain();
    let paint = |stripe| paint_stripe(stripe, view, district, colors, light, layers, seconds);
    #[cfg(target_arch = "wasm32")]
    paint(c.terrain_stripes(1).pop().unwrap());
    #[cfg(not(target_arch = "wasm32"))]
    {
        use rayon::prelude::*;
        // Independent narrower strips balance shore, open water and hills.
        let count = match rayon::current_num_threads() {
            1 => 1,
            2..=4 => 4,
            _ => 8,
        };
        c.terrain_stripes(count).into_par_iter().for_each(paint);
    }
}

fn paint_stripe(
    mut stripe: crate::pixels::TerrainStripe<'_>,
    view: &View,
    district: &District,
    colors: &GroundColors,
    light: Light,
    layers: crate::render::Layers,
    seconds: f64,
) {
    let stone = mix(colors.stone, colors.soil, 0.28);
    let mut ceiling = [HEIGHT; WIDTH as usize];
    let mut depth = view.near;
    while depth < 1450.0 {
        let haze =
            0.10 + ((depth - view.near) / 430.0_f64).min(1.0) as f32 * 0.62 + light.fog * 0.23;
        // Approximate the ground footprint from horizontal and longitudinal spacing.
        let projected = depth * depth / (view.height.max(3.5) * view.focal);
        let texture = Texture::new((depth / view.focal * projected).sqrt());
        let along_track = (view.camera.forward.z.abs() < 1e-8).then(|| {
            district
                .map
                .section(view.camera.eye.x + view.camera.forward.x * depth)
        });
        for (column, end) in ceiling[..stripe.width].iter_mut().enumerate() {
            if *end == 0 {
                continue;
            }
            let point = view.ray(depth, (stripe.start + column) as i32);
            let section = along_track.unwrap_or_else(|| district.map.section(point.x));
            let height = district.elevation(point, section);
            let row = view.project_height(height.meters, depth).max(0);
            if row >= *end {
                continue;
            }
            let color = colors.at(point, section, district, texture).map(|color| {
                let surface = if height.rock > 0.0 {
                    mix(color, stone, height.rock * 0.58)
                } else {
                    color
                };
                let shade = if height.rock > 0.045 {
                    let (sun_x, sun_z) = light.sun_direction;
                    let toward_sun = Point {
                        x: point.x + f64::from(sun_x) * 4.0,
                        z: point.z + f64::from(sun_z) * 4.0,
                    };
                    let away_from_sun = Point {
                        x: point.x - f64::from(sun_x) * 4.0,
                        z: point.z - f64::from(sun_z) * 4.0,
                    };
                    let toward = district
                        .elevation(toward_sun, district.map.section(toward_sun.x))
                        .meters;
                    let away = district
                        .elevation(away_from_sun, district.map.section(away_from_sun.x))
                        .meters;
                    ((away - toward) / 1.3).clamp(-1.0, 1.0) as f32
                } else {
                    0.0
                };
                let air = if shade >= 0.0 {
                    light.horizon
                } else {
                    light.dusk
                };
                let direct = light.sunlight * (1.0 - light.cover * 0.62) * (1.0 - light.fog * 0.48);
                let surface = if shade == 0.0 {
                    surface
                } else {
                    mix(surface, air, shade.abs() * (0.10 + direct * 0.24))
                };
                let tree_line = match district.region {
                    Region::Alpine => 41.0,
                    Region::Nordlys => 34.0,
                    _ => f64::INFINITY,
                };
                let dusting = ((height.meters - tree_line) / 18.0).clamp(0.0, 1.0) as f32;
                let surface = if dusting > 0.0 {
                    mix(surface, colors.snow, dusting * 0.55)
                } else {
                    surface
                };
                light.haze(surface, haze)
            });
            // Only exposed water retains the sky backdrop. Opaque terrain and
            // the subsequent depth-tested sprite pass mask these reflections.
            if layers.water && color.is_none() {
                let edge = (point.z - section.shore).min(section.opposite - point.z);
                let (shade, extent) = match district.region {
                    Region::Komorebi => (colors.grass, 28.0),
                    Region::Nordlys => (light.deep, 84.0),
                    Region::Alpine => (light.horizon, 60.0),
                    Region::Cyberpunk => (light.dusk, 42.0),
                };
                let shadow = (1.0 - smooth(edge / extent)) as f32;
                for y in row..*end {
                    let pixel = &mut stripe.rows[y as usize].pixels[column];
                    *pixel = mix(*pixel, shade, 0.26 * shadow);
                }
            }
            if layers.water && color.is_none() && district.region != Region::Komorebi {
                // Reflection bands use world coordinates. Phase varies by source
                // so even at a stop they never blink in unison.
                let cell = (point.x / 7.0).floor() as i64;
                let key = hash(district.map.key ^ cell as u64);
                let phase = seconds * 0.83 + point.z * 0.53 + f64::from(unit(key)) * 6.0;
                let glint = (0.62 + 0.38 * phase.sin()) as f32;
                let (tint, intensity) = match district.region {
                    Region::Cyberpunk if key % 5 == 0 => (
                        rgb([0xf04e9c, 0xb778e8, 0xffb255][(key % 3) as usize]),
                        0.13 + light.night * 0.32,
                    ),
                    Region::Nordlys if key % 11 == 0 => (
                        rgb(0xffbe78),
                        light.night
                            * 0.45
                            * smooth((point.z - section.shore) / (section.opposite - section.shore))
                                as f32,
                    ),
                    Region::Alpine => {
                        let shadow = noise(district.map.key, point.x / 130.0) as f32;
                        // Keep a cool reflection of the snow line on clear nights.
                        let sky = mix(light.deep, light.horizon, shadow);
                        let snow = light.night * (1.0 - light.cover) * (0.6 + 0.4 * shadow);
                        (mix(sky, rgb(0xb4c9ef), snow), 0.17)
                    }
                    _ => (light.water, 0.0),
                };
                if intensity > 0.0 {
                    for y in row..*end {
                        let pixel = &mut stripe.rows[y as usize].pixels[column];
                        *pixel = mix(*pixel, tint, intensity * glint);
                    }
                }
            }
            stripe.terrain_column(
                column,
                row,
                *end,
                depth as f32,
                color.map(|v| if layers.terrain { v } else { rgb(0x15151c) }),
            );
            *end = row;
        }
        // Resolve thin road and platform markings even with a distant lens.
        depth += projected.clamp(0.030, depth * 0.065 + 0.15);
    }
    // Beyond the sampled terrain, continue the distant bank to the skyline.
    // Leaving the water backdrop exposed here creates a second, floating lake.
    for (column, &end) in ceiling[..stripe.width].iter().enumerate() {
        if end > HORIZON && end < HEIGHT {
            let distant = stripe.rows[end as usize].pixels[column];
            let sky = stripe.rows[HORIZON as usize].pixels[column];
            for y in HORIZON..end {
                let fraction = (y - HORIZON) as f32 / (end - HORIZON) as f32;
                stripe.rows[y as usize].pixels[column] = mix(sky, distant, fraction);
            }
        }
    }
}

fn signal(c: &mut Canvas, x: i32, y: i32, scale: f32, height: i32, clear: bool) {
    let width = (scale * 0.42).clamp(1., 6.) as i32;
    c.rect(x - width / 2, y - height, width, height, rgb(0x413b4a));
    c.rect(
        x - width,
        y - height,
        width * 2 + 1,
        4 * width,
        rgb(0x282639),
    );
    c.ellipse(
        x,
        y - height + width * 2,
        width,
        width,
        if clear { rgb(0x81edaf) } else { rgb(0xfb695b) },
    );
}

/// Only inland signals stand in front of the player in Exterior.
pub fn near_signals(c: &mut Canvas, scene: &Scene, view: &View) {
    for placed in &scene.objects {
        if let Object::Signal(clear) = placed.object {
            let p = placed.point;
            let lateral = scene.district.railway.main(p.x).lateral(p);
            if lateral >= 0. || !view.sees_rail_side(lateral) {
                continue;
            }
            let col = view.side_x(p.x, lateral);
            if !(-10. ..f64::from(WIDTH) + 10.).contains(&col) {
                continue;
            }
            let (x, y) = view.project_rail(&scene.district, p).expect("broadside");
            signal(
                c,
                x,
                y,
                view.side_scale(lateral) as f32,
                view.side_height(lateral, 4.8),
                clear,
            );
        }
    }
}

pub fn render(
    c: &mut Canvas,
    scene: &Scene,
    view: &View,
    light: Light,
    layers: crate::render::Layers,
) {
    let colors = GroundColors::new(scene.district.region, light, scene.weather);
    paint_terrain(
        c,
        view,
        &scene.district,
        &colors,
        light,
        layers,
        scene.seconds,
    );

    c.checkpoint("terrain");
    let mut objects = Vec::new();
    for placed in &scene.objects {
        let (support, layer) = placed.object.placement();
        let enabled = match layer {
            Layer::Vegetation => layers.vegetation,
            Layer::Moving => layers.moving,
            Layer::Structures => layers.structures,
        };
        if !enabled {
            continue;
        }
        if view.broadside && matches!(support, Support::Railway) {
            // Coastward signals participate in depth sorting. The near bank
            // and the bridge deck have dedicated passes around the trains.
            if let Object::Signal(_) = placed.object {
                let p = placed.point;
                let lateral = scene.district.railway.main(p.x).lateral(p);
                if lateral >= 0. {
                    let (x, y) = view.project_rail(&scene.district, p).unwrap();
                    if (-10..WIDTH + 10).contains(&x) {
                        objects.push((
                            view.setback + lateral,
                            x,
                            y,
                            view.side_scale(lateral) as f32,
                            p,
                            placed.object,
                        ));
                    }
                }
            }
            continue;
        }
        if let Some((depth, x, y, scale)) = view.project(placed.point, placed.altitude) {
            let object = match placed.object {
                Object::Ferry(direction, key) => Object::Ferry(
                    view.ferry_direction(placed.point, direction, &scene.district),
                    key,
                ),
                other => other,
            };
            objects.push((depth, x, y, scale, placed.point, object));
        }
    }
    objects.sort_by(|a, b| b.0.total_cmp(&a.0));
    if layers.water {
        for &(_, x, y, scale, _, object) in &objects {
            if let Object::Ferry(direction, key) = object {
                let size = (scale * 1.12).clamp(0.15, 2.5);
                Sprite::new(x, y, size).reflection(c, direction, light, key, scene.seconds);
            }
        }
    }
    c.checkpoint("reflections");
    // Insert the elevated line at its parallax depth, behind near platforms.
    let mut metro =
        (layers.structures && scene.district.region == Region::Cyberpunk && view.broadside)
            .then_some(view.screen_travel(scene.pose.point, scene.origin));
    let draw_metro = |c: &mut Canvas, travel| {
        c.sprite_depth(None);
        crate::landscape::cyberpunk_railway(c, light, scene.seconds, travel);
    };
    // Insert the illustrated loop behind close infrastructure. Main-line
    // poles, the player consist and window frames still cover this pass.
    let mut loop_depth = (view.broadside && scene.mode == Mode::Train).then_some(
        view.setback + crate::world::railway::LOOP_OFFSET
            - crate::rolling_stock::passenger::HALF_WIDTH,
    );
    let loop_pass = |c: &mut Canvas| {
        c.sprite_depth(None);
        if layers.structures {
            if let Some(span) = view.bridge_span(&scene.district) {
                crate::landscape::bridge(c, view, span, light, scene);
            }
            crate::views::loop_track(c, scene, view, light);
        }
        if let Some(other) = scene.passing_train.as_ref().filter(|_| layers.moving) {
            let [left, right] = view.passing_bounds(&scene.district, other);
            if left < WIDTH && right > 0 {
                crate::views::train_body(c, scene, view, light, other.cars[1].center.x, false);
            }
        }
    };
    c.record_occluders(!view.broadside && layers.moving && scene.passing_train.is_some());
    for (depth, x, y, scale, point, object) in objects {
        if depth <= SIDE_FOCAL / crate::landscape::METRO_PARALLAX {
            if let Some(travel) = metro.take() {
                draw_metro(c, travel);
            }
        }
        if loop_depth.is_some_and(|d| depth <= d) {
            loop_pass(c);
            loop_depth = None;
        }
        c.sprite_depth(Some(depth as f32));
        let mut local_light = light;
        local_light.fog = (light.fog + (depth - view.near) as f32 / 2200.0).min(1.0);
        match object {
            Object::BridgePost { next, top } => {
                let post = local_light.haze(rgb(0x494353), 0.14);
                let rail = local_light.haze(rgb(0xb49887), 0.22);
                let head = y - (scale * crate::scene::BRIDGE_RAIL_HEIGHT as f32).round() as i32;
                c.rect(x, head, (scale * 0.10).ceil() as i32, y - head + 1, post);
                if let Some((_, nx, ny, _)) = view.project(next, top) {
                    c.line((x, head), (nx, ny), rail);
                }
            }
            Object::WaterBridge {
                next,
                deck,
                arch,
                pier,
            } => {
                let structure = local_light.haze(rgb(0x494353), 0.14);
                let rail = local_light.haze(rgb(0xb49887), 0.22);
                let section = scene.district.map.section(point.x);
                let start_z = section.shore + 2.0;
                let span = (section.opposite - section.shore - 4.0).max(1.0);
                let deck_at = |point: Point| {
                    let t = ((point.z - start_z) / span).clamp(0.0, 1.0);
                    deck + arch * 4.0 * t * (1.0 - t)
                };
                let start_deck = deck_at(point);
                let end_deck = deck_at(next);
                if let (
                    Some((_, sx, sy, _)),
                    Some((_, nx, ny, _)),
                    Some((_, rsx, rsy, _)),
                    Some((_, rnx, rny, _)),
                ) = (
                    view.project(point, start_deck),
                    view.project(next, end_deck),
                    view.project(point, start_deck + 1.4),
                    view.project(next, end_deck + 1.4),
                ) {
                    c.line((sx, sy + 2), (nx, ny + 2), structure);
                    c.line((rsx, rsy), (rnx, rny), rail);
                    c.line((sx, sy - 2), (nx, ny - 2), rail);
                    if pier {
                        c.line((x, y), (sx, sy + 1), structure);
                    }
                }
            }
            Object::Ferry(direction, _) => {
                let size = (scale * 1.12).clamp(0.15, 2.5);
                Sprite::new(x, y, size).ferry(c, direction, local_light);
            }
            Object::Station(index) => {
                let name = &scene.stations[index].name;
                let size = if view.broadside && scale > 3.0 {
                    1.5
                } else {
                    (scale * 0.29).clamp(0.10, 1.8)
                };
                Sprite::new(x, y, size).station_sign(c, local_light, name);
            }
            Object::StationDetail(index, role, key) => {
                let size = (scale * 0.26).min(1.8);
                if size >= 0.13 {
                    Sprite::new(x, y, size).station_detail(c, local_light, scene, index, role, key);
                }
            }
            Object::Shelter(design) => {
                let size = (scale * 0.25 * [1.0, 1.14, 0.88][design]).min(1.8);
                if size >= 0.13 {
                    Sprite::new(x, y, size).station_shelter(
                        c,
                        local_light,
                        scene.district.region,
                        design,
                    );
                }
            }
            Object::Planter(key) => {
                let size = (scale * 0.38).min(1.8);
                if size >= 0.20 {
                    Sprite::new(x, y, size).station_planter(c, local_light, key);
                }
            }
            Object::BicycleRack(key) => {
                let size = (scale * 0.42).min(1.8);
                if size >= 0.18 {
                    Sprite::new(x, y, size).station_bicycle_rack(c, local_light, key);
                }
            }
            Object::Signal(clear) => {
                let height = if view.broadside {
                    view.side_height(scene.district.railway.main(point.x).lateral(point), 4.8)
                } else {
                    (scale * 4.8).clamp(2., 94.) as i32
                };
                signal(c, x, y, scale, height, clear)
            }
            Object::Lamp => {
                let size = (scale * 0.18).min(2.4);
                if size >= 0.12 {
                    Sprite::new(x, y, size).streetlamp(c, local_light);
                }
            }
            Object::GroundCover(key) => {
                let distance = (point.x - scene.pose.point.x).hypot(point.z - scene.pose.point.z);
                let fade = smooth((150.0 - distance) / 40.0) as f32;
                let variation = 0.065 + unit(key ^ 97) * 0.065;
                let size = (scale * variation).min(2.5) * fade;
                if size >= 0.11 {
                    Sprite::new(x, y, size).ground_cover(
                        c,
                        local_light,
                        scene.district.region,
                        key,
                    );
                }
            }
            Object::Verge(key, plant) => {
                let size = (scale * 0.10).min(2.2);
                if size >= 0.18 {
                    let bend = plant.bend;
                    if plant.reeds {
                        Sprite::new(x, y, size * 1.6).reeds(c, local_light, key, bend);
                    } else {
                        Sprite::new(x, y, size).verge(
                            c,
                            local_light,
                            scene.district.region,
                            key,
                            bend,
                        );
                    }
                }
            }
            Object::Buoy(red) => {
                let size = (scale * 0.18).min(1.5);
                if size >= 0.11 {
                    Sprite::new(x, y, size).buoy(c, local_light, red);
                }
            }
            Object::Attachment(attachment) => {
                let size = (scale * 0.25).min(2.4);
                if size >= 0.13 {
                    crate::animation::draw_attachment(c, x, y, size, local_light, attachment);
                }
            }
            Object::Feature(feature, gait) => draw_feature(
                c,
                &feature,
                x,
                y,
                scale,
                scene.district.region,
                local_light,
                gait,
            ),
        }
    }
    if let Some(travel) = metro {
        draw_metro(c, travel);
    }
    c.record_occluders(false);
    if loop_depth.is_some() {
        loop_pass(c);
    }
    c.sprite_depth(None);
}

fn draw_feature(
    c: &mut Canvas,
    feature: &Feature,
    x: i32,
    y: i32,
    scale: f32,
    region: Region,
    light: Light,
    gait: Option<crate::animation::PedestrianPose>,
) {
    let variety = 0.78 + unit(feature.key ^ 26) * 0.39;
    let meters_per_pixel = match feature.kind {
        FeatureKind::Tree => 0.29,
        FeatureKind::Tower => 0.49,
        FeatureKind::House => 0.25,
        FeatureKind::Car => 0.16,
        FeatureKind::Person if region == Region::Cyberpunk => 0.28,
        FeatureKind::Person => 0.14,
        FeatureKind::Grass => 0.075,
        FeatureKind::Boat => 0.22,
    };
    let size = (scale * meters_per_pixel * variety).min(2.5);
    if size < 0.11 {
        return;
    }
    let sprite = Sprite::new(x, y, size);
    match feature.kind {
        FeatureKind::Tree => sprite.tree(c, region, light, feature.key),
        FeatureKind::House => sprite.house(c, region, light, feature.key),
        FeatureKind::Tower => sprite.tower(c, region, light, feature.key),
        FeatureKind::Car => sprite.car(c, light, feature.key),
        FeatureKind::Person => {
            if let Some(pose) = gait {
                sprite.person(c, light, feature.key, pose);
            }
        }
        FeatureKind::Grass => sprite.grass(c, light, feature.key),
        FeatureKind::Boat => sprite.skiff(c, light, feature.key),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulation::Ride;
    use crate::world::World;

    #[test]
    fn camera_axes_and_rail_projection_round_trip() {
        let ride = Ride {
            seed: 6,
            elapsed: 424.6,
            ..Ride::default()
        };
        let scene = Scene::sample(&mut World::for_ride(&ride), &ride);
        let district = &scene.district;
        let x = scene.pose.point.x + 35.;
        let main = district.railway.main(x).center;
        let other = district.railway.passing_frame(x).unwrap().center;
        for camera in [
            Camera::Window,
            Camera::Carriage,
            Camera::Driver,
            Camera::Exterior,
            Camera::Landscape,
            Camera::Director,
        ] {
            let v = View::new(scene.pose, ride.mode, camera, district);
            for col in [0, 120, 240, 479] {
                let p = v.ray(240., col);
                assert_eq!(v.project(p, 0.).unwrap().1, col);
                if v.broadside {
                    assert_eq!(v.track_x(v.track_at_column(col)), col);
                }
            }
            let a = v.project_rail(district, main).unwrap();
            let b = v.project_rail(district, other).unwrap();
            if camera == Camera::Driver {
                assert!(b.0 > a.0);
            } else {
                assert!(b.0 > WIDTH / 2 && b.0 < a.0);
                assert!(b.1 < a.1);
            }
        }
    }

    #[test]
    fn terrain_partitions_preserve_color_depth_and_water_at_every_column() {
        let ride = Ride::default();
        let mut world = World::new(ride.seed, ride.region);
        let scene = Scene::sample(&mut world, &ride);
        let district = &scene.district;
        let view = View::new(scene.pose, Mode::Train, Camera::Landscape, district);
        let light = view.lighting(scene.light);
        let colors = GroundColors::new(district.region, light, scene.weather);
        let draw = |count| {
            let mut canvas = Canvas::new();
            canvas.begin_terrain();
            for stripe in canvas.terrain_stripes(count) {
                paint_stripe(
                    stripe,
                    &view,
                    district,
                    &colors,
                    light,
                    crate::render::Layers::ALL,
                    scene.seconds,
                );
            }
            canvas
        };
        let mut reference = draw(1);
        let full = reference.terrain_stripes(1).pop().unwrap();
        for count in [2, 3, 4, 8] {
            let mut split = draw(count);
            let actual = split.terrain_stripes(1).pop().unwrap();
            for (a, b) in actual.rows.iter().zip(&full.rows) {
                assert_eq!(a.pixels, b.pixels);
                assert_eq!(a.depth, b.depth);
                assert_eq!(a.water, b.water);
            }
        }
    }

    #[test]
    fn broadside_cameras_share_forward_and_landscape_screen_directions() {
        let mut ride = Ride {
            elapsed: 250.0,
            camera: Camera::Window,
            ..Ride::default()
        };
        let mut world = World::new(ride.seed, ride.region);
        let first = Scene::sample(&mut world, &ride);
        let later = {
            ride.elapsed += 0.5;
            Scene::sample(&mut world, &ride)
        };
        let cameras = [
            Camera::Landscape,
            Camera::Window,
            Camera::Carriage,
            Camera::Driver,
            Camera::Exterior,
            Camera::Director,
        ];
        for camera in cameras {
            if camera == Camera::Driver {
                continue;
            }
            let view = View::new(first.pose, Mode::Train, camera, &first.district);
            let x = first.pose.point.x;
            let z = first.pose.point.z;
            let behind = view.project(Point { x: x - 25.0, z }, 0.0).unwrap().1;
            let ahead = view.project(Point { x: x + 25.0, z }, 0.0).unwrap().1;
            assert!(
                ahead > behind,
                "{camera} must place forward track to the right"
            );

            let landmark = Point { x: x + 45.0, z };
            let before = view.project(landmark, 0.0).unwrap().1;
            let later_view = View::new(later.pose, Mode::Train, camera, &later.district);
            let after = later_view.project(landmark, 0.0).unwrap().1;
            assert!(after < before, "{camera} must move fixed scenery leftward");
        }
    }

    #[test]
    fn ferry_bow_follows_projected_channel_from_either_bank() {
        let ride = Ride::default();
        let mut world = World::new(ride.seed, ride.region);
        let scene = Scene::sample(&mut world, &ride);
        let channel = |x| {
            let b = scene.district.map.section(x);
            Point {
                x,
                z: (b.shore + b.opposite) * 0.5,
            }
        };
        let point = channel(100.0);
        for (mode, heading) in [(Mode::Train, 0.0), (Mode::Walk, 0.0), (Mode::Walk, 180.0)] {
            let mut pose = scene.pose;
            pose.heading = heading;
            pose.point = point;
            pose.point.z += if heading == 0.0 { -150.0 } else { 150.0 };
            let view = View::new(pose, mode, Camera::Window, &scene.district);
            let u = |x| view.continuous(channel(x), 0.0).unwrap().1;
            for direction in [-1, 1] {
                let step = u(point.x + f64::from(direction)) - u(point.x);
                assert_eq!(
                    view.ferry_direction(point, direction, &scene.district),
                    step.signum() as i32
                );
            }
        }
    }

    #[test]
    fn panorama_travel_matches_camera_orientation() {
        let ride = Ride::default();
        let mut world = World::new(ride.seed, ride.region);
        let scene = Scene::sample(&mut world, &ride);
        let mut pose = scene.pose;
        pose.point = Point { x: 130.0, z: 5.0 };
        for (mode, camera, expected) in [
            (Mode::Train, Camera::Landscape, 30.0),
            (Mode::Train, Camera::Window, 30.0),
            (Mode::Train, Camera::Carriage, 30.0),
            (Mode::Train, Camera::Exterior, 30.0),
            (Mode::Train, Camera::Driver, 5.0),
            (Mode::Drive, Camera::Window, -30.0),
            (Mode::Drive, Camera::Carriage, 30.0),
        ] {
            let view = View::new(pose, mode, camera, &scene.district);
            assert!((view.screen_travel(pose.point, 100.0) - expected).abs() < 1e-8);
        }
    }

    #[test]
    fn terrain_rays_and_sprites_agree_on_the_same_screen_column() {
        let ride = Ride::default();
        let mut world = World::new(ride.seed, ride.region);
        let scene = Scene::sample(&mut world, &ride);
        for (mode, camera) in [
            (Mode::Train, Camera::Landscape),
            (Mode::Train, Camera::Exterior),
            (Mode::Train, Camera::Driver),
            (Mode::Walk, Camera::Carriage),
            (Mode::Drive, Camera::Exterior),
        ] {
            let view = View::new(scene.pose, mode, camera, &scene.district);
            for column in [0, 100, 240, 479] {
                for depth in [view.near + 8.0, 350.0, 900.0] {
                    let point = view.ray(depth, column);
                    let ground = scene.district.map.elevation(point);
                    let (actual, x, y, _) = view.project(point, ground).unwrap();
                    assert!((actual - depth).abs() < 1e-8);
                    assert_eq!(x, column);
                    assert_eq!(y, view.project_height(ground, depth));
                }
            }
        }
    }

    #[test]
    fn driver_camera_advances_toward_a_fixed_forward_landmark() {
        let ride = Ride::default();
        let mut world = World::new(ride.seed, ride.region);
        let scene = Scene::sample(&mut world, &ride);
        let later_pose = Pose {
            point: Point {
                x: scene.pose.point.x + 10.0,
                z: scene.pose.point.z,
            },
            ..scene.pose
        };
        let landmark = Point {
            x: scene.pose.point.x + 90.0,
            z: scene.pose.point.z,
        };
        let before = View::new(scene.pose, Mode::Train, Camera::Driver, &scene.district)
            .project(landmark, 0.0)
            .unwrap();
        let after = View::new(later_pose, Mode::Train, Camera::Driver, &scene.district)
            .project(landmark, 0.0)
            .unwrap();
        assert!(after.0 < before.0, "fixed forward scenery must get closer");
        assert!(
            after.3 > before.3,
            "fixed forward scenery must grow as we approach"
        );
        assert!(
            after.2 > before.2,
            "fixed ground scenery must move down the view"
        );
    }

    #[test]
    fn station_edges_doors_and_sidetracks_share_the_main_datum() {
        use crate::world::railway::GAUGE_HALF;
        let mut sidings = 0;
        for &region in Region::ALL {
            for seed in 0..8 {
                let mut ride = Ride {
                    region,
                    seed,
                    ..Ride::default()
                };
                ride.elapsed = ride.train().next.arrival + 3.;
                let scene = Scene::sample(&mut World::for_ride(&ride), &ride);
                let d = &scene.district;
                let x = scene.pose.point.x;
                let site = d.site(x).unwrap();
                let view = View::new(scene.pose, ride.mode, Camera::Exterior, d);
                let (_, _, row, _) = view
                    .project(scene.pose.point, d.rail_height(scene.pose.point))
                    .unwrap();
                assert!(row.abs_diff(view.rail_row(0., 0.)) <= 1);
                for door in scene
                    .visit
                    .unwrap()
                    .doors
                    .into_iter()
                    .filter(|door| door.active)
                {
                    let lip = Point {
                        x: door.point.x,
                        z: site.platforms[0].front,
                    };
                    assert!(site.platforms[0].supports(lip));
                    assert!((lip.z - door.point.z - 0.30).abs() < 1e-8);
                    let (_, _, y, _) = view.project(lip, d.rail_height(lip)).unwrap();
                    assert!(y <= row && row - y <= 5);
                }
                for i in 0..site.platforms.len() {
                    let center = if i == 0 {
                        d.railway.main(x).center.z
                    } else {
                        sidings += 1;
                        site.siding(x, i).unwrap()
                    };
                    for z in [center - GAUGE_HALF, center + GAUGE_HALF] {
                        assert_eq!(
                            d.track_surface(Point { x, z }, Some(site)),
                            Some(crate::scene::TrackSurface::Steel)
                        );
                    }
                }
            }
        }
        assert!(sidings > 0);
    }

    #[test]
    fn side_and_driver_views_project_the_same_station_sign() {
        let mut ride = Ride::default();
        ride.elapsed = ride.train().next.arrival;
        let mut world = World::new(ride.seed, ride.region);
        let scene = Scene::sample(&mut world, &ride);
        let sign = scene.objects.iter().find(|placed| {
            matches!(placed.object, Object::Station(i) if scene.stations[i].x == scene.pose.point.x)
        }).unwrap();
        let section = scene.district.map.section(sign.point.x);
        let ground = section.elevation(scene.district.map, sign.point);
        assert!((sign.altitude - ground.meters - 0.47).abs() < 1e-8);
        for camera in [Camera::Window, Camera::Driver] {
            let view = View::new(scene.pose, Mode::Train, camera, &scene.district);
            let (depth, x, y, scale) = view.project(sign.point, sign.altitude).unwrap();
            assert!((0..WIDTH).contains(&x) && (0..HEIGHT).contains(&y));
            if camera == Camera::Window {
                assert!(y < HEIGHT - 14, "sign base {y} behind the sill");
            }
            let hit = view.ray(depth, x);
            let distance = (hit.x - sign.point.x).hypot(hit.z - sign.point.z);
            assert!(distance * f64::from(scale) <= 0.501);
        }
    }

    #[test]
    fn night_paving_is_warm_under_lamps_and_stays_dark_between_them() {
        let ride = Ride {
            elapsed: 560.0,
            weather: crate::presets::Weather::Drizzle,
            ..Ride::default()
        };
        let mut world = World::new(ride.seed, ride.region);
        let scene = Scene::sample(&mut world, &ride);
        let station = scene
            .stations
            .iter()
            .find(|station| station.name == "Hinode Harbor")
            .unwrap();
        let mut light = Light::sunset();
        light.night = 1.0;
        let colors = GroundColors::new(
            scene.district.region,
            light,
            crate::weather::conditions(&ride),
        );
        let sample = |x| {
            colors
                .at(
                    Point { x, z: 11.2 },
                    scene.district.map.section(x),
                    &scene.district,
                    Texture::new(0.1),
                )
                .unwrap()
        };
        let lamp = station.x - 33.0 + 1.2;
        let between = station.x + 5.5 + 0.4;
        let brightness = |color: Color| color.into_iter().map(u16::from).sum::<u16>();
        assert!(scene.district.lamp_pool(Point { x: lamp, z: 11.2 }) > 0.99);
        assert_eq!(
            scene.district.lamp_pool(Point {
                x: between,
                z: 11.2
            }),
            0.0
        );
        assert!(brightness(sample(lamp)) > brightness(sample(between)) + 25);

        let shelter = scene
            .district
            .shelters
            .iter()
            .find(|shelter| (shelter.x - station.x).abs() < 30.0)
            .unwrap();
        assert!(scene.district.sheltered(*shelter));
        assert!(!scene.district.sheltered(Point { x: lamp, z: 11.2 }));
    }

    #[test]
    fn channel_and_docks_use_the_same_banks_in_every_world() {
        for region in Region::ALL.iter().copied() {
            let ride = Ride {
                region,
                ..Ride::default()
            };
            let mut world = World::new(ride.seed, region);
            let scene = Scene::sample(&mut world, &ride);
            let district = &scene.district;
            let colors = GroundColors::new(region, scene.light, scene.weather);
            let x = district.map.nearby_junction(scene.pose.point.x);
            for offset in [0.0, 12.0] {
                let x = x + offset;
                let section = district.map.section(x);
                let deck = Point {
                    x,
                    z: section.shore + 5.0,
                };
                assert_eq!(
                    colors
                        .at(deck, section, district, Texture::new(0.1))
                        .is_some(),
                    offset == 0.0
                );
                assert_eq!(
                    district.elevation(deck, section).meters > 0.0,
                    offset == 0.0
                );
                let channel = Point {
                    x,
                    z: (section.shore + section.opposite) * 0.5,
                };
                assert_eq!(
                    colors.at(channel, section, district, Texture::new(0.1)),
                    None
                );
                assert_eq!(district.elevation(channel, section).meters, 0.0);
            }
        }
    }
}
