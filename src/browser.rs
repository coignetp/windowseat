use crate::presets::{Camera, Region};
use crate::render::Renderer;
use crate::simulation::Ride;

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

    fn frame(&mut self, elapsed: f64, seed: u32, region: u32, camera: u32) -> *const u8 {
        self.ride.seed = u64::from(seed);
        self.ride.region = Region::by_id(region).unwrap_or(Region::Cyberpunk);
        self.ride.camera = Camera::by_id(camera).unwrap_or(Camera::Exterior);
        self.ride.elapsed = if elapsed.is_finite() {
            elapsed.clamp(0.0, MAX_ELAPSED_SECONDS)
        } else {
            0.0
        };
        self.renderer
            .frame(&self.ride, BROWSER_WIDTH, BROWSER_HEIGHT, &mut self.pixels);
        self.pixels.as_ptr()
    }
}

/// Allocate an engine instance for the browser viewer.
#[no_mangle]
pub extern "C" fn windowseat_new() -> *mut std::ffi::c_void {
    Box::into_raw(Box::new(BrowserEngine::new())).cast()
}

/// Render one RGB frame and return its address in WebAssembly linear memory.
/// The returned bytes remain valid until the next frame call or release.
///
/// # Safety
/// Pass null or a live pointer returned by `windowseat_new` with exclusive access.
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
///
/// # Safety
/// Pass null or an exclusively owned live engine. Never use the pointer again.
#[no_mangle]
pub unsafe extern "C" fn windowseat_free(engine: *mut std::ffi::c_void) {
    if !engine.is_null() {
        unsafe { drop(Box::from_raw(engine.cast::<BrowserEngine>())) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contracts() {
        let mut e = BrowserEngine::new();
        for (i, name) in ["komorebi", "alpine", "nordlys", "cyberpunk"]
            .iter()
            .enumerate()
        {
            for (j, view) in [
                "window",
                "carriage",
                "driver",
                "exterior",
                "landscape",
                "director",
            ]
            .iter()
            .enumerate()
            {
                e.frame(539.5, 1984, i as u32, j as u32);
                assert_eq!(e.ride.region.to_string(), *name);
                assert_eq!(e.ride.camera.to_string(), *view);
                assert_eq!(e.ride.region, name.parse().unwrap());
                assert_eq!(e.ride.camera, view.parse().unwrap());
                assert_eq!(e.pixels.len(), 480 * 270 * 3);
            }
        }
    }
    #[test]
    fn invalid_inputs() {
        let mut e = BrowserEngine::new();
        e.frame(f64::NAN, 0, u32::MAX, u32::MAX);
        assert_eq!(
            (e.ride.region, e.ride.camera, e.ride.elapsed),
            (Region::Cyberpunk, Camera::Exterior, 0.)
        );
    }
}
