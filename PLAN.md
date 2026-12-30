# Windowseat roadmap

**Next is [the curve prototype](NEXT.md#t5).** [The freight pilot](NEXT.md#t4), [oncoming trains](NEXT.md#t3), [passing bounds](NEXT.md#t1)
and [regional designs and stop panel](NEXT.md#t2) are implemented. Keep
[Camera 2](NEXT.md#t0) in the playback review through braking and departure.

Prototype [occasional turns](NEXT.md#t5)
on an existing canyon bend after T0. Verify clearance with passenger and
freight traffic before generating new curves.

| Workstream | Immediate work | Evidence |
| --- | --- | --- |
| [World generation](PLAN.md#world-generation-roadmap) | Pin straight and curved track, check turnout clearance and freight access | Stable route geometry, supported cars and rejected conflicts |
| [Scene rendering](PLAN.md#scene-rendering-roadmap) | Sample cabin motion and light, share track poses across cameras and profile slow frames | Deterministic braking, encounter and curve replays at 30/60 Hz |
| [Graphics](PLAN.md#graphics-roadmap) | Rebuild Camera 2, then refine train silhouettes, lighting and regional details | Clear glass, stable fixtures and readable motion through a stop and turn |

The [station matrix](REVIEW.md#p0p2-station-and-train-completion--2026-12-30)
passed 240 automated visits. Live motion and sign readability remain open.
Keep the endless silent train default. Use cycling and lookout as controls.

## Following the work

Use the [delivery sequence](NEXT.md#delivery-sequence) to pick the next
patch and the [reference journeys](NEXT.md#reference-journeys) to reproduce
it. Record implementation, automated checks and 1× viewing separately in
the [completion record](NEXT.md#completion-record).

## Ownership

| Question | Owner | Output the next stream can rely on |
| --- | --- | --- |
| What exists here and what supports it? | World generation | Seeded geography, route availability, sites, stable keys, bounds and support in meters |
| Where is it at this instant and which pixels can it cover? | Scene rendering | Observer and actor poses, weather state, shot timing, projection, depth, clipping and frame delivery |
| What should the viewer recognize and follow? | Graphics | Silhouettes, materials, palette, lighting, animation appearance, framing feedback and visual acceptance |

For a boat, world generation supplies navigable water and placement. Scene
rendering evaluates its course, wake attachment and occlusion. Graphics
draws the hull, foam and reflected light. Diagnose a mismatch in that order.
Some files, especially `projection.rs`, serve more than one stream.

Use the [implemented API](RENDERERS.md) and [working example](examples/journeys.rs).
Ride configures the start, Experience records inputs and a prepared sampler
answers absolute-time queries. The map and pixel views consume the same Scene.
Cycling, lookout, Shore and schema 1 playback already ship in the codebase.

## Longer roadmap and dependencies

The [immediate queue](NEXT.md) sets implementation order. T0–T5 are
train milestones across the existing priorities. P0–P2 describe the
generation 4 baseline. Use P3 for site access, P4 for train materials, P5
throughout and P6 for rail traffic. The remaining work stays in
[Stations](STATIONS.md) and [Journey](JOURNEY.md).

| Phase | Priority and dependency | World generation | Scene rendering | Graphics | Exit evidence |
| --- | --- | --- | --- | --- | --- |
| 1 | P0 · Implemented | One station layout, support and access | Stop position, depth and aperture | Name and platform visibility | Two complete reference stops, regional matrix and per-fault regressions |
| 2 | P1 · Implemented | Four sizes with valid track connections | Shared bounds and lighting anchors | Regional architecture | 16 region and size combinations plus natural distribution |
| 3 | P1 · Implemented | Actor paths and reserved door space | Dwell timeline, boarding and cues | Passengers, boards and weather details | Short and long dwell replays including seek and pause |
| 4 | P2 · Implemented, live review open | Track geometry and tunnel portals | Braking, wheel contact and Director | Tunnel lighting and suspension | Continuous 30-minute ride and dense arrival |
| 5 | P3 · After station entrances | Streets, parcels and banks | Opening and obstruction traces | Settlement transitions | Connected entrances and reviewed bay and canal clips |
| 6 | P4 · After stable geometry | Material identity and exposure | Distance detail and lighting | Textures, weather and atmosphere | Paired motion clips at both sizes in four regions |
| 7 | P5 · Measure throughout | Bounded site and chunk caches | Profile, cull and pace output | Compare optimized frames | Stage timings, physical host results and 60-minute memory trace |
| 8 | P6 · After site and performance checks | Regional networks and landmarks | Long transitions and compatibility | Seasonal and regional variants | Natural seeds, controls and full release review |

## Existing verification work

| Scope | World generation | Scene rendering | Graphics |
| --- | --- | --- | --- |
| Reference cases | [W1](PLAN.md#world-generation-roadmap) map bay and canal | [S1](PLAN.md#scene-rendering-roadmap) align traces and replay | [G1](PLAN.md#graphics-roadmap) watch both openings |
| Complete journey | W2 support and sightlines | S2 continuous motion | G2 Komorebi through departure |
| Product coverage | W3 regional and Shore checks | S3 time, transfers and hosts | G3–G4 regional identity and weather |
| Release | W4 sweep and compatibility | S4 sustained delivery | G5 live playback |

Use existing clips immediately. If a placement change moves a subject,
repeat its scene and graphics checks before accepting the new composition.
If a draw change alters a world key or pose, stop and locate the first
divergent stage. Use generation 4 for comparisons and generation 3 for migration checks. Review seeded layout
or schedule changes separately with the migration plan in [W4](PLAN.md#w4-release-and-compatibility).

## Evidence and scope

- For each edit capture the affected case and a nearby control. Compare
  world data, sampled state, then pixels. Require exact same-build replay.
  Explain intended differences between revisions.
- For each pull request run the Rust suite and short [replay checks](CONTRIBUTING.md#isolated-world-review).
  Include the relevant route, view, time and failure artifact. Keep timing
  advisory on shared machines.
- For release run the [full queue](NEXT.md#release-checks). Keep manifests
  and reports under a fresh revision directory in `target/plan-review/`.
  Commit compact cases and decisions. Record skipped checks as open.
- Keep new regions, additional travel modes and renderer replacement outside
  this cycle. Optional native sound remains a [ride check](RIDE.md#native-listening-session).

# World generation roadmap

**[Next train milestone](NEXT.md#next-train-milestone)** — Pin an existing canyon bend and a straight control for [T5](NEXT.md#t5). Check clearance for all cars through passing loops and freight sites. Reserve the full path of a turn before placing scenery.

Provide a repeatable answer to what exists at a location, even when the
traveler arrives from the opposite direction or after a long seek. Use
[src/world.rs](src/world.rs) for seeded chunks and features,
[geography](src/geography.rs) for sections and routes, and
[placement](src/placement.rs) for candidate support and clearance.

Generation 3 already has [seam and eviction tests](src/checks/generation.rs),
[terrain checks](src/checks/terrain_sweep.rs) and a rail-free Shore preset.
The [last review](REVIEW.md#journey-api-and-shore-verification--2026-12-18)
caught a plant appearing 141 m ahead at x = 768 m. Shore now searches
15 columns each way. Retain the corridor's existing range as a control.

## W1. Map the openings

1. Resolve entry, center, widest and exit from [water pins](tests/water_pins.json)
   for Komorebi 1984 and 1985. Add 187 s as a quiet control on 1984.
   Map the near bank, water extent, bridge ends, nearby buildings, vegetation
   and boat course. Save feature keys and candidate rejection reasons.
2. Repeat around Cyberpunk 31 at 2375.952–2388.952 s. Mark which foreground
   objects remain after the opposing train clears. Pass the coordinates
   to [S1](PLAN.md#scene-rendering-roadmap) and the paired views to [G1](PLAN.md#graphics-roadmap).
3. Compare sorted keys, coordinates and support in fresh, warm, reverse and
   evicted loads. Check both sides of the nearest chunk seam. Separate a
   missing object from an object outside the sampled neighborhood.

**Accept** when the same bounded area yields the same sites regardless of
load order, and each suspected obstruction has a map location or a recorded
scene-level explanation. A low water count alone cannot justify moving a lot.

## W2. Verify ground and sightlines

- Trace the bank across a chunk edge. Check that adjacent sections agree on
  water extent and path height. Follow bridge ends to supported ground and
  verify foundations against the same terrain used by navigation.
- Sample the complete shuttle course including turns. Report the first key
  and location that leave the water. Give scene rendering valid positions
  for testing wake clipping behind a roof and a bank.
- Compare walking eye level with the train and lookout near the [rural
  houses](REVIEW.md#regional-houses). Revisit the 500 m walking samples.
  Identify terrain, path height or foreground density before proposing edits.
- If G1 confirms a persistent blockage, change one placement or terrain
  rule in isolation. Compare the next opening, quiet control, neighboring
  chunks and both seeds. Preserve intentional enclosure between landmarks.

**Accept** when there are no unsupported structures, duplicate seam owners
or land crossings in the fixtures. Document each deliberate obstruction.
Send any changed coordinates through W4 before replacing references.

## W3. Expand beyond the bay

| Case | Generation checks | Handoff |
| --- | --- | --- |
| Alpine lake | Match viaduct supports to slope and inspect the long opening for repeated fir groups | Pier bases and ridge references |
| Nordlys harbor | Check headland continuity and building spacing through district changes | Harbor lots and keys for window lights |
| Cyberpunk canal | Follow wall, channel and workshop footprints to Market Station | Canal edges and platform bounds |
| Shore | Sample cycling and lookout around x = 768 m and additional seams in both directions | Shared nearby plant keys, path, navigable water and empty rail lists |

Extend the 14 s Shore cycling and lookout samples across additional seams.
Check nearby features within the tested 150 m neighborhood across the
boundary, allowing legitimate range entry and exit. Exercise reverse travel,
cache turnover and a rejected rail start. Check for invisible railway
clearance by comparing candidate rejections with actual route availability.

Report spacing, runs of identical variants and sparse sections alongside
existing object-kind counts. Ask graphics to compare visible shapes before
classifying repetition. Preserve the seed, interval and warm-up for outliers.

**Accept** when every reference route has a mapped opening, quiet stretch
and station, and the same Shore patch agrees from two supported positions
within overlapping coverage. Report coverage separately for each preset.

## W4. Release and compatibility

1. Run the [release checks](NEXT.md#release-checks) with at least 100 seeds
   per corridor region. Record actual sample counts, missing landmarks,
   seam failures and longest low-visibility runs. Report Shore coverage
   separately. Promote confirmed defects to small named fixtures.
2. Compare generation 3 feature keys, route geometry and station times with
   the previous accepted revision. Verify old saves, shared moments and
   water pins. Keep the recording schema version independent of generation.
3. For an incompatible layout or schedule, document the generation decision,
   how existing saves reopen or migrate, how unsupported links fail and how
   pins are regenerated. Retain the old evidence and review changed routes
   before accepting new pins. Never refresh expectations on failure.

**Accept** when hard invariants pass, all identity changes have a reviewed
compatibility decision and advisory outliers have replayable examples.

# Scene rendering roadmap

**[Next train milestone](NEXT.md#next-train-milestone)** — Sample [Camera 2](NEXT.md#t0) motion from distance, speed and acceleration. Keep lighting, braking and dwell deterministic. Use [T5](NEXT.md#t5) to share track heading and car poses across cameras.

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

# Graphics roadmap

**[Next train milestone](NEXT.md#next-train-milestone)** — Rebuild [Camera 2](NEXT.md#t0) first. Compose the view from one seat, bring outside light onto the table and let loose objects respond to the ride. Review [turns](NEXT.md#t5) from inside and outside.

The first priority is a subject the eye can follow through a moving window.
Regional houses, ridges, water colors, weather and the Komorebi shuttle
already have [capture evidence](REVIEW.md#living-landscape). Decide which
images still need work by watching the transitions between them.

The [cross-stream review](REVIEW.md#cross-stream-verification) covers
the first automated checks for water contrast, wake taper and platform
sign visibility. Use these to locate an interruption before watching it.

## G1. Establish the visual baseline

1. Watch Komorebi 1984 from 401.878 to 425.513 s at normal speed with
   sound off and HUD hidden. Start in Window, then Landscape. Mark the
   reveal, clearest silhouette, boat disappearance and return, and where
   the eye rests. Compare 187 s and repeat with 1985's own pins.
2. Watch Cyberpunk 31 around 2375.952–2388.952 s with context before and
   after. Mark the instant the opposing train clears and the next readable
   canal view. The [paired sweep](REVIEW.md#sweep-obstruction-replay--2026-12-18)
   counted 13 low-water samples in Window and six in Landscape. Inspect
   continuous motion before judging the composition.
3. Review both sizes at native scale. If an object is absent on the map,
   send the case to W1. If its projected edge jumps or clips incorrectly,
   send it to S2. If a correctly placed shape blends into the bank, test
   its outline and value contrast here.

**Accept** when both scenes have annotated clips and a decision to retain,
adjust or investigate each obstruction. Record the reason for an intentional
occlusion. Keep the existing seed 31 smoke fixture either way.

## G2. Finish the Komorebi sequence

Work on one observed issue per comparison. Use [layer passes](CONTRIBUTING.md#isolated-world-review)
to isolate the change. Preserve the same seed, observer, weather and time.

| Pass | Art direction | Check at 320×180 and 480×270 |
| --- | --- | --- |
| Depth | Separate far ridge, tiled eaves and near cedar crowns by value. Reduce repeated bright edges on passing foliage | Follow the shoreline for five consecutive seconds through thin poles. Check Window and Carriage |
| Water | Keep the hull distinct from sheltered water. Taper the wake and soften reflected highlights | No foam on land or through a roof. Hull and wake return together after occlusion |
| Small motion | Vary nearby reed and flag shapes while preserving shared wind direction | No synchronized reset or flickering isolated pixels during lookout or dwell |
| Station | Check the timber shelter, lettering and lamp pools through approach, stop and departure | Identify where the sign is readable. Compare the known Window crop with Driver before redrawing the shelter |

Start with [sprites](src/sprites.rs), [houses](src/sprites/houses.rs),
[landscape](src/landscape.rs), [palette](src/palette.rs) and [views](src/views.rs).
Send clipping or attachment defects to scene rendering. Keep placement
changes separate. Compare day and night house sheets with
`python3 -B tests/review_houses.py` after a release build.

**Accept** when both seeds pass a normal-speed opening and stop review.
Attach a before/after pair for each edit and an unchanged nearby control.
Keep the quieter version if extra detail competes with the subject.

## G3. Give each route a recognizable sequence

Use [the per-seed timings](RIDE.md#scenes-to-inspect). Watch two consecutive
legs per world on 1984 and 1985 in Window and Landscape. Add the named
opening separately if it falls outside the watched legs.

| World | Follow through the opening | Inspect in motion | Arrival |
| --- | --- | --- | --- |
| Komorebi | Cedars part above tiled roofs and the bay | Crown repetition and wake contrast | Timber shelter and small lettering |
| Alpine | Dark firs frame the lake below the viaduct | Snow-edge shimmer, saddle against sky and pier contact | Pitched roof against meadow |
| Nordlys | Low headland reveals a harbor | Shore separation in fog and staggered warm windows | Lamps remain attached to buildings |
| Cyberpunk | Workshops open onto a canal under the skyline | Narrow towers, neon competing with signs and wet paving | Market platform after the crossing |

Pair each opening with a quiet interval and a Director transition. Compare
near and far sprite silhouettes at both sizes. Where repetition persists,
compare masks of visible variants and the W3 spacing report to distinguish
reused artwork from repeated placement. Review Shore once moving at cycling
speed and once fixed. Look for exposed tile boundaries and animation loops
that fast travel conceals.

**Accept** when each route has a recorded five-second subject to follow,
a place to rest and a readable arrival. Log exceptions with timestamps.
Check that a regional edit leaves another region's control frame intact.

## G4. Review weather and light

- Hold Komorebi at 560 s and vary the starting clock through dusk. Compare
  sky, darkest roof and lamp gaps. Replay natural dusk from 96 s to check
  transitions. Inspect [sky](src/sky.rs) and [atmosphere](src/atmosphere.rs).
- Compare clear, drizzle and rain with the same observer. Inspect exposed
  paving, the shelter and carriage glass. Watch drizzle and sleet from
  840 s, snow against Alpine trees and wet Cyberpunk signs.
- Check Director at blend start, midpoint and end. Compare with a manual
  view for brightness pulses and double images. Examine frame pairs only
  after the uninterrupted pass.

**Accept** when precipitation starts and ends without isolated flashes,
sheltered surfaces stay matte, lamp pools stay attached and the main
silhouette remains legible. Include a wet and a clear control per region.

## G5. Approve live playback

Run the [release matrix](RIDE.md#verification-and-release) with S4. Group
sequence flags by cause and inspect unknown peaks and recurring distractions
first. Record the review coverage, including unexamined cases. Repeat a
fresh seed to catch tuning tied to the reference pictures.

**Accept** when the physical display review covers all four worlds, the
two Shore experiences and both hosts. Give every unresolved distraction
a replay, responsible stream and release decision in [REVIEW.md](REVIEW.md).
