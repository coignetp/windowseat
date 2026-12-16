# Windowseat roadmap

Windowseat is a silent-by-default, infinite travel experience for Ghostty. Start it alongside an album and let the world pass by. A seed identifies a route you can return to or share. All scenery and animation run locally. Music playback stays independent. Optional railway, weather and environmental sounds have their own volume control.

## Destination

A traveler should recognize the same bay, station and passing traffic from every camera. A contributor should be able to give that journey a new look, add an animation or introduce a weather type without changing the route. **The seed chooses variation and candidate locations. The engine guarantees continuity for every seed.**

| Change | Where the work belongs | What must stay stable |
| --- | --- | --- |
| Add a visual animation | One animation definition, its artwork and tests | World placement, simulation, cameras and the phase of other animations |
| Change a world's visual identity | Materials and artwork owned by that world | Other worlds, placement, collisions and schedules |
| Add weather | One weather definition, optional local effects and tests | Generation, camera logic, audio engine, CLI parser and save format |
| Change the seed | Deterministic choices within geographic and motion constraints | Connected routes, valid placement, continuous terrain and smooth motion |

A **world** defines geography, settlement patterns and its fixed Nostalgia visual identity. There is no separate style choice.

## Starting point

The original six delivery milestones are implemented through persistent exploration. The [README](README.md) covers the three worlds, four travel modes, camera controls, presets, exports and benchmarks.

- `world.rs` and `geography.rs` generate and sample the route. The cache holds nine 768 m chunks. Generation and drawing share deterministic helpers in `random.rs`.
- `scene.rs` samples a shared scene once per frame. `projection.rs` projects its terrain and objects for side and forward views. The director renders both views of a dissolve from that scene.
- The timetable has its own offset. Boarding preserves world time. `animation.rs` samples ferry motion, walking cycles, cloud drift and station attachments from journey time.
- `atmosphere.rs` currently combines weather selection, lighting, particles and final color grading. Ground and sprite colors also live in the renderer. Preset names appear in Rust enums and CLI help.

## World layers and skins

The seed drives geography and object candidates in world coordinates. Scene sampling
resolves those candidates against the terrain and adds animation poses from journey
time. Both cameras project the same scene. Near and distant scenery share that
terrain, so changing camera direction does not change which objects belong there.

Treat sky, terrain, static scenery, moving actors and glass as layers with separate
responsibilities. Each world selects its fixed Nostalgia materials and artwork
from the scene's surface and object types. Sprite variants should preserve their
ground or water contact point and fit the footprint supported by the scene.

## Progress and next steps

