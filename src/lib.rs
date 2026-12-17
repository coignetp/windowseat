#![allow(dead_code)] // The browser library reuses core modules also used by the native CLI.

mod animation;
mod art;
mod atmosphere;
mod collision;
mod director;
mod diagnostic;
mod geography;
mod landscape;
mod navigation;
mod placement;
mod pixels;
mod presets;
mod projection;
mod random;
mod render;
mod scene;
mod simulation;
mod sky;
mod sprites;
mod palette;
mod transport;
mod views;
mod weather;
mod world;

#[cfg(test)]
mod checks;
#[cfg(test)]
mod output;
#[cfg(test)]
mod persistence;

use presets::{Camera, Region};
use render::Renderer;
use simulation::Ride;
use std::str::FromStr;

/// Fixed render size used by the browser viewer. The browser scales this with
/// nearest-neighbor filtering so the engine keeps its pixel-art appearance.
pub const BROWSER_WIDTH: u32 = 480;
pub const BROWSER_HEIGHT: u32 = 270;
const MAX_ELAPSED_SECONDS: f64 = 1.0e12;

struct BrowserEngine {
    ride: Ride,
    renderer: Renderer,
    pixels: Vec<u8>,
}

impl BrowserEngine {
    fn new() -> Self {
        let ride = Ride::default();
        Self {
            renderer: Renderer::new(&ride, true),
            ride,
            pixels: Vec::new(),
        }
    }

    fn frame(
        &mut self,
        elapsed: f64,
        seed: u32,
        region: u32,
        camera: u32,
    ) -> *const u8 {
        const REGIONS: [&str; 4] = ["komorebi", "alpine", "nordlys", "cyberpunk"];
        const CAMERAS: [&str; 4] = [
            "window", "carriage", "driver", "exterior",
        ];

        self.ride.seed = u64::from(seed);
        self.ride.region = Region::from_str(REGIONS[(region as usize).min(REGIONS.len() - 1)])
            .expect("browser region catalog is valid");
        self.ride.camera = Camera::from_str(CAMERAS[(camera as usize).min(CAMERAS.len() - 1)])
            .expect("browser camera catalog is valid");
        self.ride.elapsed = if elapsed.is_finite() {
            elapsed.clamp(0.0, MAX_ELAPSED_SECONDS)
        } else {
            0.0
        };
        self.renderer.frame(
            &self.ride,
            BROWSER_WIDTH,
            BROWSER_HEIGHT,
            &mut self.pixels,
        );
        self.pixels.as_ptr()
    }
}

/// Allocate an engine instance for the browser viewer.
#[no_mangle]
pub extern "C" fn windowseat_new() -> *mut std::ffi::c_void {
    Box::into_raw(Box::new(BrowserEngine::new())).cast()
}

/// Render one RGB frame and return its address in WebAssembly linear memory.
/// The returned bytes remain valid until the next frame call on this instance.
#[no_mangle]
pub unsafe extern "C" fn windowseat_frame(
    engine: *mut std::ffi::c_void,
    elapsed: f64,
    seed: u32,
    region: u32,
    camera: u32,
) -> *const u8 {
    let Some(engine) = (unsafe { engine.cast::<BrowserEngine>().as_mut() }) else {
        return std::ptr::null();
    };
    engine.frame(elapsed, seed, region, camera)
}

/// Release an engine instance created by `windowseat_new`.
#[no_mangle]
pub unsafe extern "C" fn windowseat_free(engine: *mut std::ffi::c_void) {
    if !engine.is_null() {
        unsafe { drop(Box::from_raw(engine.cast::<BrowserEngine>())) };
    }
}
