# Generation 3 review against e6c1dd7

The release script passed with 98 active tests, temporary installation,
PTY smoke and a 30-minute simulation. All eight 30-minute timeline outputs
matched the baseline byte for byte for seeds 1984 and 1985. Director PNGs
at 197.75, 420, 539.5 and 560 seconds matched for both seeds in all three
non-city worlds at 320×180. City facade, shelter and reflection pixels
changed deliberately. Layout and station schedules retain generation 3.

The release profile also passed all seven normally skipped benchmarks and
listening sample tests. After fixes for rapid pause, stationary movement
sounds, pending cues on transfers and world changes after boarding,
32 director captures matched their pre-fix images across both seeds.
The PTY test checks that key 5 saves Landscape in a bookmark and key 6
saves Director on exit.

The viewer passed the built-page test. Removing the Cyberpunk option
caused the expected failure. An instrumented copy in isolated headless
Chrome retained 3,407,872 bytes of WASM linear memory from the eighth to
the twenty-fourth paused world switch. That measure excludes browser
heap and graphics buffers. The test exercised a seed change and all six views.

## City route

```sh
cargo build --release --locked
mkdir -p target/plan-review
bin=target/release/windowseat
"$bin" --no-save --generation 3 --seed 1984 --world cyberpunk --time 19:25 --weather clear --at 2337.687 --camera landscape --resolution 320x180 --export target/plan-review/canal.png
"$bin" --no-save --generation 3 --seed 1984 --world cyberpunk --time 17:30 --weather rain --at 539.5 --camera window --resolution 480x270 --export target/plan-review/market-window.png
```

Market arrival is 00:09:01 and departure is 00:09:39. The first scenic
canal bridge comes later. The diagnostic map shows the railway running
along the bank with a separate bridge spanning the water. A rail crossing
would require a separate geography change. Near buildings and a passing
train hide much of the channel at 2329.855 seconds.

The water pins use 25 evenly spaced landscape samples across each landmark.
A temporary solid mask on exposed water measured pixels remaining after
occlusion. The most exposed interior sample for Cyberpunk showed 3,639
pixels at 2337.687 seconds versus 980 at the center. For seed 1985 it
showed 5,902 at 1619.709 seconds versus 2,492 at center. These are sampled
maxima. Komorebi and Nordlys use nearby bridge openings and Alpine uses a lake.

At 560 seconds in rainy Komorebi with a 06:00 start, a trial roof drip
changed one of 26 window frames at 320×180 and two at 480×270.
Landscape gave the same counts and driver gave nine and thirteen.
The trial was too hard to see consistently to justify retaining it.

## Local measurements

Three release runs per world used the market command above with
`--camera driver --benchmark 90` in place of the window camera and export.
Values are medians of the three runs, baseline → current.

| World | Generation p95 ms | Encoding p95 ms | Peak RSS MiB |
| --- | --- | --- | --- |
| Cyberpunk | 5.10 → 5.01 | 0.48 → 0.45 | 10.3 → 10.2 |
| Komorebi | 5.02 → 4.71 | 0.48 → 0.42 | 10.1 → 10.1 |

The offline mixer delivered one release and one latch at each tested
update rate, with onset detected within one update. The 60-second
clear and drizzle renders stayed below clipping. Crossed cues enter a
FIFO and play at the next available callback block. Long stalls can delay
them. No device latency can be inferred from these results.

## Remaining review

An unmodified viewer in headless Chrome completed two paused world cycles,
rapid resume and pause, a seed change and all six camera selections.
Over 20 animation intervals per view the p95 was 16.7–16.8 ms. This short
localhost check does not measure sustained performance on a physical display.

Real Ghostty delivery, human motion and listening
review and physical device measurements against the 100 ms goal remain
open. The local review sampled frames across the six-view clips. It did
not exhaustively classify every flagged pair. Use the replay commands in
`target/plan-review/metrics.json` for individual frames.

## Four-world silhouette pass

The release build produced 32 matched captures with `scripts/world_review.py`.
A second export matched every PNG byte for byte. Local sets are in
`target/world-art-before` and `target/world-art-after`. The locked Rust
suite passed 100 tests with seven ignored.

| Comparison | Observation | Remaining check |
| --- | --- | --- |
| Alpine 1985 landscape | Two snowy summits frame a darker saddle. | Watch snow edges during fast travel. |
| Nordlys 1985 landscape | The low right headland leaves a sliver of distant shore. | Check separation in fog. |
| Cyberpunk 1984 landscape | Lower roofs open sky above the elevated train. | Check narrow crowns in motion. |
| Komorebi 1984 window | The lit eave reads best at 480×270. | The window crops the shelter at 320×180. Seed 1985 misses it entirely at 560 s. |

The daylight driver samples around 539.5 s show the full Komorebi roof.
Half-second samples are available in `target/world-art-motion`. Real-time
playback in Ghostty and the browser remains unverified.

## Regional houses

The architecture pass took about six minutes of elapsed workspace time,
including checks. The 180 minutes in the planning document was an overestimate.
The starting binary included the previous silhouette work. The eight
30-minute timelines matched that binary byte for byte.

Run `cargo build --release --locked` and `python3 -B tests/review_houses.py`.
Open `target/plan-review/houses/sheet.png` for near and far sprites with
day and night lighting. Rows follow world order below. The same directory
contains the two-seed landscape views at 320×180 and 480×270.

| World | Seed 1984 seconds | Seed 1985 seconds | Generation p95 ms before → after |
| --- | ---: | ---: | ---: |
| Komorebi | 64 | 83 | 4.02 → 3.88 |
| Alpine | 416 | 1760 | 3.92 → 3.91 |
| Nordlys | 94 | 1397 | 3.81 → 3.85 |
| Cyberpunk | 54 | 54 | 4.73 → 4.70 |

