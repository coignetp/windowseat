# Journey, landscape and performance

[Roadmap](PLAN.md) · [Station overhaul](STATIONS.md) · [Current queue](NEXT.md)

P2–P6 continue the ride beyond the platform. Collect P5 measurements with
the first P0 captures and repeat them after every iteration. The dedicated
optimization pass follows the denser scenes so it can address measured costs.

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

Use P1 entrances as fixed destinations. Keep the [existing opening review](NEXT.md#explain-two-openings)
available throughout. The following order prevents decorative detail from
covering a missing path or unsupported building.

1. **Map the approach.** Export both sides of two consecutive stops per
   region. Mark track, platform, water, slopes, roads, parcels, access paths
   and protected views. Compare the same stretch from a moving train and a
   fixed lookout. Save the longest empty and most crowded intervals.
2. **Connect the settlement.** Link entrance to street or trail. Place
   buildings along reachable frontages and cluster services near larger
   stations. Reject footprints crossing tracks, water or existing buildings.
   Test path connectivity and collision bounds across chunk edges.
3. **Shape the outskirts.** Reduce building density gradually. Align field
   edges, fences, hedges and service paths with parcels. Derive vegetation
   patches from soil and exposure. Compare an approach, a village edge and
   open country from both directions of travel.
4. **Repair transitions.** Blend bank height, ground cover and materials
   across river, coast, mountain and settlement boundaries. Check bridges
   at both ends, water under boats, slope contact and seam replay after
   eviction. Keep station ramps and crossings clear.
5. **Protect the view.** Rank repeated arrangements and uninterrupted
   blockages across seeds. Inspect the Komorebi bay at 413.35–415.67 s
   and Cyberpunk 31 near 2382.452 s. Compare the map, projected mask and
   visible image before moving a subject. Preserve justified occlusion.

**Finish** when every sampled entrance is connected, required footprints
are supported, and changed scenic intervals have an explicit before/after
decision. Report longest gaps and repeat counts by region. Review examples
of both extremes before setting a numerical repetition limit.

## P4 · Textures and atmosphere

Use the same pose, weather and light for each before/after pair. Change one
material family at a time. Review both stills and moving clips at 320×180
and 480×270. Keep 960×540 as a separate performance stress case.

| Order | Implementation | Check in motion |
| --- | --- | --- |
| 4.1 Ground | Separate soil, grass clumps, gravel and ballast by scale and color. Anchor patterns to world coordinates and reduce fine detail with distance | Compare a slow approach with full speed. Look for crawling stones, moiré and a visible detail cutoff |
| 4.2 Buildings and foliage | Vary roof courses, boards, masonry, bark, crown outlines and weathering with stable object keys | Revisit after a cold seek. Track roof edges and distant trees for flicker or sudden pattern changes |
| 4.3 Contact and light | Attach shadows to feet, posts, benches and eaves. Use the P0 anchors for lamp pools. Reserve contrast for the sign and edge | Check noon, dusk, night and fog. Inspect overlapping lamps and daylight reflections |
| 4.4 Water and rain | Separate water ripples, reflections and wakes. Add wet paving, eave runoff and sheltered dry patches | Track the ferry, canal gap and Market lettering in clear weather and rain. Check that reflections end at material boundaries |
| 4.5 Distance and time | Tune haze by depth, preserve ridge separation, then grade dawn, sunset and nighttime palettes | Watch continuous transitions and compare Alpine 24 at 1830.996 s with a daylight lake. Check that highlights retain shape |

**Finish** with paired clips and stills for every region. Record visible
shimmer, readability and subject continuity using [G3–G5](GRAPHICS.md).
Investigate abrupt frame changes with layer masks. Document intentional
changes to color and texture separately from world geometry changes.

## P5 · Performance and resources

### Measurement protocol

- [ ] Record revision, hardware, host, resolution, refresh rate, worker count
  and power mode. Use release builds and identical seeds, times and weather.
  Cover open track, dense settlement, approach, mid-dwell, departure, rain,
  tunnel transition and paused playback. Include the busiest major station.
- [ ] Measure cold startup separately. Warm up each case, alternate baseline
  and candidate at least three times and report median run results plus
  worst observed pauses. Collect p50, p95 and worst frame by stage, CPU
  time per rendered frame, resident memory and cache occupancy.
- [ ] Separate simulation, world queries, projection, sprite drawing, post
  effects, encoding and output. Compare headless generation with terminal
  writes and browser presentation. Count skipped and duplicated frames.
- [ ] Compare the default two native workers with an explicit override at
  the same playback rate. Keep uncapped throughput as a separate diagnostic.
  The [earlier measurements](REVIEW.md) exclude terminal display cost.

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

### Proposed acceptance targets

| Measurement | Target | Verification |
| --- | --- | --- |
| Interactive cadence | Terminal targets 30 FPS, browser capped at 60 FPS | Count actual presentations on normal and high-refresh displays |
| Native generation plus encoding | p95 below 12 ms at 960×540 on the reference machine | Measure combined frame times directly, including dense stops |
| Delivered frame interval | p95 ≤ 36.7 ms at 30 Hz and ≤ 18.3 ms at 60 Hz | Investigate every gap over two frame periods under [S4](SCENE.md#s4-measure-delivery) |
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

**Finish** each family with a forced example, a naturally occurring seed,
a nearby negative control and a compatibility decision. Record changes to
generation, save data or shared links under [W4](WORLD.md#w4-release-and-compatibility).
Keep the existing four regions as the first proving ground.

## Final review

Run the [release checks](NEXT.md#release-checks) from the candidate revision.
Review two consecutive legs per world on both reference seeds. Include
Shore cycling, lookout, transfers and reboarding as controls. Record physical
playback and optional listening separately from automated runs. For each
priority list completed cases, failures, skipped checks, replay locations,
measured results and the decision in [REVIEW.md](REVIEW.md).
