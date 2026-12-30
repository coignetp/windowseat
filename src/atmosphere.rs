use crate::pixels::{mix, rgb, Canvas, WIDTH};
use crate::random::{hash, unit};
use crate::simulation::Ride;
use crate::sky::Light;
use crate::weather::Conditions;
use crate::world::{noise, smooth};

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
        mix(plain, slate, weather.light_attenuation.min(0.82))
    };
    let sun_x = 82 + ((time - 338.0) * 0.346) as i32;
    let sun_at = if (338.0..1128.0).contains(&time) {
        let angle = ((time - 338.0) / (1128.0 - 338.0)) * std::f32::consts::PI;
        Some((sun_x, 127 - (angle.sin() * 105.0) as i32))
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
        sun_direction: crate::sky::sun_direction(sun_x.clamp(82, 355)),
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

// Fade the last few particles as density changes. Existing particles keep
// their identities and trajectories even through a rain/snow crossover.
fn particles(intensity: f32, capacity: u64) -> impl Iterator<Item = (u64, f32)> {
    let count = intensity * capacity as f32;
    (0..count.ceil() as u64).map(move |i| {
        let opacity = smooth(f64::from(count - i as f32) / 3.0) as f32;
        (i, intensity * opacity)
    })
}

pub fn precipitation(c: &mut Canvas, weather: Conditions, light: Light, key: u64, time: f64) {
    let ink = mix(light.peach, rgb(0xc3cade), 0.72);
    for (snow, intensity, capacity) in [(false, weather.rain, 295), (true, weather.snow, 180)] {
        let seed = if snow { key ^ 0x5a07 } else { key };
        let speed = if snow { 24.0 } else { 102.0 };
        for (i, opacity) in particles(intensity, capacity) {
            let id = hash(seed ^ i);
            let velocity = speed + f64::from(unit(id)) * 34.0;
            let y = (f64::from(unit(id ^ 147)) * 270.0 + time * velocity).rem_euclid(272.0) as i32;
            let x = (f64::from(unit(id ^ 19)) * 480.0 - time * velocity * 0.39).rem_euclid(485.0)
                as i32;
            if snow {
                c.blend(x, y, ink, opacity * (0.30 + unit(id ^ 77) * 0.50));
                if id & 7 == 0 {
                    c.blend(x + 1, y, ink, opacity * 0.44);
                }
            } else {
                for dy in 0..(2 + (velocity / 36.0) as i32) {
                    c.blend(
                        x - dy / 2,
                        y + dy,
                        ink,
                        opacity * (0.17 + unit(id ^ 43) * 0.28),
                    );
                }
            }
        }
    }

    // Distant sheet lightning rises and fades without a bright launch frame.
    if weather.storm > 0.55 {
        let period = 37.0 + f64::from(unit(key ^ 98)) * 14.0;
        let age = time.rem_euclid(period);
        let pulse = smooth(age / 0.45) * smooth((1.8 - age) / 1.35);
        let glow = 0.08 * pulse * smooth((f64::from(weather.storm) - 0.55) / 0.45);
        if glow > 0.0 {
            for pixel in &mut c.pixels {
                *pixel = mix(*pixel, rgb(0xb7c0e0), glow as f32);
            }
        }
    }
}

pub fn glass_rain(c: &mut Canvas, weather: Conditions, light: Light, seconds: f64) {
    for (i, opacity) in particles(weather.rain, 55) {
        let key = hash(i ^ 4416);
        let x = 20 + (key % 440) as i32;
        let move_y = (seconds * f64::from(2.0 + 8.0 * unit(key ^ 67))) as i64;
        let y = 18 + (((key >> 12) % 228) as i64 + move_y).rem_euclid(228) as i32;
        let ink = mix(light.water, light.sun, 0.46);
        c.blend(x, y, ink, opacity * 0.58);
        c.blend(x, y + 1, ink, opacity * 0.25);
        if key & 3 == 0 {
            for r in 1..5 {
                c.blend(x - r / 3, y + r, ink, opacity * 0.23);
            }
        }
    }
}
