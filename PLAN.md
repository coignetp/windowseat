# Windowseat roadmap

**All three streams now have repeatable checks across four regions and
100 seeds per region.** This is a shared automated baseline. Graphics
still has the largest gap in live review, followed by scene delivery.
The [latest review](REVIEW.md#cross-stream-verification) separates measured
coverage from the remaining release decisions.

| Workstream | Automated evidence | What still limits release |
| --- | --- | --- |
| [World generation](WORLD.md) | Corridor seams, support, eviction and Shore cycling and lookout checks across 400 seed and region pairs | Broader Shore seam coverage and classification of recurring blocked views |
| [Scene rendering](SCENE.md) | Projected tracks, exact Shore frame replay, metro depth order and matched 30/60 Hz bay samples | Other moving silhouettes, transfers and sustained host pacing |
| [Graphics](GRAPHICS.md) | Water visibility and contrast across the same routes, two-size regional fixtures, ferry and sign measurements after occlusion | Normal-speed review of regional identity, weather, legibility and fatigue |

Start with [the station queue](NEXT.md). Preserve the endless silent train
default. Use cycling and lookout to separate travel motion from changes
in the landscape.

## Ownership

| Question | Owner | Output the next stream can rely on |
| --- | --- | --- |
| What exists here and what supports it? | World generation | Seeded geography, route availability, sites, stable keys, bounds and support in meters |
| Where is it at this instant and which pixels can it cover? | Scene rendering | Observer and actor poses, weather state, shot timing, projection, depth, clipping and frame delivery |
| What should the viewer recognize and follow? | Graphics | Silhouettes, materials, palette, lighting, animation appearance, framing feedback and visual acceptance |

For a boat, world generation supplies navigable water and placement. Scene
rendering evaluates its course, wake attachment and occlusion. Graphics
draws the hull, foam and reflected light. Diagnose a mismatch in that order.
Some files, especially `projection.rs`, serve more than one stream.

Use the [implemented API](RENDERERS.md) and [working example](examples/journeys.rs).
Ride configures the start, Experience records inputs and a prepared sampler
answers absolute-time queries. The map and pixel views consume the same Scene.
Cycling, lookout, Shore and schema 1 playback already ship in the codebase.

## Delivery order

The first milestone is a reliable arrival, stop and departure at Hinode
Harbor and Market Station. P0–P2 implementation is now in the generation 4
build; the test evidence and remaining live review are recorded in
[REVIEW.md](REVIEW.md#p0-p2-station-and-train-completion--2026-12-30).
[P0 and P1](STATIONS.md) describe the station work. [P2 through P6](JOURNEY.md)
cover the rest of the ride. Each row produces a reviewable result. The W, S
and G links below describe how to verify it.

| Iteration | Priority and dependency | World generation | Scene rendering | Graphics | Exit evidence |
| --- | --- | --- | --- | --- | --- |
| 1 | P0 · Start now with P5 baseline | One station layout, support and access | Stop position, depth and aperture | Name and platform visibility | Two complete reference stops, regional matrix and per-fault regressions |
| 2 | P1 · After shared layout | Four sizes with valid track connections | Shared bounds and lighting anchors | Regional architecture | 16 region and size combinations plus natural distribution |
| 3 | P1 · After boarding checks | Actor paths and reserved door space | Dwell timeline, boarding and cues | Passengers, boards and weather details | Short and long dwell replays including seek and pause |
| 4 | P2 · After stable stops | Track geometry and tunnel portals | Braking, wheel contact and Director | Tunnel lighting and suspension | Continuous 30-minute ride and dense arrival |
| 5 | P3 · After station entrances | Streets, parcels and banks | Opening and obstruction traces | Settlement transitions | Connected entrances and reviewed bay and canal clips |
| 6 | P4 · After stable geometry | Material identity and exposure | Distance detail and lighting | Textures, weather and atmosphere | Paired motion clips at both sizes in four regions |
| 7 | P5 · Measure throughout | Bounded site and chunk caches | Profile, cull and pace output | Compare optimized frames | Stage timings, physical host results and 60-minute memory trace |
| 8 | P6 · After site and performance checks | Regional networks and landmarks | Long transitions and compatibility | Seasonal and regional variants | Natural seeds, controls and full release review |

## Existing verification work

| Scope | World generation | Scene rendering | Graphics |
| --- | --- | --- | --- |
| Reference cases | [W1](WORLD.md) map bay and canal | [S1](SCENE.md) align traces and replay | [G1](GRAPHICS.md) watch both openings |
| Complete journey | W2 support and sightlines | S2 continuous motion | G2 Komorebi through departure |
| Product coverage | W3 regional and Shore checks | S3 time, transfers and hosts | G3–G4 regional identity and weather |
| Release | W4 sweep and compatibility | S4 sustained delivery | G5 live playback |

Use existing clips immediately. If a placement change moves a subject,
repeat its scene and graphics checks before accepting the new composition.
If a draw change alters a world key or pose, stop and locate the first
divergent stage. Keep generation 3 as the baseline. Review seeded layout
or schedule changes separately with the migration plan in [W4](WORLD.md#w4-release-and-compatibility).

## Evidence and scope

- For each edit capture the affected case and a nearby control. Compare
  world data, sampled state, then pixels. Require exact same-build replay.
  Explain intended differences between revisions.
- For each pull request run the Rust suite and short [replay checks](CONTRIBUTING.md#isolated-world-review).
  Include the relevant route, view, time and failure artifact. Keep timing
  advisory on shared machines.
- For release run the [full queue](NEXT.md#release-checks). Keep manifests
  and reports under a fresh revision directory in `target/plan-review/`.
  Commit compact cases and decisions. Record skipped checks as open.
- Keep new regions, additional travel modes and renderer replacement outside
  this cycle. Optional native sound remains a [ride check](RIDE.md#native-listening-session).
