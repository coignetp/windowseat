use crate::random::{hash, unit};
use crate::pixels::{mix, rgb, Canvas, WIDTH};
use crate::presets::{Region, Weather};
use crate::simulation::Ride;
use crate::sky::Light;
use crate::world::{noise, smooth};

#[derive(Clone, Copy)]
pub struct Conditions {
    pub name: Weather,
    pub cover: f32,
    pub rain: f32,
    pub fog: f32,
    pub snow: f32,
    pub storm: f32,
}

impl Conditions {
    fn new(name: Weather) -> Self {
        let [cover, rain, fog, snow, storm] = match name {
            Weather::Auto | Weather::PartlyCloudy => [0.38, 0.0, 0.0, 0.0, 0.0],
            Weather::Clear => [0.03, 0.0, 0.0, 0.0, 0.0],
            Weather::Rain => [0.88, 0.68, 0.28, 0.0, 0.0],
            Weather::Fog => [0.62, 0.0, 0.91, 0.0, 0.0],
            Weather::Snow => [0.78, 0.0, 0.40, 0.82, 0.0],
            Weather::Storm => [1.0, 1.0, 0.44, 0.0, 1.0],
        };
        Self {
            name,
            cover,
            rain,
            fog,
            snow,
            storm,
        }
    }
}

pub fn conditions(ride: &Ride) -> Conditions {
    if ride.weather != Weather::Auto {
        return Conditions::new(ride.weather);
    }
    let key = hash(ride.seed ^ (ride.region as u64 + 0xd252));
    let age = if ride.still { 0.0 } else { ride.elapsed };
    let slot = (age / 187.0).floor() as i64;
    let t = smooth(((age / 187.0 - slot as f64) - 0.12) / 0.82) as f32;
    let choose = |i: i64| {
        if i <= 0 {
            return if ride.region == Region::Afterglow {
                Weather::Rain
            } else {
                Weather::PartlyCloudy
            };
        }
        let humidity = noise(key, i as f64 * 0.54);
        if humidity > 0.89 && !matches!(ride.region, Region::Nordlys | Region::Alpine) {
            Weather::Storm
        } else if humidity > 0.68 {
            match ride.region {
                Region::Alpine | Region::Nordlys => Weather::Snow,
                Region::Heartland => Weather::PartlyCloudy,
                _ => Weather::Rain,
            }
        } else if humidity > 0.50 && matches!(ride.region, Region::Moorland | Region::Nordlys) {
            Weather::Fog
        } else if humidity < 0.36 {
            Weather::Clear
        } else {
            Weather::PartlyCloudy
        }
    };
    let from = Conditions::new(choose(slot));
    let to = Conditions::new(choose(slot + 1));
    let lerp = |a, b| a + (b - a) * t;
    Conditions {
        name: if t < 0.5 { from.name } else { to.name },
        cover: lerp(from.cover, to.cover),
        rain: lerp(from.rain, to.rain),
        fog: lerp(from.fog, to.fog),
        snow: lerp(from.snow, to.snow),
        storm: lerp(from.storm, to.storm),
    }
}

const NIGHT: [u32; 9] = [
    0x111930, 0x24314f, 0x3f4b69, 0x59627e, 0x494e69, 0x263850, 0x313d58, 0xc5c6e8, 0x8488b2,
];
const DAWN: [u32; 9] = [
    0x4d557b, 0x8c799e, 0xe39fa5, 0xf5c49e, 0x9a8b9b, 0x4b657e, 0x505878, 0xffe6bd, 0xffb579,
];
const DAY: [u32; 9] = [
    0x567ba0, 0x82a1bb, 0xb7c4c6, 0xd4d7c6, 0x929eab, 0x346d87, 0x586c87, 0xfff0cb, 0xe5d6b7,
];
const GOLD: [u32; 9] = [
    0x5c7297, 0x8b8ba9, 0xc7a3a5, 0xe8c5a1, 0x9a899a, 0x4b6d84, 0x555576, 0xffefd0, 0xffc284,
];
const DUSK: [u32; 9] = [
    0x313854, 0x675273, 0xb67582, 0xdb958a, 0x776a87, 0x314a67, 0x414464, 0xf3b5a0, 0xd98b86,
];

