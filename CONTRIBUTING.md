# Changing Windowseat

Build with `cargo build --release --locked` and run `cargo test --locked`.
Run `bash tests/release.sh` to exercise installation and the native terminal.
Keep captures under `target/plan-review/`.

## Isolated world review

Run these commands from the repository root. The runner builds the release
example once per invocation and uses a single process for the entire clip.
It writes a fresh directory under `target/plan-review/` and prints its path.

```sh
python3 scripts/world_review.py run bay --stage motion --passes --loop
python3 scripts/world_review.py run bay --stage world --seconds .1
python3 scripts/world_review.py run bay --stage scene --freeze camera
python3 scripts/world_review.py run station --world nordlys --seed 1985 --minutes 1200
python3 scripts/world_review.py run helm --camera landscape --fps 60
python3 scripts/world_review.py run quiet --around 255 --world komorebi --seed 27
python3 tests/world_review_smoke.py
python3 scripts/world_review.py sweep --count 100
```

Open `index.html` directly in a browser. The report embeds the frames.
Step, scrub or click a spike. Select a feature to inspect its projected
position on the 480×270 internal canvas, depth in meters and world velocity
in meters per second. The map and artwork share one scene. World cases
show candidate sites and banks. Scene cases show position and depth.
Motion cases rank adjacent pairs by mean absolute RGB change in
`motion.json`. Large changes can come from foreground trains or cuts.

Motion reports also save `subjects.json`. Select a ferry or station and
enable Anchors to see its amber bounds. For each projected subject the
runner redraws the same scene without that object. The count includes
wake, reflection and blending. Zero pixels with null bounds means no
visible contribution. Missing keys mean the active camera had no projected
anchor. Bounds are inclusive output pixels, while the anchor uses the
480×270 canvas. A strong pixel changes by at least 16 in any RGB channel.
This measures the effect of removing a subject, not perceived legibility.

Use `--layers terrain,water` to narrow the draw list, `--freeze animation`
to advance the camera at fixed world time, or `--cold` to rebuild chunks
and bypass the sky cache on every tick. Hidden ground retains depth.
`--passes` records unscaled 480×270 buffers in draw order, including both
sides of a Director dissolve. Numbered entries in the map menu show the
intermediate buffers. It also renders once more per selected layer and highlights every
output pixel affected by omitting it. Masks can overlap. They include
blending and occlusion effects. Use short clips to bound report size.

Cases live in [world_cases.json](tests/world_cases.json). The runner resolves
journey events before capture. `--minutes` sets the starting clock in minutes
after midnight. `--around` centers the clip at an absolute journey second.
The recorded inputs are triples of tick, steering change and throttle change.

```sh
python3 scripts/world_review.py run bay --output target/plan-review/a
# Make a change, then rebuild and replay the recorded ticks.
python3 scripts/world_review.py replay target/plan-review/a/manifest.json --output target/plan-review/b
python3 scripts/world_review.py compare target/plan-review/a target/plan-review/b
```

The comparison updates the second report with a wipe and pixel difference
view. A mismatch returns a failure status and saves the earliest divergent
tick in `failure.json`. Pass that file to `replay` to run the original
inputs on the current checkout. Retain the old capture for comparison.
Replay does not restore source code or intentionally corrupted artifacts.
Cache mode may differ. Other manifest fields must agree.
Motion reports include basic labels for camera changes, weather changes and
watercraft crossing the view; unclassified peaks remain linked to their
frame pair for review.

The sweep runs seeds starting at zero across all regions. Its water opening
threshold uses the Window camera at 320×180 and counts changed pixels when
the water layer is omitted. Inspect
`ranking.json` for busy and sparse samples, repeated kinds, occupied
foreground bins and projection rounding error. The first lake or bridge
within 32 legs gets 31 one-second samples. Fewer than 288 changed pixels
counts as obstructed for ranking. That is a proxy for visibility, including
occlusion by passing trains. A null
opening means there was no suitable landmark. Use the reported seed,
world and time with `run quiet --around` to inspect any result.

Each opening's `water_footprints` follows the same order as `water_pixels`,
starting 15 seconds before `at`. The two Shore entries check candidates,
anchor replay and exact RGB replay after eviction at 14 s. Their
`changes_from_start` arrays compare the first frame with the next 1/60 s
and 1/30 s samples. Review large changes alongside the corresponding
`cycle` or `lookout` case with matching inputs. The sweep uses no steering.

