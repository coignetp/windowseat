# World generation roadmap

[Roadmap](PLAN.md) · [Current queue](NEXT.md) · [Replay instructions](CONTRIBUTING.md#isolated-world-review)

**[Station priority](STATIONS.md)** — Define one station layout for scenery and support. Verify clearances, access and boarding before adding sizes and settlement connections. See the [subsequent journey work](JOURNEY.md).

Provide a repeatable answer to what exists at a location, even when the
traveler arrives from the opposite direction or after a long seek. Use
[src/world.rs](src/world.rs) for seeded chunks and features,
[geography](src/geography.rs) for sections and routes, and
[placement](src/placement.rs) for candidate support and clearance.

Generation 3 already has [seam and eviction tests](src/checks/generation.rs),
[terrain checks](src/checks/terrain_sweep.rs) and a rail-free Shore preset.
The [last review](REVIEW.md#journey-api-and-shore-verification--2026-12-18)
caught a plant appearing 141 m ahead at x = 768 m. Shore now searches
15 columns each way. Retain the corridor's existing range as a control.

## W1. Map the openings

1. Resolve entry, center, widest and exit from [water pins](tests/water_pins.json)
   for Komorebi 1984 and 1985. Add 187 s as a quiet control on 1984.
   Map the near bank, water extent, bridge ends, nearby buildings, vegetation
   and boat course. Save feature keys and candidate rejection reasons.
2. Repeat around Cyberpunk 31 at 2375.952–2388.952 s. Mark which foreground
   objects remain after the opposing train clears. Pass the coordinates
   to [S1](SCENE.md) and the paired views to [G1](GRAPHICS.md).
3. Compare sorted keys, coordinates and support in fresh, warm, reverse and
   evicted loads. Check both sides of the nearest chunk seam. Separate a
   missing object from an object outside the sampled neighborhood.

**Accept** when the same bounded area yields the same sites regardless of
load order, and each suspected obstruction has a map location or a recorded
scene-level explanation. A low water count alone cannot justify moving a lot.

## W2. Verify ground and sightlines

- Trace the bank across a chunk edge. Check that adjacent sections agree on
  water extent and path height. Follow bridge ends to supported ground and
  verify foundations against the same terrain used by navigation.
- Sample the complete shuttle course including turns. Report the first key
  and location that leave the water. Give scene rendering valid positions
  for testing wake clipping behind a roof and a bank.
- Compare walking eye level with the train and lookout near the [rural
  houses](REVIEW.md#regional-houses). Revisit the 500 m walking samples.
  Identify terrain, path height or foreground density before proposing edits.
- If G1 confirms a persistent blockage, change one placement or terrain
  rule in isolation. Compare the next opening, quiet control, neighboring
  chunks and both seeds. Preserve intentional enclosure between landmarks.

**Accept** when there are no unsupported structures, duplicate seam owners
or land crossings in the fixtures. Document each deliberate obstruction.
Send any changed coordinates through W4 before replacing references.

## W3. Expand beyond the bay

| Case | Generation checks | Handoff |
| --- | --- | --- |
| Alpine lake | Match viaduct supports to slope and inspect the long opening for repeated fir groups | Pier bases and ridge references |
| Nordlys harbor | Check headland continuity and building spacing through district changes | Harbor lots and keys for window lights |
| Cyberpunk canal | Follow wall, channel and workshop footprints to Market Station | Canal edges and platform bounds |
| Shore | Sample cycling and lookout around x = 768 m and additional seams in both directions | Shared nearby plant keys, path, navigable water and empty rail lists |

Extend the 14 s Shore cycling and lookout samples across additional seams.
Check nearby features within the tested 150 m neighborhood across the
boundary, allowing legitimate range entry and exit. Exercise reverse travel,
cache turnover and a rejected rail start. Check for invisible railway
clearance by comparing candidate rejections with actual route availability.

Report spacing, runs of identical variants and sparse sections alongside
existing object-kind counts. Ask graphics to compare visible shapes before
classifying repetition. Preserve the seed, interval and warm-up for outliers.

**Accept** when every reference route has a mapped opening, quiet stretch
and station, and the same Shore patch agrees from two supported positions
within overlapping coverage. Report coverage separately for each preset.

## W4. Release and compatibility

1. Run the [release checks](NEXT.md#release-checks) with at least 100 seeds
   per corridor region. Record actual sample counts, missing landmarks,
   seam failures and longest low-visibility runs. Report Shore coverage
   separately. Promote confirmed defects to small named fixtures.
2. Compare generation 3 feature keys, route geometry and station times with
   the previous accepted revision. Verify old saves, shared moments and
   water pins. Keep the recording schema version independent of generation.
3. For an incompatible layout or schedule, document the generation decision,
   how existing saves reopen or migrate, how unsupported links fail and how
   pins are regenerated. Retain the old evidence and review changed routes
   before accepting new pins. Never refresh expectations on failure.

**Accept** when hard invariants pass, all identity changes have a reviewed
compatibility decision and advisory outliers have replayable examples.
