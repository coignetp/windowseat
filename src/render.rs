use crate::atmosphere::{self, Conditions};
use crate::pixels::{mix, rgb, Canvas};
use crate::presets::{Camera, Mode, Region};
use crate::scene::Scene;
use crate::simulation::Ride;
use crate::sky::{self, Light};
use crate::views;
use crate::world::{smooth, World};
use crate::{art, director};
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
    transition: Canvas,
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
            transition: Canvas::new(),
            world: World::new(ride.seed, ride.region),
            cached_sky: None,
            cache,
        }
    }

    pub fn frame(&mut self, ride: &Ride, width: u32, height: u32, rgb: &mut Vec<u8>) {
        let scene = self.sample(ride);
        self.compose(ride, &scene);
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
        let (camera, transition) = director::composition(ride, &self.world);
        if let Some((previous, _)) = transition {
            self.draw(ride, scene, previous);
            self.outgoing.clone_from(&self.canvas.pixels);
        }
        self.draw(ride, scene, camera);
        if let Some((_, progress)) = transition {
            self.canvas.dissolve_from(&self.outgoing, progress);
        }
    }

    fn draw(&mut self, ride: &Ride, scene: &Scene, camera: Camera) {
        let weather = scene.weather;
        let seconds = ride.elapsed;
        let x = scene.pose.point.x;
        let view = projection::View::new(scene.pose, ride.mode, camera, &scene.district);
        let light = view.lighting(scene.light);
        let key = (ride.seed, light);
        if !self.cache || self.cached_sky.as_ref() != Some(&key) {
            sky::backdrop(&mut self.base, light, ride.seed);
            self.cached_sky = Some(key);
        }
        self.canvas.pixels.copy_from_slice(&self.base.pixels);
        let c = &mut self.canvas;
        if ride.region == Region::Nordlys {
            atmosphere::aurora(c, light, seconds, ride.seed);
        }
        sky::clouds(c, light, ride.seed, seconds);
        let wet = self.world.water(x);
        let lateral = view.lateral();
        sky::waves(c, light, ride.seed, seconds, -x * lateral);
        let coast = if ride.region == Region::Komorebi {
            let proximity = 1.0 - smooth(((x - scene.origin).abs() - 190.0) / 1350.0);
            (proximity * smooth((lateral - 0.7) / 0.3)) as f32
        } else {
            0.0
        };
        if coast < 1.0 {
            let ridge_view = x + scene.pose.point.z * 1.5 + lateral * 1650.0;
            landscape::ridges(c, &self.world, ridge_view, light);
        }
        if coast > 0.0 {
            c.layer((0, 85, 480, 90), coast, |c| {
                art::coast_ridges(c, light, ride.seed, scene.origin - x, 0);
            });
        }
        if wet > 0.45 && weather.rain < 0.31 {
            let visibility = smooth((0.31 - f64::from(weather.rain)) / 0.12)
                * smooth((f64::from(wet) - 0.45) / 0.12)
                * smooth((0.56 - f64::from(light.night)) / 0.12);
            c.layer((0, 96, 480, 22), visibility as f32, |c| {
                art::gulls(c, light, ride.seed, x, seconds);
            });
        }
        projection::render(c, scene, &view, light);
        let mut inside_tunnel = false;
        if ride.mode == Mode::Train {
            if view.broadside {
                if camera == Camera::Exterior {
                    if let Some(span) = view.bridge_span(&scene.district) {
                        landscape::bridge(c, span, light);
                    }
                }
                opposing_train(c, scene, &view, light, ride);
                if matches!(camera, Camera::Window | Camera::Carriage) {
                    landscape::poles(c, &self.world, x, &view, light);
                }
            }
            inside_tunnel = views::tunnel(
                c,
                &mut self.transition,
                scene,
                light,
                !view.broadside,
            );
            if camera == Camera::Exterior {
                views::side_track(c, scene, &view, light);
                views::train_body(c, 105, 219, 3, ride.region, light, ride.seed);
            }
        }
        if !inside_tunnel {
            wet_ground(c, weather, light, ride.mode);
            atmosphere::precipitation(c, weather, light, self.world.key(), seconds);
        }
        match (camera, ride.mode) {
            (Camera::Window, Mode::Train) => {
                art::frame(c, light);
                atmosphere::glass_rain(c, weather, light, seconds);
            }
            (Camera::Carriage, Mode::Train) => {
                atmosphere::glass_rain(c, weather, light, seconds);
                views::carriage(c, light, seconds);
            }
            (Camera::Driver, Mode::Train | Mode::Drive) => views::cab(c, light, ride.mode),
            (Camera::Landscape | Camera::Driver, Mode::Sail) => views::bow(c, light, seconds),
            _ => {}
        }
        crate::styles::apply(c, ride.style, ride.seed);
    }
}

fn wet_ground(c: &mut Canvas, weather: Conditions, light: Light, mode: Mode) {
    if mode == Mode::Sail || weather.rain + weather.snow < 0.1 {
        return;
    }
    for y in 218..270 {
        let extent = if y % 8 > 3 { 1 } else { 2 };
        for x in (y % 7..480).step_by(9) {
            for dx in 0..extent {
                let tone = if weather.snow > weather.rain {
                    rgb(0xb9c2cf)
                } else {
                    mix(light.horizon, light.deep, 0.42)
                };
                c.blend(
                    x + dx,
                    y,
                    tone,
                    (weather.rain * 0.24 + weather.snow * 0.43) * ((x % 37 + 12) as f32 / 50.0),
                );
            }
        }
    }
}

fn opposing_train(c: &mut Canvas, scene: &Scene, view: &projection::View, light: Light, ride: &Ride) {
    let Some(other) = scene.passing_train else { return };
    let px = view.track_x(other);
    if (-190..690).contains(&px) {
        views::train_body(
            c,
            px - 135,
            196,
            3,
            ride.region,
            light,
            ride.seed ^ 341,
        );
    }
}
