# Windowseat roadmap · A long, quiet ride

Start the train, settle into a window seat and let the landscape unfold.
A stand of cedars slips past. Beyond it, fishing boats sit almost still
on the bay. The train slows beside a small platform, waits a while and
rolls on into the rain.

**The release test is a relaxing half hour without touching the controls.**
The ride should reward someone watching closely and feel comfortable
at the edge of their attention. Keep it endless, silent by default and
free of prompts. Every milestone should improve the view or the sound
from aboard the train.

**Next milestone · [A living landscape](WORLD.md)** starts with a headless
replay harness and takes the Komorebi bay from first glimpse to last.

**Follow-on roadmap · [Make the ride hold up in motion](NEXT.md)** turns the
remaining route, pacing and replay findings into release gates.

## First delivery · One complete ride to the first stop

Use generation 3, Komorebi, seed 1984, Window, clear weather and a
09:00 start. Watch from launch through the first departure after arrival.
Listen to nothing on this pass. Write down the first moment you want to
look away and what drew your attention. Replay that moment in Carriage
and Landscape to distinguish a window framing issue from a problem
with the landscape itself.

```sh
cargo build --release --locked
mkdir -p target/plan-review
bin=target/release/windowseat
"$bin" --no-save --generation 3 --seed 1984 --world komorebi --time 09:00 --weather clear --camera window
```

For a quick comparison, capture the same water opening through the
window and on the diagnostic map. Repeat at 480x270 for browser scale.

```sh
"$bin" --no-save --generation 3 --seed 1984 --world komorebi --time 09:00 --weather clear --camera window --at 410.741 --resolution 320x180 --export target/plan-review/window.png
"$bin" --no-save --generation 3 --seed 1984 --world komorebi --time 09:00 --weather clear --camera window --at 410.741 --resolution 320x180 --diagnostic --export target/plan-review/map.png
```

Deliver a timestamped baseline, one focused fix for the most distracting
repeatable issue, a regression check and matching before/after clips.
Replay the whole leg after the fix. If a clip looks better but the ride
feels busier, keep the quieter version. Use the same process for the
remaining milestones, in order.

## 1. Make the window seat comfortable

Start with one uninterrupted leg in Komorebi, from one platform to the
next. Use Window view at normal speed with the HUD hidden and sound off.
Get this ride right before changing Director or adding scenery elsewhere.

- [ ] Record seed 1984 in Ghostty and the browser. Log the timestamps
  where a passing object fills the window, a distant edge shimmers,
  motion stutters or a landmark disappears before it can be recognized.
  Keep a second recording with seed 1985 to check the fixes.
- [ ] Steady the horizon and window frame. Watch near posts, roofs
  and distant slopes together through acceleration, cruising and braking.
  Fix visible jumps while preserving the different speeds of each layer.
- [ ] Break up runs of close trees and poles that produce a flashing
  rhythm. Leave enough uninterrupted space to follow a distant subject.
  Check the same stretch in Carriage view.
- [ ] Review the first minute from a fresh launch on both platforms.
  Keep controls discoverable without leaving instructions over the view.

### Diagnose the motion before changing the art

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

**Ready when** the whole leg plays smoothly at normal speed, the bay
stays visible long enough to follow its shoreline, and the train comes
to rest without the scenery creeping past the window.

## 2. Give every route a rhythm

Compose one memorable stretch per world. Let enclosed sections build
toward an opening, hold the view, then leave a quiet stretch before
the next point of interest.

| World | Approach | View to linger on | Arrival |
| --- | --- | --- | --- |
| Komorebi | Cedar slopes and rice fields | A bright bay beyond tiled roofs | A timber shelter by the fishing village |
| Alpine | A dark stand of firs | A glacial lake below the viaduct | A pitched roof at the meadow edge |
| Nordlys | Low pines along the shore | A long fjord beneath the headland | Warm windows at the harbor |
| Cyberpunk | Workshops and apartment blocks | A canal reflecting the skyline | The covered platform at Market Station |

- [x] Map the views against journey time. Tune gaps in the foreground,
  contrast at the horizon and the spacing of landmarks. Keep some
  stretches almost empty so the eye can rest.
- [ ] Give stations a gradual approach and departure. During the stop,
  let small movements such as rain on paving carry the scene. Keep the
  sign readable and the platform still.
- [ ] Watch two consecutive legs per world on both seeds. Mark repeated
  arrangements and blocked views. Vary placement where the scenery
  starts to feel like a short loop.

### Scenes to inspect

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

**Ready when** each world has a recorded stretch where the main subject
can be followed from the window for at least five consecutive seconds.
Use this as a first design target. Allow thin poles to pass through the
view. Track longer obstructions and review the surrounding minute for
repetitive gaps. Confirm that edits leave station times and object
positions unchanged, or isolate any placement change for replay review.

## 3. Let light and weather change slowly

- [ ] Watch a clear afternoon turn to dusk, then repeat in poor weather.
  Smooth visible steps in sky color, distant haze and lit windows.
- [ ] Verify the existing lamp pools against their fixtures. Keep sheltered paving
  matte and break up reflections on exposed wet ground.
- [ ] Review rain, snow and city lights in motion at native pixel sizes.
  Reduce high-contrast flicker and check that distant silhouettes remain
  legible through weather transitions.

### Isolate weather from motion

1. **Light only.** Hold elapsed time at 560 seconds in Komorebi. Vary
   the starting clock through dusk with clear weather. Compare the sky,
   the darkest roof and the gap between the lamps. Then replay a natural
   dusk transition to catch sudden jumps between adjacent frames.
