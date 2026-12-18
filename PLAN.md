# Windowseat roadmap · Journeys and animated landscapes

A cyclist follows the shore and stops above a small bay. The rider watches
a boat slip behind a roof, then sees it again farther along its wake. Someone
opening the same place as an animated landscape should see that boat at the
same instant, even if they never start a journey.

**The goal is a Rust API that lets a caller choose a place, a way to observe
it and a time, then draw the result in one or more views.** A contributor
should be able to add a way to travel without writing terrain generation,
or animate a landscape without inventing a vehicle, a timetable or a station.

Cycling and a fixed shoreline are proposed examples for testing the design.
Keep the train as the default experience, endless and silent by default.
Keep the current four worlds, their palettes and their saved moments usable.
Start with the existing corridor coordinates and pixel renderer. Revisit
free flight, arbitrary terrain meshes and runtime plugins when a concrete
experience needs them.

Start work from [NEXT.md](NEXT.md). The [train checklist](RIDE.md),
[landscape cases](WORLD.md) and [review log](REVIEW.md) retain the visual
targets, commands and evidence behind this plan. The sketches below describe the design. The [implemented API](RENDERERS.md)
uses Ride for the starting configuration, Experience for input history and
Sampler for absolute-time queries. Cycling, lookout and shore are available
in the native and browser viewers.

## Where the engine is today

| Existing code | Reuse | Change to make |
| --- | --- | --- |
| [Ride](src/simulation.rs), [navigation](src/navigation.rs), [transport](src/transport.rs) | Train schedules, boarding offsets, route following, manual input and contact handling | Separate the observer's motion from the passage of world time and the selected camera. |
| [World](src/world.rs), [geography](src/geography.rs), [placement](src/placement.rs) | Seeded chunks, sections, feature keys and support checks | Make route infrastructure optional throughout generation, placement and sampling. |
| [Scene](src/scene.rs), [animation](src/animation.rs) | Sampling at an explicit pose, weather, light, located objects and attachments | Remove the requirement for three stations, rail cues and a travel mode in every snapshot. |
| [Renderer](src/render.rs), [diagnostic map](src/diagnostic.rs) | Draw several outputs from the same sample | Replace the second mutable source of settings, the caller's Ride, with an explicit view request. |
| [Browser](src/browser.rs), [native persistence](src/persistence.rs) | Small Wasm entry points, saves and replay commands | Carry the new experience and its parameters through each host without breaking old callers. |

Train, Walk, Drive and Sail already exist. Adding another Mode today touches
navigation, geography, collision, composition and controls. A second issue
shows up even with speed zero. Ride's still flag holds travel time and the
clock at their starting values while Scene also reads elapsed seconds.
An animated lookout needs an explicit location and a running world clock.

## The proposed caller experience

The following Rust sketches show the intended flow. They are design examples,
not compilable code for today's crate.

```rust
let world = WorldSpec::legacy(Region::Komorebi, 1984)
    .with_clock(9, 0).with_weather(Weather::Clear);
let mut engine = Engine::new(world)?;
let ride = Experience::train();
let time = Seconds::new(410.741)?;
let bay = engine.sample(&ride, time)?;
let lookout = Experience::fixed(bay.observer.anchor());

pixels.draw(&bay, &View::window(320, 180), &mut rgb)?;
map.draw(&bay, &MapView::around_observer(), &mut diagnostic)?;

let later = engine.sample(&lookout, time.plus(30.0)?)?;
pixels.draw(&later, &View::landscape(480, 270), &mut rgb)?;
```

The train anchor above is a useful parity test. For a public lookout preset,
select a supported bank site with a clear view of water. Save its resolved
coordinates. A cyclist uses the same sampling and drawing calls, supplying
a cycling profile, a path start and any recorded controls.

| Contract | Owns | Rules |
| --- | --- | --- |
| WorldSpec | Generator ID and generation, full seed, region, initial clock and weather policy | Validate once. Changing identity invalidates affected caches and route state. Camera and output size never enter generation. |
| Experience | Fixed anchor or travel profile, initial state and ordered input history | Bind to a compatible world. Report unavailable routes or invalid starts before rendering. |
| Engine | World queries, chunk caches and replay checkpoints | Sampling at an absolute time is repeatable in any call order. Cache contents affect cost only. |
| Observer | Position, altitude, heading, velocity and support | Use meters, seconds and degrees. Preserve current x along the corridor, z across it and local height datum. Separate eye height from ground height. |
| SceneSnapshot | Sample time, observer, district, conditions, light, stable objects, actor poses and optional infrastructure | Return an immutable sample valid across subsequent engine calls. Share heavy immutable data where useful. No host handles or output buffers. |
| View | Lens, orientation, framing, optional interior and dimensions | Resolve camera capability and Director transitions before drawing. Both sides of a dissolve use the same sample. |
| Output | Pixel or map renderer and caller-owned destination | Validate dimensions and buffer limits. Document RGB layout and lifetime. Keep PNG, terminal delivery and browser scaling outside sampling. |

