# Windowseat visual roadmap

Start with one rainy evening at Hinode Harbor. Make the platform easy to read from a moving train, then carry the same lighting and composition principles into all three worlds. Keep the Nostalgia palette, existing routes and station schedules. The [world art plan](WORLD_ART_PLAN.md) gives regional art direction and examples.

## Reference journey

Use Komorebi, seed 1984, generation 3. The clock advances during travel. Starting at 14:30 puts arrival at 18:06 local time. Repeat with a 06:00 start for daylight and 17:30 for night. Use clear weather and drizzle at the same time to isolate the effect of wet surfaces.

| Elapsed time | Camera | What to inspect |
| --- | --- | --- |
| 00:08:59.5–00:09:01 | Driver | Track clearance, platform edge and first view of the shelter |
| 00:09:20 | Window and landscape | Sign readability, roof shadow, lamp placement and reflections during the stop |
| 00:09:39–00:09:55 | Exterior | Platform end, changing occlusion and transition back to open scenery |
| 00:20:22–00:20:58 | Window | Compare Kogane Harbor with Hinode Harbor under matching local light |

For a daylight comparison at 09:44 local time, capture 00:09:20 with a 06:00 start and 00:20:40 with a 01:28 start. Use the same weather. Confirm event times with the timeline when changing seeds, worlds or generation.

### Capture sets

Use the smallest set that answers the question under review. Keep the original frames alongside each candidate.

| Set | Shots | Decision |
| --- | --- | --- |
| Light | Hinode at 560 s, window view, three start times × clear and drizzle | Do changes respond to light and surface wetness independently? |
| Approach | Driver from 539.5 s, 12 frames spaced 0.25 s apart, then normal-speed playback from 525 s | Does the eye follow the platform edge into the stop without flicker? |
| Architecture | Both stops below in each world, 560 s and 1240 s, matched daylight, window and exterior | Can the regional roofline and the differences between stops be seen at train speed and at rest? |
| Motion | Same rainy dwell with animation disabled and enabled, followed by a dry control | Does the new effect remain attached, occasional and weather-dependent? |

Generation 3, seed 1984 uses the same first two stop intervals in all three worlds. Recheck the timeline before reusing these times with other seeds.

| World | First stop | Second stop | Compare |
| --- | --- | --- | --- |
| Komorebi | Hinode Harbor | Kogane Harbor | Roof pitch, entrance position and planting |
| Alpine | Silber Dorf | Tannen Dorf | Eave depth, masonry base and bench placement |
| Nordlys | Fjordvik Nord | Havn Nord | Windbreak, board colors and waiting-room windows |

## 1. Lighting and weather

- [x] Tune sky, distant ridges and nearby silhouettes together in `src/sky.rs` and `src/landscape.rs`. Keep distant layers softer than the roofline and platform edge, including under cloud cover.
- [x] Replace the station-centered tint in `src/projection.rs` with pools centered on the existing lamp anchors. Fade them in through dusk and keep the space between lamps darker.
- [x] Coordinate the paving with `wet_ground` in `src/render.rs`. Break up wet reflections, mask sheltered surfaces and soften highlights under snow.

### Implementation order

1. **Establish the daylight palette.** Compare adjacent sky, ridge, tree and roof colors in a clear frame. Keep the strongest light–dark edges near the platform lip and sign. Check the same silhouette under overcast light before tuning the night palette.
2. **Locate the light sources.** Use the lamp positions emitted by the world. The current pair sits 33 units before and 44 units after the station center. Derive the lighting from those objects so a layout change moves the illumination with them. Gather nearby lamps once per scene and skip samples outside each light’s reach.
3. **Separate light from reflection.** Apply a soft warm falloff to dry paving. Add narrow interrupted highlights on wet exposed paving, with variation keyed to ground coordinates. Keep the light visible on dry ground. Snow should diffuse the lit area and suppress the wet streaks.
4. **Check the final drawing order.** The current wet-ground pass draws a screen-space pattern near the bottom of the frame. Inspect it over the new paving, shelter posts and passing train. Prevent a second highlight from being painted across foreground objects. Keep rain on the window independent of puddles outside.

| Deliberate test change | Expected result |
| --- | --- |
| Remove one lamp from the fixture | Its contribution disappears and the opposite pool stays in place |
| Move the camera while holding world time fixed | A marked point on the paving retains its illumination when visible |
| Cover half a wet patch with a shelter | The exposed half retains the wet highlight and the covered half retains diffuse light |
| Sample both sides of dusk onset | Brightness follows the shared night factor without a single-frame switch |

**Automated validation.** At fixed night lighting, sample the paving under each lamp, between them and outside their reach. Compare the contribution with lamps disabled at the same points. Moving one fixture in a test scene should move its pool. Check dry, wet and sheltered samples separately.

