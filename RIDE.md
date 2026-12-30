# Ride review and release checklist

Use this shared checklist to accept the [three workstreams](PLAN.md)
together. Record new results against the candidate revision. The
[previous runs](REVIEW.md) establish historical coverage only.

## First ride

Use generation 4, Komorebi, seed 1984, Window, clear weather and a
09:00 start. Watch from launch through the first departure after arrival.
Listen to nothing on this pass. Write down the first moment you want to
look away and what drew your attention. Replay that moment in Carriage
and Landscape to distinguish a window framing issue from a problem
with the landscape itself.

```sh
cargo build --release --locked
mkdir -p target/plan-review
bin=target/release/windowseat
"$bin" --no-save --generation 4 --seed 1984 --world komorebi --time 09:00 --weather clear --camera window
```

For a quick comparison, capture the same water opening through the
window and on the diagnostic map. Repeat at 480x270 for browser scale.

```sh
"$bin" --no-save --generation 4 --seed 1984 --world komorebi --time 09:00 --weather clear --camera window --at 410.741 --resolution 320x180 --export target/plan-review/window.png
"$bin" --no-save --generation 4 --seed 1984 --world komorebi --time 09:00 --weather clear --camera window --at 410.741 --resolution 320x180 --diagnostic --export target/plan-review/map.png
```

Repeat with seed 1985 and its own water pins. Keep the HUD hidden.
Watch the first minute on both hosts for distracting prompts, then follow
the horizon through acceleration and braking. Check that the platform
stops completely while rain, people and traffic continue. Watch the whole
leg again after any change.

## Assign a distraction

| Symptom | First comparison | Where to investigate |
| --- | --- | --- |
| The whole image hesitates | Replay exported frames at even intervals and compare with live playback | Native generation, encoding and writes in `src/terminal.rs`, or browser animation intervals and canvas drawing |
| A sign slides against the platform | Track its base relative to the paving in side and cab views | Terrain rays, sprite projection and rounding in `src/projection.rs` |
| The horizon ticks during smooth travel | Follow one distant ridge across a district boundary | Panorama travel and layer offsets in `src/landscape.rs` |
| Close objects flash across the glass | Compare the map with Window and Carriage at the same instant | Object spacing in `src/world.rs`, then cropping and contrast in `src/views.rs` |

For each failure capture five seconds on either side. Check normal speed
first, then step through frames. Separate intentional pixel steps from
direction reversals or one-frame disappearances. During dwell, compare
fixed anchors such as the sign base and roof corners while allowing rain,
clouds and other trains to move.

Add a focused test at the failing time. Compare a direct seek with
continuous playback and a repeat after leaving and revisiting the area.
Preserve the [renderer boundary](RENDERERS.md). A camera may change how
an object is drawn. Object placement belongs to the shared world.

