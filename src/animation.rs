//! Visual poses sampled directly from journey time before camera projection.
use std::f64::consts::TAU;

use crate::geography::Point;
use crate::pixels::Canvas;
use crate::random::{hash, unit};
use crate::sky::Light;
use crate::sprites::Sprite;
use crate::weather::Conditions;
use crate::world::smooth;

const GAIT_KEY: u64 = 0xa6c6_c423_be0d_69c3;
const FLAG_KEY: u64 = 0x7d27_32df_ca13_cc24;

pub struct AnimationContext {
    seconds: f64,
    object_id: u64,
    variation_key: u64,
    pub anchor: Point,
    pub weather: Conditions,
}

impl AnimationContext {
    /// A paused journey supplies the same timestamp on every sample. Still mode
    /// holds the viewpoint while ambient animation follows elapsed journey time.
    pub fn new(
        world_seconds: f64,
        object_id: u64,
        variation_key: u64,
        anchor: Point,
        weather: Conditions,
    ) -> Self {
        Self {
            seconds: world_seconds,
            object_id,
            variation_key,
            anchor,
            weather,
        }
    }

    fn object_phase(&self, animation_key: u64) -> f64 {
        f64::from(unit(
            hash(self.object_id) ^ self.variation_key ^ animation_key,
        ))
    }

