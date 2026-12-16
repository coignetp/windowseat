use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

macro_rules! presets {
    ($name:ident { $($item:ident => $text:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name { $($item),+ }

        impl fmt::Display for $name {
            fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
                out.write_str(match self { $(Self::$item => $text),+ })
            }
        }

        impl FromStr for $name {
            type Err = String;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                match value {
                    $($text => Ok(Self::$item),)+
                    _ => Err(format!("Expected one of {}. Got {value}.", [$($text),+].join(", "))),
                }
            }
        }
    };
}

presets!(Region {
    Komorebi => "komorebi", Alpine => "alpine", Nordlys => "nordlys",
    Riviera => "riviera", Afterglow => "afterglow", Heartland => "heartland", Moorland => "moorland",
});
pub use crate::styles::Style;
presets!(Weather {
    Auto => "auto", Clear => "clear", PartlyCloudy => "partly-cloudy", Rain => "rain",
    Fog => "fog", Snow => "snow", Storm => "storm",
});
presets!(Camera {
    Landscape => "landscape", Window => "window", Carriage => "carriage",
    Driver => "driver", Exterior => "exterior", Director => "director",
});
presets!(Mode { Train => "train", Walk => "walk", Drive => "drive", Sail => "sail" });

impl Mode {
    pub fn default_camera(self) -> Camera {
        match self {
            Self::Train => Camera::Window,
            Self::Walk | Self::Sail => Camera::Landscape,
            Self::Drive => Camera::Driver,
        }
    }

    pub fn speed(self) -> f64 {
        match self {
            Self::Train => 22.0,
            Self::Walk => 1.65,
            Self::Drive => 15.0,
            Self::Sail => 5.4,
        }
    }
}
