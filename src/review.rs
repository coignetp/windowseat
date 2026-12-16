use crate::atmosphere;
use crate::director;
use crate::presets::{Camera, Weather};
use crate::simulation::Ride;
use crate::transport::Journey;
use crate::world::{Landmark, LandmarkKind, World};

#[derive(Default)]
pub struct Timeline {
    station: Option<i64>,
    landmark: Option<Landmark>,
    camera: Option<(Camera, f64)>,
    weather: Option<Weather>,
    cuts: usize,
    shortest: Option<f64>,
}

impl Timeline {
    pub fn sample(&mut self, ride: &Ride, world: &World, train: &Journey) {
        let at = ride.elapsed;
        let stopped = (train.dwell_left > 0.0).then_some(train.current.number);
        if stopped.is_some() && self.station != stopped {
            print_event(
                ride,
                &format!(
                    "Arrive at {} · {:.0}s to departure",
                    train.current.name, train.dwell_left
                ),
            );
        } else if stopped.is_none() && self.station.is_some() {
            print_event(ride, &format!("Depart {}", train.current.name));
        }
        self.station = stopped;

        let landmark = world
            .landmarks(train.x)
            .into_iter()
            .filter(|spot| (spot.x - train.x).abs() <= spot.radius)
            .min_by(|a, b| (a.x - train.x).abs().total_cmp(&(b.x - train.x).abs()));
        if self.landmark != landmark {
            if let Some(last) = self.landmark {
                if last.kind == LandmarkKind::Tunnel {
                    print_event(ride, "Tunnel exit");
                }
            }
            if let Some(next) = landmark {
                let name = match next.kind {
                    LandmarkKind::Village => "Fishing village",
                    LandmarkKind::Tunnel => "Tunnel entrance",
                    LandmarkKind::Bridge => "Viaduct",
                    LandmarkKind::Lake => "Lakeshore",
                    LandmarkKind::Woods => "Woodland",
                    LandmarkKind::Fields => "Fields",
                    LandmarkKind::City => "City blocks",
                    LandmarkKind::Canyon => "Canyon",
                };
                print_event(ride, name);
            }
            self.landmark = landmark;
        }

        let weather = atmosphere::conditions(ride).name;
        if self.weather != Some(weather) {
            print_event(ride, &format!("Weather · {weather}"));
            self.weather = Some(weather);
        }
        let camera = director::shot(ride, world);
        if self.camera.is_none_or(|(last, _)| last != camera) {
            if let Some((last, start)) = self.camera {
                let length = at - start;
                self.shortest = Some(self.shortest.map_or(length, |old| old.min(length)));
                self.cuts += 1;
                print_event(ride, &format!("Cut to {camera} · {last} held {length:.0}s"));
            } else {
                print_event(ride, &format!("Open on {camera}"));
            }
            self.camera = Some((camera, at));
        }
    }

    pub fn finish(self, at: f64) {
        if let Some((camera, start)) = self.camera {
            println!(
                "{} · End on {camera} · {:.0}s into shot",
                duration(at),
                at - start
            );
        }
        if let Some(shortest) = self.shortest {
            println!(
                "{} camera cuts · shortest completed shot {shortest:.0}s",
                self.cuts
            );
        }
    }
}

fn print_event(ride: &Ride, event: &str) {
    println!(
        "{} · {} · {event}",
        duration(ride.elapsed),
        crate::clock_text(ride.clock())
    );
}

fn duration(seconds: f64) -> String {
    let sign = if seconds < 0.0 { "-" } else { "" };
    let seconds = seconds.abs().floor() as u64;
    format!(
        "{sign}{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}