**Visual acceptance.** Watch a dusk transition from the cab and window. The lamps brighten gradually, reflections stay on the ground, the platform edge remains visible and the sign stays readable at rest. Check an empty stretch of track for stray light.

## 2. Landscape composition and decoration

- [ ] Select one leg per world and mark the point where a major view opens up. Frame a bay in Komorebi, a lake below a viaduct in Alpine and a fjord in Nordlys.
- [x] Shape foreground gaps around those views. Use grouped trees and fences to frame the middle distance. Simplify fine detail at distance to reduce shimmer.
- [x] Add one regional detail group per world, starting with field banks, stone walls and jetty posts respectively. Place them along suitable terrain features with gaps between groups. Keep decorative randomness independent of route and terrain generation.

### Build one landscape sequence per world

| World | Before the opening | Main view | How the view closes |
| --- | --- | --- | --- |
| Komorebi | Cedar trunks and short garden fences | A low field edge leaves a strip of bay visible beyond it | A cluster of roofs leads into the harbor |
| Alpine | A wooded cut with a low retaining wall | A gap reveals the curve of the lake and bridge supports | A rising meadow brings the foreground back gradually |
| Nordlys | A sheltered slope with scattered pine | A low headland exposes open water against a distant ridge | A jetty and sheds introduce the next settlement |

Find a suitable existing location for each composition using the route contact sheets. Record the start, widest opening and end in elapsed seconds. If the terrain lacks a proposed feature, choose a comparable local view. Preserve seeded geography. The regional framing and detail groups are in place; exact three-point view pins on a reviewed route remain open.

### Placement and scale

- **Field banks.** Follow field edges on gentle terrain. End before a path or water crossing. Vary length and leave occasional access gaps.
- **Retaining walls.** Follow the uphill side of a cut. Step the top edge with the grade and terminate at bridge approaches. Avoid isolated segments that appear suspended.
- **Jetty posts.** Align groups with existing shore access. Check contact against the local waterline and leave the sailing channel clear.
- **Distance.** Draw close groups with a few distinct edges, merge middle-distance details into solid forms and omit distant single-pixel accents. Scrub camera motion through each transition to catch sudden disappearance.
- **Conflict handling.** Resolve optional props against existing footprints in `src/placement.rs`. Drop a conflicting decoration before displacing a required structure. Keep purely painted details inside the parent sprite’s bounds.

For each group, test one suitable site, one blocked site and one crossing a chunk edge. Include an intentionally invalid placement to show that the check can catch the defect.

**Automated validation.** Extend generation fixtures for new prop kinds. Cover steep ground, shorelines, occupied sites and chunk boundaries. Regenerate in reverse order and after eviction. Compare IDs and positions, then disable decorations and confirm terrain samples, tracks and station times are unchanged.

**Visual acceptance.** Review each marked opening in landscape and driver views at normal speed. The distant subject should remain recognizable through the opening. Repeat on a second seed per world to catch repeated spacing, abrupt density changes and obstructed views. Save the elapsed time of any defect.

## 3. Stations with local character

- [x] Rework the existing shelter silhouettes around tiled eaves in Komorebi, broad pitched roofs in Alpine and glazed windbreaks in Nordlys. Reuse the sign, lamp and platform anchors.
- [x] Compose the approach, stop and departure together. Lead a visible path to the entrance, leave clear space around the name and taper the platform into local scenery.
- [x] Vary two consecutive stops per world through shelter size, seating and one local prop group. Check the longest generated names before settling the sign dimensions.

### Build a reusable stop layout

1. **Block out the platform.** Mark the track edge, walking route, crossing, shelter footprint, sign and lamp positions in a diagnostic capture. Reserve the path from the entrance to the boarding area before placing seating or planters.
2. **Draw the shelter at three distances.** Start with roof and supports in `src/sprites.rs`. Add regional materials once the silhouette works in the driver view. Reserve small details such as bracket shadows, a timetable or a crate for close views.
3. **Vary the stops.** Give the first Komorebi stop a planter near the entrance and the second a bicycle rack at the far end. Try a short bench versus a longer covered seating area in Alpine, and an open windbreak versus an enclosed waiting room in Nordlys. Omit optional details if they obscure the sign or narrow the path.
4. **Verify the sign at actual size.** The current sprite draws lettering above scale 0.88 and caps it at 24 characters. Test short, longest generated and 24-character labels immediately below and above that threshold. Check that the first and last glyphs fit the panel. Require readable lettering in the intended close view and a stable sign silhouette at distance.
5. **Inspect occlusion.** Follow a shelter post as it passes in front of the bench and behind the window frame. Walk the platform in both directions. Check for light leaking through opaque walls, doubled posts or visible gaps beneath the base.

