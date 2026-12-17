# Windowseat development roadmap

**Start by making Cyberpunk selectable in the browser.** The Rust engine already supports four worlds. The browser menu still has three, so pressing G skips Cyberpunk. Fix that visible gap first, then make the next world easier to add by giving the catalog, simulation and presentation code clear owners.

The next player-facing goals are a station stop you can recognize by sound and a city journey with a distinct canal crossing and market arrival. Use those improvements to exercise the shared engine. Defer a fifth world until adding content no longer requires keeping independent lists in sync.

## Starting point

At revision `e6c1dd7`, generation 3, the following work is already in place.

| Area | What works | What still needs attention |
| --- | --- | --- |
| Worlds | Komorebi, Alpine, Nordlys and Cyberpunk have Rust presets, native cycling and review sequences. | The README and HTML menu omit Cyberpunk. Rust, HTML and Python repeat world lists. |
| Views | Native rendering supports window, carriage, landscape, driver, exterior and director. | The WebAssembly adapter and browser menu expose window, carriage, driver and exterior. |
| Engine | Both entry points use the same Rust source files. A sampled scene feeds pixel art and diagnostics. | The binary and library each declare core modules. A change to shared code can require two sets of wiring and tests. |
| Audio | A persistent CPAL mixer follows speed, mode, wind, precipitation and volume. Playback starts silent. | Scheduled cues, shelter acoustics, transfer transitions and device latency still need work. |
| Art | Regional stations, lighting, city towers, flying taxis and wet neon accents exist. | Review motion across cameras, locate the canal reveal and refine the market foreground. |

## Delivery order

| Milestone | First reviewable change | Dependency |
| --- | --- | --- |
| 1. Restore browser access | Select and cycle through all four worlds | Can ship immediately |
| 2. Unify the catalog | Generate browser choices and test native ordering from Rust | Pin existing IDs in milestone 1 |
| 3. Share the engine | Run one replay through library and native entry points | Capture reference cases before moving code |
| 4. Make stops audible | Play one door release at a scheduled arrival | Requires a tested journey event source |
| 5. Finish the city journey | Reproduce and review one canal crossing | Scouting can begin immediately. Use the shared scene for new objects |
| 6. Prove extensibility | Add one regional detail through the documented workflow | Use findings from the city and sound work |

Keep structural moves and intentional changes to the ride in separate pull requests. A contributor should be able to review a refactor by replaying the same journey before and after it.

## 1. Restore browser access and pin compatibility

- [ ] Add Cyberpunk with value 3 to `web/index.html`. Update the README introduction, G shortcut and browser instructions. Describe the four current browser views accurately.
- [ ] Build the viewer with `./scripts/build-wasm.sh` after installing the `wasm32-unknown-unknown` target. Serve `target/wasm` over HTTP. Select Cyberpunk directly, pause, change worlds and cycle with G through the wrap back to Komorebi. Confirm each change redraws while paused and preserves seed and elapsed time.
- [ ] Add a regression test that checks the HTML option values against the Rust browser mapping. Verify the selected region in the engine as well as the menu text. A stale menu must fail the test.
- [ ] Record the existing numeric contracts before changing the adapter. World IDs 0–3 mean Komorebi, Alpine, Nordlys and Cyberpunk. Camera IDs 0–3 mean window, carriage, driver and exterior. Preserve the existing handling of invalid input in a separate test.

**Complete when** a fresh browser build can show the market skyline, G visits every world once per cycle and removing one option causes a test failure.

## 2. Give presets one source of truth

