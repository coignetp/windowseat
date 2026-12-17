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
presets!(Mode { Train => "train":0, Walk => "walk":1, Drive => "drive":2, Sail => "sail":3 });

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
