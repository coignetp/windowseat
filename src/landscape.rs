use crate::projection::View;
use crate::random::{hash, unit};
use crate::pixels::{mix, rgb, Canvas, HEIGHT, WIDTH};
use crate::presets::Region;
use crate::sky::{Light, HORIZON};
use crate::world::{noise, smooth, LandmarkKind, World};

pub fn ridges(c: &mut Canvas, world: &World, x: f64, light: Light) {
    let (lift, far, mid, front) = match world.region {
        Region::Komorebi => (0.0, 0x7a809a, 0x606f91, 0x4d637d),
        Region::Alpine => (47.0, 0x8692ac, 0x677b9a, 0x496780),
        Region::Nordlys => (36.0, 0x7b809c, 0x5d7390, 0x445c79),
        Region::Riviera => (14.0, 0x9490a0, 0x7a7791, 0x776b7c),
        Region::Afterglow => (-7.0, 0x6f718c, 0x666782, 0x555c78),
        Region::Heartland => (-5.0, 0xa48c8e, 0x928088, 0x796872),
        Region::Moorland => (13.0, 0x8b8e9f, 0x72828c, 0x5a7078),
    };
    let key = world.key();
    let land = 1.0 - f64::from(world.water(x));
    let canyon = world
        .landmarks(x)
        .into_iter()
        .filter(|spot| spot.kind == LandmarkKind::Canyon)
        .map(|spot| 1.0 - smooth((x - spot.x).abs() / (spot.radius + 530.0)))
        .fold(0.0, f64::max);
    for (layer, hex) in [far, mid, front].into_iter().enumerate() {
        let layer = layer as f64;
        let depth = 0.72 - layer as f32 * 0.22;
        let color = light.haze(
            mix(
                mix(rgb(hex), rgb(0x9d665a), canyon as f32 * 0.52),
                rgb(0x273452),
                light.night * 0.52,
            ),
            depth,
        );
        let rim = mix(color, light.peach, 0.11 + depth / 8.0);
        for px in 0..WIDTH {
            let position = x - (f64::from(px) - 240.0) * (21.0 - layer * 7.0);
            let key = key ^ ((layer as u64 + 1) * 32467);
            let mass = noise(key, position / (1900.0 - layer * 460.0));
            let small = noise(key ^ 292, position / (420.0 - layer * 79.0));
            let rough = noise(key ^ 71, position / (60.0 - layer * 13.0));
            let base = 136.0 + layer * 2.0;
            let height = (mass * (26.0 + lift * (1.0 - layer * 0.13))
                + small * (7.0 + lift * 0.09)
                + rough * 6.0
                + land * layer * 9.0)
                * if layer > 1.0 { 0.57 + land * 0.50 } else { 1.0 };
            let ledges = ((mass * 44.0 + small * 12.0) / 7.0).floor() * 7.0;
            let y = (base - height - canyon * ledges) as i32;
            let floor = HORIZON + 2 + (layer * 1.5) as i32;
            c.rect(px, y, 1, floor - y, color);
            c.dot(px, y, rim);
            if lift > 30.0 && height > 55.0 && layer < 1.5 {
                let snow = light.haze(rgb(0xdac8c7), depth * 0.70);
                c.rect(
                    px,
                    y,
                    1,
                    ((height - 53.0) * (0.45 + small * 0.42)) as i32,
                    snow,
                );
            }
            if px % 4 == 0 {
                c.dot(px, y + 3 + (small * 9.0) as i32, mix(color, rim, 0.49));
            }
        }
    }
}

pub fn poles(c: &mut Canvas, world: &World, position: f64, view: &View, light: Light) {
    let dark = mix(rgb(0x282433), rgb(0x151a2e), light.night);
    let top = mix(dark, light.peach, 0.18);
    let interval = 153.0;
    let first = ((position - 410.0) / interval).floor() as i64;
    let mut prev = None;
    for offset in 0..8 {
        let n = if view.screen_direction() < 0.0 {
            first + offset
        } else {
            first + 7 - offset
        };
        let along =
            n as f64 * interval + 125.0 + f64::from(unit(world.key() ^ n as u64)) * 15.0;
        let x = view.track_x(along);
        let y = 33 + (hash(world.key() ^ n as u64) % 20) as i32;
        if let Some((px, py)) = prev {
            for wire in [0, 7] {
                let start = (px as i32).max(0);
                let end = x.min(WIDTH);
                for wx in start..end {
                    let t = (wx - px) as f32 / (x - px) as f32;
                    let wy = py as f32 + (y - py) as f32 * t + 48.0 * t * (1.0 - t);
                    c.blend(
                        wx,
                        wy as i32 + wire,
                        dark,
                        if wire == 0 { 0.78 } else { 0.58 },
                    );
                }
            }
        }
        prev = Some((x, y));
        c.rect(x - 2, y - 3, 4, HEIGHT - y + 4, dark);
        c.rect(x + 1, y + 8, 1, HEIGHT - y, top);
        c.rect(x - 14, y + 3, 28, 2, dark);
        c.rect(x - 9, y + 8, 18, 1, top);
        for dx in [-12, 0, 11] {
            c.rect(x + dx, y - 1, 2, 4, top);
            c.dot(x + dx, y - 2, mix(top, light.sun, 0.24));
        }
        c.rect(x - 3, 156, 6, 8, top);
        c.rect(x - 3, 160, 6, 5, dark);
    }
}

pub fn bridge(c: &mut Canvas, span: std::ops::Range<i32>, light: Light) {
    let (start, end) = (span.start, span.end);
    let shade = light.haze(rgb(0x494353), 0.15);
    let rail = light.haze(rgb(0x80666b), 0.18);
    c.rect(start, 218, end - start, 12, shade);
    c.rect(start, 205, end - start, 2, rail);
    c.rect(start, 214, end - start, 2, rail);
    for p in (start..end).step_by(19) {
        c.rect(p, 205, 2, 15, shade);
        if (p - start) % 76 == 0 {
            c.polygon(
                &[(p - 8, 222), (p + 9, 222), (p + 6, 270), (p - 4, 270)],
                shade,
            );
            c.rect(p + 5, 229, 2, 39, rail);
        }
    }
}