- [ ] Extend the preset definitions in `src/presets.rs` with ordered iteration, display labels and explicit browser IDs. Keep the existing CLI spellings and serialized names. Make browser ordering independent of enum declaration order.
- [ ] Use the ordered regions in `Ride` cycling in `src/simulation.rs` and derive the world list in `src/cli.rs` help. Keep the existing behavior that resets manual exploration on a world change.
- [ ] Replace the local string arrays in `BrowserEngine::frame` in `src/lib.rs` with typed lookups. Append landscape and director as IDs 4 and 5 after checking projection and dissolves at 480×270.
- [ ] Have a small native build helper emit the catalog as JSON. Let `scripts/build-wasm.sh` embed it in the generated HTML and let `tests/review_sequences.py` read the same output. Keep the browser distribution to two files. Fail the build on duplicate IDs, missing labels or a missing template marker.
- [ ] Replace the temporary HTML parity test with a check of the built viewer. Keep an independent expected mapping for existing IDs so a coordinated accidental reorder still fails.

**Complete when** every preset round-trips through parsing and display, all worlds survive native save and reload, and the review tool and browser discover a new test entry without edits to Python or JavaScript. Document any intentionally unsupported views.

## 3. Make the shared engine easier to change

### Capture behavior before moving modules

- [ ] Extend the existing checks in `src/checks/` with a small table of journeys covering each world, a chunk boundary, a stop, a camera dissolve and a manual transfer. Use seed 1984 for review and 1985 to catch assumptions tied to one route.
- [ ] For each case compare direct seek, forward playback and save/reload where supported. Record route position, schedule, accepted feature keys, ground or water anchors and camera cue. Compare identical native frames within the same build environment. Use scene values for cross-platform comparisons.
- [ ] Preserve the distinction between shared moments and saved sessions. The CLI currently requires the exact generation. Persistence upgrades supported older saves and rejects zero or future generations. Add fixtures for each path before touching either format.

### Move one responsibility at a time

| Owner | Responsibility | First extraction |
| --- | --- | --- |
| Library | Ride state, advancing time, sampling and rendering | Expose a narrow API around the existing `Ride`, `Engine`, `Scene` and `Renderer`. Move the browser adapter into its own module. |
| Native binary | CLI, terminal input, persistence, CPAL and Kitty output | Import the library API from `src/main.rs`. Remove duplicate module declarations as callers migrate. |
| World generation | Seeded geography, station schedule, placement and stable identities | Extract the Cyberpunk lot rules from `World::chunk` into a focused function with explicit inputs. Preserve candidate order and random draws. |
| Scene sampling | Resolve placement, terrain support, weather and animation once per journey instant | Reuse sampled shelter and station data across views and audio. Keep device handles out of the scene. |
| Presentation | Projection, palette, sprites, diagnostic overlays and audio synthesis | Split city facade drawing from shared sprite primitives. Keep the diagnostic renderer usable for inspecting anchors. |

Follow [the renderer contract](RENDERERS.md). A new physical object gets its identity and position before projection. A camera can simplify its appearance at a distance. It cannot move it to improve the composition. Both sides of a director dissolve must observe the same sampled instant.

- [ ] Move shared tests to the library and keep terminal, save-file and device tests with the binary. Check test coverage by behavior as duplicate executions disappear.
- [ ] Build native and WebAssembly targets after each extraction. Keep native dependencies behind the existing Cargo target boundary. Narrow the library-wide dead-code allowance once ownership is clear.
- [ ] Keep generation 3 stable during refactors. For a deliberate change to seeded layout or schedules, document the replay impact, decide whether to bump `GENERATION` and supply migration and rejection tests before merging.

**Complete when** the binary consumes the library, a shared simulation change needs one implementation and one set of core tests, and the reference journeys retain their schedules, anchors and expected images.

## 4. Make the journey audible

Start with the existing mixer in `src/audio.rs`. Use Komorebi, seed 1984, starting at 14:30. Listen from 539.5 to 595 elapsed seconds in clear weather and drizzle at equal volume. The train reaches Hinode Harbor around 541 seconds and leaves around 579 seconds.

