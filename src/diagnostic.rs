//! A scene-only diagnostic view for route geometry and object anchors.
use crate::pixels::{rgb as color, Canvas};
use crate::scene::{Object, Scene};
use crate::world::{FeatureKind, LandmarkKind};

const X_RADIUS: f64 = 384.0;
const Z_MIN: f64 = -120.0;
const Z_MAX: f64 = 1000.0;

/// A top-down diagnostic renderer. It consumes an already sampled scene and
/// does not make generation, placement, simulation, or random choices.
pub struct DiagnosticRenderer {
    canvas: Canvas,
}

impl Default for DiagnosticRenderer {
    fn default() -> Self {
        Self {
            canvas: Canvas::new(),
        }
    }
}

impl DiagnosticRenderer {
    pub fn draw(
        &mut self,
        scene: &Scene,
        width: u32,
        height: u32,
        rgb: &mut Vec<u8>,
    ) -> Result<(), &'static str> {
        crate::render::validate_size(width, height)?;
        self.frame(scene, width, height, rgb);
        Ok(())
    }

    pub fn frame(&mut self, scene: &Scene, width: u32, height: u32, rgb: &mut Vec<u8>) {
        let canvas = &mut self.canvas;
        canvas.pixels.fill(color(0x15252c));
        let center_x = scene.pose.point.x;
        let point = |x: i32, z: f64| {
            let screen_y = ((Z_MAX - z) / (Z_MAX - Z_MIN) * 269.0).round() as i32;
            (x, screen_y)
        };

        for screen_x in 0..480 {
            let x = center_x + (f64::from(screen_x) / 479.0 * 2.0 - 1.0) * X_RADIUS;
            let section = scene.district.map.section(x);
            let near = point(screen_x, section.shore).1;
            let far = point(screen_x, section.opposite).1;
            for y in near.min(far)..=near.max(far) {
                canvas.dot(screen_x, y, color(0x174f68));
            }
            if !scene.stations.is_empty() {
                canvas.dot(screen_x, point(screen_x, 0.0).1, color(0xf4d16b));
            }
            canvas.dot(
                point(screen_x, section.road).0,
                point(screen_x, section.road).1,
                color(0xb97348),
            );
            canvas.dot(
                point(screen_x, section.path).0,
                point(screen_x, section.path).1,
                color(0xd0bc91),
            );
            canvas.dot(point(screen_x, section.shore).0, near, color(0x74c9d6));
            canvas.dot(point(screen_x, section.opposite).0, far, color(0x74c9d6));
        }

        for landmark in scene.district.landmarks {
            if (landmark.x - center_x).abs() <= X_RADIUS {
                let x = ((landmark.x - center_x + X_RADIUS) / (2.0 * X_RADIUS) * 479.0).round()
                    as i32;
                let section = scene.district.map.section(landmark.x);
                let tint = match landmark.kind {
                    LandmarkKind::Village => color(0xf0b77a),
                    LandmarkKind::Bridge => color(0xf2e5ad),
                    LandmarkKind::Lake => color(0x63b5d1),
                    LandmarkKind::Woods => color(0x72aa77),
                    LandmarkKind::Fields => color(0xd4c66d),
                    LandmarkKind::City => color(0xf18f73),
                    LandmarkKind::Canyon => color(0xb889bd),
                };
                canvas.line(point(x, section.shore), point(x, section.opposite), tint);
            }
        }

        for placed in &scene.objects {
            let dx = placed.point.x - center_x;
            if dx.abs() > X_RADIUS || !(Z_MIN..=Z_MAX).contains(&placed.point.z) {
                continue;
            }
            let x = ((dx + X_RADIUS) / (2.0 * X_RADIUS) * 479.0).round() as i32;
            let y = point(x, placed.point.z).1;
            let tint = match placed.object {
                Object::Feature(feature, _) => match feature.kind {
                    FeatureKind::Tree => color(0x63c17a),
                    FeatureKind::House => color(0xffc478),
                    FeatureKind::Tower => color(0xf58d70),
                    FeatureKind::Boat => color(0x7bd8e8),
                    FeatureKind::Person => color(0xffefb5),
                    FeatureKind::Car => color(0xe56c67),
                    FeatureKind::Grass => color(0xb7d77a),
                },
                Object::Attachment(_) => color(0xffffff),
                Object::Station(_) | Object::Shelter(_) => color(0xffd76e),
                Object::Planter(_) => color(0x87bb76),
                Object::BicycleRack(_) => color(0xc3c4cb),
                Object::Lamp => color(0xffffaa),
                Object::GroundCover(_) => color(0x788c62),
                Object::Verge(..) => color(0x9aca77),
                Object::Buoy(_) => color(0x70d7e8),
                Object::Ferry(_, _) | Object::WaterBridge { .. } => color(0xf2f2ed),
                Object::BridgePost { .. } => color(0xe3c889),
            };
            canvas.dot(x, y, tint);
            canvas.dot(x + 1, y, tint);
        }

        for pole in &scene.catenary_poles {
            let dx = pole.point.x - center_x;
            if dx.abs() <= X_RADIUS && (Z_MIN..=Z_MAX).contains(&pole.point.z) {
                let x = ((dx + X_RADIUS) / (2.0 * X_RADIUS) * 479.0).round() as i32;
                let y = point(x, pole.point.z).1;
                canvas.line((x, y - 2), (x, y + 2), color(0xb7c4c0));
            }
        }

        canvas.scale_into(width, height, rgb);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geography::Point;
    use crate::navigation::Navigation;
    use crate::presets::{Mode, Region};
    use crate::scene::Scene;
    use crate::simulation::Ride;
    use crate::transport;
    use crate::world::World;

    #[test]
    fn diagnostic_and_pixel_renderers_can_consume_the_same_scene() {
        let mut ride = Ride {
            camera: crate::presets::Camera::Exterior,
            ..Ride::default()
        };
        let mut world = World::new(ride.seed, ride.region);
        let bridge = (0..96)
            .flat_map(|number| {
                let from = transport::station(ride.seed, ride.region, number);
                let to = transport::station(ride.seed, ride.region, number + 1);
                world.leg_landmarks(&from, &to).into_iter().collect::<Vec<_>>()
            })
            .find(|spot| spot.kind == LandmarkKind::Bridge)
            .expect("diagnostic fixture has a bridge");
        ride.mode = Mode::Walk;
        let transition_age = (2..120)
            .find_map(|slot| {
                let age = slot as f64 * 187.0 + 50.0;
                let conditions = |elapsed| {
                    crate::weather::conditions(&Ride {
                        elapsed,
                        ..ride.clone()
                    })
                };
                let before = conditions(age - 1.0);
                let after = conditions(age + 1.0);
                ((after.cover - before.cover).abs() > 0.0).then_some(age)
            })
            .expect("seeded weather has a changing transition");
        ride.elapsed = transition_age;
        ride.navigation = Some(Navigation {
            at: transition_age,
            point: Point {
                x: bridge.x,
                z: world.geography().section(bridge.x).path,
            },
            course: None,
        });
        let scene = Scene::sample(&mut world, &ride);
        let weather_before = crate::weather::conditions(&Ride {
            elapsed: transition_age - 1.0,
            ..ride.clone()
        });
        assert_ne!(scene.weather.cover, weather_before.cover);
        assert!(scene
            .objects
            .iter()
            .any(|placed| matches!(placed.object, Object::Attachment(_))));
        assert!(scene.objects.iter().any(|placed| {
            matches!(placed.object, Object::WaterBridge { .. })
        }));
        let mut diagnostic = DiagnosticRenderer::default();
        let mut first = Vec::new();
        let mut second = Vec::new();
        diagnostic.frame(&scene, 480, 270, &mut first);
        diagnostic.frame(&scene, 480, 270, &mut second);
        assert_eq!(first, second);
        assert!(first.iter().any(|&byte| byte != 0));
        assert_eq!(scene.district.region, Region::Komorebi);

        let mut through_shared_scene = Vec::new();
        let mut sampled_in_renderer = Vec::new();
        crate::render::Renderer::new(&ride, true).frame_scene(
            &ride,
            &scene,
            480,
            270,
            &mut through_shared_scene,
        );
        crate::render::Renderer::new(&ride, true).frame(
            &ride,
            480,
            270,
            &mut sampled_in_renderer,
        );
        assert_eq!(through_shared_scene, sampled_in_renderer);
    }
}
