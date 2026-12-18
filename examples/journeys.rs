//! cargo run --release --example journeys
use windowseat::{
    diagnostic::DiagnosticRenderer,
    experience::{Action, Experience, Input},
    png::png,
    presets::{Camera, Landscape, Mode, Weather},
    render::Renderer,
    simulation::Ride,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::path::Path::new("target/journeys");
    std::fs::create_dir_all(output)?;
    let train = Ride {
        minutes: 540.,
        weather: Weather::Clear,
        ..Ride::default()
    };
    let mut pixels = Renderer::default();
    let mut map = DiagnosticRenderer::default();
    let mut rgb = Vec::new();
    for mode in [Mode::Train, Mode::Cycle, Mode::Lookout] {
        let mut recording = Experience::new(Ride {
            mode,
            camera: mode.default_camera(),
            landscape: if mode == Mode::Train {
                Landscape::Corridor
            } else {
                Landscape::Shore
            },
            ..train.clone()
        });
        if mode == Mode::Cycle {
            recording.inputs = vec![
                Input {
                    at: 4.,
                    action: Action::Steer {
                        degrees: -8.,
                        throttle: -0.5,
                    },
                },
                Input {
                    at: 6.,
                    action: Action::Follow,
                },
            ];
        }
        std::fs::write(
            output.join(format!("{mode}.json")),
            serde_json::to_vec_pretty(&recording)?,
        )?;
        let mut sampler = recording.prepare()?;
        let scene = sampler.sample(if mode == Mode::Train { 410.741 } else { 5. })?;
        for camera in [mode.default_camera(), Camera::Exterior] {
            pixels.draw(&scene, camera, 480, 270, &mut rgb)?;
            png(&output.join(format!("{mode}-{camera}.png")), 480, 270, &rgb)?;
        }
        map.draw(&scene, 480, 270, &mut rgb)?;
        png(&output.join(format!("{mode}-map.png")), 480, 270, &rgb)?;
    }
    Ok(())
}
