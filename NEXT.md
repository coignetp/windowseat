# Next steps · Sample one bay from two viewpoints

The [roadmap](PLAN.md) starts with a compatibility test, then extracts the
Rust sampling API. Keep the first change small enough to review without
changing any artwork. The train review below continues alongside this work.

## Implementation status

The Rust sampler, checked renderers, cycling profile, animated lookout,
shore preset and JSON playback are implemented. Start with
[the working example](examples/journeys.rs) and [verification notes](REVIEW.md).
The remaining review includes long-run delivery on physical displays,
human listening and normal-speed composition checks.

## First implementation sequence

### A. Pin the current behavior

- [x] Build the release binary and capture the [existing bay and map](RIDE.md#first-delivery--one-complete-ride-to-the-first-stop).
  Use Komorebi 1984, generation 3, 09:00, clear and 410.741 seconds.
  Keep 187 seconds as a quiet control.
- [ ] Record entry, widest view and exit from [water pins](tests/water_pins.json).
  Compare stable keys, coordinates, weather, actor poses and RGB output.
  Include cold and warm caches. Save the baseline revision with the reports.
- [ ] Expand [world cases](tests/world_cases.json) with walking, driving,
  a blocked route and reboarding. Extend the runner for any missing input
  types before recording cases that require them.
- [ ] Pin legacy still, pause, timetable and clock behavior separately.
  Capture a saved manual course and a shared moment for migration tests.

Use the current tools for the first captures. Choose a new output directory
for subsequent runs. See the [replay guide](CONTRIBUTING.md#isolated-world-review)
for comparison and failure replay.

```sh
cargo test --locked
cargo build --release --locked
python3 scripts/world_review.py run bay --stage motion --passes --output target/plan-review/api-before
python3 scripts/world_review.py run helm --camera landscape --fps 60
python3 tests/world_review_smoke.py
```

**Review evidence.** Include a matching replay and one deliberately altered
test input that produces an understandable failure. Keep the altered input
in the test fixture only.

### B. Draw a single snapshot twice

- [x] Add a library example that translates an existing Ride, samples once
  and draws both the window and diagnostic map.
- [x] Separate the view request from simulation state. Preserve the existing
  frame entry points as adapters. Draw in both orders and retain the first
  snapshot while sampling another time.
- [x] Compare the baseline against the new path for all four regions.
  Resolve discrepancies at the earliest differing stage. Update
  [RENDERERS.md](RENDERERS.md) when the contract actually changes.

**Review evidence.** Show matching pixels per renderer before and after the
change, shared control points across renderers and a test counting samples.

### C. Leave the observer at the bay

- [ ] Pin the observer at the captured pose. Advance world time by 30 seconds
  and compare the fixed view with a true pause. Repeat across a weather change.
- [ ] Track one boat and its wake through occlusion. Verify the same pose
  at common times in 30 and 60 Hz runs, after seeking and after cache eviction.
- [x] Add a supported bank anchor and reopen it in a fresh process. Document
  the new example, its errors and the difference from legacy --still.

**Review evidence.** Supply the clip, map, replay inputs and automated
assertions for stable ground, moving actors and a frozen pause. Continue
with the [cycling profile](PLAN.md#4-separate-travel-rules-and-prove-them-with-cycling)
once this example can run through the shared API.

## Ongoing train review

Use the [landscape cases](WORLD.md) and [train checklist](RIDE.md) as
controls during each extraction. Keep visual tuning in separate changes.

### 1. Review the long obstruction in Cyberpunk

The 31-second sweep found 13 consecutive low-water-visibility samples in
Cyberpunk seed 31 near 2,380 seconds. The [paired replay](REVIEW.md#sweep-obstruction-replay--2026-12-18)
shows an opposing train for about five seconds followed by dense foreground.
Review it at normal speed before deciding whether to change the composition.
The water-pixel threshold measures visible water area. It does not yet know
whether the view is blocked by a train, bridge, canal wall or camera framing.

- [x] Add a sweep replay command that opens the reported 31-second interval
  with the original seed, world, clock and sample rate.
- [x] Report visible water by screen region, with nearby water-bearing
  anchors and train position beside the existing map and image.
- [ ] Use the two-camera replay to decide whether seed 31 is an intended
  city composition or a blocked view. Record the decision with before and
  after captures.
- [x] Add the accepted interval to the smoke suite so this exact interval stays
  covered as the route changes.

**Gate.** A reviewer can identify the cause of the 13-second interval from
one report. Either the view remains deliberately occluded and has a named
fixture, or it receives a tested composition change.

### 2. Review one complete journey in each world

Headless reports expose jumps and spacing. Watch the scenes at ordinary speed
to decide whether the route has a comfortable rhythm. Use the existing
reference seeds, both Window and Landscape, then inspect one station stop
and one Director transition per world.

- [ ] Watch two consecutive legs of each world on seeds 1984 and 1985.
- [ ] Mark first reveal, clearest view, quiet interval, arrival, dwell and
  departure. Record each moment with a replay case.
- [ ] Review the large changes already attributed to passing trains. Check
  whether bridges, tree groups and roofs repeatedly enter and leave at the
  same side of the frame.
- [ ] Make one visual change at a time and compare it with the nearby quiet
  control. Preserve the seed and generation when changing presentation.

**Gate.** The review notes describe what draws the eye, where the eye can
rest, what moves while stopped, and any remaining distraction in all four
worlds. Every reported distraction has a replay case.

### 3. Turn motion reports into useful limits

The current motion trace measures object anchors and image changes. It does
not compare complete projected silhouettes or automatically minimize a
failure interval. Add checks that separate a real jump from expected motion
such as passing trains, Director cuts, weather and the sun.

- [ ] Add keyed screen-space tracks for generated features and moving actors.
  Compare the unsnapped projection with adjacent pixel positions at 30 and
  60 Hz. Keep shared timestamps identical between rates.
- [ ] Classify expected high-change events in the report. Leave unknown
  spikes visible and linked to their image pair.
- [ ] When an invariant fails, find the shortest failing tick interval while
  retaining all warm-up and input events needed to recreate the scene.
- [ ] Add constructed fixtures for a bank crossing a chunk edge, bridge
  abutments, roof and boat occlusion, and platform dwell.

**Gate.** A planted projection jump, missing anchor, one-frame flash and
occluded water feature each produce a short replay bundle with a specific
failure reason. Expected motion remains inspectable without being reported
as a defect.

### 4. Measure the actual half-hour experience

The current timing numbers cover scene sampling and drawing on one Mac.
They exclude terminal output, browser frame delivery and physical display
presentation. Capture those paths on named hardware before setting release
budgets.

- [ ] Record 30 minutes at native 30 Hz and browser 60 Hz. Keep the
  application in the foreground and save journey-time frame intervals.
- [ ] Report p50, p95 and worst interval, cache occupancy, process memory
  after warm-up, resolution, refresh rate and machine details.
- [ ] Investigate every interval over two frame periods with the matching
  headless replay. Repeat the run after the fix.
- [ ] Check that paused playback, direct seeking, camera changes and world
  changes preserve deterministic scene sampling and do not grow memory.

**Gate.** A full run completes without a persistent hitch or cache growth.
The p95 frame interval is within the existing target of 1.1 times the frame
period on the named test hardware.

### 5. Prepare a release review bundle

- [ ] Re-run the Rust checks, Python replay cases, browser checks, 100-seed
  world sweep and the established sequence review.
- [ ] Keep reference captures, replay manifests, timing summaries and review
  decisions together under a versioned release directory.
- [ ] Update [REVIEW.md](REVIEW.md), [CONTRIBUTING.md](CONTRIBUTING.md) and
  [the main roadmap](PLAN.md) with measured results and accepted changes.

**Release gate.** Every automated check passes. The four route reviews and
the full [train playback matrix](RIDE.md#verification-and-release) are recorded with their replays and hardware
details. Remaining visual distractions have a named owner and case.
