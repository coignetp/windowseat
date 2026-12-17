# Generation 3 review against e6c1dd7

The release script passed with 98 active tests, temporary installation,
PTY smoke and a 30-minute simulation. All eight 30-minute timeline outputs
matched the baseline byte for byte for seeds 1984 and 1985. Director PNGs
at 197.75, 420, 539.5 and 560 seconds matched for both seeds in all three
non-city worlds at 320×180. City facade, shelter and reflection pixels
changed deliberately. Layout and station schedules retain generation 3.

The release profile also passed all seven normally skipped benchmarks and
listening sample tests. After fixes for rapid pause, stationary movement
sounds, pending cues on transfers and world changes after boarding,
32 director captures matched their pre-fix images across both seeds.
The PTY test checks that key 5 saves Landscape in a bookmark and key 6
saves Director on exit.

The viewer passed the built-page test. Removing the Cyberpunk option
caused the expected failure. An instrumented copy in isolated headless
Chrome retained 3,407,872 bytes of WASM linear memory from the eighth to
the twenty-fourth paused world switch. That measure excludes browser
heap and graphics buffers. The test exercised a seed change and all six views.

## City route

```sh
cargo build --release --locked
mkdir -p target/plan-review
bin=target/release/windowseat
"$bin" --no-save --generation 3 --seed 1984 --world cyberpunk --time 19:25 --weather clear --at 2337.687 --camera landscape --resolution 320x180 --export target/plan-review/canal.png
"$bin" --no-save --generation 3 --seed 1984 --world cyberpunk --time 17:30 --weather rain --at 539.5 --camera window --resolution 480x270 --export target/plan-review/market-window.png
```

Market arrival is 00:09:01 and departure is 00:09:39. The first scenic
canal bridge comes later. The diagnostic map shows the railway running
along the bank with a separate bridge spanning the water. A rail crossing
would require a separate geography change. Near buildings and a passing
train hide much of the channel at 2329.855 seconds.

The water pins use 25 evenly spaced landscape samples across each landmark.
A temporary solid mask on exposed water measured pixels remaining after
occlusion. The most exposed interior sample for Cyberpunk showed 3,639
pixels at 2337.687 seconds versus 980 at the center. For seed 1985 it
showed 5,902 at 1619.709 seconds versus 2,492 at center. These are sampled
maxima. Komorebi and Nordlys use nearby bridge openings and Alpine uses a lake.

At 560 seconds in rainy Komorebi with a 06:00 start, a trial roof drip
changed one of 26 window frames at 320×180 and two at 480×270.
Landscape gave the same counts and driver gave nine and thirteen.
The trial was too hard to see consistently to justify retaining it.

## Local measurements

Three release runs per world used the market command above with
`--camera driver --benchmark 90` in place of the window camera and export.
Values are medians of the three runs, baseline → current.

| World | Generation p95 ms | Encoding p95 ms | Peak RSS MiB |
| --- | --- | --- | --- |
| Cyberpunk | 5.10 → 5.01 | 0.48 → 0.45 | 10.3 → 10.2 |
| Komorebi | 5.02 → 4.71 | 0.48 → 0.42 | 10.1 → 10.1 |

The offline mixer delivered one release and one latch at each tested
update rate, with onset detected within one update. The 60-second
clear and drizzle renders stayed below clipping. Crossed cues enter a
FIFO and play at the next available callback block. Long stalls can delay
them. No device latency can be inferred from these results.

## Remaining review

An unmodified viewer in headless Chrome completed two paused world cycles,
rapid resume and pause, a seed change and all six camera selections.
Over 20 animation intervals per view the p95 was 16.7–16.8 ms. This short
localhost check does not measure sustained performance on a physical display.

Real Ghostty delivery, human motion and listening
review and physical device measurements against the 100 ms goal remain
open. The local review sampled frames across the six-view clips. It did
not exhaustively classify every flagged pair. Use the replay commands in
`target/plan-review/metrics.json` for individual frames.
