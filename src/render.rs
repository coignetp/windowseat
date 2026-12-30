use crate::art;
use crate::atmosphere;
use crate::pixels::Canvas;
use crate::presets::{Camera, Mode, Region};
use crate::scene::Scene;
use crate::simulation::Ride;
use crate::sky::{self, Light};
use crate::views;
use crate::world::{smooth, World};
use crate::{landscape, projection};

/// Only interactive input uses wall time. Saved frames and director dissolves
/// remain pure functions of the ride, including after a backward seek.
pub struct LiveView {
    renderer: Renderer,
    start: Option<std::time::Instant>,
    previous: Option<Camera>,
    source: Vec<crate::pixels::Color>,
}

impl LiveView {
    pub fn new(ride: &Ride, cache: bool) -> Self {
        Self {
            renderer: Renderer::new(ride, cache),
            start: None,
            previous: None,
            source: Vec::new(),
        }
    }

    pub fn changing(&self) -> bool {
        self.start.is_some()
    }

    pub fn change(&mut self, now: std::time::Instant, previous: Option<Camera>) {
        // Interruptions, seeks and transfers start at the last displayed image.
        self.previous = if self.changing() { None } else { previous };
        self.source.clone_from(&self.renderer.canvas.pixels);
        self.start = Some(now);
    }

    pub fn frame(
        &mut self,
        ride: &Ride,
        now: std::time::Instant,
        resolution: (u32, u32),
        rgb: &mut Vec<u8>,
    ) -> Scene {
        let scene = self.renderer.sample(ride);
        let age = self
            .start
            .map(|start| now.duration_since(start).as_secs_f64());
        if let Some(t) = age.filter(|&t| t < 0.55) {
            if let Some(camera) = self.previous {
                self.renderer.compose(camera, &scene);
                self.source.clone_from(&self.renderer.canvas.pixels);
            }
            self.renderer.compose(ride.camera, &scene);
            self.renderer
                .canvas
                .dissolve_from(&self.source, smooth(t / 0.55) as f32);
        } else {
            self.start = None;
            self.renderer.compose(ride.camera, &scene);
        }
        self.renderer
            .canvas
            .scale_into(resolution.0, resolution.1, rgb);
        scene
    }
}

/// Diagnostic pass selection. Hidden terrain still provides depth.
#[derive(Clone, Copy)]
pub struct Layers {
    pub terrain: bool,
    pub water: bool,
    pub vegetation: bool,
    pub structures: bool,
    pub moving: bool,
    pub atmosphere: bool,
    pub carriage: bool,
}

impl Layers {
    pub const ALL: Self = Self {
        terrain: true,
        water: true,
        vegetation: true,
        structures: true,
        moving: true,
        atmosphere: true,
        carriage: true,
    };
}

pub use crate::projection::View;

pub(crate) fn validate_size(width: u32, height: u32) -> Result<(), &'static str> {
    if width == 0
        || height == 0
        || width > 8192
        || height > 8192
        || u64::from(width) * u64::from(height) > 16_777_216
    {
        Err("Invalid frame dimensions")
    } else {
        Ok(())
    }
}

pub struct Renderer {
    pub layers: Layers,
    outgoing: Vec<crate::pixels::Color>,
    base: Canvas,
    canvas: Canvas,
    world: World,
    cached_sky: Option<(u64, Light)>,
    cache: bool,
}

impl Default for Renderer {
    /// A snapshot-only caller needs no simulation settings.
    fn default() -> Self {
        Self::new(&Ride::default(), true)
    }
}

impl Renderer {
    pub fn new(ride: &Ride, cache: bool) -> Self {
        Self {
            layers: Layers::ALL,
            outgoing: Vec::new(),
            base: Canvas::new(),
            canvas: Canvas::new(),
            world: World::for_ride(ride),
            cached_sky: None,
            cache,
        }
    }

    pub fn frame(&mut self, ride: &Ride, width: u32, height: u32, rgb: &mut Vec<u8>) {
        let scene = self.sample(ride);
        self.frame_scene(ride, &scene, width, height, rgb);
    }

