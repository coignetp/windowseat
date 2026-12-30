"""Event captures for the station matrix. All times come from the Rust timetable."""
import itertools
import json
from pathlib import Path
import subprocess

from review_png import read_frame, write_sheet

ROOT = Path(__file__).resolve().parents[1]
LAYERS = ["terrain", "water", "vegetation", "structures", "moving", "atmosphere", "carriage"]


def event_samples(events, fps):
    a, d = events["arrival"], events["departure"]
    tick = 1 / fps
    return {
        "lead": a - 50, "cut": a - 49, "blend": a - 48.4, "driver": a - 48,
        "approach": a - 15, "braking": a - 3, "before": a - tick, "arrival": a,
        "release": a + tick, "alight": a + 2, "dwell": (a + d) / 2,
        "board": d - 4, "latch": d - 1, "departure": d, "moving": d + tick,
        "exit": d + 3, "clear": d + 15,
    }


def capture(binary, output, revision, world, seed, camera, size, light, fps=30, number=1):
    weather = "rain" if light == "rain" else "clear"
    events = json.loads(subprocess.check_output(
        [binary, "events", str(seed), world, weather, str(number)]))
    samples = event_samples(events, fps)
    if world == "cyberpunk" and seed == 1984 and number == 1:
        samples.update({f"market-{t}": t for t in (539.5, 560, 579)})
    # Check the proposed three second Window reading interval at 10 Hz.
    if camera == "window":
        samples.update({
            f"readable-{i:02}": events["arrival"] + 1 + i / 10
            for i in range(31)
        })
    samples = dict(sorted(samples.items(), key=lambda sample: sample[1]))
    # 09:00 is the reference starting clock. Put the night dwell at 22:00.
    minutes = 540 if light == "day" else (1320 - events["station"] * 0.4) % 1440
    data = dict(schema=1, generation=events["generation"], revision=revision, seed=seed,
                world=world, mode="train", camera=camera, weather=weather, minutes=minutes,
                start=samples["lead"], fps=fps, size=size, stage="motion", cache=True,
                station_number=number, schedule=events, station_masks=True, layers=LAYERS,
                frames=len(samples), times=list(samples.values()), labels=list(samples),
                inputs=[], freeze="none")
    directory = output / f"{world}-{seed}-{number}-{camera}-{size[0]}-{light}-{fps}"
    directory.mkdir(parents=True, exist_ok=True)
    (directory / "manifest.json").write_text(json.dumps(data, indent=2) + "\n")
    timings = subprocess.check_output([binary, directory], text=True)
    result = dict(case=directory.name, timings=[json.loads(line) for line in timings.splitlines()],
                  schedule=events, samples={}, issues=[])
    key = f"station-{number}"
    last = -float("inf")
    bases = []
    for i, (label, at) in enumerate(samples.items()):
        row = json.loads((directory / f"{i}.json").read_text())
        if row["time"] != at:
            raise ValueError(f"{directory} missed sample {label} at {at}")
        base = row["scene"]["tracks"].get(key, {}).get("pixel")
        ink = row.get("lettering", {}).get(key, {})
        result["samples"][label] = dict(tick=i, at=at, base=base, ink=ink,
                                         board=row["subjects"].get(key),
                                         camera=row["scene"]["active"])
        if label.startswith("market-"):
            continue
        if row["x"] < last - 1e-8:
            result["issues"].append(f"reversal at {label}")
        last = row["x"]
        if events["arrival"] <= at <= events["departure"]:
            if abs(row["x"] - events["x"]) > 1e-7 or row["speed"] != 0:
                result["issues"].append(f"missed stop at {label}")
            if camera != "director":
                bases.append(base)
            if camera == "window" and not ink.get("strong"):
                result["issues"].append(f"no visible lettering at {label}")
        if label.startswith("readable-") and not ink.get("strong"):
            result["issues"].append(f"three-second reading interval interrupted at {label}")
    if not bases and camera != "director":
        result["issues"].append("missed stop")
    if bases and any(base != bases[0] for base in bases):
        result["issues"].append("static sign drift")
    if size[0] == 320 and light == "day" and camera == "window":
        write_sheet(directory / "contact.png", [read_frame(directory / f"{i}.png")
                                                  for i in range(len(samples))])
    (directory / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    return result


def review_stations(output, worlds, matrix=False):
    subprocess.run(["cargo", "build", "--release", "--locked", "--example", "world_review"],
                   cwd=ROOT, check=True)
    binary = ROOT / "target/release/examples/world_review"
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    if subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT):
        revision += "+working-tree"
    cases = itertools.product(
        worlds if matrix else ("komorebi", "cyberpunk"), (1984, 1985),
        ("window", "carriage", "driver", "director", "exterior") if matrix else ("window",),
        ((320, 180), (480, 270)) if matrix else ((320, 180),),
        ("day", "night", "rain") if matrix else ("day",))
    results = [capture(binary, output, revision, *case) for case in cases]
    failures = [r["case"] for r in results if r["issues"]]
    report = dict(revision=revision, cases=results, failures=failures)
    (output / "visits.json").write_text(json.dumps(report, indent=2) + "\n")
    print(f"{len(results)} visits, {len(failures)} failures. Records in {output}")
    if failures:
        raise ValueError(f"Station review failed for {failures}")
    return report