Use [world generation](PLAN.md#world-generation-roadmap) for placement and support,
[scene rendering](PLAN.md#scene-rendering-roadmap) for motion and delivery, and
[graphics](PLAN.md#graphics-roadmap) for readability and visual rhythm.

## Scenes to inspect

Watch two consecutive legs in each world on both seeds. Start in Window
and repeat in Landscape. Record a subject that stays readable for five
seconds, allowing thin poles to pass, then mark the next quiet interval.
Include a stop and the first departure after it.

Use the [water fixtures](tests/water_pins.json) as scouting points.
Times are elapsed seconds. The widest sample was measured in Landscape.
Locate the best Window view separately and record its start and end.

| World | Seed 1984 interval | Widest 1984 / 1985 | Question for the window seat |
| --- | --- | --- | --- |
| Komorebi | 401.878–425.513 | 410.741 / 415.791 | Can you follow the far shore between bridge supports? |
| Alpine | 676.711–804.270 | 783.010 / 191.430 | Does the far ridge stay distinct from the lake throughout the long opening? |
| Nordlys | 911.028–935.160 | 933.149 / 248.199 | Is there time to see the headland before the trees return? |
| Cyberpunk | 2318.108–2341.602 | 2337.687 / 1619.709 | Does the canal become visible after the passing train clears? |

Inspect entry, center, widest sample and exit. In Cyberpunk, compare
2329.855 with 2337.687. The railway follows the bank. Preserve the
passing train and look for a clear view after it passes. Review Market
Station separately at 539.5, 560 and 579 seconds. This canal scene
falls outside the first half hour and needs its own playback check.

## Weather and Director

Use [G4](PLAN.md#g4-review-weather-and-light) for light and weather.
Compare Director to the uninterrupted Window ride. Review every cut that
hides an opening, reverses movement abruptly or interrupts an arrival.

- Trace the shot length and trigger. Inspect gaps below 45 seconds. The
  filler threshold does not guarantee a minimum for every shot.
- Check the 49-second Driver lead into stations and the hold through dwell.
  Compare the first shot after departure with the previous schedule.
- For Komorebi 1984 inspect 115.354 s, 115.954 s and 116.554 s for the
  start, midpoint and end of the first dissolve. Keep 196 s as a steady
  control. Repeat in rain, seek into the blend, pause and resume. Confirm
  that manual selection returns control immediately.

## Native listening session

Keep the train silent by default. Compare headphones and speakers at low
volume, then repeat muted. Arrival and changes of pace should remain clear.

Use the [offline sample instructions](CONTRIBUTING.md#native-sound)
before testing on hardware. Start the live comparison at 539.5 seconds
in Komorebi with seed 1984, a 14:30 start and `--ambience`. Play clear
and drizzle at identical volume through departure.

| Moment | Listen for | Regression check |
| --- | --- | --- |
| Approach | Wheel pulse slows with travel while rain remains steady | Compare the same interval at 15, 30 and 60 control updates per second |
| Dwell | Wheel layer settles to silence and each station cue sounds once | Cross a cue in one long update and several short ones |
| Departure | Rolling sound returns gradually without a gain jump | Compare small and large audio blocks in `src/audio.rs` |
| Interruption | No click or delayed cue after pause, mute or seek | Seek across the stop and verify pending cues are cleared |

**Ready when** the complete low-volume ride has no recurring intrusive
sound, duplicate cue or audible dropout. Record device, buffer size,
underruns and measured latency against the existing 100 ms goal.
Keep browser playback silent for this milestone. Offline comparisons
cover synthesis, while listening on hardware covers actual delivery.

## Verification and release

Run the [automated checks](NEXT.md#release-checks) first. Use
[ride pacing](CONTRIBUTING.md#ride-pacing) in the foreground on physical
displays. Run each cell unattended for 30 minutes. Ask viewers which scene
they remember and when they wanted to change the camera.

| 30 minutes per world in each row | Komorebi | Alpine | Nordlys | Cyberpunk |
| --- | --- | --- | --- | --- |
| Ghostty · Window · muted | 1984 | 1985 | 1984 | 1985 |
| Browser · Window · muted | 1984 | 1985 | 1984 | 1985 |
| Ghostty · Director · ambience on | 1985 | 1984 | 1985 | 1984 |
| Browser · Director · muted | 1985 | 1984 | 1985 | 1984 |

The train matrix takes eight hours of playback. Reserve it for release.
For a focused change, run the affected scene and one untouched control.
For the fresh-seed check, log the seed before watching so any surprise
can be replayed. Record skipped checks explicitly. Keep unresolved
repeated distractions open with a timestamp and reproduction steps.

Add four half-hour Shore sessions, cycling and lookout in each host,
for ten hours of scheduled playback including the train matrix. Use Driver
for cycling and Landscape for lookout, seed 1984, with automatic weather.
Log additional fresh-seed and focused checks separately.

### Review record

Copy one row per run into [REVIEW.md](REVIEW.md). Include revision,
generation, host version, machine, display refresh, size, starting clock
and weather above the table. Attach [S4 measurements](PLAN.md#s4-measure-delivery)
including warm memory and cache occupancy.

| World, seed, mode, view | Journey interval | Subject or distraction | p50 / p95 / worst gap and time | Replay and decision | Responsible stream |
| --- | --- | --- | --- | --- | --- |
| | | | | | |

Mark the run accepted, blocked or skipped. Attach the relevant manifest
and control to every reported defect. A headless simulation can reproduce
a scene while leaving physical pacing and listening open.
