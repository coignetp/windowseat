# Renderer boundary

## Sample once and draw multiple views

```rust
use windowseat::{
    diagnostic::DiagnosticRenderer,
    experience::Experience,
    presets::{Camera, Landscape, Mode},
    render::Renderer,
    simulation::Ride,
};

fn render() -> Result<(), &'static str> {
    let ride = Ride {
        landscape: Landscape::Shore,
        mode: Mode::Cycle,
        camera: Camera::Driver,
        ..Ride::default()
    };
    let mut journey = Experience::new(ride.clone()).prepare()?;
    let scene = journey.sample(30.0)?;
    let mut pixels = Renderer::default();
    let mut rgb = Vec::new();
    let mut map = Vec::new();
    pixels.draw(&scene, Camera::Driver, 480, 270, &mut rgb)?;
    DiagnosticRenderer::default().draw(&scene, 480, 270, &mut map)?;

    let pose = scene.observer().pose;
    let mut fixed = Experience::lookout(ride, pose.point, pose.heading).prepare()?;
    pixels.draw(&fixed.sample(60.0)?, Camera::Landscape, 480, 270, &mut rgb)?;
    Ok(())
}
```

Samplers accept absolute seconds from the initial elapsed time through
10¹². Each result owns its data and survives later seeks. Use `state_at`
for a resumable Ride. To pin an interactive journey with prior reactions,
record a transfer to Lookout at the desired time. The explicit lookout
constructor starts a fresh route at the supplied point.

Both draw methods replace a caller-owned buffer with tightly packed RGB8,
top row first. Dimensions must be positive, at most 8192 per axis and at
most 16,777,216 pixels. Invalid requests leave the buffer unchanged.
The checked pixel API reserves Carriage for trains. The legacy frame
wrappers retain the exploration camera shortcuts.

The observer uses meters along the route (x) and across it (z). Heading
runs from +x toward +z in degrees. Eye height and ground elevation are
separate. Shore scenes have empty station, stop and pole lists. Match
`Object::Verge(id, pose)` for a plant's identity, reed classification and
wind displacement. Existing Rust struct literals need the new landscape
and optional starting throttle fields. Older serialized rides default to
the corridor and constant throttle.

## Recording and WebAssembly

Use [the example](examples/journeys.rs) to generate schema 1 JSON for world
generation 4. Supply up to 4096 inputs in nondecreasing absolute seconds.
Equal times preserve array order. Steering takes a turn in degrees and a
throttle delta from −1 to 1. Follow, reverse and transfer are separate
actions. Re-prepare after editing the recording to discard old checkpoints.

Allocate with `windowseat_new` and release with `windowseat_free`. The
original `windowseat_frame` remains available. The v1 entry points share
one exclusive engine handle per viewer.

1. Call `windowseat_preset_v1(handle, seed, region, landscape, mode)` with
   a BigInt seed and numeric catalog IDs. A return value of 1 means success.
2. To use a recording instead, reserve up to 1 MiB with
   `windowseat_buffer_v1(handle, length)`. Copy the raw UTF-8 bytes into
   Wasm memory at the returned nonzero address. Call
   `windowseat_load_v1(handle)` for the start time. A negative result leaves
   the last valid recording active.
3. Call `windowseat_frame_v1(handle, seconds, camera)` with a camera ID or
   −1 for the recorded view. Zero indicates an error. Read 480 × 270 × 3
   bytes before the next engine call. Recreate typed arrays after memory
   growth and discard all pointers after release.

## Scene contents

Fixed roadside, station, junction and bridge candidates are selected by
`World::scenery`; keyed vegetation patches and catenary anchors are also
generated in world coordinates. `Scene::sample` applies terrain support,
computes time-dependent poses and captures the director camera cue. Renderers
may project and shade those inputs, but they must not select or reposition
world objects from the seed. `District` exposes the sampled landmark and water
context used by the illustrated horizon. The scene also carries its seed,
elapsed time and movement mode; rendering an existing scene needs only the
camera selection and output size from the caller.

The pixel art renderer accepts a sampled scene through
`Renderer::frame_scene`. `DiagnosticRenderer` draws the same scene as a simple
top-down map with route, channel, landmarks and object anchors. It does not
create scenery or sample time. Feature keys provide stable identities for
generated features; landmark kinds and object variants remain typed world
inputs. Camera projection, sprite artwork, palette and pixel buffers belong to
the renderer implementation.

When adding another renderer, add a conformance check that samples one ride
once, passes that scene to both renderers, and checks their world-space control
points separately from pixels. The diagnostic renderer test uses a bridge, an
animated attachment and a mid-transition weather sample. Repeat the sample
after chunk eviction and a direct seek. Renderer changes must not change the
sampled scene or persistence format.

## Railway coordinates

Use metres along timetable X. Positive Z is coastward, on the right when
driving toward increasing X. Sample `Railway::main` or `passing_frame`
at each contact's X. The frame supplies the centreline, heading and signed
lateral offsets at that station along the route. Use `District::rail_height`
for bed elevation and `rolling_stock` for vehicle dimensions.

Use `View::project` for perspective scenery and `View::project_rail` for
passenger rail contacts. The driver uses perspective. The illustrated
side foreground follows the main bed and keeps its vertical framing as
the terrain changes. Side sprites retain their authored vertical proportions.
Use `track_at_column` to sample rail geometry across a side image.
Camera reflection belongs in the projection basis, never in the timetable.

Use `District::track_surface` for the main line, passing loop, freight
turnout and station sidings. Steel takes priority where beds overlap.
The same sleeper phase continues through portals. Station fixtures and
boarding thresholds follow the served platform. Freight uses perspective
at the siding grade. The exterior lens lowers at yards to reveal parked
wagons above the player train, with masonry below the cutaway.

Broadside masts, bridge posts and signals use their scene anchors and
`View::side_height` for the illustrated height. Both bridge railings sit
outside the double track. The exterior shot includes inland signals in
front of the player. Onboard windows look out toward the opposite bank.

## C4 camera coherence

Sample placement, time, identity, side and animation in `Scene`. Rendering
receives an immutable snapshot. The camera suite compares the entire scene
from independent samples for every entry in `Camera::ALL`, including objects
outside the crop. New scene fields participate through derived equality.

Choose support and layer in the exhaustive `Object::placement` match.
Ground uses the terrain, water uses sea level, and railway fixtures use the
rail grade. Give railway fixtures a broadside drawing path as well as a cab
projection. Keep coastward objects in depth order behind the player and
draw inland foreground fixtures after the exterior train.

Declare each new camera's projection and visible bank in `View::new`.
Use signed lateral distance from the local main line. Window, Carriage
and Landscape look coastward on trains. The panoramic setback must not
reveal inland masts, wires, signals or guardrails. Driver uses perspective,
Exterior includes both banks, and Director inherits its source shots.
Bridge supports remain under the deck. Check both signs of the offset,
including an object that should be visible, before accepting new references.
The synchronized camera harness checks train masks at 320×180 and 480×270
and verifies visible axle projections against track across seeded services.
It also checks railway signal visibility on both sides of the route in every
region across three seeds.
