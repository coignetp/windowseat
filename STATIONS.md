# Station overhaul

[Roadmap](PLAN.md) · [Implementation queue](NEXT.md) · [Journey and landscape work](JOURNEY.md)

The implemented station and train work uses generation 4. A complete visit
is captured for Hinode Harbor and Market Station, with the other regional
layouts in the same automated matrix. See the [P0–P2 completion record](REVIEW.md#p0-p2-station-and-train-completion--2026-12-30).
The normal-speed reference display review remains a release task; a past
defect remains a regression case until reproduced on the current build.

## Starting evidence

| Existing behavior | Where to look | What to establish next |
| --- | --- | --- |
| Seed and station number fix arrival, position and a 15–40 s dwell | [Transport](src/transport.rs), [motion tests](src/checks.rs) | Compare the stopped train with the usable platform and boarding points |
| Sign at +48 m, shelter at +17, +21 or +19 m, lamps at −33 and +44 m | [World scenery](src/world.rs), [scene district](src/scene.rs) | Compare rendered props with the independently calculated light and shadow anchors |
| Paving and platform height depend on track distance and nearby junctions | [Projection](src/projection.rs), [support](src/scene.rs) | Check the full base of each object near ramps, ends and crossings |
| Regional shelters, sign glyphs, a flag, lamps and some Komorebi props already exist | [Sprites](src/sprites.rs), [animation](src/animation.rs) | Find the smallest legible sign and measure actual unobstructed time |
| Earlier work addressed Window cropping and elevated track overlap | [Review history](REVIEW.md) | Recheck both during a moving approach, in rain and at night |

## P0 · Reliable stops

### 0.1 Capture the first failure

- [x] Run the generation 4 station matrix for station number 1 in every
  region, seeds 1984 and 1985, with five cameras, both sizes and day/night/rain.
  Keep the 539.5, 560 and 579 s [Market samples](RIDE.md) as historical comparisons.
- [x] Extend the [sequence exporter](tests/review_sequences.py) to read
  arrival A and departure D from the engine for each case. Record region,
  seed, station number, generation, clock, weather, camera, size, rate,
  revision and exact sampled times. Report a missed stop explicitly.
- [x] Capture the table below. Save object positions, projected
  bounds, visible sign mask and final frame for the first bad sample and
  its last good neighbor. Use a short clip to establish duration.
- [x] Assign any detected issue to placement, projection, artwork or delivery.
  Record observed and expected behavior. Keep the unchanged case as a
  control. If both pass, advance to the regional matrix.

| Journey time | What to inspect | Failure signal |
| --- | --- | --- |
| A − 50 s through A − 48 s | Director lead into Driver | Missed cut, discontinuity or visibility loss across the blend |
| A − 15 s and A − 3 s | Platform end, signs, lamps and braking | Popping props, sliding bases, train crossing the platform |
| A − one frame, A, A + one frame | Train position, suspension and release cue | Overshoot, residual motion, early or repeated cue |
| Midpoint between A and D | Platform, name, local activity and lights | Cropped lettering, drift, disconnected shadows or frozen local activity |
| D − 1 s, D and D + one frame | Latch, doors and first motion | Boarding after closure, duplicate cue or abrupt camera shift |
| D + 3 s and D + 15 s | Platform exit and landscape recovery | Disappearing shelter, floating details or an intrusive cut |

Use the actual frame period for each rate. Sample at exact event times
even when they fall between frames. Inspect the continuous sequence from
A − 50 s to D + 15 s at normal speed for each reference stop.

### 0.2 Establish one station layout

- [x] World generation owns the platform footprint, elevation profile,
  ramps, crossing exclusions, stop marker, sign, shelter, lamps and prop
  bases. Give each a stable identity derived from the station and role.
- [x] Preserve the established stop anchors. Replace duplicate scene
  offsets with references to the generated layout. Use the same
  geometry for paving, ground support, vegetation clearance and diagnostics.
- [x] Annotate the diagnostic map with the usable boarding strip, track
  clearance, prop footprints and occupied walking space. Keep a route
  from the entrance to the boarding strip after placing furniture.
- [x] Test negative and positive station numbers, a chunk boundary, a
  nearby junction, reversed query order, eviction and a cold seek. Compare
  anchors and schedules before and after the refactor.

**Exit** — No unexpected generation 3 differences. Every required object
has one base and its lighting follows that base. A layout change that moves
existing sites goes through [W4](WORLD.md#w4-release-and-compatibility).

### 0.3 Correct placement and boarding

- [x] Check each footprint at corners and center against platform support.
  Include the ramp, nearby road and track edge. Keep trees, grass, building
  footprints, utility poles and unrelated vehicles out of reserved space.
- [x] Resolve conflicts in stable order. Place safety clearances and access
  first, then sign, shelter and lighting, then optional furniture. Move an
  optional prop to a valid slot or omit it. Report missing required props.
- [x] Calculate boarding positions from the actual train pose and visible
  car geometry. Compare each active door with the usable strip. Mark doors
  outside short platforms inactive. Test the shortest feasible stop.
- [x] Repeat checks with the train stopped and while walking away and
  reboarding. Verify that a camera change cannot change the site layout.

**Exit** — Zero unsupported required bases, blocked access paths, track
intrusions or enabled doors beyond the usable platform in the test set.
Keep a small failing fixture for every corrected fault.

### 0.4 Correct cameras, depth and lettering

| View | Required behavior | Regression check |
| --- | --- | --- |
| Window | Recognizable name and platform during dwell | Track the visible lettering after sill, glass, reflections and rain |
| Carriage | Cabin stays fixed and the view settles at rest | Compare aperture and cabin separately during braking and dwell |
| Driver | Clear approach and correct platform side | Track the same sign base until it naturally leaves the lens |
| Director | Coherent approach, dwell and return to motion | Compare the scheduled camera with a manual sample at the same time |
| Exterior | Visible train aligned with the platform | Inspect wheels, edge clearance, doors and passenger occlusion |

- [ ] Trace world base → projected base → depth mask → final pixels. Fix
  the first incorrect stage. Preserve legitimate occlusion by nearer objects.
- [ ] At both sizes check the longest generated names, spaces and accented
  Alpine names. Compare actual displayed letters with the station name.
  Adjust board width, glyph spacing, contrast or placement as indicated.
- [ ] Proposed viewing target for Window is a continuous three seconds
  of readable full station name during dwell with the HUD hidden. Record
  the interval and a normal-speed reading. A visible board alone cannot
  establish legibility.
- [ ] In a fixed view during dwell require unchanged static projected bases
  and zero train speed. Mask flags, precipitation, light changes and actors
  when comparing pixels. Pausing must freeze the entire replay.

**Exit** — Both reference stops pass the camera checks. The elevated line
stays behind Market Station where appropriate. Nearby canal and bay control
frames retain their intended views.

## P1 · Distinct, inhabited stations

### 1.1 Build the layout family

Start after 0.2. Prototype one rural halt and one town station on explicit
test seeds. Use local settlement size, terrain and available land to choose
a feasible layout. Reserve connecting tracks and approaches before drawing
extra platforms. Fall back to a smaller design when land is insufficient.
Record the reason in diagnostics.

| Size | Required spaces | Variation and edge case |
| --- | --- | --- |
| Rural halt | Short usable edge, sign, lamp, path, small shelter | Open or enclosed shelter, partial train accommodation |
| Village | Waiting room, bench, bike area and forecourt | Footpath or road entrance, accessible wet-weather cover |
| Town | Multiple served platforms, track separation, ticket office, footbridge | Bridge stairs clear of the train and sign sightline |
| Major | Covered platforms, several tracks, concourse and street connections | Roof cutaways, safe circulation and bounded crowd cost |

- [ ] Separate the random choices for layout, decoration and passengers.
  Changing a bench must leave station times, tracks and actor identities stable.
- [ ] Compare adjacent stops by silhouette, entrance side and shelter
  arrangement. Flag identical consecutive designs for review. Keep plausible
  repeats where geography constrains the site.
- [ ] Exercise every size in every region with fixtures. Compare the
  naturally generated distribution separately so forced cases cannot hide
  an unreachable layout. Resolve generation compatibility before rollout.

### 1.2 Make each region readable

| Region | Silhouette and materials | Life and surroundings | Stress case |
| --- | --- | --- | --- |
| Komorebi | Timber posts, tiled roof and recessed vending alcove | Bikes, flower pots, narrow approach street | Warm lamps washing out the nameboard |
| Alpine | Stone plinth, steep roof and timber waiting room | Trail signs, sheltered benches, mountain paths | Snow hiding steps and the platform edge |
| Nordlys | Painted boards and enclosed wind shelter | Harbor path, wind-driven flags, warm windows | Fog flattening the platform against water |
| Cyberpunk | Steel canopy, elevated structure and illuminated fascia | Departure panels, shops, wet paving and passing trains | Neon, reflections and overhead tracks competing with lettering |

Build the silhouette first, then material detail, then animated accents.
Inspect silhouettes with labels hidden at 320×180. Compare 480×270 for fine
detail. Log which features identify the region and remove details that
obscure the name, train or boarding edge.

### 1.3 Animate the visit

- [ ] Derive waiting, alighting, boarding, closing and departure from A,
  D and deterministic actor IDs. Use the existing release and latch cues.
  Queue passengers away from exits and let alighting finish first.
- [ ] Route actors around posts and benches. Keep feet on the platform,
  clip behind columns, and permit crossing the train boundary only through
  an open, active door. Avoid scheduling journeys too long for the dwell.
- [ ] Animate only visible details. Drive clocks and departure boards from
  journey time, flags from weather, and puddles and runoff from precipitation.
  Keep a quiet rural variant. Place occasional trains only on valid tracks.
- [ ] Compare short and long dwells, a single large time step, many small
  steps, mid-boarding seek, pause, resume and reboarding. Verify identical
  actor poses at shared times and exactly one cue per forward crossing.
  Preserve silent playback by default.

**Exit** — All four sizes have a valid fixture in each world. No trapped
actors, late boarding, duplicate cues or crowd activity on empty tracks.
Compare the busiest stop against the [performance budget](JOURNEY.md#p5--performance-and-resources).

## Verification matrix

| Frequency | Cases | Evidence |
| --- | --- | --- |
| Each fix | One failing case, one nearby unaffected control, cold and warm replay | Focused regression, earliest changed frame and reason |
| Each station milestone | Four regions × seeds 1984 and 1985 × five cameras × two sizes × clear day, clear night, rainy night | 240 case records using the event samples above; Window also samples the three-second reading interval at 10 Hz |
| Motion review | Hinode Harbor and Market Station in real time, shared timestamps at 30 and 60 Hz | Clips, readable intervals, stable anchors and cue counts |
| Release | At least 100 seeds per region, station numbers 1 and 2, plus targeted edge cases | At least 800 station visits checked for geometry, distributions, worst cases and replay IDs |

The existing corridor sweep covers broader terrain. Extend it with explicit
station assertions before counting visits. Save captures for failures and
representative passes. Record covered and skipped cases in [REVIEW.md](REVIEW.md).
The [release checklist](NEXT.md#release-checks) still applies.
