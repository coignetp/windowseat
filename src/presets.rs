use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

macro_rules! presets {
    ($name:ident { $($item:ident => $text:literal : $id:literal),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $name { $($item),+ }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$item),+];
            pub fn id(self) -> u32 {
                match self { $(Self::$item => $id),+ }
            }
            pub fn by_id(id: u32) -> Option<Self> {
                Self::ALL.iter().copied().find(|x| x.id() == id)
            }
            pub fn label(self) -> &'static str {
                match self { $(Self::$item => stringify!($item)),+ }
            }
            pub fn choices() -> String {
                let mut choices = Self::ALL.to_vec();
                choices.sort_by_key(|item| item.id());
                choices.iter().map(Self::to_string).collect::<Vec<_>>().join(", ")
            }
        }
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
    Komorebi => "komorebi":0, Alpine => "alpine":1, Nordlys => "nordlys":2, Cyberpunk => "cyberpunk":3,
});

impl Region {
    /// Resolve a material from this world's fixed Nostalgia palette.
    pub fn material(self, material: crate::palette::Material) -> crate::pixels::Color {
        crate::palette::material(material, self)
    }
}

pub use crate::weather::Weather;
presets!(Camera {
    Landscape => "landscape":4, Window => "window":0, Carriage => "carriage":1,
    Driver => "driver":2, Exterior => "exterior":3, Director => "director":5,
});
presets!(Mode { Train => "train":0, Walk => "walk":1, Drive => "drive":2, Sail => "sail":3, Cycle => "cycle":4, Lookout => "lookout":5 });

presets!(Landscape { Corridor => "corridor":0, Shore => "shore":1 });

impl Default for Landscape {
    fn default() -> Self {
        Self::Corridor
    }
}

impl Landscape {
    pub fn supports(self, mode: Mode) -> bool {
        self == Self::Corridor || mode.profile().route != Route::Rail
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    Rail,
    Path,
    Road,
    Channel,
    Fixed,
}

/// Speeds are meters per second. Heights and collision half-extents are meters.
#[derive(Clone, Copy, Debug)]
pub struct TravelProfile {
    pub route: Route,
    pub speed: f64,
    pub eye_height: f64,
    pub landscape_height: f64,
    pub clearance: (f64, f64),
    pub camera: Camera,
}

impl Mode {
    pub fn profile(self) -> TravelProfile {
        use Route::*;
        let (route, speed, eye_height, landscape_height, clearance, camera) = match self {
            Self::Train => (Rail, 22., 3.5, 3.5, (0.27, 0.27), Camera::Window),
            Self::Walk => (Path, 1.65, 1.65, 2.8, (0.27, 0.27), Camera::Landscape),
            Self::Drive => (Road, 15., 1.45, 2.45, (1.45, 0.77), Camera::Driver),
            Self::Sail => (Channel, 5.4, 2.2, 3.8, (1.5, 0.75), Camera::Landscape),
            Self::Cycle => (Path, 6., 1.55, 2.3, (0.95, 0.40), Camera::Driver),
            Self::Lookout => (Fixed, 0., 1.65, 5.5, (0., 0.), Camera::Landscape),
        };
        TravelProfile {
            route,
            speed,
            eye_height,
            landscape_height,
            clearance,
            camera,
        }
    }
    /// Time to change from rest to full speed, or brake to a stop.
    pub fn ramp_seconds(self) -> f64 {
        match self {
            Self::Cycle => 2.0,
            _ => 0.0,
        }
    }

    pub fn steerable(self) -> bool {
        !matches!(self.profile().route, Route::Rail | Route::Fixed)
    }
    pub fn default_camera(self) -> Camera {
        self.profile().camera
    }
    pub fn speed(self) -> f64 {
        self.profile().speed
    }
}
