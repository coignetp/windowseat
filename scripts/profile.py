#!/usr/bin/env python3
"""Collect repeatable world, scene and render stage timings for fixed cases."""

import argparse
import json
import os
import platform
import statistics
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BIN = ROOT / "target/release/examples/world_review"

CASES = (
    ("open-track", "komorebi", 1984, "bay", None, "clear", "window", "320x180"),
    ("dense-stop", "cyberpunk", 1985, "station", None, "clear", "window", "480x270"),
    ("rain", "nordlys", 1984, "weather", None, "rain", "exterior", "480x270"),
    ("alpine-route", "alpine", 1985, "quiet", 1830.996, "snow", "driver", "480x270"),
    ("director", "komorebi", 1985, "dissolve", None, "clear", "director", "480x270"),
)


def percentile(samples, percentile):
    values = sorted(samples)
    return values[max(0, (percentile * len(values) - 1) // 100)]


def capture(case, out, repetition, cold=False):
    label, world, seed, name, around, weather, camera, size = case
    command = [
        sys.executable,
        str(ROOT / "scripts/world_review.py"),
        "run",
        name,
        "--seed",
        str(seed),
        "--world",
        world,
        "--weather",
        weather,
        "--camera",
        camera,
        "--size",
        size,
        "--fps",
        "30",
        "--seconds",
        "10",
        "--stage",
        "pixels",
        "--output",
        str(out / f"{label}-{'cold' if cold else 'warm'}-{repetition}"),
    ]
    if cold:
        command.append("--cold")
    if around is not None:
        command.extend(("--around", str(around)))
    start = time.perf_counter()
    subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
    elapsed = time.perf_counter() - start
    timings_path = out / f"{label}-{'cold' if cold else 'warm'}-{repetition}" / "timings.json"
    timings = json.loads(timings_path.read_text())
    result = {"wall_seconds": elapsed}
    for stage in ("load_ns", "sample_ns", "draw_ns"):
        samples = [row[stage] for row in timings if stage in row]
        result[stage] = {
            "p50_us": statistics.median(samples) / 1000,
            "p95_us": percentile(samples, 95) / 1000,
            "worst_us": max(samples) / 1000,
        }
    result["chunks"] = max(row["chunks"] for row in timings)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "target/plan-review/performance")
    parser.add_argument("--repeats", type=int, default=3)
    parser.add_argument("--case", choices=[case[0] for case in CASES], action="append")
    args = parser.parse_args()
    if args.repeats < 3:
        parser.error("--repeats must be at least three")
    args.output.mkdir(parents=True, exist_ok=False)
    subprocess.run(
        ["cargo", "build", "--release", "--locked", "--example", "world_review"],
        cwd=ROOT,
        check=True,
    )
    cases = [case for case in CASES if args.case is None or case[0] in args.case]
    metadata = {
        "revision": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "dirty": bool(subprocess.check_output(["git", "status", "--short"], cwd=ROOT, text=True).strip()),
        "machine": platform.node(),
        "system": platform.platform(),
        "processor": platform.processor(),
        "python": platform.python_version(),
        "workers_env": os.environ.get("RAYON_NUM_THREADS", "default"),
        "resolution_and_cases": [list(case) for case in cases],
        "repeats": args.repeats,
        "note": "Headless stage timings; terminal and browser delivery are not measured.",
    }
    (args.output / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
    rows = []
    for case in cases:
        label = case[0]
        summary = {"case": label}
        for cold in (False, True):
            captures = [capture(case, args.output, repeat, cold) for repeat in range(args.repeats)]
            profile = {"runs": captures}
            for stage in ("load_ns", "sample_ns", "draw_ns"):
                run_p50 = [run[stage]["p50_us"] for run in captures]
                profile[stage] = {
                    "median_run_p50": statistics.median(run_p50),
                    "worst_run_p95": max(run[stage]["p95_us"] for run in captures),
                    "worst_frame": max(run[stage]["worst_us"] for run in captures),
                }
            summary["cold" if cold else "warm"] = profile
        rows.append(summary)
        print(f"{label}: warm draw {summary['warm']['draw_ns']['median_run_p50']:.1f} us, "
              f"cold draw {summary['cold']['draw_ns']['median_run_p50']:.1f} us")
    (args.output / "summary.json").write_text(json.dumps(rows, indent=2) + "\n")
    print(args.output)


if __name__ == "__main__":
    main()
