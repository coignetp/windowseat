use crate::atmosphere;
use crate::pixels::Canvas;
use crate::presets::{Camera, Mode, Region};
use crate::scene::Scene;
use crate::simulation::Ride;
use crate::sky::{self, Light};
use crate::views;
use crate::world::{smooth, World};
use crate::art;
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
    ) {
        let scene = self.renderer.sample(ride);
        let age = self.start.map(|start| now.duration_since(start).as_secs_f64());
        if let Some(t) = age.filter(|&t| t < 0.55) {
            if let Some(camera) = self.previous {
                let mut outgoing = ride.clone();
                outgoing.camera = camera;
                self.renderer.compose(&outgoing, &scene);
                self.source.clone_from(&self.renderer.canvas.pixels);
            }
            self.renderer.compose(ride, &scene);
            self.renderer.canvas.dissolve_from(&self.source, smooth(t / 0.55) as f32);
        } else {
            self.start = None;
            self.renderer.compose(ride, &scene);
        }
        self.renderer.canvas.scale_into(resolution.0, resolution.1, rgb);
    }
}

pub struct Renderer {
    outgoing: Vec<crate::pixels::Color>,
    base: Canvas,
    canvas: Canvas,
    world: World,
    cached_sky: Option<(u64, Light)>,
    cache: bool,
}

impl Renderer {
    pub fn new(ride: &Ride, cache: bool) -> Self {
        Self {
            outgoing: Vec::new(),
            base: Canvas::new(),
            canvas: Canvas::new(),
            world: World::new(ride.seed, ride.region),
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
        self.compose(ride, scene);
        self.canvas.scale_into(width, height, rgb);
    }

    fn sample(&mut self, ride: &Ride) -> Scene {
        if ride.seed != self.world.seed || ride.region != self.world.region {
            self.world = World::new(ride.seed, ride.region);
            self.cached_sky = None;
        }

        Scene::sample(&mut self.world, ride)
    }

    fn compose(&mut self, ride: &Ride, scene: &Scene) {
        let (camera, transition) = if ride.camera == Camera::Director {
            scene.director
        } else {
            (ride.camera, None)
        };
        if let Some((previous, _)) = transition {
            self.draw(scene, previous);
            self.outgoing.clone_from(&self.canvas.pixels);
        }
        self.draw(scene, camera);
        if let Some((_, progress)) = transition {
            self.canvas.dissolve_from(&self.outgoing, progress);
        }
    }

    fn draw(&mut self, scene: &Scene, camera: Camera) {
        let weather = scene.weather;
        let seconds = scene.seconds;
        let x = scene.pose.point.x;
        let mode = scene.mode;
        let region = scene.district.region;
        let seed = scene.seed;
        let view = projection::View::new(scene.pose, mode, camera, &scene.district);
        let light = view.lighting(scene.light);
        let key = (seed, light);
        if !self.cache || self.cached_sky.as_ref() != Some(&key) {
            sky::backdrop(&mut self.base, light, seed);
            self.cached_sky = Some(key);
        }
        self.canvas.pixels.copy_from_slice(&self.base.pixels);
        let c = &mut self.canvas;
        if region == Region::Nordlys {
            atmosphere::aurora(c, light, seconds, seed);
        }
        sky::clouds(c, light, seed, seconds);
        let wet = scene.district.water(x);
        let lateral = view.lateral();
        sky::waves(c, light, seed, seconds, -x * lateral);
        let coast = if region == Region::Komorebi {
            let proximity = 1.0 - smooth(((x - scene.origin).abs() - 190.0) / 1350.0);
            (proximity * smooth((lateral - 0.7) / 0.3)) as f32
        } else {
            0.0
        };
        if coast < 1.0 {
            let ridge_view = x + scene.pose.point.z * 1.5 + lateral * 1650.0;
            landscape::ridges(c, &scene.district, ridge_view, light);
        }
        if coast > 0.0 {
            c.layer((0, 85, 480, 90), coast, |c| {
                art::coast_ridges(c, light, seed, scene.origin - x, 0);
            });
        }
        if wet > 0.45 && weather.rain < 0.31 {
            let visibility = smooth((0.31 - f64::from(weather.rain)) / 0.12)
                * smooth((f64::from(wet) - 0.45) / 0.12)
                * smooth((0.56 - f64::from(light.night)) / 0.12);
            c.layer((0, 96, 480, 22), visibility as f32, |c| {
                art::gulls(c, light, seed, x, seconds);
            });
        }
        if region == Region::Cyberpunk {
            landscape::cyberpunk_flyers(c, scene.district.map.key, x, seconds, light);
        }
        projection::render(c, scene, &view, light);
        if region == crate::presets::Region::Cyberpunk {
            landscape::cyberpunk_reflections(c, x, weather.wetness, light);
        }
        if region == crate::presets::Region::Cyberpunk && mode == Mode::Train && view.broadside {
            landscape::cyberpunk_railway(c, light, seconds);
        }
        if mode == Mode::Train {
            if view.broadside {
                if camera == Camera::Exterior {
                    if let Some(span) = view.bridge_span(&scene.district) {
                        landscape::bridge(c, span, light, region);
                    }
                }
                opposing_train(c, scene, &view, light);
            }
            if camera == Camera::Exterior {
                views::side_track(c, scene, &view, light);
                views::train_body(c, 105, 219, 3, region, light, seed);
            }
            landscape::poles(c, &scene.catenary_poles, &scene.district, &view, light, camera);
        }
        atmosphere::precipitation(c, weather, light, scene.district.map.key, seconds);
        match (camera, mode) {
            (Camera::Window, Mode::Train) => {
                art::frame(c, light);
                atmosphere::glass_rain(c, weather, light, seconds);
            }
            (Camera::Carriage, Mode::Train) => {
                atmosphere::glass_rain(c, weather, light, seconds);
                views::carriage(c, light, seconds);
            }
            (Camera::Driver, Mode::Train | Mode::Drive) => views::cab(c, light, mode),
            (Camera::Landscape | Camera::Driver, Mode::Sail) => views::bow(c, light, seconds),
            _ => {}
        }
    }
}

fn opposing_train(c: &mut Canvas, scene: &Scene, view: &projection::View, light: Light) {
    let Some(other) = scene.passing_train else { return };
    let px = view.track_x(other);
    if (-190..690).contains(&px) {
        views::train_body(
            c,
            px - 135,
            196,
            3,
            scene.district.region,
            light,
            scene.seed ^ 341,
        );
    }
}