| Milestone | Implemented | Next check |
| --- | --- | --- |
| S1 · Complete | Boundary checks cover the available worlds and eight seeds, with replayable failures, shuffled chunk loads, long simulation, and visual sequences. Animation tests cover seeks, equal-time samples, save and resume, and interrupted camera changes. | Continue expanding fixtures as new terrain or motion is added. |
| S2 · Complete | Seeded candidate layout stays at generation 1. Terrain support guards building and plant footprints. Vegetation spacing is resolved by stable priority and ID within chunks and across adjacent chunk boundaries. Required station anchors have regression checks. | Extend footprint rules when adding new grounded object types. |
| S3 · Complete | Journey-time samples drive ferries, walking, cloud drift and the [station flag example](README.md#adding-a-station-animation). Both cameras share attachment poses. Attachment drawing routes through the animation module. | Add new pose definitions and focused sprite artwork with their tests. |
| M1 · Complete | Only Komorebi, Alpine and Nordlys are available. Nostalgia is fixed in each world's presentation, with no style selector or saved style value. | Keep palette and artwork changes in the renderer. |
| M2 · Complete | Weather IDs, climate eligibility, transitions and environment values are owned by `weather.rs`. Drizzle and sleet exercise light rain and simultaneous rain/snow, with seek-stable wetness, accumulation, visibility and sound. | Add new weather definitions and presentation consumers through the catalog. |
| M3 · Complete | The review harness exports event-by-event 30-minute journeys and focused scenes for all three worlds. Release benchmarks report generation, scene sampling, each camera projection, rendering, director dissolves, encoding and writes. A 120-frame `xterm-ghostty` PTY run records 30 fps throughput and resource use. | Use the repeatable review harness as scenes and effects change. |

S1–S3 provide the continuity, placement and animation foundation. The dependencies below describe what each mid-term milestone needs before completion.

| Horizon | Goal | Depends on |
| --- | --- | --- |
| Short term | S1 · Detect seams and animation resets | — |
| Short term | S2 · Constrain terrain and placement for every seed | S1 |
| Short term | S3 · Share animation timing and placement | S2 |
| Mid term | M1 · Keep visual identity world-owned | S2, alongside S3 if useful |
| Mid term | M2 · Add weather entirely in the weather module | S3 |
| Mid term | M3 · Verify combined journeys and document extensions | M1 and M2 |

## Short term — next three milestones

### S1. Make continuity measurable

Start with a repeatable journey that exposes a discontinuity and reports the exact coordinates needed to reproduce it. This gives every later change a common test.

1. Extend `src/checks/continuity.rs` and the generation checks with a fixed set of seeds covering every world, negative coordinates, both directions of travel, chunk eviction and shuffled load order. Include seed `1984` as a reference and retain every newly discovered failure as a small fixture.
2. Sample both sides of chunk, land-use and landmark boundaries. Check heights, slope changes, track grades, road and path offsets, channel width and alignment of bridge ends. Define tolerances in meters or grade per surface. Distinguish intentional edges such as platforms from accidental seams.
3. Compare object IDs, positions, elevations and animation phases at the same timestamps after direct seeks, save and resume, camera changes and playback at 15, 30 and 60 updates per second.
4. Capture short frame sequences around station approaches, riverbanks, camera dissolves and weather changes. Flag sudden changes in the affected area for review. Keep geometry assertions separate from image comparisons so a palette edit cannot hide a placement error.

**Done when** a failed check prints the world, seed, generation version, position or timestamp, measured jump, expected limit and a replay command. Deliberately introducing a terrain seam and resetting a loop during development should each trigger the relevant test.

### S2. Put landscape rules ahead of random placement

1. Move deterministic random helpers into a renderer-independent module. Give terrain, structures, actors and decorative effects separate stable keys derived from the seed, region, purpose and world coordinates or object ID. Preserve existing key values during extraction.
2. Sample terrain and route curves in absolute world coordinates. Use shared boundary values and slopes, continuous noise and distance-based blends for changes in elevation, vegetation density and land cover. Bound grade and curvature before projecting the scene.
3. Separate candidate placement from validation. Check shoreline clearance, terrain support, route clearance, spacing and access. Evaluate neighboring candidates across chunk edges. Resolve conflicts in stable ID order and assign one owning chunk per object.
4. Define deterministic fallbacks. Move a required structure to the nearest valid site within its allowed corridor, reroute or blend the approach if needed, and omit optional clutter when no valid site exists. Bound the search. Never depend on which chunk loaded first.
5. Keep the existing generation version for layout-preserving refactors. Before changing existing seed layouts, record the differences, version the generator and decide how older bookmarks and share commands will replay.

**Done when** the S1 checks pass for every world, the same route regenerates in any load order, adding a decorative random choice leaves the layout unchanged, and the long simulation stays within the cache limit. A seed that fails goes back into the test set. Fix the rule that allowed the failure.

### S3. Give animations one way to enter the scene

1. Define an animation context with world time, object ID, stable variation key, spatial anchor and environmental inputs. Identify whether each effect follows the world, a moving object, the camera or the glass.
2. Sample phase and pose from time. Use continuous loop endpoints, eased starts and stops, and deterministic event windows. Keep wall time for interactive UI transitions. Specify what continues in still mode and what freezes on pause.
3. Sample world-space animation once in the shared scene. Let each camera project that result. Define draw order, terrain occlusion, visibility fades and attachment points so effects stay attached during camera changes.
4. Migrate the opening ferries, walking cycles and cloud drift first. Add one new example, such as a station flag responding to wind. Keep motion that affects collisions in simulation and let animation read its result.
5. Document a minimal definition and test fixture. Include a loop boundary, an interrupted camera switch and a seek into the middle of the animation.

**Done when** the flag can be added through the animation module alone, remains attached to its station in both views, and matches at equal timestamps across playback rates, seeks and exports. Disabling it leaves all other animation phases unchanged.

## Mid term — following three milestones

### M1. Keep visual identity world-owned

Komorebi, Alpine and Nordlys each carry their fixed Nostalgia palette in renderer-owned world materials. The world choice selects geography and its corresponding artwork together. Do not expose a style flag, saved style identifier or browser control. Material edits stay in rendering and do not alter layout, animation, navigation, collisions or schedules.

### M2. Make weather independently extensible

Depends on the animation context from S3. Keep weather identifiers separate from the fixed visual identity of each world.

1. Separate the climate timeline, weather definitions and presentation effects. A definition owns its ID, climate eligibility, transition duration, intensity curves and optional particle, glass, sound and lighting effects.
2. Publish continuous environmental values for visibility, cloud cover, wind, precipitation, surface wetness, accumulation and light attenuation. Give consumers defaults. The director, audio mixer, animation system and world palettes consume these values through stable interfaces.
3. Blend effects independently. Let rain and snow overlap, keep existing particles on continuous trajectories, and let surfaces dry or thaw gradually. Derive recent history from a bounded deterministic time window so direct seeks agree with playback.
4. Migrate existing presets and automatic selection. Use the weather catalog for CLI help, validation, saved IDs and share commands. Keep explicit overrides reproducible.
5. Prove the extension path with **drizzle** and **sleet**. Drizzle tests reuse of existing effects. Sleet tests simultaneous particle types, accumulation and changing sound levels.

**Done when** each new type is implemented inside weather alone. Test clear → drizzle → rain and rain → sleet → snow in both directions through time. Check the glass, ground, sky and audio envelopes at transition boundaries, including a mid-transition restore.

### M3. Prove the systems work together

1. Add a repeatable review route combining a coastal departure, station flag, viaduct, dusk, changing weather and a transfer. Review matching timestamps in Komorebi, Alpine and Nordlys, each with its fixed Nostalgia look. Include a second seed in another world.
2. Keep a fast representative matrix for routine tests and a larger rotating seed sweep for extended checks. Compare geometry, animation and presentation separately. Record failed seeds and short clips or frame strips.
3. Track median and p95 timings for generation, scene sampling, each projection, dual-camera dissolves, effects, encoding and terminal writes. Benchmark heavy combinations at 960 × 540 and verify sustained 30 fps on a named reference terminal. The full frame budget is about 33.3 ms. Measure memory during long trips.
4. Publish one worked example per extension with the files changed, supported inputs, defaults, replay commands and tests. Review the changes for unnecessary dependencies on unrelated systems.

**Done when** a contributor can follow the examples to add one animation and one weather type independently. The combined journey must survive camera changes, seeking, chunk reloads and resume without visible seams, phase resets or changes to the underlying layout.

**Review results (2026-12-16).** The review script exports 19 Komorebi, 18 Alpine and 20 Nordlys event frames along each 30-minute route, plus a second Alpine route for seed 1985 and eight 12-frame focus sequences per world, including a transfer walk. It records route timelines and replay commands in `target/review-sequences/metrics.json`. The focused station-approach and transfer-walk comparisons stayed below the image-difference flag in all three worlds. Viaduct, weather and camera-dissolve changes remain visual review cues because they include expected movement and transitions.

Release measurements on Darwin arm64 with Rust 1.100.1, at 960 × 540:

- Full scene rendering p95 ranged from 2.61 ms for Nordlys sail to 6.04 ms for Alpine walk. The director dissolve p95 was 5.95 ms; zlib encoding p95 was 1.09 ms.
- A 120-frame PTY run with `TERM=xterm-ghostty` completed in 3.98 s (30.2 fps): generation p95 6.78 ms, encoding p95 1.79 ms, write p95 1.36 ms, 15.6% CPU and 8.7 MiB peak RSS. The harness answers the Kitty graphics handshake and measures packet delivery; it does not measure Ghostty's compositor or display latency.
- A 48-hour simulated trip covered 3,580.6 km, made 247 stops and peaked at nine cached chunks, within the nine-chunk limit.

The named terminal result is therefore a repeatable `xterm-ghostty` PTY measurement. To compare terminal display latency, repeat the frame run in a live Ghostty window with its compositor in the measurement path.

## Proposed next milestone

### M4. Pace discoveries across a journey

Now that the route and camera views share stable scenery, make a long ride feel intentional by spacing recognizable discoveries and giving each world a distinct sequence of landmarks. Keep the three worlds and their embedded Nostalgia identity fixed.

1. Measure landmark, station and camera-shot spacing over representative seeds in Komorebi, Alpine and Nordlys.
2. Tune event placement and director shot lengths against the existing journey timeline, keeping the route continuous and deterministic.
3. Add replayable timeline fixtures and contact sheets that show the full sequence, including station stops and transfers.

**Done when** representative long journeys meet the creative pacing targets below, the same seed reproduces the same event sequence, and review captures show a clear geographic identity in every camera.

## Verification to keep running

Use the [engine checks and benchmarks](README.md#engine-checks-and-benchmarks) for timing methodology and the [terminal checks](README.md#verification) for interactive behavior. These commands exercise the current build.

```sh
cargo test --locked
cargo test --release --locked benchmark_ -- --ignored --nocapture --test-threads=1
cargo build --release --locked
./target/release/windowseat --seed 1984 --camera director --simulate 00:30:00 --timeline
./target/release/windowseat --seed 1984 --simulate 48:00:00
python3 tests/pty_smoke.py target/release/windowseat
python3 tests/review_sequences.py
```

A long simulation checks scheduling and cache bounds. Review moving sequences separately for visual continuity. Record the machine, build and terminal with performance results.

## Creative reference

### First scene — Komorebi Coast

At 17:30 in late summer, a Japanese coastal local follows the edge of a bay. The passenger looks past the window frame toward a low sun. Broken clouds catch peach light. Blue ridges recede into haze beyond the water. A broken path of gold shifts on the waves. Fishing boats pass slowly while dark poles and sagging wires sweep across the glass. Tiled roofs briefly hide the shore. A small station, a stretch of cedar forest and a second bay give the journey a sense of progression.

Use the Nostalgia palette, partly cloudy weather and the framed passenger view at launch. Keep the horizon steady, reflections subtle and controls hidden. The first frame should work as a still landscape. Movement should reward a long look without demanding attention.

### World identities

| World | Local character |
| --- | --- |
| Komorebi | Japanese fishing villages, rice fields, cedar forests and coastal railway |
| Alpine | Viaducts, glacial lakes and mountain villages |
| Nordlys | Fjords, pine forests, fishing ports and auroras |

Keep the journey autonomous and quiet. Aim for a discovery every 3–5 minutes, 8–15 minutes between stations and 15–40 seconds per stop. Give director shots room to breathe, usually 45–120 seconds. Preserve the one-hour day cycle, optional local ambience, nearest-neighbor pixel art and deterministic offline exports.
