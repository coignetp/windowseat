"""Capture matched landscape and station references for the world art pass."""
import argparse
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def main():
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
                subprocess.run([
                    ROOT / "target/release/windowseat", "--no-save", "--generation", "3",
                    "--world", world, "--seed", seed, "--camera", camera,
                    "--at", str(at), "--time", start, "--weather", weather,
                    "--resolution", size, "--export", path,
                ], check=True)


if __name__ == "__main__":
    main()