Use typed Rust data first. Introduce a trait where two implementations need
different behavior. Give authors a small working example before committing
to a public extension interface. Keep internal chunk layout, sprite tables
and caches private.

## 1. Establish a compatibility baseline

Record generation 3 before extracting code. Use seeds 1984 and 1985 in all
four regions. Include a station approach, dwell and departure, a Director
dissolve, a weather change and a quiet control. Add walking and driving cases
alongside the existing helm input replay. Include one obstruction, one
transfer back to rail and a save made midway through a turn.

For each case store the build revision, world identity, starting clock,
weather, initial state, controls, sample times, view and output size.
Compare observer and feature coordinates, actor IDs, animation poses,
conditions and schedule events before comparing image bytes. Keep reference
artifacts under target/plan-review and commit compact case definitions.

**Exit when** a fresh checkout can reproduce the baseline and a deliberately
changed anchor is distinguished from a palette-only change. Record existing
differences before making them release criteria.

## 2. Extract sampling and presentation

1. Add the new entry point alongside Scene::sample and Renderer::frame.
   Adapt existing Ride values without rounding elapsed time, losing train
   offsets or applying steering twice. Start with the bay example above.
2. Make the engine own the matching World. Resolve the observer, load the
   required neighborhood, sample conditions, place candidates, animate
   actors and return a snapshot. Specify bounds large enough for all
   supported views. If a view needs more coverage, request it explicitly.
3. Move camera choice, framing and overlays into the presentation layer.
   Keep the deterministic shot schedule available to a view planner.
   Keep interactive camera fades local to the host. A map needs neither.
4. Route existing frame calls through adapters. Update [the renderer
   contract](RENDERERS.md) and add a Rust example rendering two views and
   the diagnostic map without sampling again.

**Exit when** reversing draw order, changing resolution, evicting chunks or
sampling a later instant leaves the first snapshot unchanged. Require byte
parity for unchanged reference frames on the same build target. Investigate
any differences before retiring a legacy path.

## 3. Deliver a fixed animated view

Ship the smallest new experience first. Pin an observer above Komorebi's
bay and keep the horizon and nearby foundations stationary. Let boats, wind,
reflections, passing traffic, weather and daylight continue. Reuse an
existing region so changes to time can be checked against a moving train.

| Operation | Observer | World and animation |
| --- | --- | --- |
| Play at a lookout | Anchor and heading stay fixed | Advance from absolute elapsed time. |
| Stop a journey at a station | Follow the schedule through dwell | Keep the local scene alive through departure. |
| Pause | Hold the current pose | Repeat the same sample until resume. |
| Seek or change playback rate | Resolve at the requested time | Sample that same instant independent of frame rate. |
| Legacy --still | Preserve existing Ride behavior | Pin current behavior in a fixture before refactoring. |

For a shared instant compare the same world actors from a fixed observer and
a passing traveler with no interactions. Match by key within overlapping
coverage. Allow different occlusion and framing. Keep review-only camera
and animation freezes available independently.

**Exit when** a headless example exports a moving scene at a fixed point,
a direct seek reproduces its middle frame, and pausing freezes all motion.
Verify that a fresh process can reopen the exact anchor and clock.

## 4. Separate travel rules and prove them with cycling

Define a travel profile for route requirements, speed and acceleration,
clearance, contact response, accepted controls, view choices and optional
sound cues. Give it read-only access to supported surfaces and nearby
obstacles. Keep advancing state and resolving actor reactions in one place.
Use the train schedule for rail and share course following among path,
road and channel profiles where their rules agree.

- Resolve a start or transfer against the destination surface. Keep
  world time continuous. Return a specific error and preserve the original
  state if no valid entry exists. Keep boarding offsets local to rail.
- Record inputs in journey time with a stable order for equal timestamps.
  Reconstruct manual motion from initial state or a matching checkpoint.
  Invalidate later checkpoints when editing the past. Bound the in-memory
  cache and retain enough replay data to seek correctly.
- Implement a bicycle on the existing shore path. Give it a rider's eye
  height, coasting, braking and a safe stop before an obstacle. Check a
  bend, manual turn, return to following and transfer to walking. Keep
  optional camera sway out of the physical pose.
- Resolve view choices from capabilities. Offer a forward view and a
  landscape view on the bicycle. Reject a requested carriage interior
  through the new API. Preserve existing shortcut behavior in legacy hosts.

