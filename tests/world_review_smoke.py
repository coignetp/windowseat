"""Verify stage isolation, replay and failure localization against production Rust."""
import json
import subprocess
import sys
from pathlib import Path
import tempfile
import unittest
from types import SimpleNamespace
import shutil
import struct
import zlib

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import world_review as review
from review_png import png_chunk, PNG_SIGNATURE


def case(name="bay", **options):
    defaults = dict(
        case=name,
        seed=1984,
        world="komorebi",
        fps=30,
        seconds=0.1,
        layers=",".join(review.LAYERS),
        freeze="none",
        cold=False,
        passes=False,
        minutes=540,
        weather=None,
        camera=None,
        around=None,
        size="320x180",
        stage="pixels",
    )
    return review.resolve(SimpleNamespace(**{**defaults, **options}))


class Review(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        subprocess.run(
            ["cargo", "build", "--release", "--locked", "--example", "world_review"],
            cwd=review.ROOT,
            check=True,
        )
        review.BASE.mkdir(exist_ok=True, parents=True)

    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(dir=review.BASE)
        self.root = Path(self.temp.name)

    def tearDown(self):
        self.temp.cleanup()

    def test_visible_subjects_survive_scaling_and_distinguish_occlusion(self):
        for size in ("320x180", "480x270"):
            def subjects(name, **options):
                capture = review.capture(
                    case(name, size=size, stage="motion", **options),
                    self.root / (name + size + str(options.get("around", ""))),
                )
                return review.load(capture / "subjects.json")[1]["subjects"]

            ferry = subjects("bay")
            key, = ferry
            self.assertTrue(key.startswith("ferry-"))
            self.assertGreater(ferry[key]["strong"], 32)
            self.assertEqual(
                subjects("bay", around=413.9)[key],
                dict(bounds=None, pixels=0, strong=0),
            )
            self.assertGreater(subjects("bay", around=415.9)[key]["pixels"], 0)
            sign = subjects("station", world="cyberpunk", seed=1985)["station-1"]
            left, top, right, bottom = sign["bounds"]
            # The board and two narrow legs occupy just over a third of
            # their bounding box. A metro pillar through the board breaks it.
            area = (right - left + 1) * (bottom - top + 1)
            self.assertGreater(sign["pixels"] / area, 0.34)

    def test_matrix(self):
        for name in review.load(review.ROOT / "tests/water_pins.json"):
            world, seed = name.split("-")
            for event in ("bay", "station", "dissolve", "weather"):
                with self.subTest(route=name, event=event):
                    c = case(event, world=world, seed=int(seed))
                    root = self.root / (name + event)
                    warm = review.capture(c, root / "warm")
                    cold = review.capture(dict(c, cache=False), root / "cold")
                    try:
                        review.compare(warm, cold)
                    except Exception:
                        shutil.copytree(
                            root,
                            review.BASE / "failures" / root.name,
                            dirs_exist_ok=True,
                        )
                        raise
                    for i in range(c["frames"]):
                        for ext in (".png", "-map.png", ".json"):
                            file = f"{i}{ext}"
                            self.assertEqual(
                                (warm / file).read_bytes(), (cold / file).read_bytes()
                            )
                    scene = review.load(warm / "1.json")["scene"]
                    if event == "dissolve":
                        self.assertIsNotNone(scene["camera"][1])
                    if event == "weather":
                        self.assertNotEqual(
                            scene["weather"],
                            review.load(warm / "0.json")["scene"]["weather"],
                        )
                    if event == "station":
                        self.assertEqual(review.load(warm / "1.json")["speed"], 0)
                    shutil.rmtree(root)

    def test_rates_and_direct_seek(self):
        c = case(seconds=0.2, passes=True)
        normal = review.capture(c, self.root / "30")
        fast = review.capture(dict(c, fps=60, frames=12), self.root / "60")
        seek = review.capture(
            dict(c, start=c["start"] + 3 / 30, frames=1), self.root / "seek"
        )
        for i in range(6):
            self.assertEqual(
                (normal / f"{i}.png").read_bytes(), (fast / f"{2*i}.png").read_bytes()
            )
        self.assertEqual((normal / "3.png").read_bytes(), (seek / "0.png").read_bytes())
        self.assertGreater(review.load(normal / "3.json")["coverage"]["water"], 0)

    def test_sweep_obstruction_replay_has_two_views_and_region_report(self):
        ranking = self.root / "ranking.json"
        ranking.write_text(
            json.dumps(
                [
                    {
                        "world": "cyberpunk",
                        "seed": 31,
                        "opening": {
                            "blocked_samples": 13,
                            "blocked_start": 2375.952,
                            "blocked_end": 2388.952,
                            "sample_seconds": 1,
                        },
                    }
                ]
            )
        )
        root = self.root / "obstruction"
        review.replay_sweep(ranking, "cyberpunk", 31, root)
        for camera in ("window", "landscape"):
            bundle = root / camera
            manifest = review.load(bundle / "manifest.json")
            self.assertEqual(
                (manifest["seed"], manifest["world"], manifest["fps"]),
                (31, "cyberpunk", 1),
            )
            obstruction = review.load(bundle / "obstruction.json")
            self.assertEqual(obstruction["sweep_interval"], [2375.952, 2388.952])
            self.assertEqual(len(obstruction["frames"]), 16)
            frame = obstruction["frames"][1]
            self.assertEqual(len(frame["water_by_screen_region"]), 9)
            self.assertIn("train_x", frame)
            self.assertIn("nearby_water_landmarks", frame)
            self.assertIn("nearby_water_anchors", frame)
            self.assertTrue((bundle / "index.html").exists())
            if camera == "window":
                replay = [review.load(bundle / f"{i}.json") for i in range(16)]
                water = [replay[i]["coverage"]["water"] for i in range(1, 14)]
                self.assertLess(min(water), 288)
                self.assertGreaterEqual(max(water), 288)
                self.assertLess(sum(pixels < 288 for pixels in water), 13)

    def test_passes(self):
        for name in ("bay", "dissolve"):
            c = case(name, seconds=1 / 30, size="480x270", stage="motion")
            ordinary = review.capture(c, self.root / (name + "-ordinary"))
            out = review.capture(dict(c, passes=True), self.root / name)
            self.assertEqual(
                (ordinary / "0.png").read_bytes(), (out / "0.png").read_bytes()
            )
            passes = review.load(out / "0.json")["passes"]
            self.assertEqual(passes[0], "00-sky")
            self.assertIn("03-terrain", passes)
            if name == "dissolve":
                self.assertIn("08-outgoing", passes)
            else:
                self.assertEqual(
                    (out / "0-08-framing.png").read_bytes(),
                    (out / "0.png").read_bytes(),
                )
            review.compare(
                out,
                review.capture(dict(c, passes=True), self.root / (name + "-repeat")),
            )

    def test_replay_and_failures(self):
        c = case()
        base = review.capture(c, self.root / "base")
        exact = review.capture(review.load(base / "manifest.json"), self.root / "exact")
        review.compare(base, exact)
        for error in ("anchor", "flash", "missing"):
            edit = self.root / error
            shutil.copytree(base, edit)
            if error == "anchor":
                data = review.load(edit / "1.json")
                next(iter(data["scene"]["tracks"].values()))["xyz"][0] += 1
                review.save(edit / "1.json", data)
            elif error == "flash":
                (edit / "1.png").write_bytes(
                    PNG_SIGNATURE
                    + png_chunk(
                        b"IHDR", struct.pack(">IIBBBBB", 320, 180, 8, 2, 0, 0, 0)
                    )
                    + png_chunk(b"IDAT", zlib.compress((b"\x00" + b"\xff" * 960) * 180))
                    + png_chunk(b"IEND", b"")
                )
            else:
                (edit / "1.png").unlink()
            with self.assertRaises(ValueError):
                review.compare(base, edit)
            failure = review.load(edit / "failure.json")
            self.assertEqual(failure["tick"], 1)
            self.assertIn(
                {"anchor": "scene.tracks", "flash": "pixels", "missing": "1.png"}[
                    error
                ],
                failure["reason"],
            )
            replay = review.capture(failure["case"], self.root / (error + "-replay"))
            review.compare(base, replay)
        with self.assertRaises(ValueError):
            review.capture(dict(c, generation=99), self.root / "future")

    def test_stages(self):
        for stage in ("world", "scene"):
            out = review.capture(case(stage=stage), self.root / stage)
            self.assertFalse(list(out.glob("*.png")))
            self.assertIn(stage, review.load(out / "0.json"))
        for freeze in ("camera", "animation"):
            out = review.capture(case(freeze=freeze), self.root / freeze)
            rows = [review.load(out / f"{i}.json") for i in (0, 2)]
            self.assertEqual(rows[0]["x"] == rows[1]["x"], freeze == "camera")

            def ferry(row):
                return next(
                    v["xyz"]
                    for v in row["scene"]["tracks"].values()
                    if v["kind"] == "ferry"
                )

            self.assertEqual(ferry(rows[0]) == ferry(rows[1]), freeze == "animation")
        helm = case("helm", seconds=0.6)
        review.compare(
            review.capture(helm, self.root / "helm"),
            review.capture(helm, self.root / "again"),
        )


if __name__ == "__main__":
    unittest.main()