- [ ] Derive scheduled events from the interval between consecutive journey times. Begin with a single door release. Identify an occurrence by journey, stop, visit and cue type. A slow update should deliver crossed events once. A seek, reload or world change should discard stale events and reconstruct continuous sounds.
- [ ] Pass continuous controls and a bounded queue of timed cues to the audio callback. Keep file access, allocation and blocking waits out of the callback. Count dropped events and underruns. Prioritize station cues over incidental ambience when capacity is exhausted.
- [ ] Add brake friction during deceleration and a latch before scheduled departure. Verify that an unscheduled halt produces neither door cue. Check wheel spacing against distance at different playback speeds and preserve quiet carriage ambience at rest.
- [ ] Blend exterior rain into roof taps using sampled cover. Add bridge resonance and market traffic with distance falloff. Crossfade to footsteps, tire noise and hull wash on transfers. Give sound variation independent seeded inputs so an extra voice cannot change scenery.
- [ ] Render isolated layers and the full mix into test buffers at 15, 30 and 60 simulation updates per second. Compare cue counts and onset times, inspect peaks and listen across a minute of steady motion. Switch cameras during arrival and pause just before departure.
- [ ] Exercise M, volume, pause, quit and device failure in native smoke tests. Verify unattended simulation, PNG export and default silent playback never open a device. Keep browser audio outside this milestone.

**Complete when** a listener can distinguish braking, dwell and departure without watching, a dissolve never duplicates a cue and mute leaves no queued sound on resume. Measure response during a busy approach and dissolve against a proposed 100 ms target. Report the device, buffer size, latency and underruns separately from offline mixer results.

## 5. Finish one Cyberpunk journey

### Locate the views before adding detail

- [ ] Review the route in daylight with the diagnostic map and landscape camera. Pin the entry, widest view and exit of a real water crossing. Tenjin Canal is a station name and does not establish where water is visible. If the route lacks a clear crossing, record the obstruction and scope a generation change separately.
- [ ] Add the three pins and the Market Station approach to the sequence review tool. Store elapsed seconds, seed, generation, clock, weather, camera and resolution. Scout seed 1985 independently.
- [ ] Inspect the sequence from low workshops through apartment blocks to an open skyline and covered shops. Use [the world art plan](WORLD_ART_PLAN.md) for regional direction. Preserve the city’s current exclusion of vegetation, road cars and boats unless the design changes explicitly.

### Improve one shot per change

| Shot | Change | Review criterion |
| --- | --- | --- |
| Residential approach | Vary roof profiles and group lit rooms by stable building and floor keys. Reduce distant window detail. | Windows stay attached across seeks and camera changes. Towers remain distinct in daylight. |
| Canal opening | Break reflections into vertical bands on exposed water. Check occlusion against bridge supports and banks. | Water reads clearly in motion and highlights stop at solid surfaces. |
| Market arrival | Add awnings, vents and sparse violet, magenta and amber signs. Keep a clear strip around the station name. | The sign and signals remain legible at 320×180. Covered paving stays dry. |
| Departure | Check taxi paths, crowds and the transition out of dense lots. Bound nearby lights and sound sources. | No abrupt appearance at chunk edges, clipping through roofs or repeated sound bursts. |

**Complete when** reviewers have watched moving clips in all six native views and each supported browser view, checked clear daylight and rainy night, and compared cost with Komorebi on the same machine. Resolve reproducible regressions before adding districts.

## 6. Make the next contribution routine

Use the following checklist for a real change, then revise it wherever the contributor had to discover an undocumented dependency.

| To add | Start here | Evidence to include |
| --- | --- | --- |
| A world | Register the preset, define geography, station names, weather and art choices, then implement placement rules. | Selection, cycling, save/replay, two seeds, a daylight silhouette and a busy night benchmark |
| A physical prop | Assign a stable key in generation, check spacing and terrain, sample its pose, then draw it. | Diagnostic anchor, edge-of-chunk continuity and two camera views |
| A visual effect | Read sampled weather, material and time. Keep shading in presentation. | Matched on/off clips, pause and seek checks, cost at both resolutions |
| A camera | Define projection and framing, register controls and browser availability, then check director transitions. | Same scene anchors before and after switching, including a dissolve |
| A sound | Choose a continuous parameter or scheduled event, then add a mixer voice. | Offline waveform checks, a listening sample and seek behavior |