**Automated validation.** Extend the existing side and driver station projection test to cover shelter and lamp anchors. Check that prop footprints avoid the track, crossing and walking route. Verify identical station names and layouts after seeking away and back.

**Visual acceptance.** Compare two stops per world in matching light, first with names hidden to judge regional identity and then with names visible to check lettering. Inspect the entire stop from the window and walk past the shelter to catch floating props or blocked entrances.

## 4. Optional animation

- [ ] Prototype a single drip from a shelter eave during drizzle. Anchor it to the roof, stop it at the paving and end emission when the rain clears. Derive phase from journey time and shelter identity.
- [ ] Compare equal-length clips with and without the effect. Keep it only if it makes the rain easier to perceive without drawing attention away from the station.

### Motion cases

| State | Behavior to implement and check |
| --- | --- |
| Dry roof | No droplets, including after a direct seek into clear weather |
| Drizzle | A bead forms at one eave tip, falls and ends on the paving without crossing a bench |
| Rain easing | Finish a visible fall and stop spawning new drops once the roof dries |
| Two visible shelters | Stagger phases using stable shelter identities. Adding a third shelter leaves both phases unchanged |
| Pause or camera dissolve | A paused drop stays fixed in world space. Both views sample the same point during a dissolve |

Use the station flag attachment tests in `src/checks/continuity.rs` as a model. Compare poses at identical elapsed times after playback at 15, 30 and 60 updates per second. Include a deliberately shifted roof anchor and confirm the test detects it.

**Validation.** Sample emission, mid-fall, impact and loop restart. Pause, resume, seek and reload at the same journey time. Verify matching poses and no drift during a camera change. Defer animation if the effect flickers or its repetition is distracting. The first three phases can ship without it.

## Validation workflow

Before editing the artwork, capture the existing sequences and the reference timeline.

```sh
cargo build --release --locked
python3 tests/review_sequences.py --output target/art-before
./target/release/windowseat --no-save --world komorebi --seed 1984 --generation 3 --time 14:30 --simulate 00:30:00 --timeline
```

Add the reference shots above to the comparison set. For example, export the rainy stop with this command and change the filename for the matching after shot.

```sh
./target/release/windowseat --no-save --world komorebi --seed 1984 --generation 3 --time 14:30 --weather drizzle --at 00:09:20 --camera window --resolution 480x270 --export target/hinode-before.png
```

After each phase, run the focused checks described above as part of the Rust suite and capture a fresh comparison.

```sh
cargo test --locked
cargo build --release --locked
python3 tests/review_sequences.py --output target/art-after
```

### Performance comparison

Run the following on the baseline and candidate builds. The 90 frames cover three simulated seconds across arrival. Repeat with `--at 560 --camera window` for the stationary scene and with the recorded start of the wooded approach in landscape view.

```sh
./target/release/windowseat --no-save --world komorebi --seed 1984 --generation 3 --time 14:30 --weather drizzle --at 539.5 --camera driver --resolution 480x270 --benchmark 90
```

Warm up once, then record three runs per case on the same machine. Compare the median of the reported generation p95 values, encoding p95 and peak RSS separately. Investigate a generation p95 increase above 10% by repeating the comparison with the new effect disabled. Treat 10% as a proposed review trigger. The benchmark writes to `/dev/null`, so check actual display smoothness separately.

### Review record

For each phase, record the build revision and any uncommitted changes, capture set, exact replay command, before and after paths, expected change, observed defect and pass or follow-up decision. Keep unresolved defects tied to the smallest reproducible clip.

**2026-12-16 review.** Lighting and station work passed automated checks and visual inspection on generation 3, seed 1984. Captures are under `target/plan-review/station-captures/`; the route contact sheets and per-frame flags are in `target/plan-review/`. `python3 tests/review_sequences.py --output target/plan-review` reported no adjacent-frame flags in station-approach or transfer-walk clips. The light-pool check confirms warmer paving under a lamp than between lamps and no wet highlight beneath the shelter. Regional shelters and local props were inspected at matched daylight in window and driver views. Exact landscape opening pins (before, widest, end) and the optional eave drip remain follow-up items.

- **Automated checks.** Require passing tests. Inspect flagged frames in each run’s `metrics.json`. The script flags changes between adjacent frames within a run. Compare the before and after contact sheets separately to judge the artwork.
- **Playback.** Review at 320×180 and 480×270. Replay the wet station and wooded approach in Ghostty and the browser on the same machine. Compare frame times with the baseline, including a director dissolve. Investigate any repeatable new stutter.
- **Sign-off.** Keep paired frames, a short moving sequence per affected world and the replay commands. Record each failed check with its seed, generation, camera, weather and elapsed time. Recheck the same scene after the fix before marking a phase complete.
