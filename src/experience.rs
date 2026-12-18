//! Versioned, seekable journeys. Inputs use absolute seconds, in document order.
//! A Ride is a resumable state. An Experience also retains the input history.
use crate::geography::Point;
use crate::navigation::{Course, Navigation};
use crate::presets::{Camera, Mode};
use crate::scene::Scene;
use crate::simulation::{Engine, Ride};
use crate::world::{World, GENERATION};
use serde::{Deserialize, Serialize};

pub const SCHEMA: u32 = 1;
const MAX_INPUTS: usize = 4096;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Experience {
    pub schema: u32,
    pub generation: u32,
    pub initial: Ride,
    #[serde(default)]
    pub inputs: Vec<Input>,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Input {
    pub at: f64,
    pub action: Action,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub enum Action {
    Transfer(Mode),
    Steer { degrees: f64, throttle: f64 },
    Follow,
    Reverse,
}

impl Experience {
    pub fn new(initial: Ride) -> Self {
        Self {
            schema: SCHEMA,
            generation: GENERATION,
            initial,
            inputs: Vec::new(),
        }
    }

    /// Fix the observer at an explicit world point, retaining the clock and climate.
    /// Heading is in degrees from +x towards +z. The terrain supplies the height.
    pub fn lookout(mut ride: Ride, point: Point, heading: f64) -> Self {
        ride.reset_route();
        ride.still = false;
        ride.mode = Mode::Lookout;
        ride.camera = Camera::Landscape;
        ride.navigation = Some(Navigation {
            at: ride.elapsed,
            point,
            course: Some(Course {
                heading,
                start_heading: heading,
                throttle: 0.,
                start_throttle: None,
                ease_in: false,
            }),
        });
        Self::new(ride)
    }

    /// Validate the complete recording before making it available for playback.
    pub fn prepare(self) -> Result<Sampler, &'static str> {
        if self.schema != SCHEMA || self.generation != GENERATION {
            return Err("Unsupported experience schema or world generation");
        }
        let ride = &self.initial;
        if !ride.landscape.supports(ride.mode) {
            return Err("Missing rail route");
        }
        if !ride.valid() || ride.elapsed < 0. {
            return Err("Invalid initial state");
        }
        if self.inputs.len() > MAX_INPUTS {
            return Err("Too many inputs");
        }
        let mut mode = ride.mode;
        let mut previous = ride.elapsed;
        for input in &self.inputs {
            if !(previous..=1.0e12).contains(&input.at) {
                return Err("Invalid or unordered input time");
            }
            previous = input.at;
            match input.action {
                Action::Transfer(next) => {
                    if !ride.landscape.supports(next) {
                        return Err("Missing rail route");
                    }
                    mode = next;
                }
                _ if !mode.steerable() => return Err("This observer cannot steer"),
                Action::Steer { degrees, throttle }
                    if !degrees.is_finite() || !(-1.0..=1.0).contains(&throttle) =>
                {
                    return Err("Invalid steering input")
                }
                _ => {}
            }
        }
        Ok(Sampler {
            world: World::for_ride(ride),
            recording: self,
            checkpoints: Vec::new(),
        })
    }
}

/// Each checkpoint follows an input. Seeking never mutates the recording.
/// Rebuild with Experience::prepare after editing the input history.
pub struct Sampler {
    world: World,
    recording: Experience,
    checkpoints: Vec<Ride>,
}

impl Sampler {
    pub fn recording(&self) -> &Experience {
        &self.recording
    }

    pub fn state_at(&mut self, seconds: f64) -> Result<Ride, &'static str> {
        if !(self.recording.initial.elapsed..=1.0e12).contains(&seconds) {
            return Err("Time outside recording range");
        }
        let count = self
            .recording
            .inputs
            .partition_point(|input| input.at <= seconds);
        let completed = self.checkpoints.len().min(count);
        let mut ride = if completed == 0 {
            self.recording.initial.clone()
        } else {
            self.checkpoints[completed - 1].clone()
        };
        for input in &self.recording.inputs[completed..count] {
            Engine::new(&ride).advance(&mut ride, input.at);
            match input.action {
                Action::Transfer(mode) => ride.change_mode(mode),
                Action::Steer { degrees, throttle } => ride.steer(degrees, throttle),
                Action::Follow => ride.follow(),
                Action::Reverse => ride.turn_around(),
            }
            self.checkpoints.push(ride.clone());
        }
        Engine::new(&ride).advance(&mut ride, seconds);
        Ok(ride)
    }

    pub fn sample(&mut self, seconds: f64) -> Result<Scene, &'static str> {
        let ride = self.state_at(seconds)?;
        Ok(Scene::sample(&mut self.world, &ride))
    }

    pub fn cached_chunks(&self) -> usize {
        self.world.count()
    }
}
