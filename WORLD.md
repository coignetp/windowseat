# A living landscape

**Landscape review for [A long, quiet ride](RIDE.md).** From the window,
you glimpse the bay between cedars, follow a boat behind a roof and see it
again farther along the same wake. The near bank moves quickly. The far
shore barely shifts. At the platform the train settles completely while
water, flags and people keep moving. Rewind and the same little story unfolds.

The development goal is equally concrete. Spot a jump during a ride, save
its coordinates, replay two seconds around it, identify which stage changed
and turn that moment into a regression test without opening a terminal
graphics session, starting a browser or riding to the location.

## 1. Ship the replay loop before changing scenery

Start with generation 3, Komorebi 1984, clear, 09:00 start, Window at
320×180. Use the existing [water pins](tests/water_pins.json) from entry
401.878 s through exit 425.513 s. Center the short loop on 410.741 s.
Keep a neighboring quiet stretch as a control. Record today's output first.

The [review runner](scripts/world_review.py) builds its release example
automatically. See [the workflow](CONTRIBUTING.md#isolated-world-review)
and [verification notes](REVIEW.md#living-landscape).

```sh
python3 scripts/world_review.py run bay --stage world
python3 scripts/world_review.py run bay --stage scene --around 410.741 --seconds 2
python3 scripts/world_review.py run bay --stage pixels --layers terrain,water --loop
python3 scripts/world_review.py run bay --output target/plan-review/base
python3 scripts/world_review.py replay target/plan-review/base/manifest.json --output target/plan-review/edit
python3 scripts/world_review.py compare target/plan-review/base target/plan-review/edit
# After a mismatch
python3 scripts/world_review.py replay target/plan-review/edit/failure.json
```

- [x] Extend the existing Python runner, preserving its positional capture
  mode. Share PNG and sheet utilities with `tests/review_sequences.py`.
  Run a batch in one Rust process using the production engine. Keep probes
  in test or example builds. Avoid a second generator or simulation.
- [x] Check in small named case definitions. Resolve pins and event offsets
  into a standalone JSON manifest with schema version, generation, world,
  seed, start clock, journey ticks, sampling rate, weather, camera, size,
  travel mode, input history, cache mode and layer selection. Record revision,
  dirty state and build profile separately. Compute time from tick indices.
  Replay resolved values even if the pin file changes. Reject unsupported
  generations explicitly.
- [x] Write each run to a fresh directory under `target/plan-review/`.
  No saves, audio, network, display, wall clock or changes to user settings.
  Generate a self-contained local HTML report with play, scrub, single step,
  synchronized map and ride, before/after wipe, changed pixels and a copyable
  replay command. Keep frame files and JSON useful without the viewer.
- [x] Return nonzero on broken invariants, missing frames or incompatible
  comparisons. Show the earliest divergent tick and feature, retain surrounding
  frames and enough input history to reproduce it. Test the harness with a
  displaced anchor, a one-frame flash and a missing frame. Each must point
  to the right stage. A clean rerun must compare equal.

**First merge gate.** From a clean checkout build once, run one case twice
in different directories and replay a planted failure from its manifest.
Target under five seconds for 60 warm 320×180 frames including report creation
on a named development machine. Record build time separately. Measure before
setting a CI timeout.

## 2. Make each stage independently inspectable

Follow the [renderer boundary](RENDERERS.md). A developer working on foam
should be able to hold the bank, camera and sunlight still.

| Stage | Smallest useful input | Evidence and checks |
| --- | --- | --- |
| World | Seed and bounded route interval with neighbor chunks | Map banks, track, supports, placement candidates and rejection reasons. Compare sorted feature keys and geometry across forward, reverse, cold and evicted loads. |
| Scene | Ride history and sample ticks | Trace keyed anchors, pose, velocity, light, weather and camera cue. Compare direct seek with playback where seek is defined. Replay steering inputs for exploration. |
| Pixels | One sampled scene or a tiny constructed fixture | Pass the same sample to diagnostic and art renderers. Inspect projected anchors, depth order, masks and final pixels. Repeat with cache on and off. |
| Motion | Consecutive samples at 30 and 60 Hz | Plot screen tracks against unrounded projection, layer coverage and frame deltas. Link spikes to the corresponding frame pair. Compare shared ticks. |

- [x] Add reusable Rust fixtures for a bank crossing a chunk edge, a bridge
  abutment, a roof occluding a boat and a stopped platform. Allow a fixed
  camera with advancing animation and a moving camera with fixed animation.
  Keep these overrides outside normal playback and label them in reports.
- [x] Expose terrain, water, vegetation, structures, moving subjects,
  atmosphere and carriage separately. Capture intermediate passes in normal
  draw order. Verify all layers enabled matches the ordinary frame byte for
  byte. Treat hidden-layer renders as diagnostics when blending depends on
  earlier passes.
- [x] Add a sweep that ranks seeds by longest blocked opening, repeated
  silhouettes, sparse stretches and largest unexplained motion. Save the
  smallest failing interval with its original warm-up. Promote interesting
  cases explicitly. Keep subjective rankings advisory.

## 3. Finish the bay as one continuous sequence

Land each change with a failing case or annotated before clip, its fix and
a nearby control. Review the full opening at normal speed after each pass.

1. **Coherent ground.** Derive shoreline material, vegetation density and
   settlement edges from shared geography. Carry district transitions across
   chunk boundaries. Reserve sightlines through the foreground. Show the
   boat route, bank and bridge supports together on the map. Reject floating
   foundations, disconnected bridge ends and boats crossing land.
2. **Smooth travel.** Trace one cedar, roof and far ridge through the opening.
   Keep projection continuous until the final pixel snap. Give connected
   parts a common origin. Check culling margins, depth ties and cache swaps
   on entry, exit, reverse travel and braking. Flag steps outside the
   continuous projection's rounding envelope. A stationary rigid anchor
   must stay on the same pixel with a fixed camera.
3. **Life with continuity.** Give the boat a keyed course, wake and reflection
   that survive occlusion. Let wind move nearby reeds and flags together
   with local variation. Keep activity sparse. At a stop, follow one small
   action through arrival, dwell and departure. Verify stable identity,
   water support, phase after seek and no collective reset at cycle edges.
4. **Light and depth.** Carry sky color into distant slopes and sheltered
   water. Clip reflections to water and respect foreground occlusion.
   Compare clear morning, rainy dusk and a weather transition at identical
   positions. Check the silhouette at both sizes and through carriage glass.

**Bay gate.** Watch entry to exit twice, once in Window and once in Landscape.
Mark when the boat disappears and returns, when the bay reads most clearly
and where the eye rests. Explain every visible jump using the traces.
Repeat on seed 1985 using its own pins. Review the station separately.

## 4. Give each world its own motion and rhythm

Reuse the checks, vary the composition. Pair every showcase with a quiet
interval and a station stop. Use route events to find them per seed.

| World | Sequence to deliver | Failure to catch |
| --- | --- | --- |
| Komorebi | Cedars open onto tiled roofs and a fishing boat | A wake shines through the bank |
| Alpine | Firs part above a lake as the train crosses a viaduct | Piers slide against the cliff or the ridge jumps |
| Nordlys | A headland reveals a harbor with scattered warm windows | Lights pulse in sync or drift off buildings |
| Cyberpunk | Workshops give way to a canal and rainy Market platform | Reflections cross paving or signs obscure the stop |

Keep generation 3 as the comparison baseline. Separate presentation work
from changes to seeded geography, placement or schedules. Before shipping
layout changes, review the generation bump, save migration, shared links
and pin regeneration together. Preserve old evidence. Never refresh expected
outputs automatically on failure.

## Verification status

Automated checks and sampled visual review are recorded in REVIEW.md.
The layer inspector records intermediate buffers in production draw order
and measures the final pixels affected by each layer through omission.
The sweep measures the longest consecutive run of obstructed samples
in a 31-second window at one-second resolution and records the interval.
It uses counts by object kind as a proxy for repetition. Exact silhouette
matching and automatic input minimization remain open. The bay shuttle crosses behind foreground
scenery and the passing train. The roof occlusion check uses a constructed
fixture. Full real-time viewing and physical display pacing remain manual.

## 5. Verify at three speeds

- **Every edit** runs one fixture and a short loop. Compare semantic fields
  first, then inspect pixels. Require exact replay within the same build.
  Compare different revisions against declared intended changes.
- **Every pull request** runs the Rust checks and short headless cases for
  each world on seeds 1984 and 1985. Cover chunk eviction, opening, dwell,
  weather change and Director dissolve across the set. Publish compact
  failure bundles. Keep timing advisory on shared runners.
- **Before release** sweep at least 100 seeds per world for geometry and
  replay invariants. Watch two legs per world on both reference seeds.
  Exercise all six views, both sizes, a backward seek and a mode transfer.
  Run the existing release and built-viewer checks. Record a hands-off
  half hour on native and browser using [ride pacing](CONTRIBUTING.md#ride-pacing).

Report generation, sampling and drawing costs separately from terminal
flush and canvas intervals. On fixed hardware target p95 intervals within
1.1× the frame period at 30 Hz native and 60 Hz browser. Investigate every
gap over two periods with its journey timestamp. Track cache occupancy
against `CACHE_LIMIT` and memory after warm-up. Record hardware, resolution,
refresh rate, p50, p95 and worst gap alongside the baseline.

**Done** when a second developer can reproduce a failure from the bundle,
all hard checks pass, and the ride review records where each view opens,
what keeps moving at rest and any remaining distractions. Add the commands,
measured budgets and accepted visual changes to CONTRIBUTING.md and REVIEW.md.
Defer a new world, editor, renderer replacement and audio work until this
loop proves useful across the existing four routes.