Times are medians of three alternating 90-frame benchmarks per binary at
the seed 1984 pins with clear weather, 09:00 start, landscape and default
native benchmark resolution. Small differences overlap run-to-run variation.

The release script passed 101 tests with eight ignored, temporary installation,
PTY smoke and simulation. The WASM build and Node viewer test passed. Forcing
both Komorebi variants to use the same shape failed the new mask test at
half scale. Restoring variant selection passed it again.

Walking checks sampled seed 1984 at 500 m intervals from 500 to 14500 m,
with origin time 450 s and capture time 456 s. Cyberpunk storefronts are
visible at 5500 m in landscape. The rural shore path often hides all but
roofs behind terrain, including in side views. Improving sight lines needs
a separate terrain or path review. No lots or collision bounds changed.

An isolated headless Chrome run used the built viewer with a temporary
seek hook and frame counter. All eight landscape clips drew 600–601 frames
in ten seconds each. Midpoint screenshots were sampled. This does not
establish frame pacing on a physical display or in Ghostty.

## Quiet ride review · 2026-12-17

Baseline 83503ad, generation 3, Komorebi, seed 1984, Window, clear,
09:00, muted. These observations come from native exports and contact
sheets. A viewer's first distraction during uninterrupted playback is
still an open question.

At 410.741 s the near pole made a dark vertical cut through the bay in
Window, Carriage and Landscape. The same pole stays at the same track
position. Its edges now let the scenery show through in the two glazed
views. An opposing train enters near 412 s. At 539.5–579 s the sill
cropped the station sign and platform. The lower Window eye now shows
the posts down to the paving. Check the lettering at 480×270 as it is
small at 320×180. The first arrival and departure still appear at 541
and 579 s in the one-second timeline.

Local artifacts under `target/plan-review/` include `before1984.mp4`
and `after1984.mp4` (405.741–415.741 s) and the corresponding 1985
clips (410.791–420.791 s), 480×270 at 30 fps. The first pair compares
the baseline with both pole and framing changes. Use `glass1984.mp4`
to isolate the pole change. Map and Window PNGs cover both sizes.

### Window scouting

The sequence reviewer samples 12 daylight frames per interval. These
are candidate viewing windows, with thin poles and some intervening
trees. The samples cannot exclude an obstruction between frames.

| World | Seed 1984 seconds | Seed 1985 seconds |
| --- | --- | --- |
| Komorebi | 406–411 | 414.718–419.718 |
| Alpine | 780.510–785.510 | 188.930–193.930 |
| Nordlys | 930.160–935.160 | 247.126–252.126 |
| Cyberpunk | 2335.187–2340.187 | 1617.209–1622.209 |

The canal is visible under the elevated railway. Moving cars and supports
account for large local differences in the city sheets. At 560 s the
platform sign and shelter remain in place across clear, drizzle and rain
samples starting at 14:15, 14:30, 14:45 and 15:00. Both sizes were
exported. City windows and signs now fade through their dusk thresholds.

### Scheduling and playback

Clear 09:00 Director simulations for the eight world and seed combinations
matched the baseline after excluding camera events and shot summaries.
The shortest completed shot was 46 s at one-second sampling. Alpine
1985 previously opened with 18 s in Window. It now opens in Landscape
for 116 s. Alpine 1984 holds Landscape from 675 to 807 s across the lake.
The default Komorebi 196 s fixture shows a steady shot. The first switch
is logged at 116 s and the next at 208 s. The reviewer now locates the
first switch from each Director timeline and keeps 196 s as a control.

On macOS arm64, both native builds rendered the first 590 s at 30
samples/s with `--resolution 320x180 --benchmark 17700`. Generation
median/p95 was 3.41/4.00 ms before and 2.91/3.36 ms after, one run each
with other checks running. The benchmark writes to /dev/null. These
numbers measure rendering cost and do not establish Ghostty pacing.

Isolated headless Chrome, Komorebi Window, default browser clock and
weather, 480×270. Both shared seeds drew 3,600 intervals in 60 s each.
Median/p95/maximum time between canvas writes was 16.7/17.5/17.8 ms
for both. A fresh page picked 2793412331. A separate click check with
that seed entered the expanded canvas fallback. Native fullscreen and
physical presentation remain open.

### Verification and remaining review

Rust and release checks passed with 106 active tests, eight ignored,
temporary installation, PTY smoke and simulation. The WASM build and
Node 22 viewer checks passed. Replay checks cover all six camera choices
at 410.741 s after advancing, restoring and revisiting. The final review covered 152 sequences and eight
route sheets. All 1,144 distinct frames in flagged pairs reproduced
byte for byte across the two replay passes. The offline
listening test produced 48 kHz mono clear and drizzle WAVs from 535 to
595 s. A regression checks the wheel phase boundary and station cue
onsets. The browser stays silent.

Still open are normal-speed viewing in Ghostty and on physical browser
displays, the eight-hour release matrix, two-leg subjective reviews,
viewer feedback, and hardware listening on headphones and speakers.
Device buffer size, underruns and measured output latency remain unknown.
In particular, inspect the tree runs around 192 s and the approaching
train near 412 s in Komorebi before changing shared placement.

## Second quiet ride pass · 2026-12-17

Baseline 52118a6. Komorebi 1984 at 192 s showed repeated round crowns.
Narrow cedars now appear among them using stable tree keys. No lots,
anchors or collision bounds changed. At 560 s, downsampling previously
removed strokes from Hinode Harbor. The sign now fills each letter cell
and preserves the 3×5 glyphs at 320×180 across all nine sampling offsets.
Station names remain small. Check readability at normal viewing distance.

