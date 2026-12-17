# Windowseat roadmap

**First, make the ride audible.** A listener should hear the train slow into Hinode Harbor, pick out rain on the shelter during the stop and hear the wheels gather speed again. Keep playback silent by default.

**Next, prepare a fourth world.** New worlds are in scope. Start with `cyberpunk`, a dense city of elevated railways, apartment towers, lit shops and canals. The first deliverable is one replayable city journey with a measured rendering cost. Use that journey to decide how to expand the world.

## 1. Make native audio follow the journey

Today `src/main.rs` checks audio every 400 ms, but `src/audio.rs` hands a 16-second WAV to macOS `afplay` and waits for it to finish. A train can stop while its wheels keep sounding. Fix that before layering in individual effects.

- [ ] Record the current Komorebi approach, stop and departure using the reference journey below. Mark braking, standstill and first movement against the simulation timeline. Save a dry take and a drizzle take at the same volume.
- [ ] Separate synthesis from output. Feed a mixer journey time, distance, speed, travel mode, weather conditions and nearby scene features. Render short blocks into either a test buffer or a continuous native output stream. Keep file operations and device startup off the render loop.
- [ ] Carry oscillator phase, noise state and gain ramps across blocks. Start with a target of 100 ms or less from a change in motion to an audible response. Measure latency and underruns during a camera dissolve and a busy station approach.
- [ ] Keep M and −/+ as master controls. Pause and mute must silence queued sound. On resume or seek, rebuild ongoing sounds at the destination and discard stale events. Release output on quit and let the ride continue if the device fails.
- [ ] Keep simulation, PNG export and default playback free of device startup and temporary audio files. Keep the mixer testable without speakers. Leave browser playback for a separate decision.

**Ready for effects when** the wheel rhythm stops with the train, volume changes are smooth and a minute of steady motion crosses the old 16-second boundaries without a gap or click.

## 2. Build the sound effects in listening order

Add one layer at a time. Save isolated tracks and the full mix so a reviewer can identify which layer masks a quieter cue.

| Order | Sound | Trigger and behavior |
| --- | --- | --- |
| 1 | Rail joints and rolling vibration | Space the paired wheel taps by distance traveled. Thin out the low rumble as speed falls. Keep a quiet carriage hum at rest. |
| 2 | Brakes, doors and departure | Fade in brake friction during deceleration. Play a soft door release once at a scheduled stop and a latch before departure. Skip both on an unscheduled halt. |
| 3 | Weather and shelter | Use wind and precipitation from `src/weather.rs`. Blend diffuse rain into distinct roof taps near cover. Let snow soften the mix. |
| 4 | Passing scenery | Anchor bridge resonance, passing traffic and platform ambience to route positions. Fade each source with distance and soften exterior sounds inside the carriage. |
| 5 | Transfers | Crossfade to footsteps, tire noise or hull wash as travel mode changes. Match cadence to motion and retire the previous vehicle’s sounds. |

- [ ] Schedule brief sounds when journey time crosses an event. Key each occurrence by journey, location and event type so two cameras sharing a scene cannot trigger it twice. Handle a skipped update separately from a deliberate seek.
- [ ] Vary taps and impacts with stable seeded choices independent of visual randomness. Limit simultaneous sources and reserve headroom for a passing vehicle in heavy rain.
- [ ] Render the same segment at 15, 30 and 60 simulation updates per second. Compare event counts and onset times, check peaks before clipping and test pause, direct seek, reload and repeated camera switches around a stop.
- [ ] Extend `tests/pty_smoke.py` for mute, cleanup and unavailable output. Run `cargo test --locked` and listen through a full leg on headphones and laptop speakers.

**Ready for city work when** a listener can distinguish approach, dwell and departure without watching, a camera cut never repeats a door cue and the rain stays audible between wheel taps. Record any distracting repetition during a longer ride.

## 3. Prepare the cyberpunk world

### Map the integration points

- [ ] Trace `Region` from `src/presets.rs` through CLI help, save and replay, world cycling, WebAssembly and the browser selector. Inventory hard-coded lists and numeric IDs. Preserve the existing names and ordering when adding `cyberpunk`.
- [ ] Capture generation 3 reference journeys for Komorebi, Alpine and Nordlys. Compare station times, seeded placement and matching frames after shared changes. Give city blocks their own random inputs so adding a rooftop detail cannot move a station.
- [ ] Define the city’s materials, weather choices, station names and route features. Test the palette in bright daylight first. The skyline, track and platforms should read with every artificial light switched off.

### Compose one trip from the outskirts to the center

