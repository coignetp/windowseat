//! Renderer-owned visual styles and their stable CLI and save identifiers.
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::pixels::{mix, rgb, Canvas, Color, HEIGHT, WIDTH};
use crate::random::hash;
use crate::sky::HORIZON;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Style {
    Nostalgia,
    Natural,
    Dreamscape,
    Midnight,
    Film,
    Watercolor,
    Cyberpunk,
}

#[derive(Clone, Copy, Debug)]
pub struct StyleDefinition {
    pub id: Style,
    pub description: &'static str,
}

const CATALOG: [StyleDefinition; 7] = [
    StyleDefinition {
        id: Style::Nostalgia,
        description: "Original warm pixel-art palette",
    },
    StyleDefinition {
        id: Style::Natural,
        description: "Cooler greens and blues",
    },
    StyleDefinition {
        id: Style::Dreamscape,
        description: "Soft pink and violet color grade",
    },
    StyleDefinition {
        id: Style::Midnight,
        description: "Deep blue night color grade",
    },
    StyleDefinition {
        id: Style::Film,
        description: "Grainy, desaturated film grade",
    },
    StyleDefinition {
        id: Style::Watercolor,
        description: "Muted paper-like color grade",
    },
    StyleDefinition {
        id: Style::Cyberpunk,
        description: "Neon cyan highlights and violet shadows",
    },
];

impl Style {
    pub const fn catalog() -> &'static [StyleDefinition] {
        &CATALOG
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Nostalgia => "nostalgia",
            Self::Natural => "natural",
            Self::Dreamscape => "dreamscape",
            Self::Midnight => "midnight",
            Self::Film => "film",
            Self::Watercolor => "watercolor",
            Self::Cyberpunk => "cyberpunk",
        }
    }
}

impl fmt::Display for Style {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(self.id())
    }
}

impl FromStr for Style {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::catalog()
            .iter()
            .find(|entry| entry.id.id() == value)
            .map(|entry| entry.id)
            .ok_or_else(|| {
                format!(
                    "Expected one of {}. Got {value}.",
                    Self::catalog()
                        .iter()
                        .map(|entry| entry.id.id())
                        .collect::<Vec<_>>()
                        .join(", ")
                )
            })
    }
}

/// Apply the selected renderer look after scene composition.
pub fn apply(canvas: &mut Canvas, style: Style, key: u64) {
    if style == Style::Nostalgia {
        return;
    }
    for (i, pixel) in canvas.pixels.iter_mut().enumerate() {
        let [r, g, b] = pixel.map(f32::from);
        let value = r * 0.22 + g * 0.68 + b * 0.10;
        let gray = [value as u8; 3];
        let adjusted: Color = match style {
            Style::Natural => [
                (r * 0.96) as u8,
                (g * 1.04).min(255.0) as u8,
                (b * 1.04).min(255.0) as u8,
            ],
            Style::Dreamscape => mix(
                *pixel,
                rgb(if value > 110.0 { 0xf6c7d7 } else { 0x806fa8 }),
                0.24,
            ),
            Style::Midnight => mix(
                *pixel,
                rgb(if value > 139.0 { 0x6399d1 } else { 0x182548 }),
                0.48,
            ),
            Style::Film => {
                let grain = (hash(key ^ i as u64) % 7) as f32 - 3.0;
                mix(*pixel, gray, 0.50)
                    .map(|p| (f32::from(p) + grain + 4.0).clamp(0.0, 255.0) as u8)
            }
            Style::Watercolor => {
                let y = (i / WIDTH as usize) as i32;
                mix(
                    *pixel,
                    rgb(0xd7c6c5),
                    0.15 + 0.14 * (1.0 - (y - HORIZON).abs() as f32 / HEIGHT as f32),
                )
            }
            Style::Cyberpunk => {
                let brightness = value / 255.0;
                let shadow = mix(*pixel, rgb(0x190f3a), 0.62 * (1.0 - brightness));
                let accent = if r > g * 1.12 && r > b * 1.08 {
                    0xf149bb
                } else {
                    0x1de6ed
                };
                mix(shadow, rgb(accent), 0.18 + brightness * 0.40)
            }
            Style::Nostalgia => *pixel,
        };
        *pixel = adjusted;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_ids_round_trip_and_are_unique() {
        let ids: Vec<_> = Style::catalog().iter().map(|entry| entry.id.id()).collect();
        let unique: std::collections::HashSet<_> = ids.iter().copied().collect();
        assert_eq!(unique.len(), ids.len());
        for entry in Style::catalog() {
            assert_eq!(entry.id.id().parse::<Style>().unwrap(), entry.id);
            assert_eq!(entry.id.to_string(), entry.id.id());
            assert_eq!(
                serde_json::to_string(&entry.id).unwrap(),
                format!("\"{}\"", entry.id.id())
            );
        }
    }

    #[test]
    fn cyberpunk_grade_changes_the_image_deterministically() {
        let mut original = Canvas::new();
        original.pixels.fill([128, 128, 128]);
        original.pixels[0] = [8, 8, 16];
        original.pixels[1] = [240, 230, 230];
        let mut first = Canvas::new();
        let mut second = Canvas::new();
        first.pixels.clone_from(&original.pixels);
        second.pixels.clone_from(&original.pixels);
        apply(&mut first, Style::Cyberpunk, 1984);
        apply(&mut second, Style::Cyberpunk, 1984);
        assert_ne!(first.pixels, original.pixels);
        assert_eq!(first.pixels, second.pixels);
        assert!(first.pixels[0][2] > first.pixels[0][0]);
        assert!(first.pixels[1][1] > first.pixels[1][0]);
    }
}