Rain and snow now have independent trajectories through sleet. The
previous storm started with a 28% tint over the full frame. The first
frame now has zero lightning tint and the glow peaks at 8% after 0.45 s.
See `target/plan-review/iteration/` for matched 480×270, 30 fps clips.
The prefixes `base-` and `weather-` identify the two builds. Each file
has 300 frames. Woods spans 187–197 s, stop 536–546 s, storm 0–10 s
and Alpine sleet 835–845 s. The remaining clips use Komorebi.

Director traces covered 24 half-hour simulations across all four worlds,
seeds 1984, 1985 and 2793412331, automatic weather at the default clock
and clear weather from 09:00. Sampled camera switches and route events
matched the baseline. The shortest completed shot was 45.498 s in
Nordlys on the third seed. Default Komorebi 1984 changes to Window
for woods at 207.907 s, Exterior for the bridge at 382.878 s and Driver
at 491.105 s, exactly 49 seconds before arrival.

The sequence reviewer produced 160 sequences and eight route sheets.
All 1,215 distinct frames in flagged pairs reproduced byte for byte.
The release checks passed offline using cached dependencies after an
index timeout. Rust reported 112 passed and eight ignored. WASM and
Node 22 viewer checks passed.

| Local delivery sample | Intervals | Median ms | p95 ms | Max ms | Journey s at max |
| --- | ---: | ---: | ---: | ---: | ---: |
| PTY 640×360 output, Komorebi 1984 Window from 187 s | 300 | 33.31 | 37.77 | 43.71 | 193.934 |
| Headless Chrome, Komorebi 1984 Window | 600 | 16.7 | 17.5 | 20.0 | 8.033 |
| Headless Chrome, Alpine 1985 Director | 600 | 16.6 | 17.6 | 19.1 | 6.591 |