    /// Render a previously sampled scene. Callers can pass the same immutable
    /// snapshot to another renderer for geometry and attachment comparisons.
    pub fn frame_scene(
        &mut self,
        ride: &Ride,
        scene: &Scene,
        width: u32,
        height: u32,
        rgb: &mut Vec<u8>,
    ) {
        self.compose(ride.camera, scene);
        self.canvas.scale_into(width, height, rgb);
    }

    /// Capture the next composition in draw order, including both sides of
    /// any Director dissolve. Buffers are unscaled 480×270 RGB.
    pub fn capture_passes(&mut self) {
        self.canvas.passes = Some(Vec::new());
    }

    pub fn take_passes(&mut self) -> Vec<(&'static str, Vec<u8>)> {
        self.canvas.passes.take().unwrap_or_default()
    }

    fn sample(&mut self, ride: &Ride) -> Scene {
        if !self.world.matches(ride) {
            self.world = World::for_ride(ride);
            self.cached_sky = None;
        }

        Scene::sample(&mut self.world, ride)
    }

    /// Draw packed RGB8 pixels using only a snapshot and presentation settings.
    /// On invalid input the destination is unchanged.
    pub fn draw(
        &mut self,
        scene: &Scene,
        camera: Camera,
        width: u32,
        height: u32,
        rgb: &mut Vec<u8>,
    ) -> Result<(), &'static str> {
        if camera == Camera::Carriage && scene.mode != Mode::Train {
            return Err("Carriage view requires a train");
        }
        crate::render::validate_size(width, height)?;
        self.compose(camera, scene);
        self.canvas.scale_into(width, height, rgb);
        Ok(())
    }

    fn compose(&mut self, requested: Camera, scene: &Scene) {
        let (camera, transition) = if requested == Camera::Director {
            scene.director
        } else {
            (requested, None)
        };
        if let Some((previous, _)) = transition {
            self.draw_camera(scene, previous);
            self.canvas.checkpoint("outgoing");
            self.outgoing.clone_from(&self.canvas.pixels);
        }
        self.draw_camera(scene, camera);
        self.canvas.checkpoint("framing");
        if let Some((_, progress)) = transition {
            self.canvas.dissolve_from(&self.outgoing, progress);
        }
    }

    fn draw_camera(&mut self, scene: &Scene, camera: Camera) {
        let point = scene.pose.point;
        let tunnel = (scene.mode == Mode::Train)
            .then(|| scene.district.railway.tunnel(point))
            .flatten();
        let exposure = tunnel.map_or(1., |t| t.exposure(point));
        let loss = tunnel.map_or(0., |t| t.light_loss(point));
        let mut weather = scene.weather;
        weather.rain *= exposure;
        weather.snow *= exposure;
        weather.storm *= exposure;
        let seconds = scene.seconds;
        let x = scene.pose.point.x;
        let mode = scene.mode;
        let region = scene.district.region;
        let seed = scene.seed;
        let view = projection::View::new(scene.pose, mode, camera, &scene.district);
        let light = view.lighting(scene.light);
        // The frame, cab, passenger fittings and exterior body travel through
        // the same portal. Keep sky and distant scenery in outdoor light.
        let mut onboard = light;
        onboard.night += (1. - onboard.night) * loss;
        onboard.sunlight *= 1. - loss;
        let key = (seed, light);
        if !self.cache || self.cached_sky.as_ref() != Some(&key) {
            sky::backdrop(&mut self.base, light, seed);
            self.cached_sky = Some(key);
        }
        self.canvas.pixels.copy_from_slice(&self.base.pixels);
        let c = &mut self.canvas;
        if self.layers.atmosphere && region == Region::Nordlys {
            atmosphere::aurora(c, light, seconds, seed);
        }
        if self.layers.atmosphere {
            sky::clouds(c, light, seed, seconds);
        }
        c.checkpoint("sky");
        let wet = scene.district.water(x);
        let lateral = view.lateral();
        let travel = view.screen_travel(scene.pose.point, scene.origin);
        if self.layers.water {
            sky::waves(c, light, seed, seconds, travel);
        }
        c.checkpoint("waves");
        let coast = if region == Region::Komorebi {
            let proximity = 1.0 - smooth(((x - scene.origin).abs() - 190.0) / 1350.0);
            (proximity * smooth((lateral - 0.7) / 0.3)) as f32
        } else {
            0.0
        };
        if self.layers.terrain && coast < 1.0 {
            let ridge_view = scene.origin + lateral * 1650.0 - travel;
            landscape::ridges(c, &scene.district, x, ridge_view, light);
        }
        if self.layers.terrain && coast > 0.0 {
            c.layer((0, 85, 480, 90), coast, |c| {
                art::coast_ridges(c, light, seed, travel, 0);
            });
        }
        if self.layers.moving && wet > 0.45 && weather.rain < 0.31 {
            let visibility = smooth((0.31 - f64::from(weather.rain)) / 0.12)
                * smooth((f64::from(wet) - 0.45) / 0.12)
                * smooth((0.56 - f64::from(light.night)) / 0.12);
            c.layer((0, 96, 480, 22), visibility as f32, |c| {
                art::gulls(c, light, seed, scene.origin + travel, seconds);
            });
        }
        if self.layers.moving && region == Region::Cyberpunk {
            landscape::cyberpunk_flyers(
                c,
                scene.district.map.key,
                scene.origin + travel,
                seconds,
                light,
            );
        }
        c.checkpoint("horizon");
        projection::render(c, scene, &view, light, self.layers);
        c.checkpoint("sprites");

        // Near a portal rain belongs behind the masonry. Use the same
        // sampled exposure for the precipitation pass and the window glass.
        if self.layers.atmosphere && tunnel.is_some() {
            atmosphere::precipitation(c, weather, light, scene.district.map.key, seconds);
        }
        views::freight::paint(
            c,
            scene,
            &view,
            light,
            self.layers.structures,
            self.layers.moving,
        );
        if mode == Mode::Train {
            if !view.broadside && self.layers.moving {
                if let Some(other) = &scene.passing_train {
                    views::approach(c, scene, &view, light, other);
                }
            }
            if self.layers.structures {
                if let Some(tunnel) = tunnel {
                    landscape::poles(
                        c,
                        &scene.catenary_poles,
                        &scene.district,
                        &view,
                        light,
                        camera,
                    );
                    // The near wall is cut away in Exterior so the cars remain visible.
                    crate::tunnel::paint(c, &view, light, tunnel, x);
                }
                if camera == Camera::Exterior {
                    views::side_track(c, scene, &view, light);
                    views::train_body(c, scene, &view, onboard, x, true);
                    projection::near_signals(c, scene, &view);
                }
                if tunnel.is_none() {
                    landscape::poles(
                        c,
                        &scene.catenary_poles,
                        &scene.district,
                        &view,
                        light,
                        camera,
                    );
                }
            }
        }
        c.checkpoint("railway");
        if self.layers.atmosphere && tunnel.is_none() {
            atmosphere::precipitation(c, weather, light, scene.district.map.key, seconds);
        }
        c.checkpoint("weather");
        if mode == Mode::Train && camera == Camera::Carriage {
            let (dx, dy) = crate::animation::train_suspension(x - scene.origin, scene.pose.speed);
            c.offset_view(dx, dy, (84, 36, 312, 147));
        }
        if !self.layers.carriage {
            return;
        }
        let mut reflection = light;
        reflection.night *= 1. - loss;
        match (camera, mode) {
            (Camera::Window, Mode::Train) => {
                art::frame(c, onboard);
                if self.layers.atmosphere {
                    atmosphere::glass_rain(c, weather, light, seconds);
                }
                views::window_reflections(c, reflection, seconds, seed, region);
            }
            (Camera::Carriage, Mode::Train) => {
                if self.layers.atmosphere {
                    atmosphere::glass_rain(c, weather, light, seconds);
                }
                views::carriage_lit(c, scene, onboard);
                views::window_reflections(c, reflection, seconds, seed, region);
            }
            (Camera::Driver, Mode::Train | Mode::Drive) => {
                if mode == Mode::Train && self.layers.atmosphere {
                    atmosphere::glass_rain(c, weather, light, seconds);
                }
                views::cab(c, onboard, mode)
            }
            (Camera::Landscape | Camera::Driver, Mode::Sail) => views::bow(c, light, seconds),
            _ => {}
        }
    }
}
