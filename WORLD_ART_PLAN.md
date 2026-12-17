# Windowseat world art plan

Keep the Nostalgia palette and the quiet pace of the ride.
## Regional architecture · original 180-minute budget

Implemented in the regional house pass. See [review results](REVIEW.md#regional-houses) for coverage and remaining limitations.

The four regions share one house outline, door and window layout in
`Sprite::house`. Make a passing settlement recognizable by shape at 320×180.
Aim for two distinct building designs per world, visible from the train
and on foot. Keep the existing house lots, ground contact, collision bounds,
dusk timing and generation 3 replay. This session starts from the current
silhouette pass, including any uncommitted changes.

### Working schedule

Start a clock and log actual elapsed minutes at each checkpoint in REVIEW.md.
These are budgets. Use the early-finish queue below if a block is short.

| Minutes | Deliverable | Check before moving on |
| --- | --- | --- |
| 0–15 | Build release and save the binary under `target/plan-review/houses/`. Find a visible house per world for seeds 1984 and 1985 using village or city timeline entries and nearby frames. | Save eight replay commands and baseline PNGs. Verify the house is visible. The water pins often miss buildings. |
| 15–35 | Add a repeatable house contact sheet using the existing sprite drawing code. Show two keys per region at near and far scales in daylight and after dusk. Extract common lighting from `src/sprites.rs` and choose designs using stable feature keys. | Compare the refactor with the saved binary before changing shapes. The same key must select the same design at every distance. |
| 35–55 | Komorebi courtyard house and shopfront. Use a low tiled hip roof and recessed entrance on one, a raised gable and fabric awning on the other. | Keep the awning clear of the door. Collapse fine latticework into a dark band at distance. |
| 55–75 | Alpine chalet and barn. Give the chalet deep overhangs, a balcony and stone base. Give the barn a tall hay door and offset loft opening. | Roof and balcony remain separate at train scale. No floating foundations. |
| 75–95 | Nordlys fishing shed and cottage. Use a narrow front gable, timber supports and paired doors for the shed. Add a low glazed porch and chimney to the cottage. | Check against snow and dark water. The shed should read differently from the Alpine barn even in grayscale. |
| 95–115 | Cyberpunk shop and utility block. Use a projecting lightbox and shutter for the shop, a stepped parapet, vents and rooftop tank for the block. | Keep signs fixed to the facade and dimmer than the elevated train lights. Verify these are houses, since towers have a separate renderer. |
| 115–135 | Add Rust rendering tests for deterministic redraw, distinct silhouette masks across regions, both variants and bounds at two scales. Check dusk does not change geometry. | Run the focused tests. Temporarily reuse one silhouette to verify the distinction test fails, then restore it. Freeze feature work. |
| 135–150 | Run native and browser checks below. Regenerate the contact sheet and eight matched views. Compare original and new 30-minute timelines for all eight world/seed pairs. | Record results and identify any failing cases. Inspect both sizes at native resolution. |
| 150–170 | Watch 10 seconds around each of the eight selected shots at normal speed. Check one walking approach per world and repeat the hardest transitions in the browser. | Fix or simplify flickering trim, clipping, abrupt detail changes and excessive glow. Replay the affected shots. |
| 170–180 | Rerun affected checks after edits. Record commands, elapsed time, best before/after pair per world and any unverified playback in REVIEW.md. | Report actual coverage and outstanding failures. Keep generated files under target. |

### Validation commands

Run from the repository root. Save the original binary before the first edit.
Use distinct output directories for each comparison.

```sh
mkdir -p target/plan-review/houses
cargo build --release --locked
cp target/release/windowseat target/plan-review/houses/before
# Example baseline timeline. Repeat with both binaries, all worlds and both seeds.
target/plan-review/houses/before --no-save --world alpine --seed 1984 --simulate 00:30:00 --timeline
# After implementation
cargo build --release --locked
bash tests/release.sh
./scripts/build-wasm.sh
node tests/viewer.mjs
git diff --check
```

The native release script includes Rust tests, temporary installation, PTY
smoke and simulation. The viewer test needs Node 22. Neither replaces watching
the moving scenes. The cached Rust suite alone took 17 seconds during planning.

### Scope decisions at the checkpoints

- If the first two worlds run over budget by minute 75, finish one strong design per remaining world first. Keep the last 65 minutes for tests and review. Report any missing variants.
- If ahead, first add a third design to the world with the most visible repetition. Next automate the eight route captures with saved parameters. Then compare three 90-frame benchmark runs per world against the saved binary and investigate any repeatable slowdown. Review every added design before keeping it.
- If a check fails near the deadline, document the failing replay and simplify the implicated detail. Do not mark the pass complete with a known regression.

## Previous session · silhouette pass

Make each world recognizable at 320×180 with the HUD hidden. Start with the horizon. In the seed 1984 lake and fjord captures, Alpine and Nordlys share a dark horizontal belt under pale peaks. Very few trees break the Nordlys shoreline, so changing fir sprites alone would barely affect that view.

Keep generation 3, landmark locations, camera framing and the Nostalgia palette stable. Use existing world coordinates and keys for variation. The times below are review points only.

| Elapsed | Work | Acceptance check |
| --- | --- | --- |
| 0:00–0:15 | Open the baseline pairs below. Compare Alpine and Nordlys side by side at native size. Pick a clear peak and a fjord opening to track in motion. | Record the seed and time of each chosen view. |
| 0:15–1:00 | **Alpine** · In `src/landscape.rs::ridges`, sharpen the upper profile of the far range and group the existing snow into broader, uneven faces. Preserve the low wooded ridge framing the lake. | At 783.010 s the summit reads against the sky even away from the sun. At seed 1985, 191.430 s, snow stays attached to the peaks while moving. |
| 1:00–1:45 | **Nordlys** · In the same function, lower a broad stretch of the near ridge and stagger the middle ridge behind it to suggest a receding headland. Blend the change gradually along the route. | At 933.149 s the eye can follow the water toward a saddle between slopes. Check 248.199 s on seed 1985. Cover the foreground and compare the two northern worlds again. |
| 1:45–2:20 | **Cyberpunk** · The canal shot has a nearly continuous wall of rectangular towers. In `cyberpunk_skyline`, group heights around occasional stepped crowns and leave a lower gap between clusters. Keep the elevated train and its lights unchanged. | At 2337.687 s and seed 1985 at 1619.709 s, sky separates tower groups and the train remains legible. Check for rooftops jumping at screen edges. |
| 2:20–2:55 | **Komorebi** · The rainy window crops most of the stop along the bottom edge. In `src/sprites.rs::station_shelter`, give the tiled eave a continuous highlight and a deeper underside. Keep the timber divisions quieter than the lit glazing. | At 560 s the shelter roof is distinguishable from the hillside through rain. Check the driver approach from 539.5 s in daylight for a harsh stripe or obscured lettering. |
| 2:55–3:30 | Rebuild, run tests and capture the second set. Compare both sizes. Watch five seconds either side of each primary shot at normal speed. Record the strongest pair and any remaining issue per world in `REVIEW.md`. | No new shimmer, abrupt layer changes or altered route timing. Repeat one export and compare PNG bytes to check replay. |

**Time limits.** For three hours, use 10 minutes for setup, 40 per northern world, 30 each for city and shelter, and 30 for review. With four hours, use the extra 30 minutes to split the shared conifer treatment in `Sprite::tree`. Keep Alpine firs upright and shorten the windward branches in Nordlys. Check a wooded stretch in driver view before keeping it.

### Matched captures

Run from the repository root. The first set is already available locally under `target/world-art-before`. Recreate it before editing if missing. Each run requires a fresh output directory.

```sh
cargo build --release --locked
python3 scripts/world_review.py target/world-art-before
# After the art changes
cargo test --locked
cargo build --release --locked
python3 scripts/world_review.py target/world-art-after
```

Each set contains 32 PNGs covering both seeds and sizes. Landscape uses the widest sampled water views from `tests/water_pins.json`. Window uses rain at 560 s for every route. Treat it as a framing check where the shelter is out of shot. For motion, use the same CLI options from the script, subtract five seconds from `--at` and omit `--export` and its path.

The broader backlog follows. Leave new props, platform lighting and animation for later. The roof drip trial in [REVIEW.md](REVIEW.md) was rarely visible.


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