- [ ] Pin opening, widest point and exit for a Komorebi bay, Alpine lake and Nordlys headland. Use nearby equivalents where geography differs. Review landscape and driver motion on two seeds per world.
- [ ] Try one optional shelter drip as a small extension. Derive phase from shelter identity and journey time. Stop at paving, finish an active fall as rain eases and emit nothing in clear weather. Use the flag attachment tests in `src/checks/continuity.rs` as a model. Deliberately offset the anchor to prove the test catches drift.
- [ ] Keep the drip only if matched clips improve rain readability. Record the extension steps in contributor documentation even if the effect is dropped. Introduce a shared abstraction only when two implemented features need the same behavior.

## Verification and release

### Reproduce the reference run

Run from the repository root. The timeline reports Market Station arrival at 00:09:01 and departure at 00:09:39. The 90-frame benchmark covers about three seconds of the approach at 30 simulation steps per second.

```sh
cargo build --release --locked
bin=./target/release/windowseat
mkdir -p target/plan-review
"$bin" --no-save --world cyberpunk --generation 3 --seed 1984 --time 17:30 --weather rain --simulate 00:22:00 --timeline
"$bin" --no-save --world cyberpunk --generation 3 --seed 1984 --time 17:30 --weather rain --at 539.5 --camera window --resolution 480x270 --export target/plan-review/market-window.png
"$bin" --no-save --world cyberpunk --generation 3 --seed 1984 --time 17:30 --weather rain --at 539.5 --camera driver --resolution 480x270 --benchmark 90
```

For the daylight skyline use `--time 09:00 --weather clear --at 420 --camera landscape` and a different export path. For matched Komorebi daylight stops, use 560 seconds with a 06:00 start and 1240 seconds with a 01:28 start. Both show 09:44 local time. Recheck the timeline whenever the seed or generation changes.

### Match checks to the change

| Scope | Checks |
| --- | --- |
| Every implementation change | Run `cargo test --locked` and build the release binary. Add a focused regression test that fails before the fix. |
| Rendering or generation | Run `python3 tests/review_sequences.py --output target/plan-review`. Inspect flagged frames and moving clips. Check 320×180 and 480×270 separately. |
| Terminal, input or sound | Run `python3 tests/pty_smoke.py` against the fresh release build. Verify real Ghostty playback and audio hardware separately. |
| Shared engine or browser | Run `./scripts/build-wasm.sh` and smoke-test the served viewer. Check controls, pause, seed changes and memory stability during repeated switches. |
| Release candidate | Run `bash tests/release.sh` for locked tests, temporary installation, terminal smoke checks and a 30-minute simulated journey. Repeat the browser and listening checks for affected features. |

### Decide whether to ship

Run the benchmark three times per world before and after a performance-sensitive change. Keep hardware, build profile, camera, clock, weather, resolution and elapsed time fixed. Compare median run p95 generation time, encoding time and peak RSS. The benchmark writes to `/dev/null`, so measure terminal delivery, browser frame pacing and audio underruns separately.

Historical context at `b82e465` puts rainy driver generation p95 at 5.22 ms for Cyberpunk and 4.95 ms for Komorebi. Use fresh local comparisons for decisions. As an initial review threshold, investigate a repeatable increase above 10% in p95 or peak memory. Record the cause and trade-off before accepting it. Treat broken replays, missing controls and unexpected device startup as release blockers.

Keep generated captures in `target/plan-review/`. Put durable evidence in the change description with the revision, replay command, expected result, observed result, before/after artifacts and remaining defects. Link each unresolved issue to the shortest reproducing sequence. When a milestone ships, update the starting point and move its evidence into the release notes.