| Stretch | Buildings and sight lines | Light and sound |
| --- | --- | --- |
| Depot departure | Low workshops, water tanks and exposed service tracks give a first glimpse of distant towers. | Warm maintenance bays, transformer hum and sparse wheel echoes |
| Residential canyon | Staggered apartment slabs crowd the line. Balconies, rooftop ducts and skywalks break up long facades. | Patches of occupied windows, laundry terraces in shadow and muffled traffic below |
| Canal crossing | Open a gap between blocks to reveal a stepped skyline and an elevated interchange across the water. | Broken vertical reflections, bridge vibration and a brief release from street noise |
| Market station | Stack shops under the viaduct and offices behind the platform. Keep a clear strip around the station name. | Cyan storefronts, amber platform lamps, occasional pink signs and rain on metal awnings |

Pin the entry, widest view and exit of the canal crossing plus the market stop on one seed. Replay a second seed to check that the reveal survives changes in block width and tower height.

### Prototype density and lighting

- [ ] Generate lots in world coordinates with stable building IDs, setbacks, height ranges and roof profiles. Reserve space for track curves, platforms, roads and water before placing buildings. Check both sides of chunk boundaries.
- [ ] Draw distant towers as grouped silhouettes, middle blocks as facade grids and nearby shops with authored signs, pipes, vents and awnings. Share geometry across cameras. Drop fine window detail with distance before it starts to shimmer.
- [ ] Seed window occupancy by building, floor and room. Fade lights through dusk in groups. Leave whole floors dark and keep large signs sparse. Check that stationary windows stay fixed during motion, seeks and camera changes.
- [ ] Draw most windows as bright pixels. Reserve light pools for nearby fixtures, limit their reach and hide them behind solid walls. Reflect signs on exposed wet streets and water. Keep covered paving dry and route signals legible.
- [ ] Reuse the sound mixer for ventilation fans, elevated traffic and sheltered markets. Group distant sources by block and cap nearby voices. Listen for changes at the canal and under the viaduct.

### Review before expanding the city

- [ ] Benchmark the busiest existing station and the market approach on the same machine. Record median and 95th-percentile frame times, peak memory, visible buildings, active lights and audio underruns. Profile dry daylight and rainy night with lights toggled.
- [ ] Review moving clips at 320×180 in Ghostty and 480×270 in the browser. Inspect all six cameras for flicker, repeated towers, signs obscuring the platform, clipping and sudden changes as chunks load.
- [ ] Verify selection, save, reload and replay for all four worlds. Attach the city replay commands, comparison clips, sound samples and performance results. Resolve any missed frame budget or regressions in existing journeys before adding more districts.

## Existing visual follow-ups

Lighting, regional station layouts and regional landscape details are complete. Keep the remaining composition and shelter work independent of the sound and city milestones. The [world art plan](WORLD_ART_PLAN.md) records the regional art direction.

### Reference journey

Use Komorebi, seed 1984, generation 3. The clock advances during travel. Starting at 14:30 puts arrival at 18:06 local time. Repeat with a 06:00 start for daylight and 17:30 for night. Use clear weather and drizzle at the same time to isolate wet surfaces.

| Elapsed time | Camera | What to inspect |
| --- | --- | --- |
| 00:08:59.5–00:09:01 | Driver | Track clearance, platform edge and shelter approach |
| 00:09:20 | Window and landscape | Sign readability, roof shadow and reflections during the stop |
| 00:09:39–00:09:55 | Exterior | Platform end, changing occlusion and return to open scenery |
| 00:20:22–00:20:58 | Window | Kogane Harbor against Hinode Harbor under matching local light |

For a daylight comparison at 09:44 local time, capture 00:09:20 with a 06:00 start and 00:20:40 with a 01:28 start. Confirm event times with the timeline before reusing them with another seed, world or generation.

### Pin one landscape opening per world

Choose a suitable existing route location for each composition. Preserve seeded geography; if the proposed feature is absent, use a comparable local view. Record the opening start, widest point and end in elapsed seconds.

| World | Before the opening | Main view | How the view closes |
| --- | --- | --- | --- |
| Komorebi | Cedar trunks and short garden fences | A low field edge leaves a strip of bay visible beyond it | Roofs lead into the harbor |
| Alpine | A wooded cut with a low retaining wall | A gap reveals the lake curve and bridge supports | A rising meadow brings the foreground back gradually |
| Nordlys | A sheltered slope with scattered pine | A low headland exposes open water against a distant ridge | A jetty and sheds introduce the next settlement |

Review each pinned opening in landscape and driver views at normal speed. The distant subject should remain recognizable through the opening. Repeat on a second seed per world to catch repeated spacing, abrupt density changes or obstructed views. Save the elapsed time and replay details for each defect.

### Optional shelter eave drip

- [ ] Prototype one drip from a shelter eave during drizzle. Anchor it to the roof, stop it at the paving and stop emission when the rain clears. Derive phase from journey time and stable shelter identity.
- [ ] Compare equal-length clips with and without the effect. Keep it only if it makes the rain easier to perceive without drawing attention away from the station. The lighting and station work can ship without it.