2. **Wet surfaces.** Repeat with drizzle and rain. Check the same patch
   beneath a lamp, beneath the shelter and beyond the platform. Inspect
   `src/projection.rs` for surface shading and `src/atmosphere.rs` for
   glass and falling rain. Keep the station sign readable through both.
3. **Weather in motion.** Use the existing dusk sequence starting at
   96 seconds and the drizzle and sleet sequences at 840 seconds.
   Inspect snow against dark trees in Alpine and neon reflections in
   Cyberpunk. Check both the start and end of precipitation.

**Ready when** lamp highlights remain fixed to the paving as the camera
moves, no isolated frame flashes during a transition, and a viewer can
still follow the shoreline in poor weather. Check at 320×180 and 480×270.
Leave small effects out if they only register during frame stepping.

## 4. Make Director easy to leave running

- [ ] Compare Director with the same uninterrupted Window ride. Review
  gaps shorter than 45 seconds, where the scheduler limits filler shots. Record each switch
  that interrupts a view, reverses motion abruptly or hides an arrival.
- [ ] Give a shoreline or crossing time to pass before changing angles.
  Hold a stable composition through the station stop. Skip a change
  when the current shot already frames the scene well.
- [ ] Check dissolves at dusk and in rain for brightness pulses and
  double images. Keep manual views fixed until the viewer changes them.

### Review the schedule in journey time

- [x] Trace `src/director.rs` for two legs per seed. Record each actual
  camera change, shot length, triggering landmark and time until arrival.
  Flag short shots caused by overlapping landmarks. The 45-second
  threshold in `filler` does not guarantee a minimum for every shot.
- [x] Inspect the 49-second Driver lead into stations. If a new view
  would last only a few seconds before that approach, try holding the
  previous one. Preserve the cab view through dwell and compare the
  first post-departure shot with the unmodified schedule.
- [x] Sample the first Director cut from each route trace at blend start,
  midpoint and end. For Komorebi seed 1984 the current cut starts at
  115.354 seconds; 196 seconds is a steady-shot control. Check that the
  two views sample the same train position and weather. Seek into the
  middle, pause and resume. Repeat with a wet window and a bright skyline.

**Ready when** the trace explains every switch, the featured views from
milestone 2 survive the edit, and no camera change interrupts a stop.
Check that seeking reproduces the same composition and that selecting
a manual view during a blend immediately returns control to the viewer.

## 5. Make optional sound comfortable for a full ride

- [ ] Listen at low volume with headphones and speakers. Follow the
  wheel rhythm through braking, dwell and departure. Listen for clicks,
  conspicuous loops and abrupt changes in volume.
- [ ] Let rain and distant station sounds emerge as the train slows.
  Keep occasional cues soft enough that they never demand attention.
- [ ] Repeat the ride muted. Every arrival and change of pace should
  still be clear from the movement outside.

### Native listening session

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

## How to judge the result

Watch at normal speed before inspecting individual frames. For each
world, run 30 minutes unattended in Window and Director across Ghostty
and the browser. Rotate seeds 1984 and 1985, then try a fresh seed to
catch improvements that depend on a particular route.

Record the device, view, seed and timestamps of distractions in
[REVIEW.md](REVIEW.md). Include sustained frame pacing and the
[open hardware and listening checks](REVIEW.md#remaining-review).
Ask viewers which scene stayed with them and when they felt the urge
to change the camera. Revisit recurring distractions first.

Use the [contribution checks](CONTRIBUTING.md) to protect replay,
station timing, saves and browser controls. Keep generation changes
separate from visual tuning. Store captures under `target/plan-review/`.

### Verification and release

- [ ] For each visual change run `python3 tests/review_sequences.py --output target/plan-review`
  against a fresh release build. Inspect the contact sheets and replay
  flagged pairs using the commands in `metrics.json`. Explain changes
  such as a passing train before treating a large pixel difference as a bug.
- [x] Run `cargo test --locked` and `bash tests/release.sh`. Compare
  generation 3 timelines for both seeds in all four worlds. Confirm the
  five manual views and Director still work after resume and direct seek.
- [x] Run `./scripts/build-wasm.sh` and `node tests/viewer.mjs` with
  Node 22. Check a fresh page, a shared seed and fullscreen playback.
  The viewer exposes seed, world and camera. Use native exports for
  exact clock and weather comparisons.
- [ ] Complete the unattended runs below on physical displays. Log
  frame intervals at the median and 95th percentile, the longest stall
  and any visible hitch. Compare the same device before and after.
  Investigate repeated stalls even if the average frame rate is steady.

| 30 minutes per world in each row | Komorebi | Alpine | Nordlys | Cyberpunk |
| --- | --- | --- | --- | --- |
| Ghostty · Window · muted | 1984 | 1985 | 1984 | 1985 |
| Browser · Window · muted | 1984 | 1985 | 1984 | 1985 |
| Ghostty · Director · ambience on | 1985 | 1984 | 1985 | 1984 |
| Browser · Director · muted | 1985 | 1984 | 1985 | 1984 |

The full matrix takes eight hours of playback. Reserve it for release.
For a focused change, run the affected scene and one untouched control.
For the fresh-seed check, log the seed before watching so any surprise
can be replayed. Record skipped checks explicitly. Keep unresolved
repeated distractions open with a timestamp and reproduction steps.

Walking, driving, sailing, sharing and new worlds are outside this
roadmap. Existing controls remain available.