    fn loop_phase(&self, period: f64, offset: f64) -> f64 {
        (self.seconds.rem_euclid(period) / period + offset).rem_euclid(1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlantPose {
    pub reeds: bool,
    pub bend: f64,
}

pub fn plant(context: &AnimationContext, shore: f64) -> PlantPose {
    let gust = breeze(context.seconds, context.anchor.x);
    let local = (context.seconds * 1.7 + f64::from(unit(context.object_id)) * 6.0).sin();
    PlantPose {
        reeds: (shore - context.anchor.z).abs() < 5.0,
        bend: (gust + local * 0.35) * (1.2 + f64::from(context.weather.wind)),
    }
}

/// Ease into and out of a window with zero slope at each edge.
fn eased_window(time: f64, start: f64, end: f64, ramp: f64) -> f64 {
    smooth((time - start) / ramp) * smooth((end - time) / ramp)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FerryPose {
    pub x: f64,
    pub direction: i32,
}

/// Sample longitudinal travel in world space. The scene resolves the channel
/// position at this coordinate. The hull changes facing at zero travel speed.
pub fn ferry(context: &AnimationContext, direction: i32) -> FerryPose {
    let (position, velocity) = (TAU * context.loop_phase(TAU / 0.009, 0.0)).sin_cos();
    FerryPose {
        x: context.anchor.x - f64::from(direction) * position * 175.0,
        direction: if velocity < 0.0 {
            direction
        } else {
            -direction
        },
    }
}

pub fn shuttle(bridge: f64, key: u64, seconds: f64) -> (f64, i32) {
    let (progress, speed) = (seconds * 0.021 + TAU * f64::from(unit(key))).sin_cos();
    (
        bridge - 118.0 + progress * 74.0,
        if speed < 0.0 { -1 } else { 1 },
    )
}

// A broad gust passes along the platform. Local stems respond at slightly
// different phases while their roots stay fixed.
pub fn breeze(seconds: f64, x: f64) -> f64 {
    (TAU * (seconds / 11.25 - x / 140.0)).sin()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PedestrianPose {
    /// Signed stride in [-1, 1]. Each leg swings opposite the other.
    pub stride: f64,
    /// Lift in [0, 1] for the advancing leg. Positive stride advances the
    /// right leg and negative stride advances the left leg.
    pub lift: f64,
}

/// Sample a gait attached to the pedestrian's simulation position.
pub fn pedestrian(context: &AnimationContext) -> PedestrianPose {
    let phase = context.loop_phase(0.5, context.object_phase(GAIT_KEY));
    PedestrianPose {
        stride: (TAU * phase).sin(),
        lift: eased_window(phase.rem_euclid(0.5), 0.0, 0.5, 0.25),
    }
}

/// Background layers have independent periods, including in still mode.
pub fn cloud_drift(seconds: f64) -> (i32, i32) {
    let large = (seconds * 0.58).rem_euclid(730.0) as i32;
    let small = (seconds * 0.29).rem_euclid(550.0) as i32;
    (large, small)
}

/// Small deterministic cabin response to braking, traction and track motion.
/// Positive longitudinal acceleration pulls loose objects toward the rear.
pub fn carriage_response(seconds: f64, acceleration: f64, jerk: f64, speed: f64) -> f64 {
    if !seconds.is_finite() || !acceleration.is_finite() || !jerk.is_finite() {
        return 0.0;
    }
    let travel = if speed > 0.8 {
        (seconds * 1.7).sin() * 0.16
    } else {
        0.0
    };
    (acceleration * 0.30 + jerk * 0.08 + travel).clamp(-1.5, 1.5)
}

/// Pixel-sized suspension movement for the scenery seen through train glass.
/// The amplitude fades to zero as the train enters a station.
pub fn train_suspension(distance: f64, speed: f64) -> (i32, i32) {
    let motion = smooth((speed - 0.8) / 5.0);
    if motion == 0.0 || !distance.is_finite() {
        return (0, 0);
    }
    let x = (distance * TAU / 80.).sin() * motion * 1.05;
    let y = (distance * TAU / 53. + 0.42).sin() * motion * 0.72;
    (x.round() as i32, y.round() as i32)
}

/// Attachments carry a sampled pose. Projection supplies scale, light and occlusion.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Attachment {
    Flag([f64; 4]),
}

/// Route sampled animation attachments to their renderer artwork.
pub fn draw_attachment(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    size: f32,
    light: Light,
    attachment: Attachment,
) {
    let sprite = Sprite::new(x, y, size);
    match attachment {
        Attachment::Flag(offsets) => sprite.station_flag(canvas, light, offsets),
    }
}

/// Sample vertical cloth displacement in sprite pixels from pole to free edge.
pub fn station_flag(context: &AnimationContext) -> [f64; 4] {
    let offset = context.object_phase(FLAG_KEY);
    let wave = context.loop_phase(1.25, offset);
    let gust = context.loop_phase(11.25, offset);
    let pulse = eased_window(gust, 0.18, 0.73, 0.19)
        * (0.85 + 0.15 * breeze(context.seconds, context.anchor.x));
    let storm = f64::from(context.weather.storm);
    let rain = f64::from(context.weather.rain);
    let amplitude = (0.8 + (0.9 + storm * 2.8) * pulse) * (1.0 - rain * 0.45);
    std::array::from_fn(|segment| {
        let span = segment as f64 / 3.0;
        span * amplitude * (TAU * (wave - span * 0.45)).sin()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::simulation::Ride;

    fn sample(time: f64, id: u64) -> AnimationContext {
        AnimationContext::new(
            time,
            id,
            1984,
            Point { x: 108.0, z: 0.0 },
            crate::weather::conditions(&Ride::default()),
        )
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-8, "{a} differs from {b}");
    }

    #[test]
    fn loops_match_at_both_sides_of_the_boundary() {
        let epsilon = 1e-10;
        let period = TAU / 0.009;
        for time in [-epsilon, 0.0, epsilon] {
            let before = ferry(&sample(time, 1), -1);
            let after = ferry(&sample(time + period, 1), -1);
            close(before.x, after.x);
            close(before.x, 108.0);
            assert_eq!(before.direction, after.direction);
        }

        let offset = sample(0.0, 1).object_phase(GAIT_KEY);
        let wrap = (1.0 - offset) * 0.5;
        for time in [wrap - epsilon, wrap, wrap + epsilon] {
            let pose = pedestrian(&sample(time, 1));
            close(pose.stride, 0.0);
            close(pose.lift, 0.0);
        }
    }

    #[test]
    fn event_window_eases_at_the_edges() {
        close(eased_window(-1.0, 0.0, 2.0, 0.5), 0.0);
        close(eased_window(1.0, 0.0, 2.0, 0.5), 1.0);
        close(eased_window(3.0, 0.0, 2.0, 0.5), 0.0);
        close(eased_window(0.000001, 0.0, 2.0, 0.5), 0.0);
        close(eased_window(1.999999, 0.0, 2.0, 0.5), 0.0);
    }

    #[test]
    fn carriage_response_is_deterministic_bounded_and_stationary_at_rest() {
        assert_eq!(carriage_response(1.0, 0.0, 0.0, 0.0), 0.0);
        assert_eq!(
            carriage_response(1.0, 0.4, 0.0, 5.0),
            carriage_response(1.0, 0.4, 0.0, 5.0)
        );
        assert!(carriage_response(1.0, 0.4, 0.0, 5.0) > carriage_response(1.0, -0.4, 0.0, 5.0));
        assert_eq!(carriage_response(1.0, f64::NAN, 0.0, 5.0), 0.0);
        assert!(carriage_response(1.0, 100.0, 50.0, 5.0).abs() <= 1.5);
    }

    #[test]
    fn train_suspension_is_deterministic_bounded_and_stops_at_stations() {
        assert_eq!(train_suspension(12.5, 0.0), (0, 0));
        assert_eq!(train_suspension(12.5, 0.5), (0, 0));
        for time in (0..1000).map(|i| f64::from(i) / 17.0) {
            let pose = train_suspension(time, 22.0);
            assert!(pose.0.abs() <= 1 && pose.1.abs() <= 1);
            assert_eq!(pose, train_suspension(time, 22.0));
        }
    }

    #[test]
    fn ambient_poses_hold_when_paused_and_advance_in_still_mode() {
        let pose = |ride: &Ride| {
            let context = sample(ride.elapsed, 1);
            (ferry(&context, 1), pedestrian(&context))
        };
        let mut ride = Ride {
            elapsed: 22.25,
            still: true,
            ..Ride::default()
        };
        let paused = pose(&ride);
        assert_eq!(pose(&ride), paused);
        let viewpoint = ride.pose().point;
        ride.elapsed += 0.125;
        assert_eq!(ride.pose().point, viewpoint);
        assert_ne!(pose(&ride), paused);
        ride.still = false;
        assert_eq!(
            pose(&ride),
            pose(&Ride {
                still: true,
                ..ride
            })
        );
    }

    #[test]
    fn seeks_and_playback_rates_sample_the_same_pose() {
        let pose = |seconds| {
            let context = sample(seconds, 1);
            (ferry(&context, 1), pedestrian(&context))
        };
        let seek = pose(8.0);
        for rate in [15, 30, 60] {
            let played = (0..=8 * rate)
                .map(|frame| pose(f64::from(frame) / f64::from(rate)))
                .last();
            assert_eq!(played, Some(seek));
        }
    }

    #[test]
    fn station_flag_holds_at_the_pole_and_loops() {
        let context = sample(18.375, 4);
        let segments = station_flag(&context);
        close(segments[0], 0.0);
        assert!(segments[1..].iter().any(|segment| segment.abs() > 0.1));
        for (a, b) in segments.into_iter().zip(station_flag(&sample(29.625, 4))) {
            close(a, b);
        }
        assert_ne!(segments, station_flag(&sample(18.375, 5)));
    }

    #[test]
    fn station_flag_damps_in_rain_and_flutters_in_a_storm() {
        let mut context = sample(0.0, 4);
        context.seconds = (1.0 + 0.45 - context.object_phase(FLAG_KEY)) * 11.25;
        context.weather.rain = 0.0;
        context.weather.storm = 0.0;
        let dry = station_flag(&context)[3].abs();
        context.weather.rain = 1.0;
        let wet = station_flag(&context)[3].abs();
        context.weather.storm = 1.0;
        let storm = station_flag(&context)[3].abs();
        assert!(wet < dry);
        assert!(storm > dry);
    }

    #[test]
    fn gait_phase_is_stable_per_object() {
        let first = pedestrian(&sample(5.0, 1));
        let second = pedestrian(&sample(5.0, 2));
        assert_ne!(first, second);
        assert_eq!(first, pedestrian(&sample(5.0, 1)));
    }
}
