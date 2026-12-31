use crate::geography::{Geography, Point};
use crate::presets::Mode;
use crate::world::smooth;
use serde::{Deserialize, Serialize};

const TURN_SECONDS: f64 = 0.36;
const RESTART_SECONDS: f64 = 2.2;
const MAX_COORDINATE: f64 = 3.0e13;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Course {
    pub heading: f64,
    pub start_heading: f64,
    pub throttle: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_throttle: Option<f64>,
    #[serde(default)]
    pub ease_in: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Navigation {
    pub at: f64,
    pub point: Point,
    pub course: Option<Course>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub point: Point,
    pub heading: f64,
    pub speed: f64,
}

impl Navigation {
    pub fn valid(self) -> bool {
        self.at.abs() <= 1.0e12
            && self.point.x.abs() < MAX_COORDINATE
            && self.point.z.abs() < MAX_COORDINATE
            && self.course.is_none_or(|course| {
                course.heading.is_finite()
                    && course.start_heading.is_finite()
                    && (0.0..=1.0).contains(&course.throttle)
                    && course
                        .start_throttle
                        .is_none_or(|t| (0.0..=1.0).contains(&t))
            })
    }

    pub fn sample(self, map: Geography, mode: Mode, now: f64) -> Pose {
        let since = now - self.at;
        let start = map.section(self.point.x);
        let origin = start.accessible(mode, self.point.z);
        let Some(course) = self.course else {
            let speed = mode.speed();
            let x = self.point.x + since * speed;
            let follow = |x: f64| {
                let section = map.section(x);
                let settle = smooth((x - self.point.x).abs() / 155.0);
                let z = section.follow(mode) + (origin - start.follow(mode)) * (1.0 - settle);
                section.accessible(mode, z)
            };
            let z = follow(x);
            let slope = (follow(x + 0.5) - follow(x - 0.5)).atan().to_degrees();
            return Pose {
                point: Point { x, z },
                heading: slope,
                speed,
            };
        };

        // A restart uses the integral of a linear throttle ramp and the same analytic turn.
        // Integrate speed analytically. For a ramp, turn along the distance
        // travelled so a stationary bike cannot slide sideways while braking.
        let (since, rate, throttle) =
            if let Some(start) = course.start_throttle.filter(|_| mode.ramp_seconds() > 0.) {
                let time = since.max(0.);
                let duration = (course.throttle - start).abs() * mode.ramp_seconds();
                let ramp = time.min(duration);
                let current = if duration == 0. {
                    course.throttle
                } else {
                    start + (course.throttle - start) * ramp / duration
                };
                (
                    ramp * (start + current) * 0.5 + (time - ramp) * course.throttle,
                    current,
                    1.,
                )
            } else if course.ease_in {
                let time = since.max(0.0);
                let ramp = time.min(RESTART_SECONDS);
                (
                    time - ramp + ramp * ramp / (2.0 * RESTART_SECONDS),
                    ramp / RESTART_SECONDS,
                    course.throttle,
                )
            } else {
                (since, 1.0, course.throttle)
            };
        let initial_heading = course.start_heading.rem_euclid(360.0);
        let target_heading = course.heading.rem_euclid(360.0);
        let from = initial_heading.to_radians();
        let turn =
            ((target_heading - initial_heading + 180.0).rem_euclid(360.0) - 180.0).to_radians();
        let (dx, dz, heading) = if since <= 0.0 || turn.abs() < 1e-8 {
            (since * from.cos(), since * from.sin(), from)
        } else {
            let turning = since.min(TURN_SECONDS);
            let angular = turn / TURN_SECONDS;
            let bearing = from + turning * angular;
            let cruise = since - turning;
            (
                (bearing.sin() - from.sin()) / angular + cruise * bearing.cos(),
                (from.cos() - bearing.cos()) / angular + cruise * bearing.sin(),
                bearing,
            )
        };

        let speed = throttle * mode.speed();
        let x = self.point.x + dx * speed;
        let section = map.section(x);
        let z_unclamped = section.shore + (origin - start.shore) + dz * speed;
        let z = section.accessible(mode, z_unclamped);
        let speed = if z != z_unclamped {
            rate * speed * heading.cos().abs()
        } else {
            rate * speed
        };
        Pose {
            point: Point { x, z },
            heading: heading.to_degrees(),
            speed,
        }
    }
}
