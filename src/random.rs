//! Stateless variation shared by world generation, simulation and presentation.
//! Input keys and these bit operations are part of the seeded world replay
//! contract; bump the world generation when a change alters generated layouts.

pub fn hash(mut v: u64) -> u64 {
    v = (v ^ (v >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    v = (v ^ (v >> 27)).wrapping_mul(0x94d049bb133111eb);
    v ^ (v >> 31)
}

pub fn unit(key: u64) -> f32 {
    (hash(key) >> 40) as f32 / 16_777_216.0
}
