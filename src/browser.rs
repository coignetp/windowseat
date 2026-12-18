use crate::experience::{Experience, Sampler};
use crate::presets::{Camera, Landscape, Mode, Region};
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
    config: Vec<u8>,
    sampler: Option<Sampler>,
}

impl BrowserEngine {
    fn new() -> Self {
        let ride = Ride::default();
        Self {
            renderer: Renderer::new(&ride, true),
            ride,
            pixels: Vec::new(),
            config: Vec::new(),
            sampler: None,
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

/// Select a preset using stable IDs and an exact 64-bit seed. Zero means failure.
/// # Safety
/// All v1 calls require null or a live, exclusively borrowed engine.
#[no_mangle]
pub unsafe extern "C" fn windowseat_preset_v1(
    engine: *mut std::ffi::c_void,
    seed: u64,
    region: u32,
    landscape: u32,
    mode: u32,
) -> u32 {
    let Some(e) = (unsafe { engine.cast::<BrowserEngine>().as_mut() }) else {
        return 0;
    };
    let (Some(region), Some(landscape), Some(mode)) = (
        Region::by_id(region),
        Landscape::by_id(landscape),
        Mode::by_id(mode),
    ) else {
        return 0;
    };
    let ride = Ride {
        seed,
        region,
        landscape,
        mode,
        camera: mode.default_camera(),
        ..Ride::default()
    };
    let Ok(sampler) = Experience::new(ride).prepare() else {
        return 0;
    };
    e.sampler = Some(sampler);
    1
}

/// Reserve up to 1 MiB for a UTF-8 experience document.
/// # Safety
/// As for windowseat_preset_v1. Write exactly len bytes before the next engine call.
#[no_mangle]
pub unsafe extern "C" fn windowseat_buffer_v1(
    engine: *mut std::ffi::c_void,
    len: usize,
) -> *mut u8 {
    let Some(e) = (unsafe { engine.cast::<BrowserEngine>().as_mut() }) else {
        return std::ptr::null_mut();
    };
    if !(1..=1048576).contains(&len) {
        return std::ptr::null_mut();
    }
    e.config.resize(len, 0);
    e.config.as_mut_ptr()
}

/// Load the buffered recording atomically. Returns the initial time or -1 on failure.
/// # Safety
/// As for windowseat_preset_v1.
#[no_mangle]
pub unsafe extern "C" fn windowseat_load_v1(engine: *mut std::ffi::c_void) -> f64 {
    let Some(e) = (unsafe { engine.cast::<BrowserEngine>().as_mut() }) else {
        return -1.;
    };
    let Ok(doc) = serde_json::from_slice::<Experience>(&e.config) else {
        return -1.;
    };
    let start = doc.initial.elapsed;
    let Ok(sampler) = doc.prepare() else {
        return -1.;
    };
    e.sampler = Some(sampler);
    start
}

/// Render a configured recording. Use u32::MAX for its recorded camera.
/// # Safety
/// As for windowseat_preset_v1. RGB bytes expire on the next call or free.
#[no_mangle]
pub unsafe extern "C" fn windowseat_frame_v1(
    engine: *mut std::ffi::c_void,
    elapsed: f64,
    camera: u32,
) -> *const u8 {
    let Some(e) = (unsafe { engine.cast::<BrowserEngine>().as_mut() }) else {
        return std::ptr::null();
    };
    let Some(sampler) = e.sampler.as_mut() else {
        return std::ptr::null();
    };
    let Ok(mut ride) = sampler.state_at(elapsed) else {
        return std::ptr::null();
    };
    if camera != u32::MAX {
        let Some(view) = Camera::by_id(camera) else {
            return std::ptr::null();
        };
        ride.camera = view;
    }
    e.renderer
        .frame(&ride, BROWSER_WIDTH, BROWSER_HEIGHT, &mut e.pixels);
    e.pixels.as_ptr()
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
