# Implementation queue

## Now · Reproduce a complete station visit

Follow [iteration 1](PLAN.md#delivery-order) and the [station plan](STATIONS.md).
Start with Hinode Harbor and Market Station. Use the actual timetable for
each seed. The commands below capture the existing station event. Extend
the exporter for the full visit in task 0.1.

```sh
python3 scripts/world_review.py run station --world komorebi --seed 1984 --camera window --stage world
python3 scripts/world_review.py run station --world komorebi --seed 1984 --camera window --stage motion --passes
python3 scripts/world_review.py run station --world cyberpunk --seed 1984 --camera window --stage motion --passes
```

- [ ] **0.1** Capture approach through departure and record the first
  reproducible fault or a pass. Include [P5 baseline timings](JOURNEY.md#p5--performance-and-resources).
- [ ] **0.2** Share the station layout between scenery, ground support,
  shadows and lighting. Compare generation 3 anchors before and after.
- [ ] **0.3** Verify footprints, access and boarding alignment. Fix confirmed
  conflicts and retain the failing cases.
- [ ] **0.4** Check camera framing, depth and name readability. Run the
  [station matrix](STATIONS.md#verification-matrix) and log results.
- [ ] **P1** Build the four layout sizes, regional artwork and boarding
  sequence in that order. Continue with [P2–P6](JOURNEY.md).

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
generation 3, 09:00, clear, Window, 320×180 and 30 Hz for these cases.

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
