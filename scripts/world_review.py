"""Replay, inspect and compare deterministic world and renderer cases."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import time
import tempfile
import shlex
import statistics
import base64
import struct
import zlib

ROOT = Path(__file__).resolve().parents[1]


def legacy():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="new directory for PNGs")
    output = parser.parse_args().output
    pins = json.loads((ROOT / "tests/water_pins.json").read_text())
    output.mkdir(parents=True, exist_ok=False)
    for name, pin in pins.items():
        world, seed = name.rsplit("-", 1)
        clock = "19:25" if world == "cyberpunk" else "09:00"
        shots = [
            ("landscape", pin["widest"], clock, "clear"),
            ("window", 560, "17:30", "rain"),
        ]
        for camera, at, start, weather in shots:
            for size in ("320x180", "480x270"):
                path = output / f"{name}-{camera}-{size}.png"
                subprocess.run(
                    [
                        ROOT / "target/release/windowseat",
                        "--no-save",
                        "--generation",
                        "3",
                        "--world",
                        world,
                        "--seed",
                        seed,
                        "--camera",
                        camera,
                        "--at",
                        str(at),
                        "--time",
                        start,
                        "--weather",
                        weather,
                        "--resolution",
                        size,
                        "--export",
                        path,
                    ],
                    check=True,
                )


BIN = ROOT / "target/release/examples/world_review"
BASE = ROOT / "target/plan-review"
LAYERS = "terrain,water,vegetation,structures,moving,atmosphere,carriage".split(",")
sys.path.insert(0, str(ROOT / "tests"))
from review_png import read_frame, write_sheet


def load(path):
    return json.loads(path.read_text())


def save(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n")


def directory(path):
    if path:
        path.mkdir(parents=True, exist_ok=False)
        return path
    BASE.mkdir(parents=True, exist_ok=True)
    return Path(tempfile.mkdtemp(dir=BASE, prefix="ride-"))


def resolve(a):
    spec = load(ROOT / "tests/world_cases.json")[a.case]
    at = a.around
    if at is None:
        if "pin" in spec:
            at = load(ROOT / "tests/water_pins.json")[f"{a.world}-{a.seed}"][
                spec["pin"]
            ]
        elif "event" in spec:
            at = json.loads(
                subprocess.check_output(
                    [
                        BIN,
                        "events",
                        str(a.seed),
                        a.world,
                        a.weather or spec.get("weather", "clear"),
                    ]
                )
            )[spec["event"]]
        else:
            at = spec["at"]
    if at is None or at < 0:
        raise ValueError("event unavailable, supply --around in journey seconds")
    layers = a.layers.split(",")
    if set(layers) - set(LAYERS) or a.seconds <= 0:
        raise ValueError("invalid layer or duration")
    frames = max(1, round(a.seconds * a.fps))
    return dict(
        schema=1,
        generation=3,
        seed=a.seed,
        world=a.world,
        minutes=a.minutes,
        weather=a.weather or spec.get("weather", "clear"),
        camera=a.camera or spec.get("camera", "window"),
        mode=spec.get("mode", "train"),
        inputs=spec.get("inputs", []),
        stage=a.stage,
        freeze=a.freeze,
        cache=not a.cold,
        layers=layers,
        start=max(0, at - (frames // 2) / a.fps),
        passes=a.passes,
        frames=frames,
        fps=a.fps,
        size=list(map(int, a.size.split("x"))),
    )


def report(out, case, before=None, loop=False):
    data = []
    previous = {}
    for i in range(case["frames"]):
        row = load(out / f"{i}.json")
        tracks = row.get("scene", {}).get("tracks", {})
        visible = {}
        for key, p in tracks.items():
            u, v = p["uv"]
            if 0 <= u < 480 and 0 <= v < 270:
                v3 = (
                    [
                        (a - b) * case["fps"]
                        for a, b in zip(p["xyz"], previous[key]["xyz"])
                    ]
                    if key in previous
                    else []
                )
                visible[key] = [
                    p["kind"],
                    round(u, 2),
                    round(v, 2),
                    round(p["depth"], 2),
                    *[round(x, 3) for x in v3],
                ]
        previous = tracks
        item = dict(
            t=row["time"], x=row["x"], delta=row.get("changed", 0), tracks=visible
        )
        if case["stage"] == "motion":
            item["mean"] = row.get("mean_delta", 0)
        if "world" in row:
            item["banks"] = row["world"]["banks"]
            item["scenery"] = row["world"]["scenery"]
            item["features"] = row["world"]["features"]
        if case["stage"] in ("pixels", "motion"):
            for name, path in [
                ("art", out / f"{i}.png"),
                ("map", out / f"{i}-map.png"),
                ("base", before / f"{i}.png" if before else None),
            ]:
                if path:
                    item[name] = (
                        "data:image/png;base64,"
                        + base64.b64encode(path.read_bytes()).decode()
                    )
        if "coverage" in row:
            item["coverage"] = row["coverage"]
            item["masks"] = {
                name: "data:image/png;base64,"
                + base64.b64encode((out / f"{i}-{name}.png").read_bytes()).decode()
                for name in [*row["coverage"], *row.get("passes", [])]
            }
        data.append(item)
    if case["stage"] == "motion":
        # Keep the original manifest and input history. The interval focuses
        # review on the largest adjacent changes without discarding warm-up.
        peaks = sorted(range(1, len(data)), key=lambda i: -data[i]["mean"])[:10]
        save(
            out / "motion.json",
            [
                dict(start=i - 1, end=i, seconds=data[i]["t"], mean=data[i]["mean"])
                for i in peaks
            ],
        )
    template = (ROOT / "scripts/world_report.html").read_text()
    payload = json.dumps(
        [
            case,
            data,
            loop,
            shlex.join(
                [
                    "python3",
                    "scripts/world_review.py",
                    "replay",
                    str(out / "manifest.json"),
                ]
            ),
        ]
    ).replace("<", "\\u003c")
    (out / "index.html").write_text(template.replace("/*DATA*/", payload))
    if "art" in data[0] and case["size"] == [320, 180]:
        write_sheet(
            out / "sheet.png",
            [
                read_frame(out / f"{i}.png")
                for i in range(0, len(data), max(1, (len(data) + 11) // 12))
            ],
        )


def capture(case, path, loop=False):
    if case["frames"] < 1 or case["fps"] not in (1, 30, 60) or case["start"] < 0:
        raise ValueError("invalid timeline")
    if (
        case["stage"] not in ("world", "scene", "pixels", "motion")
        or case["freeze"] not in ("none", "camera", "animation")
        or set(case["layers"]) - set(LAYERS)
    ):
        raise ValueError("invalid stage, freeze or layers")
    if case["schema"] != 1 or case["generation"] != 3:
        raise ValueError("unsupported schema or generation")
    out = directory(path)
    save(out / "manifest.json", case)
    print(out, flush=True)

    def git(*args):
        return subprocess.check_output(["git", *args], cwd=ROOT, text=True).strip()

    save(
        out / "build.json",
        dict(
            revision=git("rev-parse", "HEAD"),
            dirty=bool(git("status", "--short")),
            profile="release",
        ),
    )
    start = time.monotonic()
    proc = subprocess.run([BIN, out], capture_output=True, text=True)
    timings = [json.loads(line) for line in proc.stdout.splitlines()]
    if proc.returncode or len(timings) != case["frames"]:
        fail(out, case, len(timings), proc.stderr or "incomplete capture")
    save(out / "timings.json", timings)
    report(out, case, loop=loop)
    summary = {"seconds": time.monotonic() - start}
    for key in timings[0]:
        samples = sorted(t[key] for t in timings)
        summary[key] = dict(
            p50=statistics.median(samples),
            p95=samples[(95 * len(samples) - 1) // 100],
            worst=max(samples),
        )
    save(out / "summary.json", summary)
    print(f"{len(timings)} ticks in {summary['seconds']:.3f}s")
    return out


def fail(out, case, tick, reason):
    save(out / "failure.json", dict(case=case, tick=tick, reason=reason))
    # Keep a short visual context while retaining the entire input history.
    context = out / "context"
    context.mkdir(exist_ok=True)
    for i in range(max(tick - 2, 0), min(tick + 3, case["frames"])):
        for path in out.glob(f"{i}.*"):
            (context / path.name).write_bytes(path.read_bytes())
    raise ValueError(f"{out} tick {tick} {reason[:300]}")


def difference(a, b):
    if isinstance(a, dict) and isinstance(b, dict):
        for k in sorted(a.keys() | b.keys()):
            if k not in a or k not in b or a[k] != b[k]:
                return k + "." + difference(a.get(k), b.get(k))
    return "value"


def compare(left, right):
    case = load(left / "manifest.json")
    if dict(case, cache=True) != dict(load(right / "manifest.json"), cache=True):
        raise ValueError("incompatible manifests")
    first = None
    for i in range(case["frames"]):
        try:
            a, b = [load(d / f"{i}.json") for d in (left, right)]
            for row in (a, b):
                row.pop("changed", None)
            if a != b and not first:
                first = i, difference(a, b)
            if case["stage"] in ("pixels", "motion"):
                for suffix in [".png", "-map.png"] + [
                    "-" + name + ".png"
                    for name in [*a.get("coverage", {}), *a.get("passes", [])]
                ]:
                    paths = [d / f"{i}{suffix}" for d in (left, right)]
                    if (
                        paths[0].read_bytes() != paths[1].read_bytes()
                        and read_frame(
                            paths[0],
                            [480, 270] if suffix[1].isdigit() else case["size"],
                        )
                        != read_frame(
                            paths[1],
                            [480, 270] if suffix[1].isdigit() else case["size"],
                        )
                        and not first
                    ):
                        first = i, "pixels " + suffix
        except (OSError, ValueError, struct.error, zlib.error) as error:
            fail(right, load(right / "manifest.json"), *(first or (i, str(error))))
    case = load(right / "manifest.json")
    report(right, case, left)
    if first:
        fail(right, case, *first)
    print("Exact replay")


def sweep(count, path):
    if count < 1:
        raise ValueError("positive sweep count required")
    out = directory(path)
    rows = []
    for line in subprocess.check_output(
        [BIN, "sweep", str(count)], text=True
    ).splitlines():
        row = json.loads(line)
        samples = row.pop("samples")
        for metric in ("anchors", "repeat", "blocked_bins", "snap_error"):
            row[metric] = max(samples, key=lambda v: v[metric])
        row["sparse"] = min(samples, key=lambda v: v["anchors"])
        rows.append(row)
    save(
        out / "ranking.json",
        sorted(rows, key=lambda x: -(x["opening"] or {}).get("blocked_samples", -1)),
    )
    print(out, len(rows), "routes verified")


def main():
    if len(sys.argv) == 2 and sys.argv[1] not in (
        "run",
        "replay",
        "compare",
        "sweep",
        "-h",
        "--help",
    ):
        return legacy()
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    run = commands.add_parser("run")
    run.add_argument("case", choices=load(ROOT / "tests/world_cases.json"))
    run.add_argument("--world", default="komorebi")
    run.add_argument("--seed", type=int, default=1984)
    run.add_argument("--camera")
    run.add_argument("--minutes", type=float, default=540)
    run.add_argument("--weather")
    run.add_argument("--around", type=float)
    run.add_argument("--fps", type=int, choices=[1, 30, 60], default=30)
    run.add_argument("--seconds", type=float, default=2)
    run.add_argument("--size", choices=["320x180", "480x270"], default="320x180")
    run.add_argument(
        "--stage", choices=["world", "scene", "pixels", "motion"], default="pixels"
    )
    run.add_argument("--layers", default=",".join(LAYERS))
    run.add_argument(
        "--freeze", choices=["none", "animation", "camera"], default="none"
    )
    run.add_argument("--cold", action="store_true")
    run.add_argument("--passes", action="store_true")
    run.add_argument("--loop", action="store_true")
    replay = commands.add_parser("replay")
    replay.add_argument("file", type=Path)
    diff = commands.add_parser("compare")
    diff.add_argument("left", type=Path)
    diff.add_argument("right", type=Path)
    seeds = commands.add_parser("sweep")
    seeds.add_argument("--count", type=int, default=100)
    for sub in (run, replay, seeds):
        sub.add_argument("--output", type=Path)
    a = parser.parse_args()
    if a.action == "compare":
        return compare(a.left, a.right)
    subprocess.run(
        ["cargo", "build", "--locked", "--release", "--example", "world_review"],
        cwd=ROOT,
        check=True,
    )
    if a.action == "sweep":
        return sweep(a.count, a.output)
    if a.action == "replay":
        data = load(a.file)
        return capture(data.get("case", data), a.output)
    capture(resolve(a), a.output, a.loop)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
