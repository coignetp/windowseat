# Windowseat world art plan

Keep the Nostalgia palette and the quiet pace of the ride.

## First review scene

Use Komorebi, seed 1984. Start with the existing `station-approach` sequence at 539.5 seconds in `tests/review_sequences.py`. Locate the stop and departure on that journey and record their times. Capture the driver’s approach, the view through the window at rest and the platform receding in exterior view. Repeat in clear daylight, rainy twilight and full darkness.

Save the original frames before changing the art. Record the revision, seed, journey time, clock setting, weather, camera and resolution alongside each strip. Review at 320×180 and the browser’s 480×270. Use the same settings for each comparison.

## Light the platform

The first target is a warm shelter against cool, rain-darkened hills. From the cab, the platform edge should lead the eye to the stop. Through the window, the station name should be the easiest detail to read.

1. **Establish daylight and depth.** In `src/sky.rs` and `src/landscape.rs`, bring distant ridges closer to the horizon color. Keep stronger contrast on nearby roofs, foliage and the platform lip. Give eaves a narrow shadow and sun-facing roof edges a single highlight. Check overcast conditions before adding artificial light.
2. **Place light under the lamps.** The platform tint in `src/projection.rs` currently peaks at the station center. Use the two existing lamp positions from `src/world.rs` to shape separate pools on the paving. Sample nearby lights once per scene and bound their influence. Fade them in with dusk, retain darker gaps and keep the sign lettering crisp.
3. **Show what gets wet.** Coordinate the paving with `wet_ground` in `src/render.rs`. Add broken highlights below lamps on exposed wet ground. Keep sheltered paving matte and soften the effect under snow. Check that the rain pass preserves the platform markings.

**Review gate.** Compare lamps on and off at the same clock time. The brightest paving should sit near the fixtures in both views. Scrub through dusk and a camera change to catch sudden brightness steps, sliding reflections or halos showing through roofs. Verify that an unlit stretch of track stays dark.

## Shape the ride between stops

### 1. Compose the long view

Choose one leg per world. Sketch its silhouette at departure, midpoint and approach. Use the existing regional terrain and landmark choices to alternate enclosed stretches with openings. Give the foreground occasional fast-moving clusters, the middle distance a clear subject and the horizon a quiet outline. Leave room to see water and sky.

| World | View to reveal | Trackside details | Station character |
| --- | --- | --- | --- |
| Komorebi | A break in cedar slopes opens onto a bright bay | Rice-field banks, drainage channels, garden fences | Tiled eaves, timber posts, planters and a bicycle rack |
| Alpine | A dark stand of firs frames a lake below a viaduct | Stone retaining walls, meadow gates, stacked logs | Broad pitched roof, stone base, sheltered wooden benches |
| Nordlys | Low pines give way to a long fjord and distant headland | Wind-bent shrubs, jetty posts, fishing sheds | Painted boards, glazed windbreak, amber waiting room |

Review each leg in landscape and driver views at normal speed. Check that the main view stays visible long enough to recognize, that nearby trees leave gaps and that distant layers remain distinct in poor weather.

### 2. Place details where they belong

Start with one group per world from the table. Follow field boundaries, paths and shorelines. Vary cluster length and spacing with a dedicated seed key. Leave some suitable sites empty. Simplify distant groups to silhouettes so individual slats and leaves do not flicker in motion.

Keep persistent props in world placement and expose them through the shared scene. Reserve sprite details for features within the existing footprint. Check new props for overlap at crowded sites and chunk edges. Check that removing decorative groups leaves terrain, station positions and journey timing unchanged.

### 3. Make the whole station recognizable

Build the Komorebi stop first, then adapt the same layout rules to Alpine and Nordlys. Start from the existing sign, shelter variants, lamps and platform. Keep each station’s name and footprint stable across visits.

- **Approach.** Let a change in fencing, a path and the roofline announce the stop before the name is readable. Keep the track and crossing clear.
- **Dwell.** Frame the sign against a plain surface. Place a bench under cover and one local detail near the entrance. Keep the walking route open. Test a long station name through the window.
- **Departure.** Taper paving into a service path, then return to the local vegetation. Keep the platform end visible from the cab.

Compare two successive stops per world. Vary shelter size, roof shape and prop grouping within each regional style. Hide the names in review copies and ask which world each stop belongs to and how the two stops differ. Rework silhouettes first if color alone distinguishes them.

## Optional motion

Only try motion once the still scenes pass. Start with a short drip from a shelter eave during drizzle. Anchor it to the roof edge, let it fall to exposed paving and stop emission as the rain clears. Use journey time and a stable per-shelter phase. Compare two otherwise identical clips at normal speed.

Keep the effect only if it helps convey weather without distracting from the sign or producing visible repetition. Check that pausing, seeking, reloading and switching cameras preserve the drip’s position. If it works, try a wind-driven tuft of grass in one exposed landscape. Leave further animation for a separate review.

## Visual review

Compare before-and-after strips from `tests/review_sequences.py` and watch each route at normal speed. Check for flicker, blocked views and stutter in the browser and Ghostty, especially on wet platforms and wooded approaches.
