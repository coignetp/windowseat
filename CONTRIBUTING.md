# Changing Windowseat

Build with `cargo build --release --locked` and run `cargo test --locked`.
Run `bash tests/release.sh` to exercise installation and the native terminal.
Keep captures under `target/plan-review/`.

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
target/release/windowseat --no-save --generation 3 --seed 1984 --world komorebi --camera window --weather clear --time 09:00 --at 187 --resolution 320x180 --frames 301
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
