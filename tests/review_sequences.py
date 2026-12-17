#!/usr/bin/env python3
"""Export fixed Windowseat sequences and report abrupt local image changes."""

import argparse
import json
from pathlib import Path
import re
import shlex
import struct
import subprocess
import zlib


ROOT = Path(__file__).resolve().parents[1]
SEED = 1984
WORLD = "komorebi"
CATALOG = json.loads(subprocess.check_output(
    ["cargo", "run", "--quiet", "--locked", "--example", "catalog"], cwd=ROOT))
WORLDS = tuple(item["name"] for item in CATALOG["region"])
WIDTH, HEIGHT = 320, 180
TILE_WIDTH, TILE_HEIGHT = 16, 15
COLUMNS, FRAMES, GAP = 4, 12, 4
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"
DAYLIGHT = ("--time", "09:00", "--weather", "clear")

# These times bracket the seed 1984 train timeline events. Fixed cameras make
# local continuity changes visible without director dissolves.
SEQUENCES = (
    ("storm-launch", "train", "window", 0, 0.18, ("--time", "09:00", "--weather", "storm")),
    ("woodland-window", "train", "window", 187, 0.9, DAYLIGHT),
    ("director-control", "train", "director", 196, 0.25, ()),
    ("viaduct-entrance", "train", "exterior", 400.5, 0.25, DAYLIGHT),
    ("dusk-weather", "train", "landscape", 96, 0.75, ()),
    ("station-window", "train", "window", 539.5, 4, DAYLIGHT),
    ("station-approach", "train", "driver", 539.5, 0.25, ()),
    ("shoreline", "sail", "landscape", 14, 0.25, DAYLIGHT),
    ("transfer-walk", "walk", "landscape", 456, 0.25,
     ("--origin", "10000@450", "--time", "09:00")),
    ("drizzle", "train", "window", 840, 0.25,
     ("--time", "09:00", "--weather", "drizzle")),
    ("sleet", "train", "exterior", 840, 0.25,
     ("--time", "09:00", "--weather", "sleet")),
)


def read_frame(path):
    """Decode 8-bit RGB rows written by Windowseat's PNG exporter."""
    png = path.read_bytes()
    if not png.startswith(PNG_SIGNATURE):
        raise ValueError(f"{path}: expected a PNG")

    compressed = bytearray()
    position = len(PNG_SIGNATURE)
    while position < len(png):
        size, kind = struct.unpack_from(">I4s", png, position)
        payload = png[position + 8 : position + 8 + size]
        if kind == b"IHDR":
            if struct.unpack(">IIBBBBB", payload) != (WIDTH, HEIGHT, 8, 2, 0, 0, 0):
                raise ValueError(f"{path}: unexpected PNG dimensions or format")
        elif kind == b"IDAT":
            compressed.extend(payload)
        elif kind == b"IEND":
            break
        position += size + 12

    row_bytes = WIDTH * 3
    rows = zlib.decompress(compressed)
    if len(rows) != HEIGHT * (row_bytes + 1):
        raise ValueError(f"{path}: unexpected PNG scanline data")
    pixels = bytearray()
    for offset in range(0, len(rows), row_bytes + 1):
        row = bytearray(rows[offset + 1 : offset + row_bytes + 1])
        if rows[offset] == 1:  # PNG Sub filter used by Windowseat
            for index in range(3, row_bytes):
                row[index] = (row[index] + row[index - 3]) & 255
        elif rows[offset] != 0:
            raise ValueError(f"{path}: unsupported PNG row filter {rows[offset]}")
        pixels.extend(row)
    return pixels


def png_chunk(kind, payload):
    return (
        struct.pack(">I", len(payload))
        + kind
        + payload
        + struct.pack(">I", zlib.crc32(kind + payload))
    )


