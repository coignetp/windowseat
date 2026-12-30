# Journey, landscape and performance

[Roadmap](PLAN.md) · [Station overhaul](STATIONS.md) · [Current queue](NEXT.md)

P0–P2 implementation is complete in generation 4 and its evidence is in the
[completion record](REVIEW.md#p0p2-station-and-train-completion--2026-12-30).
Follow the [train queue](NEXT.md#next-train-milestone) for the next
changes. Begin with [Camera 2](NEXT.md#t0). Extend the existing canyon
bend into [occasional route turns](NEXT.md#t5) after the cabin motion
prototype. Reuse P2 motion checks for passing trains and P4 material checks
for carriage artwork. Collect P5 timings throughout. The freight pilot
depends on P3 site access and safe opposing traffic before P6.2.

## P2 · Train movement and journey

Start with P0's arrival and departure traces. The current schedule already
brakes to zero and includes dwell. Preserve the timing while identifying
visible motion errors. Keep the existing silent default.

| Order | Work | Evidence required |
| --- | --- | --- |
| 2.1 | Sample position, speed, acceleration and changes in acceleration across both ends of a leg. Compare the inverse distance-to-time calculation with the forward journey | Plot the worst transition and retain a regression for overshoot, reversal or a speed discontinuity |
| 2.2 | Compare near sleepers, poles and distant ridges. Tie rail vibration to distance traveled and keep suspension bounded. Preserve fixed cabin edges | Shared poses at 30 and 60 Hz, zero sway at rest, paused frame replay, no additional Window crop |
| 2.3 | Use one track centerline for sleepers, rails, switches, signal bases, bridge decks and the train. Prototype a gentle bend before changing a route | Check tangent continuity, wheel contact and stable spacing through a seam in Driver and Exterior |
| 2.4 | Define tunnel portals, track clearance and roof coverage in the world. Sample entrance, interior and exit from the camera position. Fade outdoor light, reflections, rain and optional ambience accordingly | A short tunnel and a long one, both directions of seek, day and night, no visible rain through the roof or one-frame flash |
| 2.5 | Integrate P1 door timing with wheel sound, braking and station cues. Compare Director with uninterrupted Window and manual takeover | No wheel motion at rest, no repeated cues, no jump after seeking into a dissolve, pause and resume verified |

**Finish** with a continuous 30-minute Komorebi ride and the dense Cyberpunk
arrival. Log each visible jump with a replay time. Revisit the canal after
the first half hour. Use the [Director controls](RIDE.md#weather-and-director)
and [listening checklist](RIDE.md#native-listening-session) for live review.

## P3 · World composition

Use P1 entrances as fixed destinations. Export the same seed, time, weather,
camera and dimensions for before/after comparisons. Each item below requires
a machine check plus retained route evidence; visual judgments stay open
until a person watches the clips at 1×.

| ID | Work and acceptance | Automated evidence | Human evidence |
| --- | --- | --- | --- |
| 3.1a | Export both sides of two consecutive stops in every region. Include track, platform, water, slopes, road, parcels, path and protected-view layers. | World review manifest records seed, stops, camera, scale and coverage for every layer. | Train approach and fixed lookout clips share exact clock/weather. |
| 3.1b | Report the longest empty stretch and densest interval per region and direction. | Deterministic sweep report groups world-space intervals by region and seed. | Confirm each reported extreme looks like a real gap or crowding problem. |
| 3.2a | Connect each entrance to a continuous street or trail; keep services inside reachable station catchments. | Reachability from entrance to street/service nodes; failure includes stable object keys. | Inspect representative small and major stops. |
| 3.2b | Reject building and service footprints that touch rail reserve, water, unsupported slopes or another building. | Footprint, support and collision checks across chunk boundaries, reversed query order and eviction. | Review any accepted footprint within one clearance of a protected route. |
| 3.3a | Fade settlement density by distance; align fields, fences, hedges and paths to parcel edges. | Density bins are monotone outside station catchments; parcel boundaries remain supported. | Compare approach, village edge and open country in both directions. |
| 3.3b | Place vegetation from soil, exposure and stable world keys. | Repeated and cold-cache renders match; plant footprints are supported and clear of routes. | Check patch silhouettes at near and far scale. |
| 3.4a | Blend coast, river, mountain and settlement transitions without steps or material pops. | Height/color deltas sampled across transition and chunk seams stay within documented limits. | Replay both directions at slow and full speed. |
| 3.4b | Keep bridge abutments supported, boat hulls inside water and station ramps/crossings open. | Existing terrain sweep plus route/collision checks at both bridge ends and crossings. | Inspect the approach and departure frames for every changed case. |
| 3.5a | Rank repeated layouts and uninterrupted view blockages over seeds; inspect Komorebi 413.35–415.67 s and Cyberpunk seed 31 near 2382.452 s. | Repeat counts, longest blockage, map, mask and subject coverage report with exact replay links. | Record whether each occlusion is intentional and whether the subject recovers. |
| 3.5b | Apply only changes justified by 3.5a and preserve one unchanged control scene. | Before/after manifests replay exactly; control pixels and anchors remain unchanged. | Explicit decision for the changed interval and control. |

**Finish:** all sampled entrances connect, all required footprints pass support
and clearance checks, and each modified interval has a before/after decision.
Do not invent a repetition threshold before the report includes both the
worst and best cases.

## P4 · Textures and atmosphere

Use exact pose, seed, weather and light for each pair. Change one family at a
time. Keep 320×180 and 480×270 image and motion evidence; use 960×540 only as
a separate stress case. Every material test also checks deterministic replay
after a cold seek and cache eviction.

| Order | Implementation | Check in motion |
| --- | --- | --- |
| 4.1 Ground | Separate soil, grass clumps, gravel and ballast by scale and color. Anchor patterns to world coordinates and reduce fine detail with distance | Compare a slow approach with full speed. Look for crawling stones, moiré and a visible detail cutoff |
| 4.2 Buildings and foliage | Vary roof courses, boards, masonry, bark, crown outlines and weathering with stable object keys | Revisit after a cold seek. Track roof edges and distant trees for flicker or sudden pattern changes |
| 4.3 Contact and light | Attach shadows to feet, posts, benches and eaves. Use the P0 anchors for lamp pools. Reserve contrast for the sign and edge | Check noon, dusk, night and fog. Inspect overlapping lamps and daylight reflections |
| 4.4 Water and rain | Separate water ripples, reflections and wakes. Add wet paving, eave runoff and sheltered dry patches | Track the ferry, canal gap and Market lettering in clear weather and rain. Check that reflections end at material boundaries |
| 4.5 Distance and time | Tune haze by depth, preserve ridge separation, then grade dawn, sunset and nighttime palettes | Watch continuous transitions and compare Alpine 24 at 1830.996 s with a daylight lake. Check that highlights retain shape |

Split completion into these verifiable checks:

- [x] **4.1a Ground anchors:** a world-coordinate texture sample is identical
  when reached from adjacent chunks, reverse travel or a cold seek.
- [ ] **4.1b Ground scale:** soil, grass, gravel and ballast each have a
  documented physical scale; detail fades before it aliases at either size.
- [x] **4.2a Object identity:** roofs, boards, masonry, bark and foliage use
  stable object keys and vary across neighboring objects and seeds.
- [x] **4.2b Object replay:** the same roof edges and distant tree silhouettes
  survive cache eviction and revisits without flicker or pattern changes.
- [ ] **4.3a Contact:** feet, posts, benches, eaves and station lamps have
  grounded shadow/contact masks; overlapping light pools remain bounded.
- [ ] **4.3b Contrast:** signs and platform edges pass contrast checks in
  noon, dusk, night and fog fixtures without washing out nearby materials.
- [x] **4.4a Water:** water texture, reflection, ferry wake, canal gap, wet
  paving and runoff remain inside their owning surface masks.
- [x] **4.4b Weather:** compare clear/rain/sleet/snow with sheltered dry
  patches, wetness and accumulation transitions replaying after seek.
- [ ] **4.5a Depth:** haze changes monotonically by depth while ridges and
  silhouettes remain separated in all four regions.
- [ ] **4.5b Time:** dawn, sunset and night grading are continuous; highlights
  retain shape and the Alpine night/day control pair remains distinguishable.

**Finish** with paired clips and stills for every region. Record visible
shimmer, readability and subject continuity using [G3–G5](PLAN.md#graphics-roadmap).
Investigate abrupt frame changes with layer masks. Document intentional
changes to color and texture separately from world geometry changes.

## P5 · Performance and resources

### Measurement protocol

- [ ] **5.1 Reproducible matrix:** record revision, hardware, OS/host, size,
  refresh, worker count and power mode. Run release builds with identical
  seed/time/weather for open track, dense settlement, approach, dwell,
  departure, rain, tunnel, pause and the busiest stop.
- [ ] **5.2 Cold/warm statistics:** report cold startup separately; warm each
  case, alternate baseline/candidate three times, and report median plus
  worst pause. Capture stage p50/p95/max, CPU/frame, RSS and cache occupancy.
- [ ] **5.3 Stage attribution:** time simulation, world queries, projection,
  sprites, post, encoding and output independently. Compare headless,
  terminal and browser; count missed and duplicate presentations.
- [ ] **5.4 Worker comparison:** compare default two workers and explicit
  overrides at a fixed playback rate; record uncapped throughput separately.
- [ ] **5.5 Evidence:** save raw samples, machine metadata, command lines and
  summary in `target/plan-review/performance/`; no performance target is
  considered passed without a named host and measured result.

### Optimization order

1. Remove repeated layout calculations and unnecessary allocations first.
   Reuse buffers across frames and compare allocations per station visit.
2. Cull outside the active aperture and behind verified opaque surfaces.
   Compare full frames before and after, including transparent windows,
   rain, moving trains and Director blends.
3. Cache measured expensive static work. Key by the inputs that affect it,
   bound memory, and exercise resize, clock, weather, region and seed changes.
   Compare cold and warm pixels. Discard caches that cost more than they save.
4. Simplify subpixel detail only where profiling justifies it. Review P4
   clips for changes in visual quality. Measure terminal transfer volume
   and browser canvas cost independently.
5. Check idle behavior. Pause, hide, resize, resume and switch views.
   Avoid redrawing unchanged frames while keeping input responsive.

- [ ] **5.6 Buffer reuse:** profile allocations and repeated station layout
  work; retain a before/after allocation or CPU measurement.
- [ ] **5.7 Visibility:** cull only outside the active aperture or behind
  proven opaque masks. Pixel-compare transparent windows, rain, trains and
  Director blends against uncullled output.
- [ ] **5.8 Cache:** add only measured wins. Bound cache memory and compare
  cold/warm output after resize, time, weather, region and seed changes.
- [ ] **5.9 Detail/output:** simplify only measured subpixel work; separately
  measure terminal transfer bytes and browser canvas time.
- [ ] **5.10 Idle:** pause/hide/resize/resume/view-switch checks show low idle
  CPU and immediate input response with no stale frame.

Run the headless stage profile with a fresh output directory:

```sh
python3 scripts/profile.py --output target/plan-review/performance-YYYYMMDD
# Recheck one outlier with three cold and three warm runs:
python3 scripts/profile.py --case alpine-route --output target/plan-review/alpine-profile-YYYYMMDD
```

It records three cold and three warm samples each for open track, a dense
station, rain, an Alpine route and a Director blend. Its current timers separate
world load, scene sampling and full draw. They do not split projection from
sprite/post work and do not measure terminal or browser presentation; keep
those sub-items open until the native and browser hosts expose matching stage
timers.

### Proposed acceptance targets

| Measurement | Target | Verification |
| --- | --- | --- |
| Interactive cadence | Terminal targets 30 FPS, browser capped at 60 FPS | Count actual presentations on normal and high-refresh displays |
| Native generation plus encoding | p95 below 12 ms at 960×540 on the reference machine | Measure combined frame times directly, including dense stops |
| Delivered frame interval | p95 ≤ 36.7 ms at 30 Hz and ≤ 18.3 ms at 60 Hz | Investigate every gap over two frame periods under [S4](PLAN.md#s4-measure-delivery) |
| Paused native process | Average below 1% of one core over a quiet minute | Compare paused CPU with active playback and verify immediate resume |
| Long ride | No sustained growth after warm-up over 60 minutes | Compare equal intervals, cache limits, repeated visits and post-resize memory |

Record the reference machine with results. These targets require measurement.
A run on a shared machine is advisory. Accept a performance change when it
improves the measured bottleneck without a recurring hitch, memory leak or
unexplained replay difference.

## P6 · World diversity

Start after P3 site rules and P5 budgets are measured. Add one feature
family per review so a changed route can be traced to its cause.

| Order | Feature | Placement rule | Acceptance case |
| --- | --- | --- | --- |
| 6.1 | Regional stop hierarchy | Relate halt, village, town and major stations to settlement size and route connections | Compare several consecutive legs and flag isolated major hubs or repeated layouts |
| 6.2 | Freight district | Reserve sidings, yard access, warehouses and loading clearances together | Passing train clears the passenger platform and freight never intersects a crossing |
| 6.3 | Port or fishing village | Align docks to navigable water and connect inland access | Compare from train and boat, including bank support and clear sailing paths |
| 6.4 | Mountain route | Choose viaduct or tunnel from terrain and span requirements | Replay deck, portal and valley transitions from cab and side views using P2 checks |
| 6.5 | Seasonal variants | Vary foliage, snow cover and light without moving permanent landmarks | Compare the same route across seasons, reopen a saved moment and verify the recorded season |
| 6.6 | Rare landmarks and long transitions | Use stable regional placement, spacing and visibility constraints | Report occurrence counts, repeated silhouettes and longest quiet interval across the sweep |

For every family add a generation identity, explicit placement/reservation
rule, forced fixture and nearby negative control. Add a natural-seed sweep,
save/restore coverage if the feature affects persisted state, and a compact
report with occurrence, clearance, replay and visual capture paths.

- [ ] **6.1a Hierarchy data:** classify stops by local settlement density,
  transfer links and service count; avoid isolated major hubs.
- [x] **6.1b Hierarchy visuals:** make halt/village/town/major silhouettes
  distinguishable and stable across consecutive legs.
- [ ] **6.2a Freight siting:** reserve siding, yard access, warehouses and
  loading clearance together; passenger platform remains clear.
- [ ] **6.2b Freight motion:** passing train clears platforms/crossings in
  both directions with deterministic replay.
- [ ] **6.3a Port siting:** docks meet navigable water and connect inland;
  piles, bank supports and boats share the same water geometry.
- [ ] **6.3b Port travel:** compare train and boat views; reject obstructed
  sailing paths and unsupported piers.
- [x] **6.4a Mountain route:** choose viaduct/tunnel from terrain/span needs;
  portals, decks, abutments and valley grades meet P2 continuity bounds.
- [x] **6.4b Mountain replay:** cab and side views pass at both ends, after
  seek, eviction and save/restore.
- [ ] **6.5a Seasons:** seasonal foliage/snow/light do not move permanent
  landmarks or alter collision/path geometry.
- [ ] **6.5b Season persistence:** same saved moment restores season and
  image; adjacent-season transitions do not pop.
- [x] **6.6a Landmark spacing:** stable regional placement avoids repeated
  silhouettes and protected-view conflicts across natural seeds.
- [ ] **6.6b Long transitions:** report forced and natural occurrence counts,
  longest quiet interval, nearby negative control and replay links.

**Finish** each family with a forced example, a naturally occurring seed,
a nearby negative control and a compatibility decision. Record changes to
generation, save data or shared links under [W4](PLAN.md#w4-release-and-compatibility).
Keep the existing four regions as the first proving ground.

Use the 100-seed-per-region sweep as the common natural-seed baseline:

```sh
python3 scripts/world_review.py sweep --count 100 --output target/plan-review/journey-sweep
python3 scripts/world_review.py replay-sweep target/plan-review/journey-sweep/ranking.json --world cyberpunk --seed 31 --output target/plan-review/journey-cyberpunk-31
```

## Final review

Run the [release checks](NEXT.md#release-checks) from the candidate revision.
Review two consecutive legs per world on both reference seeds. Include
Shore cycling, lookout, transfers and reboarding as controls. Record physical
playback and optional listening separately from automated runs. For each
priority list completed cases, failures, skipped checks, replay locations,
measured results and the decision in [REVIEW.md](REVIEW.md).
