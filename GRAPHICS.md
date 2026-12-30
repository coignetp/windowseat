# Graphics roadmap

[Roadmap](PLAN.md) · [Current queue](NEXT.md) · [Ride review](RIDE.md)

**[Station priority](STATIONS.md)** — Review sign readability and platform framing before expanding regional silhouettes, passengers and weather details. See the [subsequent journey work](JOURNEY.md).

The first priority is a subject the eye can follow through a moving window.
Regional houses, ridges, water colors, weather and the Komorebi shuttle
already have [capture evidence](REVIEW.md#living-landscape). Decide which
images still need work by watching the transitions between them.

The [cross-stream review](REVIEW.md#cross-stream-verification) covers
the first automated checks for water contrast, wake taper and platform
sign visibility. Use these to locate an interruption before watching it.

## G1. Establish the visual baseline

1. Watch Komorebi 1984 from 401.878 to 425.513 s at normal speed with
   sound off and HUD hidden. Start in Window, then Landscape. Mark the
   reveal, clearest silhouette, boat disappearance and return, and where
   the eye rests. Compare 187 s and repeat with 1985's own pins.
2. Watch Cyberpunk 31 around 2375.952–2388.952 s with context before and
   after. Mark the instant the opposing train clears and the next readable
   canal view. The [paired sweep](REVIEW.md#sweep-obstruction-replay--2026-12-18)
   counted 13 low-water samples in Window and six in Landscape. Inspect
   continuous motion before judging the composition.
3. Review both sizes at native scale. If an object is absent on the map,
   send the case to W1. If its projected edge jumps or clips incorrectly,
   send it to S2. If a correctly placed shape blends into the bank, test
   its outline and value contrast here.

**Accept** when both scenes have annotated clips and a decision to retain,
adjust or investigate each obstruction. Record the reason for an intentional
occlusion. Keep the existing seed 31 smoke fixture either way.

## G2. Finish the Komorebi sequence

Work on one observed issue per comparison. Use [layer passes](CONTRIBUTING.md#isolated-world-review)
to isolate the change. Preserve the same seed, observer, weather and time.

| Pass | Art direction | Check at 320×180 and 480×270 |
| --- | --- | --- |
| Depth | Separate far ridge, tiled eaves and near cedar crowns by value. Reduce repeated bright edges on passing foliage | Follow the shoreline for five consecutive seconds through thin poles. Check Window and Carriage |
| Water | Keep the hull distinct from sheltered water. Taper the wake and soften reflected highlights | No foam on land or through a roof. Hull and wake return together after occlusion |
| Small motion | Vary nearby reed and flag shapes while preserving shared wind direction | No synchronized reset or flickering isolated pixels during lookout or dwell |
| Station | Check the timber shelter, lettering and lamp pools through approach, stop and departure | Identify where the sign is readable. Compare the known Window crop with Driver before redrawing the shelter |

Start with [sprites](src/sprites.rs), [houses](src/sprites/houses.rs),
[landscape](src/landscape.rs), [palette](src/palette.rs) and [views](src/views.rs).
Send clipping or attachment defects to scene rendering. Keep placement
changes separate. Compare day and night house sheets with
`python3 -B tests/review_houses.py` after a release build.

**Accept** when both seeds pass a normal-speed opening and stop review.
Attach a before/after pair for each edit and an unchanged nearby control.
Keep the quieter version if extra detail competes with the subject.

## G3. Give each route a recognizable sequence

Use [the per-seed timings](RIDE.md#scenes-to-inspect). Watch two consecutive
legs per world on 1984 and 1985 in Window and Landscape. Add the named
opening separately if it falls outside the watched legs.

| World | Follow through the opening | Inspect in motion | Arrival |
| --- | --- | --- | --- |
| Komorebi | Cedars part above tiled roofs and the bay | Crown repetition and wake contrast | Timber shelter and small lettering |
| Alpine | Dark firs frame the lake below the viaduct | Snow-edge shimmer, saddle against sky and pier contact | Pitched roof against meadow |
| Nordlys | Low headland reveals a harbor | Shore separation in fog and staggered warm windows | Lamps remain attached to buildings |
| Cyberpunk | Workshops open onto a canal under the skyline | Narrow towers, neon competing with signs and wet paving | Market platform after the crossing |

Pair each opening with a quiet interval and a Director transition. Compare
near and far sprite silhouettes at both sizes. Where repetition persists,
compare masks of visible variants and the W3 spacing report to distinguish
reused artwork from repeated placement. Review Shore once moving at cycling
speed and once fixed. Look for exposed tile boundaries and animation loops
that fast travel conceals.

**Accept** when each route has a recorded five-second subject to follow,
a place to rest and a readable arrival. Log exceptions with timestamps.
Check that a regional edit leaves another region's control frame intact.

## G4. Review weather and light

- Hold Komorebi at 560 s and vary the starting clock through dusk. Compare
  sky, darkest roof and lamp gaps. Replay natural dusk from 96 s to check
  transitions. Inspect [sky](src/sky.rs) and [atmosphere](src/atmosphere.rs).
- Compare clear, drizzle and rain with the same observer. Inspect exposed
  paving, the shelter and carriage glass. Watch drizzle and sleet from
  840 s, snow against Alpine trees and wet Cyberpunk signs.
- Check Director at blend start, midpoint and end. Compare with a manual
  view for brightness pulses and double images. Examine frame pairs only
  after the uninterrupted pass.

**Accept** when precipitation starts and ends without isolated flashes,
sheltered surfaces stay matte, lamp pools stay attached and the main
silhouette remains legible. Include a wet and a clear control per region.

## G5. Approve live playback

Run the [release matrix](RIDE.md#verification-and-release) with S4. Group
sequence flags by cause and inspect unknown peaks and recurring distractions
first. Record the review coverage, including unexamined cases. Repeat a
fresh seed to catch tuning tied to the reference pictures.

**Accept** when the physical display review covers all four worlds, the
two Shore experiences and both hosts. Give every unresolved distraction
a replay, responsible stream and release decision in [REVIEW.md](REVIEW.md).
