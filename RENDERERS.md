# Renderer boundary

`Scene::sample` is the input boundary for presentation. Generation, route
simulation, collision responses, weather conditions and world anchored
animation have already been resolved when it returns. A renderer receives the
same `Scene` plus the `Ride` presentation settings and maps its coordinates in
meters: `x` follows the route, `z` crosses it, and `altitude` is height above
the local datum.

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
