//! Deterministic climate selection and weather-owned presentation inputs.
use crate::presets::Region;
use crate::random::hash;
use crate::simulation::Ride;
use crate::world::{noise, smooth};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Weather {
    Auto,
    Clear,
    PartlyCloudy,
    Drizzle,
    Rain,
    Fog,
    Sleet,
    Snow,
    Storm,
}

impl Weather {
    pub const fn id(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Clear => "clear",
            Self::PartlyCloudy => "partly-cloudy",
            Self::Drizzle => "drizzle",
            Self::Rain => "rain",
            Self::Fog => "fog",
            Self::Sleet => "sleet",
            Self::Snow => "snow",
            Self::Storm => "storm",
        }
    }
}

impl fmt::Display for Weather {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.id())
    }
}

impl FromStr for Weather {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        catalog()
            .iter()
            .find(|entry| entry.id.id() == value)
            .map(|entry| entry.id)
            .ok_or_else(|| {
                format!(
                    "Expected one of {}. Got {value}.",
                    catalog()
                        .iter()
                        .map(|entry| entry.id.id())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
    }
}

#[derive(Clone, Copy, Debug)]
pub struct WeatherDefinition {
    pub id: Weather,
    pub cold_climate: bool,
    pub transition_seconds: f64,
    pub cover: f32,
    pub rain: f32,
    pub fog: f32,
    pub snow: f32,
    pub storm: f32,
    pub sound_level: f32,
}

const CATALOG: [WeatherDefinition; 9] = [
    WeatherDefinition {
        id: Weather::Auto,
        cold_climate: false,
        transition_seconds: 90.0,
        cover: 0.38,
        rain: 0.0,
        fog: 0.0,
        snow: 0.0,
        storm: 0.0,
        sound_level: 0.08,
    },
    WeatherDefinition {
        id: Weather::Clear,
        cold_climate: false,
        transition_seconds: 65.0,
        cover: 0.03,
        rain: 0.0,
        fog: 0.0,
        snow: 0.0,
        storm: 0.0,
        sound_level: 0.0,
    },
    WeatherDefinition {
        id: Weather::PartlyCloudy,
        cold_climate: false,
        transition_seconds: 90.0,
        cover: 0.38,
        rain: 0.0,
        fog: 0.0,
        snow: 0.0,
        storm: 0.0,
        sound_level: 0.08,
    },
    WeatherDefinition {
        id: Weather::Drizzle,
        cold_climate: false,
        transition_seconds: 95.0,
        cover: 0.62,
        rain: 0.24,
        fog: 0.10,
        snow: 0.0,
        storm: 0.0,
        sound_level: 0.20,
    },
    WeatherDefinition {
        id: Weather::Rain,
        cold_climate: false,
        transition_seconds: 115.0,
        cover: 0.88,
        rain: 0.68,
        fog: 0.28,
        snow: 0.0,
        storm: 0.0,
        sound_level: 0.68,
    },
    WeatherDefinition {
        id: Weather::Fog,
        cold_climate: false,
        transition_seconds: 120.0,
        cover: 0.62,
        rain: 0.0,
        fog: 0.91,
        snow: 0.0,
        storm: 0.0,
        sound_level: 0.05,
    },
    WeatherDefinition {
        id: Weather::Sleet,
        cold_climate: true,
        transition_seconds: 110.0,
        cover: 0.92,
        rain: 0.38,
        fog: 0.36,
        snow: 0.46,
        storm: 0.0,
        sound_level: 0.54,
    },
    WeatherDefinition {
        id: Weather::Snow,
        cold_climate: true,
        transition_seconds: 125.0,
        cover: 0.78,
        rain: 0.0,
        fog: 0.40,
        snow: 0.82,
        storm: 0.0,
        sound_level: 0.42,
    },
    WeatherDefinition {
        id: Weather::Storm,
        cold_climate: false,
        transition_seconds: 100.0,
        cover: 1.0,
        rain: 1.0,
        fog: 0.44,
        snow: 0.0,
        storm: 1.0,
        sound_level: 1.0,
    },
];

pub fn catalog() -> &'static [WeatherDefinition] {
    &CATALOG
}

fn definition(id: Weather) -> WeatherDefinition {
    *catalog()
        .iter()
        .find(|entry| entry.id == id)
        .unwrap_or(&CATALOG[0])
}

fn eligible(id: Weather, region: Region) -> bool {
    let d = definition(id);
    !d.cold_climate || matches!(region, Region::Alpine | Region::Nordlys)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Conditions {
    pub name: Weather,
    pub cover: f32,
    pub rain: f32,
    pub fog: f32,
    pub snow: f32,
    pub storm: f32,
    pub visibility: f32,
    pub wind: f32,
    pub wetness: f32,
    pub accumulation: f32,
    pub light_attenuation: f32,
    pub sound_level: f32,
}

impl Conditions {
    fn from_definition(id: Weather) -> Self {
        let d = definition(id);
        let precipitation = d.rain.max(d.snow);
        Self {
            name: id,
            cover: d.cover,
            rain: d.rain,
            fog: d.fog,
            snow: d.snow,
            storm: d.storm,
            visibility: (1.0 - d.fog * 0.74 - precipitation * 0.13).clamp(0.12, 1.0),
            wind: (0.18 + d.storm * 0.66 + precipitation * 0.20).clamp(0.0, 1.0),
            wetness: (d.rain * 0.88 + d.snow * 0.16).clamp(0.0, 1.0),
            accumulation: d.snow,
            light_attenuation: (d.cover * 0.24 + d.fog * 0.48 + precipitation * 0.18)
                .clamp(0.0, 1.0),
            sound_level: d.sound_level,
        }
    }

    fn blend(from: Self, to: Self, t: f32) -> Self {
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        Self {
            name: if t < 0.5 { from.name } else { to.name },
            cover: lerp(from.cover, to.cover),
            rain: lerp(from.rain, to.rain),
            fog: lerp(from.fog, to.fog),
            snow: lerp(from.snow, to.snow),
            storm: lerp(from.storm, to.storm),
            visibility: lerp(from.visibility, to.visibility),
            wind: lerp(from.wind, to.wind),
            wetness: lerp(from.wetness, to.wetness),
            accumulation: lerp(from.accumulation, to.accumulation),
            light_attenuation: lerp(from.light_attenuation, to.light_attenuation),
            sound_level: lerp(from.sound_level, to.sound_level),
        }
    }
}

const SLOT_SECONDS: f64 = 187.0;

fn climate(key: u64, region: Region, slot: i64) -> Weather {
    if slot <= 0 {
        return Weather::PartlyCloudy;
    }
    let humidity = noise(key, slot as f64 * 0.54);
    let cold = eligible(Weather::Sleet, region);
    if cold {
        if humidity > 0.88 {
            Weather::Snow
        } else if humidity > 0.73 {
            Weather::Sleet
        } else if humidity > 0.67 {
            Weather::Rain
        } else if humidity > 0.50 && region == Region::Nordlys {
            Weather::Fog
        } else if humidity < 0.36 {
            Weather::Clear
        } else {
            Weather::PartlyCloudy
        }
    } else if humidity > 0.94 {
        Weather::Storm
    } else if humidity > 0.75 {
        Weather::Rain
    } else if humidity > 0.61 {
        Weather::Drizzle
    } else if humidity > 0.50 {
        Weather::Fog
    } else if humidity < 0.36 {
        Weather::Clear
    } else {
        Weather::PartlyCloudy
    }
}

fn sample_auto(ride: &Ride, age: f64, slot: i64, key: u64) -> Conditions {
    let from = Conditions::from_definition(climate(key, ride.region, slot - 1));
    let to_weather = climate(key, ride.region, slot);
    let to = Conditions::from_definition(to_weather);
    let since_slot = age - slot as f64 * SLOT_SECONDS;
    let duration = definition(to_weather).transition_seconds;
    let t = smooth((since_slot - 10.0) / duration) as f32;
    let mut current = Conditions::blend(from, to, t);

    // Recent precipitation is bounded and derived from absolute journey time,
    // so seeks and resumed rides produce the same wetness and snow coverage.
    for previous_slot in (slot - 1..=slot).rev() {
        let elapsed = (age - previous_slot as f64 * SLOT_SECONDS).max(0.0);
        let previous = Conditions::from_definition(climate(key, ride.region, previous_slot));
        current.wetness = current
            .wetness
            .max(previous.rain * (-elapsed / 330.0).exp() as f32);
        current.accumulation = current
            .accumulation
            .max(previous.snow * (-elapsed / 2400.0).exp() as f32);
    }
    for previous_slot in slot - 11..slot - 1 {
        let elapsed = (age - previous_slot as f64 * SLOT_SECONDS).max(0.0);
        let previous = Conditions::from_definition(climate(key, ride.region, previous_slot));
        current.wetness = current
            .wetness
            .max(previous.rain * (-elapsed / 330.0).exp() as f32);
        current.accumulation = current
            .accumulation
            .max(previous.snow * (-elapsed / 2400.0).exp() as f32);
    }
    current
}

pub fn conditions(ride: &Ride) -> Conditions {
    if ride.weather != Weather::Auto {
        return Conditions::from_definition(ride.weather);
    }
    let key = hash(ride.seed ^ (ride.region as u64 + 0xd252));
    let age = if ride.still {
        0.0
    } else {
        ride.elapsed.max(0.0)
    };
    let slot = (age / SLOT_SECONDS).floor() as i64;
    sample_auto(ride, age, slot, key)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sequence(region: Region, expected: &[Weather]) -> (u64, i64) {
        for seed in 0..20_000 {
            let key = hash(seed ^ (region as u64 + 0xd252));
            for slot in 2..120 {
                if expected
                    .iter()
                    .enumerate()
                    .all(|(offset, weather)| climate(key, region, slot + offset as i64) == *weather)
                {
                    return (seed, slot);
                }
            }
        }
        panic!("could not find a deterministic {region} weather sequence");
    }

    fn at(seed: u64, region: Region, elapsed: f64) -> Conditions {
        conditions(&Ride {
            seed,
            region,
            elapsed,
            ..Ride::default()
        })
    }

    #[test]
    fn catalog_has_unique_ids_and_sleet_combines_precipitation() {
        let ids: Vec<_> = catalog().iter().map(|d| d.id.to_string()).collect();
        let unique: std::collections::HashSet<_> = ids.iter().collect();
        assert_eq!(unique.len(), ids.len());
        assert_eq!(ids.len(), 9);

        let drizzle = Conditions::from_definition(Weather::Drizzle);
        let sleet = Conditions::from_definition(Weather::Sleet);
        assert!(drizzle.rain > 0.0 && drizzle.snow == 0.0);
        assert!(sleet.rain > 0.0 && sleet.snow > 0.0);
        assert!(sleet.accumulation > 0.0);
    }

    #[test]
    fn clear_drizzle_rain_and_rain_sleet_snow_are_seek_stable() {
        for (region, expected) in [
            (
                Region::Komorebi,
                &[Weather::Clear, Weather::Drizzle, Weather::Rain][..],
            ),
            (
                Region::Alpine,
                &[Weather::Rain, Weather::Sleet, Weather::Snow][..],
            ),
        ] {
            let (seed, first_slot) = sequence(region, expected);
            let mut snapshots = Vec::new();
            for step in 0..3 {
                let slot = first_slot + step as i64;
                for fraction in [0.08, 0.36, 0.72, 0.98] {
                    let elapsed = (slot as f64 + fraction) * SLOT_SECONDS;
                    snapshots.push((elapsed, at(seed, region, elapsed)));
                }
            }
            for (elapsed, expected_conditions) in snapshots.iter().rev() {
                assert_eq!(at(seed, region, *elapsed), *expected_conditions);
            }
            for pair in snapshots.windows(2) {
                assert!((pair[1].1.rain - pair[0].1.rain).abs() < 0.8);
                assert!((pair[1].1.snow - pair[0].1.snow).abs() < 0.8);
                assert!(pair[1].1.visibility.is_finite());
                assert!(pair[1].1.wetness.is_finite());
                assert!(pair[1].1.accumulation.is_finite());
            }
        }
    }
}
