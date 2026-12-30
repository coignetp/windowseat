# Windowseat

Windowseat is an endless, silent-by-default pixel-art journey through four seeded landscapes. The train drives itself through Komorebi, Alpine, Nordlys and Cyberpunk, with animated scenery, changing weather and six camera views. Each world carries its own fixed Nostalgia look. The Rust engine can run in Ghostty or in a browser through WebAssembly.

Live playback targets 30 FPS in the terminal and caps browser rendering at 60 FPS. Native live playback uses at most two renderer workers by default, with `RAYON_NUM_THREADS` available to override the limit. Benchmarks run uncapped.

## Run in Ghostty

Build and launch the terminal app:

```sh
cargo build --release --locked
./target/release/windowseat
```

The terminal app uses Kitty graphics. If your terminal or multiplexer supports Kitty graphics but the capability check fails, pass `--skip-graphics-check`. Cargo can install the command with `cargo install --path . --locked`.

Choose a world, weather, camera, or seed with command-line options:

```sh
./target/release/windowseat --world alpine --camera director
./target/release/windowseat --world nordlys --weather snow --time 21:00
./target/release/windowseat --weather drizzle
./target/release/windowseat --world alpine --weather sleet
./target/release/windowseat --seed 1984 --still
./target/release/windowseat --seed 1984 --at 01:24:32 --export moment.png
./target/release/windowseat --seed 1984 --at 01:24:32 --diagnostic --export route-map.png
```

Run `windowseat --help` for the complete option list. Each new trip gets a seed; press **Tab** to view it. Use `--seed N` to replay a trip and `--resume` to continue the saved one.

## Cycle or watch a landscape

```sh
./target/release/windowseat cycle --landscape shore --seed 1984 --time 09:00
./target/release/windowseat lookout --landscape shore --seed 1984 --time 09:00
./target/release/windowseat lookout --start 0,107 --heading 48 --seed 1984 --at 30 --export bay.png
```

The default corridor contains a railway. The shore has paths, roads and a
channel with no rail service. Choosing the shore alone starts at a lookout.
A lookout holds its position while daylight, weather, boats and plants
continue moving. Space freezes the entire scene. The older `--still` option
also holds the local clock while ambient animation continues.

## Controls

| Key | Action |
| --- | --- |
| 1–6 | Select window, carriage, driver, exterior, landscape or director view |
| Tab | Show route, speed, distance, ETA, clock, weather and seed |
| Space | Pause or resume |
| Left / Right | Seek 30 seconds backward or forward |
| Up / Down | Adjust playback speed |
| T / W / D / A | Travel by train, walking, driving or sailing |
| C / O | Cycle the path or hold the current position as a lookout |
| J / L | Steer while exploring |
| I / K | Increase or decrease exploration throttle |
| R | Turn around while exploring |
| F | Switch between manual steering and route following |
| G | Cycle Komorebi → Alpine → Nordlys → Cyberpunk, keeping the seed and time. Exploration returns to route following. |
| N / B / S | New seed, bookmark or PNG snapshot |
| M / − / + | Toggle ambience or adjust its volume |
| Q / Esc / Ctrl-C | Exit |

During exploration, **1–5** choose a direction and height; **6** restores that mode’s default view. Walking follows a shore path, driving follows a road and sailing follows a channel. Steering and throttle take over from the route, and **F** returns to route following.

## Run in a browser

The browser viewer runs the same Rust renderer as the terminal application. It renders a 480×270 image. Choose a world, landscape, travel mode, camera and unsigned 64-bit seed. Share copies a link to the current preset and time. Choose Window, Carriage, Driver, Exterior, Landscape or Director. Select Cyberpunk directly or press **G** to cycle worlds.

Install the WebAssembly target once, then build the viewer:

```sh
rustup target add wasm32-unknown-unknown
./scripts/build-wasm.sh
```

This generates `target/wasm/windowseat.html` and `target/wasm/windowseat.wasm`. Serve that directory over HTTP and open the page:

```sh
cd target/wasm
python3 -m http.server 8000
```

Visit <http://localhost:8000/windowseat.html>. Browsers restrict loading WebAssembly from a `file://` URL, so use a local server as above.

Use **Replay** to open an experience JSON file locally. Reload the page to
return to presets. Camera shortcuts remain available during replay.

## Save, share and export

Windowseat saves the active ride on exit and when bookmarking. State is stored under `$XDG_STATE_HOME/windowseat/` or `~/.local/state/windowseat/`. Pass `--state FILE` to use another history, or `--no-save` to disable saving.

```sh
./target/release/windowseat --resume
./target/release/windowseat --list-bookmarks
./target/release/windowseat --bookmark 1 --share
./target/release/windowseat --seed 1984 --at 01:24:32 --export moment.png
```

PNG exports are headless and deterministic for a given seed, world, time and resolution. Use `--resolution 640x360` or another size between `32x18` and `3840x2160`.
`--diagnostic` exports the same sampled scene as a route map showing channels, routes, landmarks and object anchors.

## Sample the engine from Rust

```sh
cargo run --release --locked --example journeys
./target/release/windowseat --experience target/journeys/cycle.json --at 5 --no-save
```

[The example](examples/journeys.rs) writes three recordings, two views per
scene and their maps to `target/journeys/`. Open the same JSON in the browser
or pass `--export frame.png` to the native command. A recording carries
ordered inputs. A bookmark or `--share` saves one resumable state.
[The rendering guide](RENDERERS.md) documents the Rust and Wasm APIs.

## Worlds

| World | Landscape |
| --- | --- |
| Komorebi | Japanese fishing villages, fields, cedar forests and a coastal railway |
| Alpine | Viaducts, glacial lakes and mountain villages |
| Nordlys | Fjords, pine forests, fishing ports and auroras |
| Cyberpunk | Neon towers, flying taxis and Market Station |

Each world has a fixed Nostalgia palette built into its visual identity. There is no separate style selection.

Weather presets include clear, partly cloudy, drizzle, rain, fog, sleet, snow and storm. Drizzle adds light rain; sleet blends rain and snow. Automatic weather changes are deterministic and can be replayed by seed and elapsed time.

### Adding a weather type

Weather IDs, climate eligibility, transition duration, precipitation, visibility, wind, surface wetness, accumulation, lighting and sound values are defined in `src/weather.rs`. To add a type, add one `Weather` ID and its `WeatherDefinition` entry, then add its climate-selection rule there if it should appear automatically. Presentation code consumes the resulting `Conditions`; it does not select or define weather types. Replay an explicit preset with `--weather NAME`, or inspect automatic transitions with `--seed 1984 --simulate 00:30:00 --timeline`.

## Development

Run the Rust checks with `cargo test --locked`. `tests/release.sh` builds and installs the CLI in a temporary directory, runs the terminal interaction checks, and simulates a journey. The [roadmap](PLAN.md) coordinates [world generation](PLAN.md#world-generation-roadmap), [scene rendering](PLAN.md#scene-rendering-roadmap) and [graphics](PLAN.md#graphics-roadmap). Start with the [implementation queue](NEXT.md) and use the [ride checklist](RIDE.md) for release review.

The renderer uses authored pixel-art sprites over seeded world coordinates. A shared scene feeds each camera, so rolling shore hills, occasional arched water bridges, roads, platforms, traffic and animation stay aligned as the view changes. The browser build exposes the renderer through a small WebAssembly interface; terminal input, audio and persistence remain part of the native application. See [RENDERERS.md](RENDERERS.md) for the scene boundary and diagnostic renderer.

## Contributing

See [the contribution guide](CONTRIBUTING.md) for catalog registration, replay
checks, visual review and offline station audio. The [generation 3 review](REVIEW.md)
records the reference shots, benchmark results and remaining playback checks.
