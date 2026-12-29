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

Start with [the review queue](NEXT.md). Preserve the endless silent train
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

Each row ends in a review decision. The columns can proceed together using
the same recorded inputs. The IDs link work here to the detailed plans.

| Milestone | World generation | Scene rendering | Graphics | Exit evidence |
| --- | --- | --- | --- | --- |
| 1 · Explain the view | W1 map bay and canal | S1 align traces and replay | G1 watch both openings | Annotated reference clips, quiet control and a decision for Cyberpunk 31 |
| 2 · Finish one journey | W2 prove support and sightlines | S2 prove continuous motion | G2 finish Komorebi through departure | Two seeds, both sizes, a tracked subject and a clean stop. Every change has an unchanged control |
| 3 · Cover the product | W3 extend regional and Shore checks | S3 verify time, transfers and hosts | G3–G4 review regional identity and weather | Eight two-leg route reviews, Shore comparisons, recorded defects and regression cases |
| 4 · Qualify release | W4 sweep and compatibility | S4 measure sustained delivery | G5 approve live playback | [Release matrix](RIDE.md#verification-and-release), results and unresolved issues in [REVIEW.md](REVIEW.md) |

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
