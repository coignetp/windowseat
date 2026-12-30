# Implementation queue

## Next train milestone

**Next implementation is T5.** T1 through T4 are implemented. Keep the
Camera 2 opening checks and regional train comparisons in the regression
suite while prototyping curves. Human playback review remains open.

Use generation 4 at `19d4441` as the comparison build. Retain the silent
default, timetable, Camera 1 framing and 30 FPS terminal / 60 FPS browser
limits. The [240 station visits](REVIEW.md#p0p2-station-and-train-completion--2026-12-30)
are the stop regression suite. Record visual decisions separately.

| Order | Priority | First reviewable result | Dependency |
| --- | --- | --- | --- |
| [T0](#t0) | Highest | Camera 2 with depth, responsive light and movement during braking | Existing Carriage and timetable |
| [T1](#t1) | High | A complete passing train with correct end lights | Existing bridge encounter |
| [T2](#t2) | High | Four distinct regional trains, inside and out, with a working stop panel | T0 interior and T1 car roles |
| [T3](#t3) | Implemented | Follow one oncoming train from Driver to Window | T1 bounds and verified track clearance |
| [T4](#t4) | Implemented | One connected freight siding with a slow shunting movement | T3 traffic and site access |
| [T5](#t5) | Route feature | Occasional left and right turns visible from the seat, cab and exterior | Prototype on an existing bend after T0, integrate with T3 and T4 before rollout |

Profile before T0 and after each change. Keep one unaffected control per
patch. For every milestone record the seed, region, clock, weather, camera,
journey interval, revision, before/after captures and decision in
[REVIEW.md](REVIEW.md). All items below are planned.

### Delivery sequence

Each row ends in a reviewable change. Keep geometry, artwork and scheduling
edits separate so a failed replay identifies the responsible change.

| Step | Work | Evidence before moving on |
| --- | --- | --- |
| 1 | T0.1 in daylight with motion disabled | Compare two seat compositions at the same tick and keep the clearer one |
| 2 | T0.2 motion, then T0.3 lighting | Isolate each effect against the chosen composition, then watch T0.4 |
| 3 | T5.1 camera experiment on existing track | Save two bend clips and a straight control. Use the findings to design T1 car geometry |
| 4 | T1 bounds and lamps, then T2 artwork and panel | Prove complete car visibility before changing silhouettes. Recheck all six doors |
| 5 | T3 single passing loop | Replay the same meeting from the cab, passenger seat and exterior |
| 6 | T4 parked yard, then shunting | Reject unsuitable sites before enabling movement |
| 7 | T5.2–T5.4 generated turns | Recheck T0 motion, T3 traffic, T4 clearances and existing saves on candidate routes |

### Reference journeys

Times below are rounded journey seconds from the local generation 4
[events exporter](examples/world_review.rs). Use full precision from
the event JSON for assertions. Re-resolve the events after schedule or
generation changes. These times assume a fresh ride with no boarding offset.

| Region and seed | Moment | What to compare |
| --- | --- | --- |
| Komorebi 1984 | Cruise 181–193, then braking from 515.105, Hinode Harbor 540.105–578.257, acceleration through 603.257 | Seat perspective, braking direction, stationary props, departure |
| Cyberpunk 1985 | Market Station 597.456–628.279, midpoint 612.867 | Rain, lamp reflections, panel text and platform activity |
| Nordlys 1984 | Bend center 1048.273, short tunnel 1074.992–1081.197 | Positive track offset, quick light change and glass clipping |
| Nordlys 1984 | Bend center 5308.855, long tunnel 5337.079–5369.856 | Same offset direction, sustained cabin light and exit |
| Nordlys 1985 | Bend center 3862.365, short tunnel 3891.318–3898.043 | Negative track offset, opposite-side control for 1984 |
| Komorebi 6 | Crossing between water controls at 420.6 and 428.6 | Left and right frame edges, water recovery and car order |

For the rainy Market clip, start the clock at 1074.853 minutes so the
midpoint falls at 22:00, matching [station review](tests/station_review.py).
Use a 09:00 start for clear Komorebi. For Nordlys set the starting clock
to `(target_minutes - 0.4 × tunnel_midpoint_seconds) mod 1440` for paired
09:00 and 22:00 storm captures.

```sh
cargo build --release --locked --example world_review
target/release/examples/world_review events 1984 komorebi clear 1
target/release/examples/world_review events 1985 cyberpunk rain 1
target/release/examples/world_review events 1984 nordlys storm 1
target/release/examples/world_review events 1985 nordlys storm 1
```

[Existing capture tools](CONTRIBUTING.md#isolated-world-review) provide
manifests, layer masks, frame differences and replay. Add the cabin masks,
traffic diagnostics and curve statistics below with their respective
milestones. The existing water sweep does not measure them.

<a id="t0"></a>

### T0 · Rebuild Camera 2 around the passenger seat

The [interior](src/views.rs) mirrors the seats and curtains, draws fixed
table props and moves the curtain hem by one pixel on a timer. The
[renderer](src/render.rs) already moves scenery behind the glass and adds
rain and reflections. The missing cues are depth, changing light on surfaces
and a response to the train's motion.

#### T0.1 · Establish the view from one seat

- [x] Establish the existing aperture on a solid-color backing and retain
  checks for glass corners and frame boundaries.
- [x] Break the mirrored seat pair into a broad near seat and a narrower
  far seat. The sill and table now lead toward the right side of the view.
- [x] Keep the 84–396 pixel clear opening intact and place the table,
  cup, curtains and seats below or beside the landscape aperture.
- [x] Replace mirrored seat assertions with foreground, opening and
  deterministic sampled-frame checks in [checks](src/checks.rs).

**First design decision.** Compare a near seat on the left with the same
seat on the right, keeping the landscape direction, sign positions and
clock identical. Use the [Carriage look-ahead](src/projection.rs) on the
approach. Check the first and last visible sign frames in both versions.
Pick the composition with the longer clear view. If tied, prefer the one
that keeps the horizon readable at 320×180.

**Measure the opening.** Draw the cabin over two contrasting solid colors
with weather, reflections and lighting effects disabled. Count the pixels
where the background survives, and compare the uninterrupted center span
at the horizon and sign height. Save the smallest opening during curtain
travel. Mark fixed points at both sill corners, the table edge and cup base.
Compare geometry masks separately from shadows and color changes.

#### T0.2 · Make motion come from the train

- [x] Carry sampled train acceleration and jerk through [Scene](src/scene.rs)
  into a bounded, stateless cabin response. The result is identical for
  direct seeks and continuous playback.
- [x] Keep the frame, table and cup base fixed. Add restrained free-end
  curtain movement and a braking-responsive hanging cup chain. Retain the
  existing scenery suspension as the only view translation.
- [x] Verify deterministic, finite and bounded response, zero movement at
  rest, and opposite response under acceleration and braking.
- [ ] Human review the motion through a full braking, dwell and restart at
  1×. Confirm it reads as inertia and does not compete with scenery.
  Reserve lateral response for the signed curvature supplied by T5.

**Motion inputs.** [Journey](src/transport.rs) already provides acceleration
and jerk. Pass the sampled values through [Scene](src/scene.rs) to
[animation](src/animation.rs). Use train time for mechanical motion and
the ride clock for lighting. Use the same sampled pose on both sides of
a Director blend. Avoid accumulating state across frame draws.

| Moment | Strap and curtain | Drink | Check |
| --- | --- | --- | --- |
| Cruise | Slight distance-driven vibration at the free ends | Nearly level | No synchronized metronome effect |
| Braking | Strap tips forward, heavier cloth follows | Surface rises toward the front | Opposite direction on acceleration |
| Dwell | Come to rest after the final response | Level by mid-dwell | Compare two settled masks while platform actors continue |
| T5 bend | Strap deflects toward the outside of the curve | Higher at the outside edge | Mirror the bend and verify the response reverses |

#### T0.3 · Let the outside light reach the seat

- [x] Add a translucent exterior-light pass over the sill and table.
  Strength follows sunlight, cloud cover and night glow. It is clipped to
  opaque cabin surfaces and does not tint scenery through the glass.
- [x] Keep reflections and rain in the glass pass before drawing cabin
  furniture. Existing tunnel light loss reaches the carriage surface pass.
- [x] Retain upholstery seams, wood edges and cup highlights as details
  anchored to their surfaces.
- [ ] Human review the brightest exit, rainy night and tunnel at 1×.
  Confirm the glow stays soft and details remain readable at 320×180.

**Layer order.** Apply scenery suspension inside the opening first. Composite
weather and reflections through the glass mask. Draw the opaque sill, wall
and furniture over it, then apply light only to the surfaces it reaches.
Check the deepest curtain fold, window corners and the cup rim at dusk.
Keep the T2 panel outside the glass mask. Capture short layer comparisons
with each effect disabled to locate leaks.

#### T0.4 · Accept a full ride in Camera 2

| Case | What to watch at 1× | Automated check to add |
| --- | --- | --- |
| Komorebi 1984, clear 09:00, cruise | Seat depth, readable landscape, no repetitive whole-frame bob | Compare fixed frame anchors and moving prop masks at 30/60 Hz. Capture: [12-second replay](target/plan-review/t0-komorebi/index.html) |
| Same leg, approach through departure | Changes in inertia, settled dwell, station name in view | Sample braking, arrival, mid-dwell, latch and restart using timetable times |
| Cyberpunk 1985, rainy night | Lamp reflections, readable platform and dry upholstery | Check glass clipping and stable sign anchors |
| Short and long tunnel fixtures | Gradual loss and return of sunlight | Seek both ways, compare at each portal and pause inside |
| Director and manual takeover | Same seat and prop poses after returning to Camera 2 | Compare identical timestamps before and after a camera switch |

Start with these **before** captures. Repeat each at 320×180 and 480×270,
then replay the saved manifests after each visual change. Use the station
exporter for exact arrival and departure times.

```sh
python3 scripts/world_review.py run quiet --world komorebi --seed 1984 --camera carriage --around 187 --seconds 12 --fps 30 --size 480x270 --stage motion
python3 scripts/world_review.py run arrival --world komorebi --seed 1984 --camera carriage --seconds 2 --fps 30 --size 480x270 --stage motion --passes
python3 scripts/world_review.py run station --world cyberpunk --seed 1985 --camera carriage --minutes 1074.853 --weather rain --seconds 12 --fps 30 --size 320x180 --stage motion
```

Accept T0 after the [first ride](RIDE.md#first-ride) in Carriage at 1×.
Record whether the cabin feels occupied, whether movement distracts from
the view and when the station first becomes readable. Compare Camera 1
with its original frames to catch accidental changes to shared glass effects.

<a id="t1"></a>

**Implementation evidence.** Completed the composition, sampled motion and
surface light code. `cargo test --locked` passed 123 library tests, 17
binary tests and 8 experience tests. The 12-second Komorebi capture ran
360 frames at 30 Hz in 3.051 s. Its report is under
`target/plan-review/t0-komorebi/`. Automated checks establish deterministic
motion and preserve the opening. The 1× checks in T0.2 and T0.3 still need
a human viewing decision before T0 is fully accepted.

### T1 · Keep every car visible until it leaves

- [x] **Reproduce.** The previous draw cutoff accepted center pixels
  from −190 through 689. [Car centers](src/boarding.rs) extend 41 m in
  each direction. At [560 / 170 pixels per meter](src/projection.rs),
  that is 135 px plus [67 px of body](src/views.rs) on either end.
  At −191 the right edge can still reach x=11 on the 480 px canvas.
  Compare against an unculled draw at both edges. Check the visible
  pixels after masks and scaling before judging the impact at 1×.
- [x] **T1.1 · Bounds.** Project both ends of each body using the same
  rounding as [the artwork](src/views.rs). Include couplers, roof gear and
  light pixels. Union the rectangles and skip only when the whole train
  misses the drawable area. Expose bounds in the review output.
- [x] **T1.2 · Verify clipping alone.** Move the train center from −220
  through 700 in one-pixel steps on the internal canvas. Compare against
  the always-drawn reference with identical artwork. Require zero pixel
  differences. Retain the last partial car and first fully empty frame
  on both edges. Repeat after downsampling and through the cabin mask.
- [x] **T1.3 · Direction.** Keep physical car indices stable. Derive which
  end leads from signed travel along the track, including the scheduled
  service direction at rest. Draw white lamps at the exposed leading end
  and red lamps at the exposed trailing end. Leave coupled ends dark.
- [x] **T1.4 · Visual regression.** Reverse service direction at the same
  position and compare lamp masks by car. The two ends must swap colors
  without changing door indices, passengers or wheel contact. Check day
  and night with a stationary and moving observer. Recheck Komorebi 6
  water controls and compare 30/60 Hz crossing frames at both sizes.

**[Verification evidence](REVIEW.md#t1-passing-train).** The renderer and
review trace share half-open bounds based on rounded car centers, a 67 px
half-body and a 3 px right coupler. At integer centers the train intersects
the canvas from −204 through 681. The old cutoff lost 14 positions on the
left and performed eight unnecessary draws on the right.

Start with these existing captures around the Komorebi crossing. Repeat with
the other size and rate for each camera. Use the same manifest after edits.

```sh
python3 scripts/world_review.py run quiet --seed 6 --around 424.6 --seconds 10 --camera exterior --size 480x270 --fps 60 --stage motion --passes
python3 scripts/world_review.py run quiet --seed 6 --around 424.6 --seconds 10 --camera window --size 320x180 --fps 30 --stage motion
```

<a id="t2"></a>

### T2 · Give the passenger train an identity

Use one regional design for the exterior and T0 cabin. These are starting
art directions. Compare adjacent regions at the same clock and weather.

| Region | Exterior silhouette and finish | Interior details |
| --- | --- | --- |
| Komorebi | Rounded cab, sage panels and cream stripe | Wood sill, woven seats and brass lamp rims |
| Cyberpunk | Angular cab, dark glazing and cyan trim | Brushed metal, dark fabric and recessed lighting |
| Alpine | Red end panels and compact roof equipment | Pale timber, wool upholstery and luggage rack |
| Nordlys | Blue steel sides and insulated window surrounds | Deep blue seats, thick seals and amber lamps |

- [x] **T2.1 · Shared design.** Give each region one set of body, trim,
  upholstery, lamp and glass colors. Select window occupancy from stable
  train, car and window keys. Check that revisiting a carriage or changing
  cameras preserves the same pattern and that adjacent cars can differ.
- [x] **T2.2 · Pilot pair.** Draw Komorebi and Cyberpunk in silhouette
  first, then add trim, interior materials and lighting. Overlay T1 bounds,
  all six door centers and wheel contacts. Extend bounds if the cab or
  roof changes. Review both trains at 320×180 with names hidden.
- [x] **T2.3 · Stop panel.** Fit a quiet, fixed panel above the glass in
  Carriage. Use [station names](src/transport.rs) and [boarding phases](src/boarding.rs).
  Support two lines and accented glyphs such as Mürren and Brücke. Check
  every generated name combination plus named stations at the smaller size.
  Keep reflections, scrolling and flashing off the panel.

Let A and D be the exact arrival and departure. Derive display state from
the sampled visit and timetable. Use the existing phase transitions as
the source of truth. The seconds below describe the current implementation.

| Interval | Panel name | Door indication |
| --- | --- | --- |
| Cruise before A | Upcoming stop until arrival | Closed |
| A to A + 0.8 s | Arrived station | Opening on served doors only |
| A + 0.8 s to D − 1.8 s | Arrived station | Open through alighting, waiting and boarding |
| D − 1.8 s to D − 1 s | Arrived station | Closing |
| D − 1 s to D | Arrived station | Latched |
| From D | Next destination | Closed |

- [x] **T2.4 · Boundary checks.** Sample one tick before, at and after
  each transition at 30 and 60 Hz. Include a short halt, long dwell and
  inactive door. Seek backward through departure, pause and reboard with
  a nonzero train offset. Require one destination change at D and agreement
  with the HUD and exterior door signals.
- [x] **T2.5 · Complete the set.** Add Alpine and Nordlys. Compare all
  four interiors and exteriors in daylight, rainy night and tunnel exit.
  Record pairs that are hard to distinguish and revise silhouettes first.
  Repeat the station matrix and T0 opening checks.

<a id="t3"></a>

### T3 · Follow an opposing train from cab to window

- [x] **T3.1 · Find a legal meeting.** Sample both routes through each
  [bridge loop](src/world/railway.rs). Mark where the tracks separate
  enough for the full car envelopes. Exclude the converging ends. Reject
  a loop that fits the engines but leaves either tail on a shared turnout.
- [x] **T3.2 · Schedule the meeting.** Derive entry and clearance times
  for both trains from their leading and trailing ends. Reserve each
  shared section until the tail clears. Keep the passenger timetable
  fixed. Resolve competing candidates by stable site ID and skip conflicts.
  Verify identical results with the candidate list reversed.
- [x] **T3.3 · Sample one encounter.** Use a [shared encounter](src/traffic.rs) with service ID, route, direction, time,
  occupied sections and positions of each car and axle. Sample these
  independently of camera and visibility. Keep the same ID across a chunk
  boundary and after cache eviction.
- [x] **T3.4 · Draw the approach.** Draw [projected positions](src/render.rs). Start with the nose in
  Driver, add foreshortened cars, then follow the tail through Carriage,
  Window and Exterior. Check depth against poles, bridge edges and portals.
  Use a stationary diagnostic observer to separate camera and train motion.

| T3.5 case | Evidence to retain | Failure condition |
| --- | --- | --- |
| Natural meeting | First visible nose, closest pass, last tail and turnout clearance | Pop-in, duplicate service, reversed car order or unsupported wheels |
| Too-short loop | Usable length and rejected train footprint | Partial spawn or a tail on the shared track |
| Conflicting times | Section IDs and both occupancy intervals | Simultaneous conflicting occupancy or passenger delay |
| Empty nearby route | Same clock and weather with no meeting | Stray lamps, car pixels or reserved track |
| Seek and camera switch | Same service and axle coordinates at shared ticks | Camera-dependent schedule or discontinuity |

- [ ] **T3.5 · Accept the encounter.** [Automated checks and sampled controls](REVIEW.md#t3-oncoming-train) passed. Watch one uninterrupted
  Driver → Window → Exterior switch at 1×. Save the first disagreement
  with its train, track, world position and projected bounds.

<a id="t4"></a>

### T4 · Pilot one freight siding

- [x] **T4.1 · Select the site.** Apply [P3 access and P6 freight
  rules](JOURNEY.md). Reject disconnected roads, unsupported ground,
  excessive grades and overlap with passenger platforms, crossings or
  protected views. Rank surviving sites by usable siding length and road
  access. Break ties with stable site keys. Record rejected candidates.
- [x] **T4.2 · Reserve the layout.** Place the turnout, siding, buffer,
  loading apron, warehouse and road connection together. Verify the track
  reaches the turnout and the road reaches the apron. Walk the passenger
  entrance route and check all six boarding areas. If any check fails,
  discard the entire site and verify no orphan props or reservations remain.
- [x] **T4.3 · Review a parked train.** Draw a locomotive, a boxcar and a
  low flat wagon. Keep wheels on the siding and cargo inside the reserved
  clearance. Pair a forced yard with the same approach without the yard
  in Driver, Carriage and Exterior. Check the station name stays readable.
- [x] **T4.4 · Move one train.** Use T3 reservations and absolute journey
  time. Verify each state below by direct seek and uninterrupted playback.

| State | Entry condition | Required observation |
| --- | --- | --- |
| Parked | No scheduled move | Wheels stationary and passenger track clear |
| Held | Any section of the proposed move is occupied | Entire rake stays put until a valid slot |
| Pulling forward | Route reserved through the planned stop | Locomotive and wagons accelerate together, couplings stay connected |
| Braking | Remaining distance reaches the planned braking distance | Speed falls smoothly, leading end stays short of the buffer |
| Loading | Stopped beside the apron | Release only vacated sections, retain occupancy beneath the wagons |

- [x] **T4.5 · Natural placement.** Retain one natural seed and a nearby
  rejected site. Sweep 100 seeds per region for occurrence, distances
  between yards, repeated layouts, unsupported geometry and conflicts.
  Review the closest pair and busiest approach. Compare stop times, saves
  and shared links before expanding beyond the pilot.

<a id="t5"></a>

### T5 · Let the train turn occasionally

The [railway](src/world/railway.rs) already provides a small lateral bend
on canyon approaches. [Train heading](src/simulation.rs) follows its slope,
but [side cameras](src/projection.rs) face a fixed 90° and the exterior
artwork places cars along a horizontal line. Use that bend to prove the
camera and wheel geometry first. Then add longer, occasional left and right
curves where the terrain allows them.

#### T5.1 · Prototype and choose the rhythm

- [ ] Pin a canyon approach, a straight control and a forced curve in each
  direction. Capture entry, maximum curvature, midpoint and exit. Plot
  distance, heading and curvature beside the frames.
- [ ] Start by trying one noticeable turn every 3–6 minutes of cruise,
  with 8–20 seconds of turning and a 4–10° change of heading. These are
  tuning ranges. Compare a subtler and a stronger version at normal speed.
  Keep long straight stretches and avoid regular left-right oscillation.
- [ ] Vary the length of the straight after a turn before easing back toward
  the corridor. Prefer a shoreline, hillside or valley as a reason to bend.
  Skip a turn when space is tight. Keep the route automatic.

**First experiment.** In Nordlys, compare the two short-tunnel bends in
[the reference journeys](#reference-journeys). The current alignment spans
500 m on either side of the bend center. Its slope is zero at the center,
so a single screenshot there misses the change of heading. Sample both
sides at 100 m intervals using `transport::leg_time_at`. Compare the
existing fixed side view with the track normal at identical travel times.
Keep the straight section immediately after the bend as the control.

#### T5.2 · Generate a continuous track

- [ ] Seed curve candidates by leg and stable site key. Reserve the entire
  swept envelope including car overhang, poles and parallel lines. Keep
  platforms, turnouts, yards, crossings, bridges and tunnel mouths straight
  in the first version. Reject conflicts with buildings, water and grades.
- [ ] Join straights with smooth transitions in position, tangent and
  curvature. Generate the same curve from either adjacent chunk. Sample
  both rails at constant gauge along the local normal. Space sleepers,
  poles and bogies by distance along the track.
- [ ] Map timetable progress to arc length and back. Keep station anchors,
  stop times and zero speed at dwell. Measure actual speed and lateral
  acceleration through entry and exit. Reject curves that force speed
  jumps or break the existing braking profile.
- [ ] Compare generation 4 saves, links and recordings before rollout.
  If seeded geometry changes, follow [W4](PLAN.md#w4-release-and-compatibility)
  and record the generation and migration decision.

**Geometry decisions to settle before rollout**

| Decision | Proposed implementation | Proof |
| --- | --- | --- |
| Travel distance | Build a monotone table of centerline distance against route x per leg. Use total path length for the scheduled speed profile | Round-trip distance → x → distance at seams and braking boundaries. Report peak speed change against the straight leg |
| Train orientation | Sample front and rear bogies along that table, then derive each car’s angle from their positions | Compare axle contact and coupler separation at maximum curvature, including when cars straddle a seam |
| Side view | Share the local tangent and normal across terrain, sprites, poles, glass and panorama projection | Track a near pole and distant ridge through entry and exit. Check heading wrap in both directions |
| Cabin forces | Use signed lateral acceleration, speed squared times curvature, in the T0 response | Double speed on a forced curve and check the input quadruples before visual limits. At rest it must vanish |
| Fallback | Discard the whole candidate when clearance or timing fails | Compare the rejected leg with its original straight control, including adjoining chunks |

#### T5.3 · Carry the turn through every camera

| Camera | Implementation | Reject if |
| --- | --- | --- |
| 1 · Window | Follow the local track normal and let near poles sweep past the distant landscape | Scenery reverses, horizon jumps or glass rotates |
| 2 · Carriage | Use the same outside heading and feed signed lateral acceleration into T0 strap and liquid motion | Cabin tilts as a flat image or props slide off the table |
| 3 · Driver | Aim along the tangent and project the rails toward the bend ahead | Rails kink at a seam or the cab cuts across the track |
| 4 · Exterior | Place each car from its two bogie positions and project couplers between adjacent ends | Wheels leave rails, cars overlap or gaps open |
| 5 · Landscape | Keep distant landmarks stable as the foreground rotates | Panorama snaps or repeats at a heading wrap |
| 6 · Director | Hold one shot through the first showcase turn and test manual takeover | A cut hides the turn or resets the pose |

#### T5.4 · Verify and tune

- [ ] Run left, right, straight, seam and rejected-site fixtures. Compare
  world, scene and pixels at shared 30/60 Hz times, after reverse seek,
  cache eviction, pause, save/restore and reboarding. Include an opposing
  train on a nearby straight and a freight approach as clearance controls.
- [ ] Sweep 100 seeds in each region. Report accepted and skipped turns,
  left/right counts, gaps in cruise minutes, peak curvature and lateral
  acceleration, minimum clearance and worst wheel-to-rail error. Attach
  the tightest turn and longest straight for review.
- [ ] Watch two consecutive legs in Carriage and Driver. Repeat the
  strongest turn in Exterior at both sizes. Record whether the direction
  is clear, the frequency feels natural and the horizon is comfortable.
  Recheck the station matrix and profile the busiest curve before rollout.

### Completion record

Keep implementation, automated verification and normal-speed viewing in
separate columns. A capture documents what to inspect. Only mark a viewing
complete after someone watches the named interval. Replace pending cells
with links to [review entries](REVIEW.md) as evidence becomes available.

| Milestone | Implementation | Automated verification | 1× review |
| --- | --- | --- | --- |
| T0 | Planned | Pending · cabin masks and motion | Pending · Hinode and rainy Market |
| T1 | Implemented | [Bounds, lamps, water and frame parity](REVIEW.md#t1-passing-train) | Komorebi 6 sampled, human 1× viewing pending |
| T2 | Implemented | [Names, phases and 240 visits](REVIEW.md#t2-regional-trains) | Four pairs sampled, human 1× viewing pending |
| T3 | Implemented | [Turnouts and frame comparisons](REVIEW.md#t3-oncoming-train) | 34 s replay generated, human 1× viewing pending |
| T4 | Implemented | [2,400 approaches, access, motion and replay](REVIEW.md#t4-freight-siding) | Alpine 24 sampled, human 1× viewing pending |
| T5 | Planned | Pending · geometry, schedule, sweep and replay | Pending · two legs and strongest turn |

For each change, compare the original build and candidate using the
[same manifest](CONTRIBUTING.md#isolated-world-review). Inspect the first
difference and identify the intended layer. Repeat on the same candidate
with cold caches and require exact output. For different frame rates,
compare matching journey timestamps directly. The manifest comparison
requires matching rates. After a generation change, compare station and
route data separately and record the migration decision.

### Performance and ride review

- [ ] Repeat the [Alpine profile](JOURNEY.md#proposed-acceptance-targets)
  and dense stop before changing the renderer. The [previous run](REVIEW.md#p3p5-roadmap-pass--2026-12-30)
  saw a 14.23 ms cold Alpine draw. Split projection, sprites and postprocessing
  and retain the slowest timestamp. Measure output separately. Optimize
  only a repeatable cost and compare identical frames before and after.
- [ ] Add turning, passing and Carriage cases to [the profiler](scripts/profile.py).
  Measure native generation plus encoding at 960×540 on the reference host
  against the proposed 12 ms p95. Current headless profiles stop at 480×270.
  Check live pacing and idle CPU separately.
- [ ] Watch the [first ride](RIDE.md#first-ride) through departure and a
  rainy Market Station visit at 1×. Record first distraction, timestamp,
  camera, control and decision in [REVIEW.md](REVIEW.md). Keep physical
  playback and listening open until observed.

Broader material work, ports, seasons and new landmarks follow this train
milestone. Keep the existing route and release checks below.

## Completed implementation · P0–P2

Generation 4 now has a shared station layout, four size variants, regional
station details, deterministic boarding, aligned train doors and track
geometry, eased braking, and short/long tunnel fixtures. The 240-case station
matrix passed; see the [completion record](REVIEW.md#p0p2-station-and-train-completion--2026-12-30).
The outstanding work in these priorities is normal-speed human review on
the reference display, recorded separately from automated verification.

```sh
cargo test --locked --release -- --include-ignored
python3 tests/review_sequences.py --stations matrix --output target/plan-review/stations-g4-matrix
```

- [x] **0.1** Capture exact timetable visits from approach through exit for
  both seeds in all regions. The matrix checks stop position and speed and
  samples 31 points across a three-second Window lettering interval.
- [x] **0.2** Share station layouts across scenery, platform, supports,
  projection, diagnostics and clearance checks. Generation 4 keeps the
  established stop anchors and has migration coverage.
- [x] **0.3** Verify footprints, access, doors, collisions and deterministic
  actor states across station sizes, regions and update rates.
- [x] **0.4** Export the full five-camera, two-size, three-lighting matrix;
  all 240 visits pass with no stop miss, sign drift or motion reversal.
- [x] **P1** Exercise all four layout sizes in all regions, natural size
  distribution, regional artwork and timed boarding/closing behavior.
- [x] **P2** Verify braking continuity, distance-based suspension, shared
  rail alignment and tunnel transitions in automated release checks.

## Remaining across the three streams

Complete the live route and display review listed below. Keep generation 4
and the 240-case report as the automated control while working through the
later P3–P6 items in [JOURNEY.md](JOURNEY.md).

| Priority | Verified so far | Still open |
| --- | --- | --- |
| P3 | Station footprints, bridge ends, bank continuity, supported objects and chunk replay have automated coverage. A 400-route sweep passed; Cyberpunk seed 31 has one 9-second sampled Window obstruction with a two-camera replay. | Entrance-to-service reachability report, density/quiet-interval ranking and explicit before/after decisions for every scenic extreme. |
| P4 | World-anchored texture replay, regional object variation, water clipping, wake continuity, wetness/snow transitions, station light pools and fixed station anchors have automated checks. | The complete paired-motion review for all material families, regions, sizes and weather/light cases. |
| P5 | Added cold/warm release profiles for load, scene sampling and full draw across five scenes. | Projection/sprite/post attribution, output-path timings, 960×540 target-host measurements, live cadence and 60-minute memory trace. |
| P6 | Station size hierarchy, bridge/tunnel route geometry, weather-driven snow variants and stable regional landmarks have automated coverage. | Freight yards and connected port infrastructure need implementation; season persistence and rare-landmark sweep need dedicated acceptance reports. |

## Explain two openings

Keep these scenes as controls for station changes and finish their visual
review during P3.

The [automated baseline](REVIEW.md#cross-stream-verification) covers
all four regions. Use the motion report's Anchors control to compare
the projected point with the visible ferry or sign. On Komorebi 1984
check the five interruptions between 413.35 and 415.67 s. On Cyberpunk
1985 check Market Station during dwell. Compare Alpine 24 at 1830.996 s
with a daytime lake before judging the night reflection.

Run from the repository root. The [runner](scripts/world_review.py) builds
its release example and prints a fresh directory per command. Defaults are
generation 4, 09:00, clear, Window, 320×180 and 30 Hz for these cases.

```sh
python3 scripts/world_review.py run bay --stage world
python3 scripts/world_review.py run bay --stage motion --passes
python3 scripts/world_review.py run quiet --stage motion
python3 scripts/world_review.py run quiet --world cyberpunk --seed 31 --around 2382.452 --seconds 24 --camera window --stage motion
python3 scripts/world_review.py run quiet --world cyberpunk --seed 31 --around 2382.452 --seconds 24 --camera landscape --stage motion
```

The last two commands center a continuous clip on the flagged interval.
Use [replay-sweep](CONTRIBUTING.md#isolated-world-review) for the original
one-second samples. Check clock and weather against the ranking before
comparing. Use the [ride checklist](RIDE.md) for uninterrupted playback.

- [ ] **G1** Watch both openings at 1×, including
  `target/plan-review/hosts/crossing-final-36.mp4`. Mark subject, reveal,
  blockage, recovery and quiet interval. Decide whether the 36 m Cyberpunk
  framing gives the canal enough room. Save annotations even if it stays.
- [ ] **W1** Attach maps, stable keys and support checks at entry, widest
  view and exit. Identify what remains between the observer and the water
  once the train passes.
- [ ] **S1** Attach the corresponding tracks, layer masks and cold-cache
  replay. Distinguish missing placement, clipped geometry and poor contrast.
- [ ] Record one decision per scene in [REVIEW.md](REVIEW.md). Assign the
  first reproducible issue to its stream and keep the other scene as a control.

## Close one complete journey

1. [W2](PLAN.md#world-generation-roadmap) checks bank, bridge and boat support. [S2](PLAN.md#scene-rendering-roadmap)
   compares the projected outline and wake at 30 and 60 Hz. [G2](PLAN.md#graphics-roadmap)
   reviews silhouette and material changes at both output sizes.
2. Make the smallest justified change. Replay the same manifest and inspect
   the earliest difference. If the scene already passes, retain the evidence
   and advance to the next unresolved case.
3. Watch Komorebi through the first departure on both reference seeds.
   Include a fixed lookout, a paused sample and the moving train. Keep a
   regression test for every corrected fault.

## Expand coverage

- [ ] W3 extends the 14 s Shore cases across more seams, checks repeated arrangements and reports
  route outliers. Match all eight corridor water fixtures to reviewed clips.
- [ ] S3 closes playback gaps. The [case file](tests/world_cases.json)
  already includes walk, drive, helm, cycle and lookout. Add blocked travel
  and reboarding to the runner after it can retain those actions.
- [ ] G3 and G4 complete the [route and weather review](RIDE.md#scenes-to-inspect).
  Log one opening, quiet interval, arrival, dwell, departure and Director
  cut per world and seed. Include the late Cyberpunk canal separately.

## Release checks

Build from the candidate revision. Use a fresh output directory for each
attempt and retain the paths printed by the smoke and review tools.

```sh
cargo test --locked
cargo build --release --locked
bash tests/release.sh
python3 tests/world_review_smoke.py
./scripts/build-wasm.sh
node tests/viewer.mjs
mkdir -p target/plan-review
review_dir=$(mktemp -d target/plan-review/release-XXXXXX)
python3 scripts/world_review.py sweep --count 100 --output "$review_dir/sweep"
python3 tests/review_sequences.py --output "$review_dir/sequences"
```

- [ ] W4 compares generation, station timings, saves and shared links.
  Record sweep counts by preset and classify new outliers.
- [ ] S4 and G5 complete the [physical playback matrix](RIDE.md#verification-and-release).
  Inspect unknown frame changes beside the matching replay. Record native
  listening results separately.
- [ ] Append the release decision to [REVIEW.md](REVIEW.md). Include
  revision, machine, tests run or skipped, coverage, measured timings,
  captures and open issues. Update [contributor instructions](CONTRIBUTING.md)
  if commands or accepted budgets change.

Release requires passing hard checks, completed playback reviews and an
explicit disposition for every recurring distraction. Keep unresolved
failures here with the responsible stream and a replay link.
