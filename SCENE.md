# Scene rendering roadmap

[Roadmap](PLAN.md) · [API contract](RENDERERS.md) · [Current queue](NEXT.md)

**[Station priority](STATIONS.md)** — Trace the train, sign and shelter from approach through departure. Verify camera depth, static anchors at rest and replayable boarding. See the [subsequent journey work](JOURNEY.md).

Turn a world and input history into a stable view at any journey time.
The [sampler](src/experience.rs), [scene](src/scene.rs), [animation](src/animation.rs)
and [renderer](src/render.rs) already support fixed and moving observers,
multiple draws and diagnostic passes. [Tests](tests/experiences.rs) exercise
draw order, lookout motion, cycling contact, reboarding and invalid updates.
The remaining work connects those checks to what moves on screen.

## S1. Align the map, scene and frame

1. Take W1's bay and canal cases. Capture the ordinary frame, diagnostic
   map and intermediate passes from the same sample. Confirm all layers
   enabled reproduces the ordinary frame. Omission masks include effects
   of blending and occlusion, so their areas can overlap.
2. Follow a cedar, roof, bridge end and boat by key. Record observer pose,
   camera cue, actor position, velocity, attachment point, projected position,
   depth and visibility. Identify the first stage where a missing subject
   disappears. Give G1 a synchronized clip and map.
3. Repeat with camera frozen, then animation frozen. Compare cold and warm
   caches. Draw map and pixels in both orders, seek away and redraw the
   retained sample. Check the same control points before comparing RGB.
4. Extend [the runner](scripts/world_review.py) to preserve ordered actions
   beyond steering triples for blocked travel and reboarding. Keep existing
   manifests readable. Reject unsupported actions explicitly.

**Accept** when a second developer can reproduce the first divergent tick
from a clean checkout. Use the existing displaced-anchor, flash and missing
frame smoke tests as controls. Measure a warm 60-frame 320×180 report
against the five-second development target, recording build time separately.

## S2. Detect movement errors

- Motion reports now supply unsnapped anchors and visible bounds for ferries
  and station signs. Extend the omission checks to a bank seam, bridge
  abutment and roof. Separate hull edges from the wake. Compare the internal 480×270
  canvas with scaled 320×180 output. Check rounding at each stage.
- For rigid points compare observed steps with the steps predicted by
  [projection](src/projection.rs). Check connected parts share an origin.
  Test near-plane culling, depth ties and cache swaps while braking and
  reversing. With fixed camera and ground, rigid points must stay put.
- For animated subjects follow the same key before and after occlusion.
  Compare pose, wind phase, wake origin and reflection mask at shared
  30/60 Hz timestamps, after direct seek and after eviction. Use a constructed
  roof case even when the real route hides the boat behind a train.
- Expand existing event labels for passing trains, cuts, sunlight and
  precipitation. Keep unknown spikes linked to both frames. Reduce a failing
  interval by replaying shorter windows while retaining prior input and
  warm-up. Verify the reduced case still fails for the same reason.

**Accept** when a planted projection jump, missing anchor, stray visible
wake and single-frame flash each yield a short replay with a specific cause.
An intentional crossing must remain visible in the report without failing
the motion check. Rewatch the entire opening after a fix.

## S3. Check time and playback across hosts

| Scenario | Exercise | Required result |
| --- | --- | --- |
| Lookout | Pin the bay, advance 30 s, cross a weather change and reopen in a fresh process | Stable observer and foundations, advancing actors and clock, matching overlapping actor keys with the traveler |
| Pause and still | Pause mid-motion and resume. Capture legacy `--still` separately | Pause repeats the entire sample. Legacy still holds travel and local clock while ambient animation continues |
| Train | Approach, dwell, departure and Director blend at 115.354 s on Komorebi 1984. Use 196 s as control | Stable platform, running local motion, same sample on both sides of the blend, reproducible midpoint after seek |
| Manual travel | Walk, drive, sail, brake a bicycle, reverse, resume following and transfer back to rail on a corridor | Same first contact and boarding offset at common ticks. Invalid transfers retain prior state |
| Recording | Load a saved manual turn, full-width seed, old link, schema 1 cycling trip and lookout in supported clients | Compare native and Wasm coordinates, clock, poses and matching-size frames. Explain any differences |

Check equal-time input ordering, edited histories, invalid versions and
unsupported views. Confirm failed loads preserve the previous recording.
Repeat creation and disposal of independent Wasm handles. Keep live manual
camera fades separate from deterministic Director playback.

**Accept** when the table has replay commands and assertions for each case,
including backward seek, resume and all six train views. Run the existing
[profile and feature walkthroughs](CONTRIBUTING.md#add-a-travel-profile-on-an-existing-path)
from a clean checkout and record any extra files required.

## S4. Measure delivery

Use [ride pacing](CONTRIBUTING.md#ride-pacing) for the [train matrix](RIDE.md#verification-and-release).
Add 30 minutes each of Shore cycling and lookout on both hosts. Include
chunk turnover, stationary animation and changing weather. Exercise pause,
seek, camera and world changes separately from unattended timing.

- Separate sampling, drawing, encoding and terminal writes from browser
  animation intervals and canvas work. Record machine, display refresh,
  resolution, host version, p50, p95 and worst gap in journey time.
- Target p95 at most 1.1 frame periods, about 36.7 ms at native 30 Hz
  and 18.3 ms at browser 60 Hz. Replay each gap over two periods headlessly
  and repeat on the same display to isolate delivery stalls.
- Track memory after warm-up and cache occupancy against `CACHE_LIMIT`.
  Compare successive stretches of equal duration and revisit an old area.

**Accept** when each named setup meets the pacing target, no repeated hitch
or sustained memory growth remains unexplained and caches stay bounded.
Record visible stutter separately from application timing.
