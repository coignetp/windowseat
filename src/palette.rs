//! Fixed Nostalgia materials embedded in each world definition.
use crate::pixels::{rgb, Color};
use crate::presets::Region;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Material {
    MountainFar,
    MountainMiddle,
    MountainNear,
    MountainSnow,
    UtilityShadow,
    BridgeShadow,
    BridgeRail,
}

/// A world's fixed palette is part of its identity, not a user-selectable style.
pub fn material(material: Material, region: Region) -> Color {
    match material {
        Material::MountainFar => match region {
            Region::Komorebi => rgb(0x7a809a),
            Region::Alpine => rgb(0x8692ac),
            Region::Nordlys => rgb(0x7b809c),
            Region::Cyberpunk => rgb(0x667b91),
        },
        Material::MountainMiddle => match region {
            Region::Komorebi => rgb(0x606f91),
            Region::Alpine => rgb(0x677b9a),
            Region::Nordlys => rgb(0x5d7390),
            Region::Cyberpunk => rgb(0x495f78),
        },
        Material::MountainNear => match region {
            Region::Komorebi => rgb(0x4d637d),
            Region::Alpine => rgb(0x496780),
            Region::Nordlys => rgb(0x445c79),
            Region::Cyberpunk => rgb(0x344a60),
        },
        Material::MountainSnow => rgb(0xdac8c7),
        Material::UtilityShadow => rgb(0x282433),
        Material::BridgeShadow => rgb(0x494353),
        Material::BridgeRail => rgb(0x80666b),
    }
}