**Exit when** adding cycling requires its profile, registration, presentation
assets if needed and tests. No bicycle branches belong in terrain generation,
the shared sample loop or either renderer. Replay the same controls at 30
and 60 Hz and compare common timestamps, including the first contact.

## 5. Generate a landscape without a railway

Build a second shoreline preset with water, a footpath, vegetation and boats.
Start from the existing section and chunk queries. Split natural features
from route construction before placing objects. A landscape declares which
routes, structures, services and animated populations it provides.

1. Make terrain support, water extent, paths and clearances queryable by
   location. Remove implicit track and platform reservations for this preset.
   Keep legacy region generation and random streams stable.
2. Group stations, poles, platforms, trains and timetable events under
   optional rail data. Remove assumptions about a nearest station from
   lighting, shelters, placement, map labels, audio and shot planning.
3. Give each generated feature a stable identity derived from generator,
   seed, spatial owner and local key. Reuse legacy keys for existing content.
   Define chunk ownership and overlap so trees, banks and wakes crossing a
   boundary appear once regardless of load direction.
4. Test fixed observation and cycling in the same new landscape. Disable
   train selection for it. A direct rail request must explain which route
   is missing. Hide ETA, platform cues and rail sound when absent.

**Exit when** the new preset can be sampled with no station lookup and no
invisible rail clearance strip. Show the same shore from two positions
on both sides of a chunk edge. Verify that old seeds are unchanged.

## 6. Make animated features reusable

Use a boat and its wake to define the authoring workflow. Placement chooses
a valid water anchor. An animation function consumes the feature key,
local environment and time to produce a pose and attachment points. The
renderer controls artwork, clipping, reflection and shading. Add wind-driven
reeds as a second example that needs no actor navigation.

Keep local phase independent of iteration order. Evaluate periodic motion
directly at the sample time. For interactions that depend on history,
replay events from a deterministic checkpoint. Define lifetimes and bounds
for wakes and transient effects so a seek cannot leave stale particles.
Expose keys, support, velocities and attachment points in diagnostic output.

**Exit when** a boat passes behind a roof and reappears with a continuous
wake. Check continuity across eviction, camera switches and seeks. Adding
reeds must leave the boat's path and phase unchanged. Demonstrate both
effects in a fixed view and a moving view.

## 7. Expose the API to native and browser callers

- Publish a small Rust example for each experience. Document defaults,
  units, errors, supported combinations and ownership. Exercise examples
  as part of the build. Keep the existing convenience wrappers during migration.
- Introduce a versioned experience description shared by exports, bookmarks
  and replay tools. Store world identity, time policy, profile or anchor,
  initial state, controls and view. Distinguish a resumable state from a
  complete replay. Version the data schema separately from world generation.
- Preserve existing save migration and strict generation checks for shared
  moments. Test old saves and commands, unknown IDs, future versions,
  invalid numbers and unsupported views. Fail before overwriting a save.
- Extend native selection, help, status, PNG and map export. Display only
  relevant controls and audio. Keep playback silent until explicitly enabled.
- Add a versioned Wasm configuration entry point alongside windowseat_frame.
  Preserve existing numeric IDs and links. Carry full seeds without JavaScript
  number rounding. Report invalid configurations explicitly. Test buffer
  lifetime, repeated creation and disposal, and independent engine instances.

**Exit when** a saved lookout and a recorded bicycle trip open at matching
world coordinates, clock and actor poses in native and browser builds.
Compare shared control points first and document any pixel differences.
The old viewer must still render its original links.

## 8. Verify motion, performance and authoring cost

Run the [review queue](NEXT.md) throughout development. Keep the full
[train release matrix](RIDE.md#verification-and-release). Add a half-hour
lookout and bicycle run on each host, covering a weather transition, a
long stationary period and sustained chunk turnover. Measure sampling,
drawing and delivery separately. Record hardware, resolution, refresh rate,
p50, p95, worst interval, memory after warm-up and cache occupancy. Target
p95 within 1.1 frame periods at native 30 Hz and browser 60 Hz. Investigate
stalls over two periods with the corresponding replay.

Publish two contributor walkthroughs in [CONTRIBUTING.md](CONTRIBUTING.md).
One adds a travel profile on an existing route. The other adds an animated
feature to a world with no rail. List every file changed and include a
failing fixture, a visual control and a working example in each walkthrough.

**Release when** both walkthroughs work from a clean checkout, the original
train experience passes its regression checks, and the new examples pass
seek, resume, playback and physical display review. Record measured results,
unresolved distractions and skipped checks in [REVIEW.md](REVIEW.md).
Keep incomplete work visible in [NEXT.md](NEXT.md).
