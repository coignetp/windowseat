use super::*;

/// Contrast weights for world-space texture bands, shared by a whole depth slice.
#[derive(Clone, Copy)]
pub(super) struct Texture {
    clumps: f32,
    grit: f32,
    flecks: f32,
}

impl Texture {
    pub(super) fn new(meters_per_pixel: f64) -> Self {
        let visibility = |size| smooth(1.5 - meters_per_pixel / size) as f32;
        Self {
            clumps: visibility(1.2),
            grit: visibility(0.28),
            flecks: visibility(0.06),
        }
    }

    pub(super) fn grain(self, seed: u64, p: Point, region: Region) -> f32 {
        if self.clumps == 0.0 {
            return 0.0;
        }
        let Point { x, z } = p;
        let (u, v) = match region {
            Region::Komorebi => (x + z * 0.35, z * 1.8),
            Region::Alpine => (x - z * 0.6, z + x * 0.3),
            Region::Nordlys => (x * 0.7, z * 2.1 + x * 0.45),
            Region::Cyberpunk => (x, z),
        };
        let mut grain = field(seed, u, v) * self.clumps;
        if self.grit > 0.0 {
            grain += field(seed ^ 0x327b, u * 4.0, v * 4.0) * self.grit * 0.85;
        }
        if self.flecks > 0.0 {
            grain += field(seed ^ 0x9e13, x * 17.0, z * 17.0) * self.flecks * 0.7;
        }
        grain
    }
}

// Smooth lattice interpolation keeps patterns continuous across zero and chunk seams.
fn field(seed: u64, u: f64, v: f64) -> f32 {
    let x = u.floor();
    let z = v.floor();
    let tx = smooth(u - x) as f32;
    let tz = smooth(v - z) as f32;
    let column = |i: u64| {
        let key = seed ^ i.wrapping_mul(0x9e3779b97f4a7c15);
        let j = z as i64 as u64;
        let a = unit(key ^ j);
        a + (unit(key ^ j.wrapping_add(1)) - a) * tz
    };
    let i = x as i64 as u64;
    let a = column(i);
    a + (column(i.wrapping_add(1)) - a) * tx - 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grain_resolves_centimeters_and_fades_at_distance() {
        for &region in Region::ALL {
            let at =
                |x, footprint| Texture::new(footprint).grain(1984, Point { x, z: 0.0 }, region);
            for x in [-768.0, 0.0, 768.0] {
                assert!((at(x - 1e-6, 0.01) - at(x + 1e-6, 0.01)).abs() < 0.001);
                assert_eq!(at(x, 2.0), 0.0);
                assert_ne!(at(x, 0.01), at(x + 0.06, 0.01));
            }
        }
    }
}