| State | Expected behavior |
| --- | --- |
| Dry roof | No droplets, including after a direct seek into clear weather |
| Drizzle | A bead forms at one eave tip, falls and ends on the paving without crossing a bench |
| Rain easing | Finish a visible fall and stop spawning new drops once the roof dries |
| Two visible shelters | Stable shelter identities stagger phases; adding a third shelter does not change the first two |
| Pause or camera dissolve | A paused drop stays fixed in world space; both views sample the same point during a dissolve |

Use the station flag attachment tests in `src/checks/continuity.rs` as a model. Compare poses at identical elapsed times after playback at 15, 30 and 60 updates per second. Include a deliberately shifted roof anchor and confirm the check detects it. Sample emission, mid-fall, impact and loop restart; pause, resume, seek and reload at the same journey time. Defer the animation if it flickers or its repetition distracts.

## Review record

**2026-12-16.** Lighting and station work passed automated checks and visual inspection on generation 3, seed 1984. Captures are under `target/plan-review/station-captures/`; route contact sheets and per-frame flags are under `target/plan-review/`. `python3 tests/review_sequences.py --output target/plan-review` reported no adjacent-frame flags in station-approach or transfer-walk clips. The light-pool check confirmed warmer paving under a lamp than between lamps and no wet highlight beneath the shelter. Regional shelters and local props were inspected at matched daylight in window and driver views. Remaining work: record the three-point landscape opening pins and evaluate the optional eave drip.

**2026-12-17.** Build revision `359d6d5` with no source changes after that commit. The native mixer now renders continuous blocks and the cyberpunk journey is registered as the fourth world. `cargo test --locked` passed (84 tests, 6 ignored); `python3 tests/pty_smoke.py` passed. The review set at `target/plan-review/` includes the cyberpunk replay timeline and clips; the market night window capture is `target/plan-review/cyberpunk/market-night-window.png`, replayed with `./target/release/windowseat --no-save --world cyberpunk --seed 1984 --generation 3 --time 17:30 --weather rain --at 539.5 --camera window --resolution 480x270 --export target/plan-review/cyberpunk/market-night-window.png`. The daylight skyline capture uses the same command with `--time 09:00 --weather clear --at 420 --camera landscape --export target/plan-review/cyberpunk/skyline-day-landscape.png`. Three 90-frame rainy driver benchmarks at 480×270 measured median generation p95 of 5.26 ms for cyberpunk and 5.05 ms for Komorebi, with median peak RSS of 10.3 MiB and 10.1 MiB respectively. The route and skyline are replayable within this initial cost; the full sound effects, six-camera visual review, canal pins, and remaining city art are still open.

**2026-12-17 design iteration.** Revision `329bce8` changes rendering and sprites only; world generation, placement, terrain and schedules were left untouched. Replaced the cyberpunk mountain horizon with a seeded multi-layer skyline, varied tower profiles and window grids, and added a pink city haze and wet-surface neon accents. Saved all six rainy night cameras under `target/plan-review/cyberpunk/noir/`. The skyline and elevated line replay identically at fixed route time. `cargo test --locked` passed (86 tests, 6 ignored); the release build passed. Three matching rainy driver benchmarks measured median generation p95 of 5.22 ms for cyberpunk and 4.76 ms for Komorebi, with median peak RSS of 10.3 MiB and 10.0 MiB. The added haze, tower facades and reflections now read as a dense neon city; canal reflections and denser market street details remain follow-ups.

**2026-12-17 city vegetation and crowd pass.** Revision `b5a2df8` limits the change to cyberpunk generation and rendering: city lots now contain towers, houses and pedestrians only; vegetation patches are empty; seeded flying taxis cross the skyline. A generation check rejects trees, grass, boats and road cars in the cyberpunk feature set while requiring buildings and a crowd. The window capture was refreshed at `target/plan-review/cyberpunk/noir/window.png`. `cargo test --locked` passed (85 and 88 passed across the two binaries, 6 ignored each); `python3 tests/pty_smoke.py` passed; release build passed. The other three worlds retain their existing vegetation generation.

**2026-12-17 color pass.** Revision `b82e465` changes only city rendering colors: removed teal from the rail, towers and flyers; increased magenta, violet and amber sign contrast; strengthened wet street reflections. Recorded a 10-second, 12 fps market approach at `target/plan-review/cyberpunk/color-pass-03/market-approach.mp4` from 120 deterministic PNG frames. `cargo test --locked` passed (85 and 88 passed, 6 ignored each); `python3 tests/pty_smoke.py` and release build passed. Three rainy approach benchmarks measured median p95 generation time of 5.22 ms for cyberpunk and 4.95 ms for Komorebi, with median peak RSS of 10.2 MiB and 9.9 MiB. Use the clip to inspect vehicle motion, station reveal and remaining green or low-contrast areas.

For each remaining phase, record the build revision and uncommitted changes, capture set, exact replay command, before and after paths, expected change, observed defect and pass or follow-up decision. Keep unresolved defects tied to the smallest reproducible clip.