The native sample used an 80×24 pseudo-terminal with 640×384 pixels.
Chrome used the built 480×270 canvas. These brief software measurements
leave the physical display, sustained playback and audio checks open.
See [ride pacing](CONTRIBUTING.md#ride-pacing) for reproduction steps.

## Living landscape

Generation 3 retains its route, station schedule, persisted state and base
feature keys. Additional decorative reeds and a shuttle at Komorebi bridges
change the visible scene. Ferry facing follows longitudinal velocity. The
wake and hull reflection are restricted to exposed water before foreground
sprites draw. Paving tapers near settlement edges. The water picks up
different colors along Alpine slopes, Nordlys shores and Cyberpunk canals.
All 32 matched reference PNGs changed relative to the pre-work capture.

### What was checked

- 115 active Rust tests passed. The eight ignored release checks passed
  separately, as did the extended terrain sweep. Installation, PTY smoke,
  a simulated 1,800-second Director ride, the WASM build and the Node
  built-viewer test passed. Chrome rendered the offline inspector headlessly and exercised frame stepping,
  pass selection and shuttle tracking.
- Five Python tests covered the two reference seeds in all four regions,
  cache parity, direct seek, 30 and 60 Hz shared ticks, both freeze modes,
  steering replay and intentional failures. Displaced anchor, flash and
  missing PNG were each localized to tick 1. The 100-seed sweep verified
  400 routes with 12 samples per route and cache eviction.
- The first visibility sweep found five routes with fewer than 288 exposed
  water pixels across all 13 one-second samples. Lowering the decorative
  bank gradually around Komorebi and Alpine bridges and lakes removed those
  five sustained obstructions. The final 31-second sweep measured 400 routes
  and found an opening in every route. The longest obstruction was 13 samples
  in Cyberpunk seed 31. Komorebi seed 6 dropped from 13 samples to two, with
  the opposing train passing through that brief obstruction. The regression
  checks both sides of the crossing.
- The existing sequence reviewer produced 160 sequences and 295 route
  event frames. Its tile threshold flagged 1,043 of 1,760 pairs. Those
  pairs include large time steps, passing objects and cuts. They remain
  advisory and have not all been visually classified.
- Captured both Komorebi openings in Window and Landscape at 30 Hz
  for 2,968 frames. The first course hid most of the hull behind the bank.
  Moving the shuttle farther across the channel exposed it at 410.741 s.
  A regression fixture checks visible pixels with and without a foreground
  roof. In the 1985 Landscape sequence the passing train obscures the boat
  and it reappears to the left of the bridge. The four largest mean RGB changes
  in their respective clips all show the passing train. The peak values
  range from 3.29 to 4.32 per channel on a 255-point scale.

### Local timing

On the development Mac (Darwin arm64, release build), a 60-frame 320×180
Komorebi Window motion capture took 0.651 s including PNGs and HTML after
the build. Median sampling was 203 µs, p95 was 217 µs. Median drawing was
3.186 ms, p95 was 3.259 ms and the slowest draw was 3.559 ms. The chunk
cache peaked at nine. A cold replay matched exactly.

These measurements exclude terminal flush, browser presentation and display
refresh. Full unattended native and browser pacing sessions, long-run memory
measurements and a second person's comfort review through two legs of every
route remain outstanding. Headless Chrome could not attach to a display link.

## PLAN verification · 2026-12-18

`cargo test --locked` passed with 115 tests and eight ignored. The release
script passed with `CARGO_NET_OFFLINE=true`, including temporary installation,
PTY smoke and a 1,800-second generation 3 Director simulation. A plain release
script attempt could not refresh crates.io because network access was
unavailable; offline mode used the existing cache. All eight normally ignored
release tests also passed separately, including the timing benchmarks and
offline audio sample generation. The Python sequence review
completed 160 sequences and eight route timelines (both reference seeds in
all four worlds), writing replay commands, contact sheets and metrics to
  `target/plan-review/metrics.json`. Pixel-delta flags remain review cues
  rather than diagnoses.

`./scripts/build-wasm.sh` and `node tests/viewer.mjs` passed with Node v22.22.0.
That test covers the shared seed, all six camera options and fullscreen
interaction. A fresh 100-seed-per-world sweep verified 400 routes and 12
samples per route. Its longest low-water interval is Cyberpunk seed 31 from
2375.952 to 2388.952 s; the sweep reports this as an obstruction candidate,
and the visual cause has not yet been classified.

The sequence report's 1,043 flagged pairs contain 1,226 distinct frames.
Every distinct flagged frame replayed byte-for-byte. I inspected the eight
five-second Window water sheets, plus Komorebi's dusk, storm, rain, sleet,
station and Director sheets and Cyberpunk's rainy canal and Market Station
sheets. This is a focused visual sample, not a classification of all 160
contact sheets.

The eight reference-seed route timelines record each cut and its cause. All
station approach cuts occur 49 s before arrival and preserve the Driver shot
through dwell. The shortest completed shot is 45.565 s in Alpine seed 1985.
The Komorebi 1984 first cut begins at 115.354 s; 196 s is a steady-shot
control, so PLAN.md now points the dissolve review at the actual cut. Clear
and rainy Cyberpunk exports at blend start, midpoint and end show a smooth
average pixel-brightness transition. Rust continuity tests also confirm that
seek and playback render the same dissolve composition.

### Sweep obstruction replay · 2026-12-18

`scripts/world_review.py replay-sweep` now opens a ranked water interval in
Window and Landscape, preserving the original seed, clock and sample rate.
Each report includes the water omission mask, changed-pixel counts in a 3×3
screen grid, nearby water landmarks and projected water or bridge anchors.
The smoke suite pins Cyberpunk seed 31's 13 low-visibility Window samples.

The ranking's water threshold was measured in Window; it is now explicit in
the sweep output. The paired Landscape capture has six below-threshold samples
in the same interval. The 16-frame sheets show an opposing train crossing for
about five seconds, followed by a dense city foreground with only narrow water
patches. The sweep identifies a low-water interval, but does not establish a
route defect. Keep the case for normal-speed review before changing the city
composition. Captures are under
`target/plan-review/cyberpunk-31-replay-v4/` in this workspace.

The offline listening test generated 60 s clear and drizzle PCM files and
converted them to 48 kHz mono WAVs under `target/plan-review/`. The synthesis
test asserts samples stay below clipping. No human listening or hardware
latency measurement was performed. Physical display pacing, a full
normal-speed ride review, and hardware listening remain open.

## Journey API and shore verification · 2026-12-18

Compared the release binary from b130b5c against the new renderer at
320×180, generation 3, 09:00 and clear weather. All 56 PNGs were identical.
The matrix used seeds 1984 and 1985 in all four regions with Window at
410.741 s, Landscape at 187 s, Director at 115.354 s and Driver at 539 s
on the train, walking and sailing at 14 s in Landscape and driving at
38 s in Driver. The local comparison lives under `target/engine-baseline/`.

The first shore boundary test exposed a verge plant entering the scene
141 m ahead when the bicycle crossed x = 768 m. Increasing the shore
candidate range from 11 to 15 columns on each side kept anchors within
150 m stable across that boundary. The corridor retains its original range.

The release script passed the Rust suite (123 passed, eight ignored),
temporary installation, terminal smoke checks and train simulation.
The Wasm build, Node viewer checks and six Python review tests passed.
The 100-seed sweep verified 400 corridor routes. The sequence review wrote
its report to `target/engine-baseline/sequences/metrics.json`. Completion
does not classify every flagged pair. Native exports, shared commands and
the Rust example produced identical cycling and lookout PNGs at 5 s.

Both 1,800-second headless shore simulations peaked at nine cached chunks
on seed 1984. The cyclist covered 10.8 km. The lookout stayed fixed.
Separate 120-frame release benchmarks at 480×270 with Zlib and output to
/dev/null measured p50 and p95 generation times of 8.50 and 9.04 ms for
cycling and 7.81 and 8.20 ms for lookout. These are local CPU measurements.
Physical display pacing, normal-speed visual review and hardware listening
remain open.

## Komorebi far-bank foliage · 2026-12-29

Compared with cd016f8, generation 3, 09:00, clear. The Window sheets
show the shuttle crossing the open bay near 410.741 s on 1984 and
entering beside the bridge near 415.791 s on 1985. In both, tiny yellow
crowns competed with the boat. At 410.741 s the scene trace places several
of these trees more than 1,000 m deep. Fade the palette toward a cool
green as the crown shrinks. Keep the existing shape, trunk and near colors.

The passing train covers the shuttle around 413.9 s on 1984. By 415.9 s
the boat is visible again on the left. On Cyberpunk 31 the train crosses
near 2380 s and the dense skyline remains after it clears. Retain the city
as a control for this change. The two 24-second, 30 Hz captures centered
on 2382.452 s show no reason to change city foliage. Whether the canal
needs a longer reveal remains open for normal-speed playback.

- The new sprite test failed before the edit with a far green-channel
  range of 73–185. It now checks muted far contrast and retained near
  contrast at 320×180 and 480×270. Rust passed 124 tests with eight
  ignored. All six Python world review smoke tests passed.
- Compared Window and Landscape at both sizes on each seed's entry,
  center, widest and exit pins plus 187 s. All 40 Komorebi images changed,
  including the quiet stretch. All 12 Cyberpunk controls at 2376,
  2382.452 and 2388 s matched pixel for pixel.
- Replayed the 60-frame motion case around 410.741 s. All scene records
  and diagnostic maps matched. Local evidence is under
  `target/plan-review/gfx/`. Use the [queue](NEXT.md) to repeat the captures.
  Review used sampled frames and contact sheets. Live playback and the
  full station sequence remain open.

## Cross-stream verification

December 29, 2026 · generation 3 · Apple Silicon macOS · compared with
1231dc3. The common baseline is a reproducible route, a repeatable scene
and a measurable final image on the same inputs. Physical playback remains
a separate release decision.

### Coverage

The [sweep](CONTRIBUTING.md#isolated-world-review) verified seeds 0–99
in each region. It checked 12 corridor locations per route, the first
water landmark at one-second intervals from −15 to +15 s and both Shore
observers at 14 s. All 800 Shore samples replayed identical tracks and RGB
after eviction and a backward seek. All 400 routes had at least one Window
sample with 288 changed water pixels and 28 strong pixels at 320×180.
Strong means at least one channel changed by 16 or more on omission.
These thresholds are scouting aids. They cannot establish sustained visibility.

| Region | Routes meeting both thresholds | Longest run below 288 pixels |
| --- | ---: | ---: |
| Alpine | 100/100 | 1 sample |
| Cyberpunk | 100/100 | 11 samples |
| Komorebi | 100/100 | 1 sample |
| Nordlys | 100/100 | 3 samples |

### Decisions

- **Komorebi** — Project the local channel direction once for both hull
  and reflection. Narrow the wake toward its tail and soften distant
  reflected highlights. Window 1984 from 408 s and 1985 from 413 s ran
  for ten seconds each at 30 Hz warm and 60 Hz cold. All 600 shared ticks
  matched on scene, subject bounds, map and RGB. On 1984 the shuttle
  contributes pixels for 321 ticks at 60 Hz before the passing train
  interrupts it. At 36 m the five gaps last 36, 2, 44, 2 and 37 ticks.
  Keep this occlusion.
  On 1985 it contributes throughout the 600 ticks.
- **Cyberpunk** — The elevated line used to cover Market Station lettering.
  Insert it in depth order using its existing parallax. Both reference
  signs read clearly in Window during dwell. Raising the Window camera from
  34 m to 36 m opens a visible canal gap after the train on seed 31 while
  retaining the station sign. The new water regression passes at 320×180 and
  480×270. Retain Driver as a control and inspect the 30 Hz crossing clip at
  1× before deciding whether the opening needs more room.
- **Alpine** — On seed 24 at 1830.996 s, the lake blended into the dark
  bank. None of the 31 samples had a strong water pixel. Reflect cool snow
  tones on clear nights, fading with cloud cover. The center now has
  152 strong pixels out of 1,635 changed. Keep the daytime lake as control.
- **Nordlys** — Retain the harbor and headland. The largest tile change in
  the sequence run occurred in Driver on 1985 at 247.226–247.326 s.
  A nearby catenary pole moves across the tile. The ridge remains continuous.

### Verification and limits

128 active Rust tests passed, plus all eight ignored tests in release mode
and seven Python review tests. The sequence runner exported 160 sequences
and 295 event frames across eight route timelines. Inspection used selected
contact sheets and per-tick measurements. The report overlay was checked
with a Node canvas stub. Local evidence lives in `target/plan-review/parity/`
under `verified`, `sequences` and the per-seed cadence directories.
Use [NEXT.md](NEXT.md) for reproduction. The host playback retry and its
remaining limits follow.

### Host playback follow-up · 2026-12-29

The final 36 m camera output has a 24 s, 30 fps Cyberpunk crossing clip at
`target/plan-review/hosts/crossing-final-36.mp4`. It combines Window and
Landscape from seed 31, starting at 2370.452 s. The clip is built from
deterministic exports, not a screen recording. Sampled frames at 1 s steps
show the opposing train clearing and a several-second canal opening behind
the buildings. The dedicated regression checks strong water contrast at
2385.852 s at both 320×180 and 480×270. The 100-seed sweep has at least one
sample above both water thresholds on every route; its longest below-threshold
runs are 1, 11, 1 and 3 one-second samples for Alpine, Cyberpunk, Komorebi
and Nordlys. A human 1× review of the clip remains open.

Chrome kept focus throughout both Cyberpunk runs. The p95 intervals between
canvas writes were 9.2 ms in Window and 8.8 ms in Landscape. Wasm linear
memory held at 3.8 MiB. Exclude Komorebi because 909 callbacks occurred
while the page was hidden or unfocused. This count cannot establish how
many frames the display dropped.

The Ghostty host run averaged 30.0 fps in each 320×180 ride. `SCENE.md`
sets a p95 flush-gap target of 36.7 ms at 30 Hz. Only Cyberpunk Window met it.

| Ride | p95 flush gap |
| --- | ---: |
| Cyberpunk Window | 34.40 ms |
| Cyberpunk Landscape | 40.15 ms |
| Komorebi Window | 40.59 ms |
| Alpine Window | 40.49 ms |
| Nordlys Driver | 40.76 ms |

Physical pacing remains open for the four rides above target, despite their
30 fps averages.

The clear and drizzle listening samples were played in Ghostty for 12 s each
at the same volume. Neither log reported an audio underrun. The host did not
report an output device name, and this session could not assess the samples
by hearing them. Hardware listening remains open. The WAVs are
`target/plan-review/hosts/clear-listening.wav` and
`target/plan-review/hosts/drizzle-listening.wav`.

## Terrain CPU profile and native throughput

A two-second macOS sample of the seed 1984 walk benchmark attributed 689
leaf samples to the two elevation routines and 497 to projection rendering.
Flat banks can skip the hill modulation fields. Native frames distribute
terrain columns over up to four threads, including the caller. Wasm keeps
one partition.

Local Apple Silicon release measurements against 36b6536, median of three
alternating runs per binary with `MODE --world WORLD --seed 1984 --benchmark 100`.
Generation times are milliseconds per frame. Throughput includes 960×540
scaling and Zlib Kitty encoding to /dev/null. Live terminal playback and
browser speed remain unmeasured.

| Mode and world | Generation before → after | Generation p95 before → after | Frames/s before → after |
|---|---:|---:|---:|
| Train Komorebi | 4.32 → 1.69 | 4.53 → 1.78 | 176 → 327 |
| Walk Alpine | 11.09 → 3.66 | 11.24 → 3.78 | 75 → 167 |
| Drive Nordlys | 10.51 → 2.84 | 10.89 → 2.97 | 83 → 227 |
| Sail Cyberpunk | 4.61 → 1.88 | 4.81 → 1.96 | 177 → 346 |
| Cycle Komorebi | 9.38 → 3.11 | 9.62 → 3.25 | 88 → 200 |
| Lookout Alpine | 9.23 → 3.24 | 9.51 → 3.40 | 89 → 190 |

Uncapped CPU utilization rose from about 100% to 168–225% across cores.
All 24 native PNG comparisons matched exactly, crossing the six modes above
with Komorebi, Alpine, Nordlys and Cyberpunk in that order, seed 1984,
starting at zero seconds and advancing 13 seconds per case.

## Train rendering and terminal compression

A three-second macOS sample of the train window at seed 1984 counted 774
leaf samples in miniz compression and block flushing. Native builds now
reuse Rayon workers for terrain and independent byte-aligned DEFLATE blocks.
The terminal receives a single zlib stream per frame. Set
`RAYON_NUM_THREADS=4` to limit the shared pool on CPU-constrained machines.

Local Apple Silicon release comparison against 4af7d94. Each cell reports
the median of three alternating runs with
`train --seed 1984 --camera CAMERA --world WORLD --benchmark 120`.
The figures include 960×540 scaling and Kitty encoding to /dev/null.
The first window case overlapped the tail of the smoke tests.
Director covers only the opening four seconds.

| Scene | Generation ms before → after | Encoding ms before → after | Frames/s before → after |
|---|---:|---:|---:|
| Komorebi window | 1.69 → 1.60 | 1.36 → 0.63 | 327 → 445 |
| Komorebi carriage | 1.91 → 1.67 | 0.70 → 0.29 | 382 → 509 |
| Komorebi exterior | 2.27 → 2.12 | 1.26 → 0.59 | 283 → 367 |
| Komorebi landscape | 1.81 → 1.53 | 1.50 → 0.52 | 301 → 488 |
| Komorebi driver | 1.88 → 1.46 | 1.67 → 0.65 | 281 → 472 |
| Komorebi director | 1.70 → 1.39 | 1.41 → 0.55 | 321 → 520 |
| Alpine window | 1.85 → 1.55 | 1.69 → 0.54 | 282 → 475 |
| Nordlys window | 1.90 → 1.52 | 1.57 → 0.53 | 288 → 487 |
| Cyberpunk window | 2.15 → 1.81 | 1.32 → 0.49 | 288 → 434 |

Uncapped CPU utilization rose from 152–199% to 334–417%. Average packet
sizes changed by −1.3% to +2.1%. Terminal display speed remains unmeasured.
Native exports matched byte for byte for all six cameras across four worlds
at seed 1984, advancing by 13 seconds per case. The compression test decodes
the stream and compares its full contents after worker and size changes.

## Five-priority implementation pass · 2026-12-30

This pass adds one concrete improvement in each priority area.

- **Performance:** native live playback defaults to two Rayon workers. Set
  `RAYON_NUM_THREADS` to choose another positive limit. Benchmarks remain
  uncapped. Four alternating 240-frame Komorebi train-window runs at 960×540
  measured median p50 generation/encoding times of 2.43/1.12 ms with two
  workers and 1.72/0.68 ms with four. Reported CPU averaged 135% and 217%,
  respectively. The two-worker path retains over 8× the 30 fps target in
  benchmark throughput. These measurements write Kitty packets to `/dev/null`
  and do not measure terminal display cost.
- **Scene rendering:** carriage-view scenery now has deterministic, bounded
  one-pixel suspension movement while the train is moving. Movement fades to
  zero at a stop and stays within the window aperture. Tests cover pixel
  offsets and preservation of the frame around the aperture.
- **Graphics:** train-window reflections use each region's palette and fade
  out in daylight or heavy fog. Pixel tests verify daylight is unchanged,
  nighttime reflections appear and regional colors differ.
- **World generation:** ground-cover density now varies across both route and
  cross-track coordinates to form seeded patches. Its candidate IDs and
  positions remain stable across overlapping queries and chunk boundaries.
- **Train experience:** the carriage view uses the suspension pose, with the
  frame and cabin kept still. The existing pause, station and camera layout
  checks remain in the suite.

Verification passed with `cargo test --locked` (113 library, 17 binary and 8
experience tests), `cargo test --release --locked -- --include-ignored`,
`bash tests/release.sh`, `bash scripts/build-wasm.sh`, `node tests/viewer.mjs`
and `python3 tests/world_review_smoke.py`. The release script exercised the
PTY, save/resume and 30-minute simulated journey. The benchmark reports CPU
workload and throughput rather than measured on-screen cadence. The live
visual decisions listed in [NEXT.md](NEXT.md) remain open for review.

## P0–P2 station and train completion · 2026-12-30

Generation 4 implements the station and train priorities in [STATIONS.md](STATIONS.md)
and [JOURNEY.md](JOURNEY.md#p2--train-movement-and-journey). A shared deterministic
layout supplies station size, platform footprint and height, ramps, access,
fixtures, clearances and track positions to world placement, scene sampling,
projection, diagnostics and collision checks. Existing station anchors remain
fixed. Constrained sites record a smaller-layout fallback. Town and major
stations gain served tracks and circulation space; regional ticket offices,
concourse, stair, canopy, clock and timetable artwork is rendered from the
shared layout. Passenger doors and paths use the same car and platform geometry.

The full station exporter is `python3 tests/review_sequences.py --stations
matrix --output target/plan-review/stations-g4-matrix`. On the working tree it
completed 240 visits with zero failures: four regions, seeds 1984 and 1985,
five cameras, two sizes, and clear day, clear night and rainy night. Each visit
checks exact timetable samples from approach through platform exit, stopped
position and speed, monotonic travel and static sign projection. Window cases
also check 31 points over three seconds at 10 Hz for visible lettering. The
report and PNG captures are retained under the command's output directory.

Automated P1 coverage exercises all four station sizes in every region, checks
natural size distributions across 100 seeds per region, and validates fallback,
fixtures, access, platform support, doors and deterministic actor poses. P2
adds the acceleration and braking curve with schedule-preserving inversion,
distance-based bounded suspension, shared track and turnout alignment, and
short and long tunnel transitions. Tunnel tests cover cameras, day and night,
storms, seek direction, portal transitions and sheltered rain. Boarding tests
cover short and long dwell, pause, seek, reboarding, cue counts and shared-time
poses at 30 and 60 Hz. The completed release suite passed with
`cargo test --locked --release -- --include-ignored` (155 passed, none ignored).
The offline release script also passed: default Rust tests, temporary install,
PTY smoke and a 30-minute Director simulation. `tests/world_review_smoke.py`
passed all seven tests; the generation 4 WASM build and `node
tests/viewer.mjs` passed. Formatting, Python compilation and `git diff --check`
passed.

**Open release review:** the matrix is automated evidence, not a substitute for
normal-speed reading and motion review on the reference display. The proposed
three-second lettering interval passes at sampled points; human readability,
continuous playback, physical display pacing, audio hardware and the broader
P3–P6 route matrix remain open. No P0–P2 implementation test failed.

## P3–P5 roadmap pass · 2026-12-30

The P3–P6 roadmap now has item IDs, separate automated and human acceptance,
and explicit evidence for each route, material, performance and diversity
task. Added `scripts/profile.py` for three-repeat cold/warm profiles of open
track, a dense station, rain, a mountain approach and a Director transition.
The world review exporter now records nanosecond stage timings as well as the
existing microsecond fields so short cache-load stages do not round to zero.

`python3 scripts/world_review.py sweep --count 100 --output
target/plan-review/journey-sweep` verified 400 natural routes (100 seeds in
each of four regions). The highest sampled water blockage was 9 one-second
samples on Cyberpunk seed 31; the replay is under
`target/plan-review/journey-cyberpunk-31/`. The matching Window and Landscape
frames retain water in the landscape view and show the Window blockage moving
with the train before the view recovers. I retained it as a control rather
than changing the camera or moving a foreground subject without evidence.

The full P5 reference-display matrix is not complete from headless captures:
terminal/browser presentation, actual high-refresh cadence, 960×540 stage
timings, host memory over a 60-minute run, and the target power mode need a
physical-host measurement. P6 freight yards and connected port infrastructure
also remain implementation work; the current passing-track, boat and buoy
fixtures do not satisfy those acceptance items. These are explicitly left
open in [JOURNEY.md](JOURNEY.md), not marked complete based on adjacent
features.

On the current macOS arm64 host, the three-repeat 320×180/480×270 headless
run reported warm/cold full-draw medians of 0.82/1.00 ms for open track,
0.91/1.09 ms for a dense stop, 1.08/1.24 ms for rain, 1.12/1.11 ms for the
Alpine route sample and 0.82/1.02 ms for a Director blend. Cold world-load
medians ranged from 0.23 to 0.39 ms. The Alpine sample had a worst per-run
draw p95 of 11.03 ms. A second three-repeat run reproduced roughly 11 ms warm
worst frames and observed a 14.23 ms cold frame, while p95 stayed at
1.20–2.11 ms. This needs stage attribution before an optimization decision.
These are local baselines, not acceptance against the 960×540 target or live
output path; raw data is under `target/plan-review/performance-run4/` and
`target/plan-review/alpine-profile-repeat/`.

## C3 synchronized camera review

Run `cargo test --locked --test cameras`. The normal Rust suite includes this
test. CI uploads the available sheets and masks on failure. Look in
`target/plan-review/c3/` for sheets with Landscape, Window and Carriage
above Driver, Exterior and Director. Each row of `tests/cameras.jsonl`
records a case and camera, inclusive train bounds with visible pixel count
([480,270,0,0,0] for no mask), then mean RGB values for an 8 by 5 grid.

The eight sheets cover Komorebi 6 before, during and after a bridge pass,
Alpine 24 at the freight siding, Cyberpunk 1985 during a Director dissolve
and rainy Market dwell, and Nordlys 1984 at the portal and inside the tunnel.
Compare each switched view with an independent seek. Check Director against
the current shot or both source frames during a blend. At the meeting, check
projected broadside axle heights against the passing loop within one pixel.
The harness also sweeps seeded Komorebi bridge services and checks every
visible passing-train axle against its selected rail in Window, Carriage,
Driver, Exterior and Landscape. For the approach, meeting, tail and freight
cases, removed-train bounds must remain within two pixels of the 480×270
bounds scaled to 320×180. Signal visibility on both signed sides is checked
for all regions across three seeds. Both size masks are saved beside the
sheets.

The train masks isolate differences after removing the opposing or freight
train. Bounds must match exactly, visible area within 1%, and block means
within two channel levels. Small local changes can escape the block check.
Inspect the sheets and masks before accepting an intentional art change.
Copy the generated `cameras.jsonl` to `tests/cameras.jsonl` only after review,
then rerun the test. These stills do not cover motion between samples.

## T1 passing train

Komorebi seed 6, clear, 09:00, 419.6–429.6 s. The Window and Exterior
motion captures at 480×270 and 320×180 matched byte for byte at all
1,200 shared 30/60 Hz timestamps. At 60 Hz the train bounds intersect
the canvas on frames 132–470 inclusive. Inspect frames 131/132 and
470/471 for the entry and exit. Each frame JSON reports the internal
pixel interval in `scene.passing_bounds`, excluding the right endpoint.

The unculled reference sweep covers 921 integer center positions, both
sizes and the Carriage overlay. At −191 the right coupler reaches column
13. The sweep pins −205/−204 and 681/682 as empty/partial transitions.
The reversal test compares the same station visit at noon and midnight.
Only 30 lamp pixels change on reversal. At rest the local service faces
right. The bridge service faces left regardless of observer speed.
The water controls at 420.6 and 428.6 s passed.

Sampled frames show the oncoming train entering from the right, crossing
behind the local train and clearing the left edge. The window trim hides
the last few columns. Local replay: `target/plan-review/t1-pass.mp4`
(Window above Exterior). Human normal-speed review remains open.

## T2 regional trains

Run `cargo run --release --locked --example train_review` for the
320×180 Carriage and Exterior pairs in `target/plan-review/t2`. The
480×270 overlays mark horizontal bounds in red, six door centers in
yellow and twelve wheel contacts in cyan. All four finishes fit the T1
bounds with the original axle and door positions.

Compared the four pairs at noon, rainy 22:00 and the Nordlys 1984 exit
at 1081.197 s. The exit is a controlled substitution of the district
region on Nordlys geometry. Komorebi and Cyberpunk had no tunnel in
the first 48 reference legs. The closest daytime profiles are Komorebi
and Nordlys. The latter has a raised roof and insulated window rims
that remain visible at 320 pixels. The Cyberpunk wedge and Alpine roof
vents distinguish the other pair even without labels. Human 1× playback
review remains open.

`cargo test --release --locked` covers the 48 generated combinations per
region and named stops, including umlauts at 320 pixels. It samples both
sides of every phase boundary and the boundary itself at 30 and 60 Hz
for a short halt and a long major stop. The HUD timetable, panel and
exterior share the departure instant and served doors. The tests also
cover reboarding, repeated and backward samples, stable occupancy and
the 312-pixel opening at rows 80, 100 and 130 across 32 samples per region.

`python3 tests/review_sequences.py --stations matrix --output target/plan-review/t2-matrix`
completed 240 visits with zero failures.

## T3 oncoming train

Run `cargo run --release --locked --example encounter_review` to recreate
the 30 Hz frames and JSONL trace under `target/plan-review/t3`. Each trace row
includes the service, route, shared intervals, occupied sections, axle
positions, projected nose and visible pixel range against a no-train render.

Komorebi 6 meets service `16024268856280574901` at 424.599758 s. The
123 m consist fits inside 772 m of separated track. The passenger clears
the west turnout at 408.057 s before opposing entry at 436.189 s. The
opposing tail clears the east at 413.010 s before passenger entry at
441.142 s. The final west reservation releases at 455.368 s.

| Frame | Observation |
| --- | --- |
| 56 | First changed Driver pixels at columns 239–240 |
| 854–855 | Cab nose gives way to Window with the same service |
| 900 | Broadside extent [45, 437), separate Carriage capture |
| 915 | Exterior shows the local train in front |
| 986–987 | Last tail pixels at columns zero and one, then a clean frame |

All 1,020 frames were compared. No gaps occurred between first and last
visibility. The C1 replay checks projected axle contact against the loop
at each visible column. The opposing train spans 391–392 pixels and moves
left by 5–6 pixels per frame through the Window to Exterior cut. The
60 Hz turnout test covers 2,401 samples across both tapers. The fixed observer test covers all four cameras. Additional
tests cover a truncated loop with only 36 m of clearance on one side,
reversed dispatch order, passenger conflicts, the empty Shore route,
chunk crossings, eviction and seek. The 320×180 controls show the bay
partly screened by the pass, readable Market Station signage, a narrow
canal behind the elevated line and visible lake water. Human review of
the continuous switch at 1× remains open.

## T4 freight siding

Run `cargo run --release --locked --example freight_review` to regenerate
`target/plan-review/t4/`. The pilot considers four locations on one
in three seeded approaches. For each eligible stop, `sites.jsonl` gives
the selected reservation and rejected keys with reasons. Komorebi 1,
stop 1 has a buffer at 13089.16 m. Candidate 1379283498736245838
was rejected for a crossing on the same approach.

| Region | Yards across seeds 0–99, stops 1–6 | Consecutive equal lengths |
| --- | ---: | ---: |
| Komorebi | 76 | 2 |
| Alpine | 135 | 2 |
| Nordlys | 47 | 1 |
| Cyberpunk | 210 | 2 |

The sweep rechecks the track at metre intervals, cold-loads each turnout,
tests reservations against placed objects and passenger times, and checks
arrival positions. The closest gap was 12618.03 m in Cyberpunk 1, stops
5–6 (`left` and `right`). Alpine 24, stop 1 (`busy`) had 717 scene
objects within 240 m along and 90 m across the route at release.
The paired Driver, Carriage and Exterior frames include a parked rake,
a separate check for visible rolling stock, and an unreserved control.
Carriage stop frames match the controls pixel for pixel at 320×180.

Use `cargo test --locked freight` for conflicting slots, failed placement,
30/60 FPS playback, direct seeks, saves and shared command replay.
The fixed Carriage lens at Alpine 24 follows all five phases in
`motion.jsonl` and frames 0–749. The 54 m rake moves 42 m in 14 s,
peaks at 6 m/s and stops 5 m short of the buffer. Only the loading
section remains occupied. Sampled frames were reviewed. Human playback
at normal speed remains open.

```sh
ffmpeg -framerate 30 -i target/plan-review/t4/%d.png -pix_fmt yuv420p target/plan-review/t4.mp4
```