pub fn light(ride: &Ride, weather: Conditions) -> Light {
    let base = Light::sunset();
    let sunset = [
        base.zenith,
        base.upper,
        base.peach,
        base.horizon,
        base.water,
        base.deep,
        base.dusk,
        base.sun,
        base.glow,
    ];
    let phases = [
        (0.0, NIGHT.map(rgb), 1.0),
        (270.0, NIGHT.map(rgb), 1.0),
        (347.0, DAWN.map(rgb), 0.20),
        (480.0, DAY.map(rgb), 0.0),
        (910.0, DAY.map(rgb), 0.0),
        (1000.0, GOLD.map(rgb), 0.0),
        (1050.0, sunset, 0.0),
        (1136.0, DUSK.map(rgb), 0.45),
        (1230.0, NIGHT.map(rgb), 1.0),
        (1440.0, NIGHT.map(rgb), 1.0),
    ];
    let time = ride.clock();
    let window = phases
        .windows(2)
        .find(|p| p[0].0 <= time && time < p[1].0)
        .unwrap_or(&phases[..2]);
    let [(from, a, n0), (to, b, n1)] = [window[0], window[1]];
    let t = (time - from) / (to - from);
    let night = n0 + (n1 - n0) * t;
    let tint = |i: usize| {
        let plain = mix(a[i], b[i], t);
        let slate = mix(
            rgb(0x8b8a9b),
            rgb(0x343b55),
            smooth((f64::from(night) - 0.35) / 0.5) as f32,
        );
        mix(
            plain,
            slate,
            (weather.rain * 0.49 + weather.fog * 0.51 + weather.snow * 0.32).min(0.82),
        )
    };
    let sun_at = if (338.0..1128.0).contains(&time) {
        let angle = ((time - 338.0) / (1128.0 - 338.0)) * std::f32::consts::PI;
        Some((
            82 + ((time - 338.0) * 0.346) as i32,
            127 - (angle.sin() * 105.0) as i32,
        ))
    } else {
        None
    };
    Light {
        zenith: tint(0),
        upper: tint(1),
        peach: tint(2),
        horizon: tint(3),
        water: tint(4),
        deep: tint(5),
        dusk: tint(6),
        sun: tint(7),
        glow: tint(8),
        sun_at,
        sunlight: smooth(f64::from((time - 338.0).min(1128.0 - time)) / 22.0) as f32,
        night,
        cover: weather.cover,
        fog: weather.fog,
    }
}

pub fn aurora(c: &mut Canvas, light: Light, time: f64, key: u64) {
    let intensity = smooth((f64::from(light.night) - 0.45) / 0.23) as f32;
    if intensity == 0.0 {
        return;
    }
    for x in 15..WIDTH - 15 {
        let phase = x as f64 * 0.020 + time * 0.12;
        let y = 55.0 + phase.sin() * 15.0 + (phase * 0.57).sin() * 14.0;
        let drape = 12 + (noise(key, x as f64 / 26.0) * 17.0) as i32;
        let stripe = 0.69 + unit(key ^ (x / 2) as u64) * 0.31;
        for dy in 0..drape {
            let t = dy as f32 / drape as f32;
            let fade =
                ((1.0 - t) * 1.25).min(t * 6.0) * stripe * light.night * (1.0 - light.cover) * 0.76;
            c.blend(
                x,
                (y as i32) - dy,
                mix(rgb(0x75ddac), rgb(0x759dca), t),
                fade * intensity,
            );
        }
    }
}

pub fn precipitation(c: &mut Canvas, weather: Conditions, light: Light, key: u64, time: f64) {
    let count = (weather.rain * 295.0 + weather.snow * 180.0) as u64;
    for i in 0..count {
        let key = hash(key ^ i);
        // Intensity changes density, never the phase of drops already falling.
        let speed = if weather.snow > weather.rain { 24.0 } else { 102.0 };
        let velocity = speed + f64::from(unit(key)) * 34.0;
        let y = (f64::from(unit(key ^ 147)) * 270.0 + time * velocity).rem_euclid(272.0) as i32;
        let x =
            (f64::from(unit(key ^ 19)) * 480.0 - time * velocity * 0.39).rem_euclid(485.0) as i32;
        let ink = mix(light.peach, rgb(0xc3cade), 0.72);
        if weather.snow > weather.rain {
            c.blend(x, y, ink, weather.snow * (0.30 + unit(key ^ 77) * 0.50));
            if key & 7 == 0 {
                c.blend(x + 1, y, ink, weather.snow * 0.44);
            }
        } else {
            for dy in 0..(2 + (velocity / 36.0) as i32) {
                c.blend(
                    x - dy / 2,
                    y + dy,
                    ink,
                    weather.rain * (0.17 + unit(key ^ 43) * 0.28),
                );
            }
        }
    }
    if weather.storm > 0.55 {
        let strike = time.rem_euclid(37.0 + f64::from(unit(key ^ 98)) * 14.0);
        let flash = if strike < 0.10 {
            (0.10 - strike) as f32 * 2.8
        } else {
            0.0
        };
        if flash > 0.0 {
            for pixel in &mut c.pixels {
                *pixel = mix(*pixel, rgb(0xb7c0e0), flash * weather.storm);
            }
        }
    }
}

pub fn glass_rain(c: &mut Canvas, weather: Conditions, light: Light, seconds: f64) {
    for i in 0..(weather.rain * 55.0) as u64 {
        let key = hash(i ^ 4416);
        let x = 20 + (key % 440) as i32;
        let move_y = (seconds * f64::from(2.0 + 8.0 * unit(key ^ 67))) as i64;
        let y = 18 + (((key >> 12) % 228) as i64 + move_y).rem_euclid(228) as i32;
        let ink = mix(light.water, light.sun, 0.46);
        c.blend(x, y, ink, weather.rain * 0.58);
        c.blend(x, y + 1, ink, weather.rain * 0.25);
        if key & 3 == 0 {
            for r in 1..5 {
                c.blend(x - r / 3, y + r, ink, weather.rain * 0.23);
            }
        }
    }
}
