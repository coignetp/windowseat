# Next steps · Make the ride hold up in motion

This roadmap follows [A living landscape](WORLD.md). The replay harness and
seed sweep are in place. The next work uses their findings to improve the
four routes, then closes the gap between a repeatable frame and a comfortable
half-hour ride.

## 1. Review the long obstruction in Cyberpunk

The 31-second sweep found 13 consecutive low-water-visibility samples in
Cyberpunk seed 31 near 2,380 seconds. First inspect the stored case in Window
and Landscape, then compare it with the passing-train and bridge positions.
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

## 2. Review one complete journey in each world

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

## 3. Turn motion reports into useful limits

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

## 4. Measure the actual half-hour experience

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

## 5. Prepare a release review bundle

- [ ] Re-run the Rust checks, Python replay cases, browser checks, 100-seed
  world sweep and the established sequence review.
- [ ] Keep reference captures, replay manifests, timing summaries and review
  decisions together under a versioned release directory.
- [ ] Update [REVIEW.md](REVIEW.md), [CONTRIBUTING.md](CONTRIBUTING.md) and
  [the main roadmap](PLAN.md) with measured results and accepted changes.

**Release gate.** Every automated check passes. The four route reviews and
both half-hour pacing runs are recorded with their replays and hardware
details. Remaining visual distractions have a named owner and case.