For a ranked water obstruction, replay its exact interval in Window and
Landscape from one report bundle:

```sh
python3 scripts/world_review.py replay-sweep target/plan-review/sweep/ranking.json \
  --world cyberpunk --seed 31 --output target/plan-review/cyberpunk-31
```

Each camera report includes the water visibility mask, a 3×3 screen-region
pixel count, train position, nearby bridge or lake landmarks, and projected
waterborne anchors. The JSON sidecar records the sweep interval and one
second of context on either side. Use the map and layer masks to decide
whether the cause is a train, bridge, bank or camera framing; the pixel
threshold still does not make that judgment automatically.
`summary.json` in a clip separates chunk loading, sampling and drawing in
microseconds. The five-second iteration target applies to 60 warm 320×180
frames including report generation with masks off. See [ride pacing](#ride-pacing)
for end-to-end measurements.

## Registering a world or camera

Add a variant, CLI spelling and unused consecutive browser ID in
`src/presets.rs`. Variant names supply the menu labels. Append new regions
because existing geography and weather keys use the Rust discriminant.
Preserve existing serde names and test fixtures. Browser order comes from
the explicit IDs. The native helper in `examples/catalog.rs` validates the
IDs and emits JSON. Python 3 embeds options in the HTML template and the
sequence reviewer reads the same helper. Leave the template markers intact.

Run `./scripts/build-wasm.sh` and `node tests/viewer.mjs` with Node 22.
The latter checks the generated menus against both the catalog and fixed
legacy IDs, runs the page script with a test DOM and instantiates the actual
WASM. Serve the two files as described in the README for a browser check.

For a world, define station names in transport, sections in geography,
districts and lots in world, weather eligibility and regional palette and
sprite choices. Run the two-seed save and frame tests. For a camera, add
projection, framing and controls, then compare the same sampled scene in
manual and director views during a dissolve. Keep generation changes
separate from refactors. Check exact generation for shared commands and
migration, zero and future generation rejection for save files.

## Placement and effects

For a new scene feature, follow the [C4 camera rules](RENDERERS.md#c4-camera-coherence).
Run `cargo test --locked --test cameras` and inspect the
[synchronized sheets](REVIEW.md#c3-synchronized-camera-review). Add a case
in `tests/cameras.rs` if the existing moments do not exercise the feature.
Include a visibility assertion or a render with the feature removed so that
updating the reference cannot silently accept a missing object. The camera
test also checks passing-train axle contact across seeded bridge services and
compares removed-train bounds at 320×180 and 480×270. Its sheets and masks are
written to `target/plan-review/c3/`.

Use a stable object key, test spacing at a chunk edge, then sample terrain
support and animation in Scene. Inspect the same instant with
`--diagnostic --export target/plan-review/map.png` and two cameras.
See [the renderer contract](RENDERERS.md). Keep material shading inside
the relevant surface pass. The city reflection bands use the exposed
channel before depth-tested sprites, so the platform stays dry.

For the shelter drip trial, use the existing shelter anchor and the roof
edge in sprite coordinates. Derive phase from the shelter key and journey
seconds. Check rain at the start of the fall so easing rain lets that drop
finish. Clamp the fall at platform height. Compare a clear frame, a paused
frame and a direct seek. Perturb the roof attachment in a test and verify
it fails. Compare matched rain captures at 320×180 and 480×270 before
keeping the effect. The first visibility trial was dropped, as recorded
in [the review](REVIEW.md).

Run `python3 tests/review_sequences.py --output target/plan-review`.
Each sequence has a contact sheet and frame commands in metrics.json.
For a new water shot, scout the generated landmark interval in daylight
with both seeds. Save the entry, center, most exposed frame and exit in
`tests/water_pins.json`. These are generation 3 review fixtures. The
reviewer adjusts the initial clock for travel time.

## Native sound

Use sampled controls for continuous sounds. For one-shot cues, extend
`transport::station_cues` and the bounded station queue. Test the interval
from the previous time exclusive to the new time inclusive. Reset the
cursor for discontinuities. Keep allocation and device access outside
the callback. Compare offline blocks at 15, 30 and 60 updates per second.

To produce 48 kHz mono listening files without opening a device, run

```sh
cargo test --locked --release --bin windowseat listening_samples -- --ignored
for weather in clear drizzle; do
  ffmpeg -y -f s16le -ar 48000 -ac 1 -i "target/plan-review/$weather.pcm" "target/plan-review/$weather.wav"
done
```

For hardware review start at 539.5 seconds with seed 1984, Komorebi,
14:30 and `--ambience`. Compare clear and drizzle at equal volume.
Record the output device, buffer frames, measured latency and underruns.

## Ride pacing

For a short native sample, run the following in a graphics-capable terminal.

```sh
target/release/windowseat --no-save --generation 4 --seed 1984 --world komorebi --camera window --weather clear --time 09:00 --at 187 --resolution 320x180 --frames 301
```

The report includes the median, 95th percentile and maximum interval
between completed terminal flushes, with journey time at the end of the
longest interval. The first draw and paused time are excluded. Use
54,001 frames for about half an hour at 30 fps. The benchmark writes
to a sink and omits these intervals.

For the built browser page, append
`?seed=1984&region=0&camera=0&pacing=600` and check the browser console
for **Windowseat canvas intervals**. The optional pacing value counts
intervals between completed canvas writes, up to 500,000. At 60 fps use
108,000 for about half an hour. Stay in the foreground and check elapsed
time because refresh rates vary. The measurement stops after one report
and shared links omit the option. Neither platform measures the instant
a physical display presents the frame.

For Director, add `--camera director --simulate 1800 --timeline` to a
native review command in place of the manual camera and frame count.
The leading timestamp is the first simulation sample after a switch.
Use the fractional time beside the cue reason to seek to the cut. Add
0.6 s for the midpoint and 1.2 s for the end of a dissolve.

## Add a travel profile on an existing path

Use Cycle as the example. Begin in `tests/experiences.rs` with a route
assertion, a stop before an obstacle and the same manual course sampled
at 30 and 60 Hz. Keep Walk as a control. If adding a new profile, the
missing Mode variant should be the first failing build.

1. Append a stable ID to Mode in `src/presets.rs`. Choose an existing Route,
   top speed, eye and landscape heights, half-extents for contact and
   default camera. Declare a throttle ramp if needed. Cycle follows Path
   at 6 m/s with a two-second full braking interval.
2. Check the existing surface and motion rules in `src/geography.rs`,
   `src/navigation.rs`, `src/simulation.rs` and `src/collision.rs`.
   Shared path profiles consume these rules directly. Only add behavior
   for a new physical requirement. Keep input history in absolute seconds
   in `src/experience.rs`. Preserve the initial throttle when resuming a ramp.
3. Register native help, selection and keys in `src/cli.rs` and
   `src/main.rs`. Choose an ambience in `src/audio.rs`. Check the
   shared command in `src/persistence.rs`. The catalog example lists all
   modes automatically. Add a default view in `web/index.html` and test
   the stable ID and replay in `tests/viewer.mjs`.
4. Add a case to `tests/world_cases.json`. Run the following checks and
   inspect path alignment during a turn. In the example, the rider slows
   at second four and resumes following at second six.

```sh
cargo test --locked --test experiences
cargo run --release --locked --example journeys
python3 scripts/world_review.py run cycle --stage motion --fps 60
python3 scripts/world_review.py run walk --stage motion --fps 60
```

## Add a wind-driven feature on the shore

Start with the lookout test in `tests/experiences.rs`. Assert that a
specific plant keeps its root while its tip moves. A constant bend should
fail the motion assertion. Sampling twice at the same instant should
produce identical pixels.

1. Place candidates in `World::scenery` in `src/world.rs`. Give each
   absolute cell and member a stable key. Extend generation beyond the
   visible bounds to cover neighboring objects that compete for space.
2. Resolve support and spacing in `src/scene.rs`. Use the anchor,
   key, conditions and seconds from AnimationContext in `src/animation.rs`.
   The existing plant function returns reed classification and bend.
   Keep the root stationary. Inspect it before and after chunk eviction.
3. Consume the pose in `src/projection.rs` and the matching sprite.
   For a new object variant, assign a map color in `src/diagnostic.rs`
   and a unique track ID in `examples/world_review.rs`. Keep the old boat
   track as an independent control.
4. Run both cases below. Check the map and vegetation pass. The lookout
   should show fixed ground as the cyclist passes the same shore.

```sh
python3 scripts/world_review.py run lookout --stage motion --seconds .5 --passes
python3 scripts/world_review.py run cycle --stage scene --around 128 --seconds .5 --cold
```