def write_sheet(path, frames):
    rows = (len(frames) + COLUMNS - 1) // COLUMNS
    width = COLUMNS * WIDTH + (COLUMNS + 1) * GAP
    height = rows * HEIGHT + (rows + 1) * GAP
    stride = width * 3 + 1
    scanlines = bytearray(stride * height)
    for index, frame in enumerate(frames):
        column = GAP + (index % COLUMNS) * (WIDTH + GAP)
        row = GAP + (index // COLUMNS) * (HEIGHT + GAP)
        for y in range(HEIGHT):
            offset = (row + y) * stride + 1 + column * 3
            scanlines[offset : offset + WIDTH * 3] = frame[y * WIDTH * 3 : (y + 1) * WIDTH * 3]

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    path.write_bytes(
        PNG_SIGNATURE
        + png_chunk(b"IHDR", header)
        + png_chunk(b"IDAT", zlib.compress(scanlines))
        + png_chunk(b"IEND", b"")
    )


def compare(before, after, limit):
    difference = bytes(abs(a - b) for a, b in zip(before, after))
    stride = WIDTH * 3
    tiles = []
    for y in range(0, HEIGHT, TILE_HEIGHT):
        for x in range(0, WIDTH, TILE_WIDTH):
            first = y * stride + x * 3
            total = sum(
                sum(difference[offset : offset + TILE_WIDTH * 3])
                for offset in range(first, first + TILE_HEIGHT * stride, stride)
            )
            tiles.append({
                "x": x,
                "y": y,
                "mean_rgb_delta": round(total / (TILE_WIDTH * TILE_HEIGHT * 3), 3),
            })
    tiles.sort(key=lambda tile: tile["mean_rgb_delta"], reverse=True)
    return {
        "frame_mean_rgb_delta": round(sum(difference) / len(difference), 3),
        "peak_tile": tiles[0],
        "flagged_tiles": [tile for tile in tiles if tile["mean_rgb_delta"] > limit],
    }


PINS = json.loads((ROOT / "tests/water_pins.json").read_text())


def lighting(seconds, night=False):
    # The simulated clock advances 24 minutes per real minute.
    minutes = round((22 if night else 11) * 60 - seconds * 0.4) % 1440
    return ("--time", f"{minutes // 60:02}:{minutes % 60:02}",
            "--weather", "rain" if night else "clear")


def shots(world, timelines):
    for seed, events in timelines.items():
        cut = next((event for event in events if " · Cut to " in event), None)
        if cut is None:
            raise ValueError(f"No Director switch in {world} seed {seed}")
        exact = re.search(r" at ([0-9.]+)s · ", cut)
        if exact:
            # Frame 2, 5 and 8 sample the start, midpoint and end of the blend.
            start, step = float(exact[1]) - 0.4, 0.2
        else:
            # Older builds only report the first whole second after the cut.
            h, m, s = map(int, cut.split(" · ")[0].split(":"))
            start, step = h * 3600 + m * 60 + s - 1.25, 0.25
        yield seed, (f"{seed}-director-dissolve", "train", "director",
                     max(0, start), step, ())
    for sequence in SEQUENCES:
        yield SEED, sequence
    for seed in (1984, 1985):
        times = PINS.get(f"{world}-{seed}", {})
        # Sample a full five seconds through the glass at a single clock setting.
        if times:
            start = min(times["widest"] - 2.5, times["exit"] - 5)
            if world == "komorebi" and seed == 1984:
                start = 406.0  # Opposing train enters the glass near 412 s.
            yield seed, (f"{seed}-water-window", "train", "window",
                         max(times["entry"], start), 5 / (FRAMES - 1), lighting(times["widest"]))
        for label, seconds in times.items():
            for view in ("driver", "landscape"):
                yield seed, (f"{seed}-{label}-{view}", "train", view, seconds, 0.1, lighting(seconds))
    if world == "cyberpunk":
        for camera in CATALOG["camera"]:
            view = camera["name"]
            for label, seconds in (("canal", PINS["cyberpunk-1984"]["widest"]), ("market", 539.5), ("departure", 579)):
                for light, options in (("day", lighting(seconds)), ("night", lighting(seconds, True))):
                    yield SEED, (f"{label}-{light}-{view}", "train", view, seconds, 0.15, options)


def review_sequence(binary, output, generation, limit, world, sequence, seed):
    name, mode, camera, start, step, options = sequence
    directory = output / world / name
    directory.mkdir(parents=True, exist_ok=True)
    pixels, frames, comparisons = [], [], []
    for index in range(FRAMES):
        seconds = start + step * index
        path = directory / f"{index:02d}.png"
        command = [
            str(binary), mode, "--no-save", "--generation", generation,
            "--seed", str(seed), "--world", world, "--camera", camera,
            "--resolution", f"{WIDTH}x{HEIGHT}", *options,
            "--at", str(seconds), "--export", str(path),
        ]
        subprocess.run(command, check=True, stdout=subprocess.DEVNULL)
        pixels.append(read_frame(path))
        frames.append({
            "seconds": seconds,
            "path": str(path.relative_to(output)),
            "replay": shlex.join(command),
        })
        if index:
            comparisons.append({
                "from_frame": index - 1, "to_frame": index,
                **compare(pixels[-2], pixels[-1], limit),
            })

    sheet = directory / "contact.png"
    write_sheet(sheet, pixels)
    flagged = sum(bool(pair["flagged_tiles"]) for pair in comparisons)
    peak = max(comparisons, key=lambda pair: pair["peak_tile"]["mean_rgb_delta"])
    first, last = (frames[peak[key]]["seconds"] for key in ("from_frame", "to_frame"))
    tile = peak["peak_tile"]
    print(
        f"{name}: {flagged}/{len(comparisons)} pairs flagged, "
        f"peak {tile['mean_rgb_delta']:.2f} at ({tile['x']}, {tile['y']}), "
        f"{first:g}s to {last:g}s"
    )
    return {
        "name": name,
        "seed": seed,
        "world": world,
        "sheet": str(sheet.relative_to(output)),
        "frames": frames,
        "comparisons": comparisons,
    }


def review_route(binary, output, generation, world, events, seed=SEED):
    """Export the route timeline at each distinct event time for visual review."""
    route_name = "journey-route" if seed == SEED else f"journey-route-seed-{seed}"
    directory = output / world / route_name
    directory.mkdir(parents=True, exist_ok=True)
    samples = []
    pixels = []
    seen = set()
    for event in events:
        clock, _, label = event.partition(" · ")
        if len(clock.split(":")) != 3:
            continue
        hours, minutes, seconds = (int(value) for value in clock.split(":"))
        at = hours * 3600 + minutes * 60 + seconds
        if at in seen or at > 30 * 60:
            continue
        seen.add(at)
        path = directory / f"{at:04d}.png"
        command = [
            str(binary), "--no-save", "--generation", generation,
            "--seed", str(seed), "--world", world, "--camera", "director",
            "--resolution", f"{WIDTH}x{HEIGHT}", "--at", str(at),
            "--export", str(path),
        ]
        subprocess.run(command, check=True, stdout=subprocess.DEVNULL)
        pixels.append(read_frame(path))
        samples.append({"seconds": at, "event": label, "path": str(path.relative_to(output)),
                        "replay": shlex.join(command)})

    sheet = directory / "contact.png"
    write_sheet(sheet, pixels)
    print(f"journey-route: {len(samples)} event frames in {world}")
    return {"world": world, "seed": seed, "sheet": str(sheet.relative_to(output)),
            "samples": samples}


def main():
    parser = argparse.ArgumentParser(
        description="Export seed 1984 sequences for visual continuity review.",
        epilog="Flags are review cues. Camera motion, scenery and weather can all change pixels.",
    )
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/windowseat",
                        help="Windowseat executable (default: target/release/windowseat)")
    parser.add_argument("--output", type=Path, default=ROOT / "target/review-sequences",
                        help="artifact directory (default: target/review-sequences)")
    parser.add_argument("--limit", type=float, default=24,
                        help="flag tiles above this mean absolute RGB delta (default: 24 of 255)")
    args = parser.parse_args()
    if not 0 <= args.limit <= 255:
        parser.error("--limit must be between 0 and 255")
    binary = args.binary.resolve()
    output = args.output.resolve()
    try:
        # Use the binary's generation so the suite can review future builds too.
        share = subprocess.check_output(
            [str(binary), "--no-save", "--seed", str(SEED), "--world", WORLD, "--share"],
            text=True,
        )
        tokens = shlex.split(share)
        generation = tokens[tokens.index("--generation") + 1]
        print(f"{WORLD}, seed {SEED}, generation {generation}, tile limit {args.limit:g}/255")
        timelines = {world: {} for world in WORLDS}
        routes = {}
        for world in WORLDS:
            for seed in (SEED, 1985):
                command = [
                    str(binary), "--no-save", "--generation", generation,
                    "--seed", str(seed), "--world", world, "--camera", "director",
                    "--simulate", "00:30:00", "--timeline",
                ]
                events = subprocess.check_output(command, text=True).splitlines()
                timelines[world][seed] = events
                key = world if seed == SEED else f"{world}-{seed}"
                routes[key] = {"replay": shlex.join(command), "events": events}
        report = {
            "worlds": list(WORLDS),
            "seed": SEED,
            "generation": int(generation),
            "route_timelines": routes,
            "resolution": [WIDTH, HEIGHT],
            "tile_size": [TILE_WIDTH, TILE_HEIGHT],
            "tile_mean_rgb_delta_limit": args.limit,
            "contact_sheet_columns": COLUMNS,
            "sequences": [
                review_sequence(binary, output, generation, args.limit, world, sequence, seed)
                for world in WORLDS
                for seed, sequence in shots(world, timelines[world])
            ],
            "journey_routes": [
                review_route(binary, output, generation, world, events, seed)
                for world in WORLDS
                for seed, events in timelines[world].items()
            ],
        }
        report_path = output / "metrics.json"
        report_path.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    except (OSError, ValueError, IndexError, struct.error, subprocess.CalledProcessError, zlib.error) as error:
        parser.exit(1, f"Sequence review failed: {error}\n")
    print(f"Review artifacts and replay commands: {report_path}")


if __name__ == "__main__":
    main()
