# Implementation queue

## Completed implementation · P0–P2

Generation 4 now has a shared station layout, four size variants, regional
station details, deterministic boarding, aligned train doors and track
geometry, eased braking, and short/long tunnel fixtures. The 240-case station
matrix passed; see the [completion record](REVIEW.md#p0-p2-station-and-train-completion--2026-12-30).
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

1. [W2](WORLD.md) checks bank, bridge and boat support. [S2](SCENE.md)
   compares the projected outline and wake at 30 and 60 Hz. [G2](GRAPHICS.md)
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
