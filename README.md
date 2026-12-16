# Windowseat

Windowseat is a silent-by-default, infinite pixel-art ride for Ghostty. A fresh trip starts aboard a coastal local in Komorebi at 17:30 in the Nostalgia palette. The train drives itself.

## Launch

From the Windowseat folder in Ghostty, launch the release build if it is already present.

```sh
./target/release/windowseat --camera director
```

To build the executable, run `cargo build --release --locked`. To install Windowseat with Cargo, run these commands.

```sh
cargo install --path . --locked
windowseat --version
windowseat --camera director
```

Cargo installs the executable in `~/.cargo/bin` by default.

Each fresh launch generates a seed. Press Tab to see it, pass `--seed N` to recreate a route, or use `--resume` to continue a saved trip.

Windowseat checks for Kitty graphics before taking over the terminal and honors Orca’s advertised Kitty support. Use `--export FILE.png` for a headless render. If a compatible terminal or multiplexer gives a false negative, launch with `--skip-graphics-check`. [Kitty graphics capability query](https://sw.kovidgoyal.net/kitty/graphics-protocol/#querying-support-and-available-transmission-mediums)

```sh
./target/release/windowseat --seed 1984 --still
./target/release/windowseat --world alpine --camera director
./target/release/windowseat --world afterglow --weather rain --time 21:00
./target/release/windowseat --seed 1984 --at 01:24:32
./target/release/windowseat walk --world komorebi
./target/release/windowseat drive --world riviera
./target/release/windowseat sail --world nordlys
```

Use `--still` to hold the viewpoint while clouds, water and boats animate. Seed `1984` opens at the Komorebi sunset. Still and moving journeys share the same landscape at departure. The default resolution is `960x540`. Use `--resolution 640x360`, `--resolution 320x180` or custom dimensions from `32x18` through `3840x2160`. Custom aspect ratios letterbox the artwork.

| Input | Action |
| --- | --- |
| 1–6 | Landscape, window, carriage, driver, exterior and automatic director |
| Tab | Route, speed, distance, ETA, clock, weather, seed and exploration elevation |
| Space | Pause or resume |
| Left / Right | Seek backward or forward 30 seconds |
| Up / Down | Adjust playback rate |
| T / W / D / A | Transfer to train, walking, driving or sailing |
| J / L | Steer left or right while exploring |
| I / K | Increase or decrease exploration throttle |
| R | Turn around while exploring |
| F | Switch between manual steering and route following |
| N / B / S | New seed, bookmark or PNG snapshot |
| M / − / + | Toggle ambience or adjust its volume |
| Q / Esc / Ctrl-C | Exit and restore the terminal |

Playback rate applies to the route and clock. At 1×, an in-world day lasts 60 minutes. The director chooses the carriage for tunnels, an open view for the exit, an exterior view for bridges and the driver on station approach. Any manual camera key turns the director off.

Director changes dissolve over 1.2 seconds of journey time. Both cameras render the same moving world during the transition. Seeking to a time inside a dissolve reproduces the blend, including in PNG exports. Try `windowseat --seed 1984 --camera director --at 491.9 --export approach.png`.

Interactive camera switches take 0.55 seconds of wall time, even while paused. A transfer, seek, turnaround or interrupted switch blends from the last displayed frame. Bookmarks and screenshots capture the destination scene without this temporary input effect.

Ambience is opt-in via `--ambience` or `--volume 0.26`. It synthesizes rail, wind and rain locally and uses macOS `afplay`. Music stays independent.

## Explore

In walking, driving and sailing modes, **1** looks forward, **2** looks right, **3** looks left, **4** lowers the viewpoint to eye level and **5** looks diagonally right from above. **6** follows the mode’s default camera. Looking around leaves your heading and route unchanged.

Walking follows a shore path, driving follows a road and sailing follows a navigable channel by default. J and L take over steering, I and K adjust throttle, and F returns to route following. Roads and cross streets connect the railway, stations and shoreline paths. Station approaches have raised platforms and crosswalks. Track grades, wooded slopes, riverbanks, and waterfronts have seeded elevations. Hills can hide scenery behind them. Village paddies, crop rows and paved blocks follow the contours. Docks and buoys mark access to the channel. The terrain, towns and traffic use the same seeded coordinates as the train view.

A transfer keeps the same distance along the route. Boarding a train adjusts its timetable while the world clock, weather and moving traffic continue. Shared commands preserve the adjustment with `--train-offset`. Walking and driving keep the lateral position when it is on land. Transferring to a boat or train moves the traveler laterally to water or the track. Shore and channel banks constrain manual movement. Cars pull onto the shoulder when they block a manual drive. The player’s car pauses, then accelerates automatically when there is room. For other obstacles, press I when the way clears, J or L to steer around them, R to turn around, or F to resume following the route.

```sh
./target/release/windowseat walk --seed 1984 --start 4000,95 --heading 25 --throttle 0
./target/release/windowseat walk --seed 1984 --world alpine --start 3820,-92 --heading -45 --time 09:00 --weather clear
./target/release/windowseat drive --world riviera --camera driver
./target/release/windowseat sail --world nordlys --time 23:00 --weather clear
./target/release/windowseat drive --seed 1984 --start 3860,89 --heading 0 --start-at 0 --at 7
./target/release/windowseat drive --seed 1984 --start 3810,55 --heading 0 --start-at 0 --at 5
```

The final example starts during a car’s pull-over. `--start X,Z` takes meters along and across the track. A heading of 0° faces forward along the railway. Throttle ranges from 0 for stationary viewing to 1 for full speed. During manual exploration, seeking samples the current course from its saved starting point. A single time jump over eight minutes checks the beginning and the approach to the destination for obstacles. Ordinary playback checks the entire course.

## Save and share

Windowseat saves the active ride on exit and when you bookmark. Its state lives in `$XDG_STATE_HOME/windowseat/state.json` or `~/.local/state/windowseat/state.json`. Use `--state FILE` for a separate ride history and `--no-save` for an unsaved ride.

If the history cannot be read, the error shows its path. `--state FILE` starts a separate history and keeps the original available for recovery. A fresh export or simulation can run independently of saved state.

```sh
./target/release/windowseat --resume
./target/release/windowseat --list-bookmarks
./target/release/windowseat --bookmark 1
./target/release/windowseat --bookmark 1 --share
./target/release/windowseat --seed 1984 --at 01:24:32 --export moment.png
```

A share command carries the seed, generation version, location, clock and visual choices. Saved manual courses retain the active obstruction, recent car responses and any acceleration in progress. Use the same resolution for a pixel-identical export.

## Review a journey

```sh
windowseat --seed 1984 --camera director --simulate 00:30:00 --timeline
windowseat --seed 1984 --camera director --at 00:04:10 --export tunnel-exit.png
```

`--simulate` advances the same engine used during live playback with a supplied clock and skips drawing frames. `--timeline` logs landmarks, station stops, weather and camera cuts. In 30 minutes Komorebi seed `1984` covered 38.6 km, stopped at Hinode Harbor and Kogane Harbor, and ran from 17:30 to 05:30 in-world. After the pacing adjustment, the director made 21 cuts, down from 26, and its shortest completed shot lasted 47 seconds, up from 13. At station stops, the driver view shows a legible platform sign and illuminated shelters after dark.

## Milestone coverage

| Milestone | Delivered |
| --- | --- |
| Sunset | Framed Komorebi bay, original pixel sprites, animated clouds and waves, PNG export and Kitty graphics |
| Motion | Seeded elevations, layered ridges, moving foliage, utility poles and wires |
| Journey | Named stations, deceleration and dwell, villages and fields, tunnels, viaducts and passing trains |
| Atmosphere | Day cycle, gradual weather, glass droplets, fog, snow, storms, lit windows, pedestrians, vehicles, birds, boats and optional ambience |
| Cinematography and cities | Six camera settings, event-driven director, Afterglow skyline, street traffic and elevated track |
| Persistent exploration | Seven worlds, seven renderer-owned styles, resume, bookmarks, shareable moments and steerable travel across the shared landscape |

The CPU renderer uses authored sprites over seeded world coordinates. It caches the sky and nine nearby world chunks. Every camera uses a shared scene sampled once per frame. Side and forward views project the same elevation field, shoreline, roads, platforms, bridge railings, boats and traffic. Terrain depth hides objects behind slopes. The train’s side cameras use a longer lens set back from the track for a panoramic view. The window view places forward travel to the right while the landscape passes left. Both cameras in a dissolve share object positions, weather and light.

Visual styles are listed from the renderer catalog in `windowseat --help`. The seven styles include Nostalgia, Natural, Dreamscape, Midnight, Film, Watercolor and Cyberpunk. Cyberpunk is the first renderer-only style extension and applies neon cyan highlights with violet shadows. Existing saved style IDs remain unchanged.

Try `windowseat --seed 1984 --camera window --style cyberpunk --at 00:04:10 --export cyberpunk.png` to compare a repeatable frame.

The opening view now shows the land between the railway and the bay. Saved positions and seeds remain compatible, though PNGs can differ from earlier builds.

Kitty uploads use zlib and two alternating image IDs by default. Ghostty surfaces that report pixel dimensions receive nearest-neighbor pixels at presentation size. Other surfaces use a cell-based fit. [Kitty graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/)

## Verification

Run `tests/release.sh` to test the Rust code, install into a temporary directory, run the PTY suite against the installed executable, and simulate the half-hour journey.

Built with Rust 1.93.1 on Apple silicon macOS. Eighteen Rust tests passed, including terrain continuity and occlusion, half-hour director pacing, and the same car pull-over and restart at 15, 30 and 60 updates per second. The PTY test covered two-ID replacement, resize while paused, route overlay, snapshots, steering, an obstacle stop, turning around, car yielding, Q, SIGTERM and terminal restoration. Bookmarks and their share commands produced byte-identical exports during and after a pull-over. An opt-in probe generated a 16-second PCM track, ran through macOS `afplay` at a near-zero volume and cleaned up the temporary WAV.

```sh
cargo test --locked
python3 tests/pty_smoke.py
./target/release/windowseat --seed 1984 --simulate 48:00:00
./target/release/windowseat --seed 1984 --simulate 01:00:00
./target/release/windowseat --seed 1984 --camera director --simulate 00:30:00 --timeline
```

The 48-hour simulation covered 3,580.6 km and 247 stops with a peak of nine cached chunks. The one-hour simulation completed a full clock cycle and covered 74.7 km with five stops.

Visually inspected exports of all seven worlds, the fixed and moving Komorebi openings, the carriage, the village, the tunnel, the viaduct and Hinode Harbor. The elevation pass added reviewed Alpine hills and lake banks, a Riviera bluff and a Nordlys waterfront. The fixed Komorebi sunset export stayed byte-identical. Standalone Ghostty 1.4.0 displayed the moving scene and restored its terminal settings after 1,350 frames. A live Ghostty font-size change resized the verifying terminal from 35×105 to 26×84 cells during a 900-frame run. The process exited successfully and restored the terminal settings. A separate PTY test covered resizing while paused. The steerable Riviera drive also ran for 1,200 frames at 30.0 fps in Orca at 640×360 and restored terminal settings on exit. [Ghostty 1.4.0 release notes](https://ghostty.org/docs/install/release-notes/1-4-0)

Cargo installation passed on macOS and Ubuntu 26.04 ARM64. Ubuntu passed the same 18 Rust tests and PTY suite. Ubuntu’s Ghostty package, which reports `1.3.0-dev+0000000`, displayed the sunset through Kitty graphics under Xvfb. The test captured the artwork before and after the window resized from 29×98 to 18×70 cells, then sent Q and verified that the terminal settings were restored. [Ghostty Linux packages](https://ghostty.org/docs/install/binary)

Run the graphical smoke test on Linux with Ghostty, Xvfb, xdotool and ImageMagick installed.

```sh
cargo build --release --locked
dbus-run-session -- xvfb-run -a -s '-screen 0 1280x900x24' \
  env GDK_BACKEND=x11 LIBGL_ALWAYS_SOFTWARE=1 GSK_RENDERER=cairo \
  tests/linux_ghostty.sh
```

### Continuity checks

Run `cargo test --release --locked terrain_sweep` to check route grades, channel widths, banks, platforms and bridge joints across seven worlds and eight seeds. Failures report the measured value, allowed range and replay commands. The generation tests also check layout compatibility and shuffled chunk visits after eviction.

Optional vegetation and verge plants use world-coordinate clearance rules with a stable priority. Vegetation spacing is resolved when chunks load, then checked against candidates in neighboring chunks. House, tower, silo and verge footprints are sampled against the terrain before placement. Station signs and shelters keep fixed anchors. Tests check that all scene objects sit at their terrain or water elevation.

After building the release executable, run `python3 tests/review_sequences.py`. It exports seven short sequences for seed 1984, writes contact sheets under `target/review-sequences/` and records per-tile changes and replay commands in `metrics.json`. Inspect flagged regions for jumps. Passing scenery and intentional dissolves can also exceed the default 24/255 threshold. Use `--limit N` to adjust it.

### Adding a station animation

The station flag is a worked example. In `src/animation.rs`, define the sampled pose in `Attachment`, emit its world anchor and pose from `station_attachments`, then route it through `draw_attachment`. Use the supplied journey time, stable object phase and weather. Keep simulation and collision positions unchanged. Add artwork as a focused drawing method in `src/sprites.rs`. Both cameras in a dissolve receive the same sampled pose, with terrain clipping and lighting applied by the renderer.

The flag uses a seeded gust cycle damped by rain and amplified by storms. Pause holds the sample. In still mode ambient motion continues. Run `cargo test --locked station_flag` and inspect the same station with both cameras.

```sh
./target/release/windowseat --seed 1984 --time 10:00 --at 540 --camera driver --export target/flag-cab.png
./target/release/windowseat --seed 1984 --time 10:00 --at 540 --camera landscape --export target/flag-side.png
```

### Engine checks and benchmarks

Run the correctness checks with `cargo test --locked`. The timing suites are opt-in. Run them in order on an idle machine with an optimized build.

```sh
cargo test --release --locked benchmark_generation -- --ignored --nocapture
cargo test --release --locked benchmark_scene_sampling -- --ignored --nocapture
cargo test --release --locked benchmark_rendering -- --ignored --nocapture
cargo test --release --locked benchmark_director_transition -- --ignored --nocapture
```

Each case warms up for one batch, then reports the median and 95th percentile of 31 batch averages in microseconds per operation. Compare runs on the same machine. There are no timing thresholds.

On the local release build from 2026-12-16, chunk spacing validation measured 220 µs for a cold Komorebi world and 41 µs to stream one chunk. Alpine measured 350 µs cold and 60 µs per streamed chunk. Station scene sampling measured 71 µs in Komorebi, 101 µs in Alpine and 82 µs in Afterglow. A two-camera 960×540 dissolve measured 5.57 ms. Spacing adds work when generating a chunk, while cached world loads stay near 0.1 µs.

In a same-run 960×540 rendering benchmark, the Komorebi train window measured 4.07 ms with Nostalgia and 4.55 ms with Cyberpunk. The full-frame style grade adds about 0.48 ms per frame in this measurement.

- Generation measures a new nine-chunk world (2 loads per batch), streaming across successive chunk boundaries (12 loads), and a cached load with a nearby feature query (512 loads). It uses seed 1984 in Komorebi, Alpine and Afterglow.
- Scene sampling measures object placement, animation poses and environment sampling during a station stop in the same three regions, with eight samples per batch.
- Rendering measures one 960×540 RGB frame per sample, advancing the timestamp by 1/30 second from the opening scene. It reuses the renderer and output buffer for each case. It covers all six train settings and the default walk, drive and sail views. This includes world lookups and scaling. Simulation steps, encoding and terminal writes are excluded.
- The director transition benchmark samples the first station approach while both the window and driver views are being drawn.

The existing `--benchmark` command below measures the full pipeline. Its generation column combines simulation and rendering.

### Historical throughput before shared terrain rendering

The local benchmark rendered 450 fixed-view frames per run. It writes the Kitty stream to `/dev/null` to isolate application rendering and encoding.

| Resolution | zlib generation | zlib encoding | zlib packet | Raw packet |
| --- | ---: | ---: | ---: | ---: |
| 960×540 | 0.33 ms | 0.66 ms | 84.3 KiB | 2,029.5 KiB |
| 640×360 | 0.23 ms | 0.38 ms | 50.7 KiB | 902.1 KiB |
| 320×180 | 0.15 ms | 0.16 ms | 21.8 KiB | 225.6 KiB |

A terrain-heavy Alpine walk at 960×540 averaged 7.68 ms to render and 1.30 ms to encode in a 450-frame headless benchmark. A Riviera drive at 640×360 averaged 4.65 ms to render and 0.49 ms to encode. The Alpine walk sustained 30.0 fps over 450 frames at 960×540 in Orca. It averaged 10.47 ms for generation, 1.32 ms for encoding and 12.20 ms for terminal writes, with 35.5% process CPU and 8.1 MiB peak RSS.

At 960×540, rebuilding the fixed sky each frame raised generation from 0.33 to 0.46 ms. Single-ID replacement changed the average packet by 0.1 KiB in the same scene. A moving 960×540 scene averaged 0.58 ms for generation, 0.82 ms for encoding and 99.6 KiB per Kitty packet.

Live measurements in Orca’s terminal use the fixed Komorebi view and report process CPU, peak RSS and time spent writing each frame to the terminal.

| Resolution | FPS | Write per frame | Transfer | CPU | Peak RSS |
| --- | ---: | ---: | ---: | ---: | ---: |
| 960×540 | 30.2 | 3.87 ms | 2.61 MB/s | 9.8% | 7.0 MiB |
| 640×360 | 30.2 | 2.18 ms | 1.57 MB/s | 6.4% | 5.3 MiB |
| 320×180 | 30.2 | 1.54 ms | 0.67 MB/s | 4.1% | 4.2 MiB |

```sh
./target/release/windowseat --seed 1984 --still --resolution 960x540 --benchmark 450
./target/release/windowseat --seed 1984 --still --resolution 960x540 --benchmark 450 --encoding raw
./target/release/windowseat --seed 1984 --still --uncached --benchmark 450
./target/release/windowseat --seed 1984 --still --replacement single --benchmark 450
./target/release/windowseat --seed 1984 --still --resolution 960x540 --frames 150
```

### Roadmap

The [Windowseat roadmap](PLAN.md) lays out short-term work on landscape continuity and animation, followed by independent rendering styles, weather extensions and combined journey tests.

### Current limitations

Exploration uses a continuous strip of terrain around the rail corridor. Obstacle stops and car pull-overs apply to manual travel. Automated trips follow their seeded schedules. Ambience uses macOS `afplay`.
