"""Generate the architecture contact sheet and matched settlement views."""
from pathlib import Path
import struct
import subprocess
import zlib

from review_sequences import PNG_SIGNATURE, ROOT, png_chunk

OUTPUT = ROOT / "target/plan-review/houses"
PINS = {"komorebi": (64, 83), "alpine": (416, 1760),
        "nordlys": (94, 1397), "cyberpunk": (54, 54)}


def main():
    subprocess.run(["cargo", "test", "--locked", "--lib", "house_sheet", "--",
                    "--ignored"], cwd=ROOT, check=True)
    pixels = (OUTPUT / "sheet.rgb").read_bytes()
    stride = 480 * 3
    rows = b"".join(b"\0" + pixels[i:i + stride] for i in range(0, len(pixels), stride))
    header = struct.pack(">IIBBBBB", 480, 270, 8, 2, 0, 0, 0)
    (OUTPUT / "sheet.png").write_bytes(
        PNG_SIGNATURE + png_chunk(b"IHDR", header)
        + png_chunk(b"IDAT", zlib.compress(rows)) + png_chunk(b"IEND", b""))
    for world, times in PINS.items():
        for seed, at in enumerate(times, 1984):
            for size in ("320x180", "480x270"):
                path = OUTPUT / f"{world}-{seed}-{size}.png"
                subprocess.run([
                    ROOT / "target/release/windowseat", "--no-save", "--world", world,
                    "--seed", str(seed), "--camera", "landscape", "--time", "09:00",
                    "--weather", "clear", "--resolution", size, "--at", str(at),
                    "--export", path,
                ], check=True)


if __name__ == "__main__":
    main()
