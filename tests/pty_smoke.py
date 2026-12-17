"""Exercise Kitty output and tty state through the normal application entry point."""
import errno
import fcntl
import json
import os
import pty
import re
import select
import shlex
import signal
import struct
import subprocess
import sys
import termios
import time
from pathlib import Path
from tempfile import TemporaryDirectory

BINARY = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else "target/release/windowseat")
ESCAPE = re.compile(rb"\x1b_G([^;]*);([^\x1b]*)\x1b\\")
ENTER = b"\x1b[?1049h"
LEAVE = b"\x1b[?1049l"
GRAPHICS_QUERY = b"\x1b_Gi=31,s=1,v=1,a=q,t=d,f=24;AAAA\x1b\\\x1b[c"


def run(state, interruption=False, exploration=False, obstacle=False, yielding=False, graphics=None, seed=1984, pacing=False):
    state = state.resolve()
    master, slave = pty.openpty()

    def resize(cols, rows, width, height):
        fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, width, height))

    def control_terminal():
        os.setsid()
        fcntl.ioctl(slave, termios.TIOCSCTTY, 0)

    resize(80, 24, 640, 384)
    args = [BINARY, "--resolution", "320x180", "--state", str(state)]
    if pacing:
        args += ["--frames", "6", "--no-save"]
    if seed is not None:
        args += ["--seed", str(seed)]
    if exploration:
        args += ["drive", "--start", "4170,60"]
    if obstacle:
        args += ["drive", "--start", "3860,89", "--heading", "0", "--start-at", "0", "--at", "7"]
    if yielding:
        args += ["drive", "--start", "3810,55", "--heading", "0", "--start-at", "0", "--at", "5"]
    wrapper = """
import subprocess, sys, termios
def settings():
    values = termios.tcgetattr(0)
    # Darwin may mark input for reprocessing when canonical mode is restored.
    if sys.platform == "darwin":
        values[3] &= ~termios.PENDIN
    return values
before = settings()
app = subprocess.Popen(sys.argv[1:])
print(f"APP_PID={app.pid}", flush=True)
code = app.wait()
assert settings() == before, "tty settings did not restore"
print("TTY_RESTORED", flush=True)
sys.exit(code)
"""
    environment = os.environ.copy()
    environment.pop("ORCA_IMAGE_PROTOCOL", None)
    process = subprocess.Popen(
        [sys.executable, "-c", wrapper, *args],
        stdin=slave, stdout=slave, stderr=slave, cwd=state.parent, env=environment,
        preexec_fn=control_terminal
    )
    data = bytearray()

    def read_until(predicate):
        start = time.monotonic()
        while not predicate():
            assert time.monotonic() - start < 8, (
                f"timed out waiting for Windowseat (status {process.poll()}, last output {data[-192:]!r})"
            )
            if select.select([master], [], [], 0.1)[0]:
                try:
                    data.extend(os.read(master, 16384))
                except OSError as error:
                    if error.errno != errno.EIO:
                        raise

    try:
        if graphics is not None:
            read_until(lambda: GRAPHICS_QUERY in data)
            if graphics:
                os.write(master, b"\x1b_Gi=31;OK\x1b\\")
            os.write(master, b"\x1b[?1;2c")
            if not graphics:
                read_until(lambda: b"TTY_RESTORED" in data)
                assert process.wait(timeout=3) == 1
                assert b"Kitty graphics are unavailable" in data
                assert ENTER not in data and b"_Ga=T" not in data
                assert not state.exists()
                return
        read_until(lambda: data.count(b"_Ga=T") >= 3)
        assert b"s=640,v=360" in data
        assert ENTER in data
        assert len(set(re.findall(rb"a=T[^;]*,i=(\d+)", data))) == 2

        if pacing:
            read_until(lambda: b"TTY_RESTORED" in data)
            assert b"5 terminal flush intervals" in data
            assert re.search(rb"max [0-9.]+ ms at [0-9.]+s", data)
        elif interruption:
            pid = int(re.search(rb"APP_PID=(\d+)", data)[1])
            os.kill(pid, signal.SIGTERM)
        elif obstacle:
            read_until(lambda: b"building ahead" in data)
            os.write(master, b"b")
            read_until(lambda: b"Bookmark 3 saved" in data)
            before = data.count(b"_Ga=T")
            os.write(master, b"r")
            read_until(lambda: data.count(b"_Ga=T") >= before + 8)
            os.write(master, b"q")
        elif yielding:
            read_until(lambda: b"Car pulling over" in data)
            os.write(master, b"b")
            read_until(lambda: b"Bookmark 4 saved" in data)
            read_until(lambda: b"Road clear" in data)
            os.write(master, b"q")
        elif exploration:
            os.write(master, b" \t")
            read_until(lambda: b"following" in data)
            os.write(master, b"jkk")
            read_until(lambda: b"manual" in data)
            os.write(master, b"b")
            read_until(lambda: b"Bookmark 2 saved" in data)
            os.write(master, b"q")
        else:
            os.write(master, b" \t")
            read_until(lambda: b"seed 1984" in data)
            for key, world in [(b"g", b"alpine"), (b"G", b"nordlys"), (b"g", b"cyberpunk"), (b"g", b"komorebi")]:
                os.write(master, key)
                read_until(lambda: b"World " + world in data)
            # Exercise the controls while paused, including on hosts with no device.
            for key, volume in [(b"M", 26), (b"+", 36), (b"-", 26), (b"m", 0)]:
                os.write(master, key)
                read_until(lambda: f"Ambience {volume}%".encode() in data)
            os.write(master, b"5")
            resize(54, 18, 432, 288)
            read_until(lambda: b"s=432,v=243" in data)
            os.write(master, b"b")
            read_until(lambda: b"Bookmark 1 saved" in data)
            os.write(master, b"6s")
            read_until(lambda: b"Saved windowseat-1984-" in data)
            snapshot, = state.parent.glob("windowseat-1984-*.png")
            assert snapshot.read_bytes()[:24] == (
                b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR" + struct.pack(">II", 320, 180)
            )
            os.write(master, b"q")

        read_until(lambda: LEAVE in data and b"TTY_RESTORED" in data)
        assert process.wait(timeout=3) == 0
        assert b"\x1b[?25h" in data, "cursor remained hidden"
        assert b"a=d,d=I" in data, "images were not released"
        assert all(len(payload) <= 4096 for _, payload in ESCAPE.findall(data))
    finally:
        if process.poll() is None:
            os.killpg(process.pid, signal.SIGKILL)
            process.wait()
        os.close(master)
        os.close(slave)


def check_shared_frame(state, selector):
    args = [BINARY,"--state",str(state),*selector]
    shared = subprocess.check_output([*args,"--share"],text=True)
    first,second = [state.parent / f"shared-{i}.png" for i in range(2)]
    common = ["--resolution","320x180"]
    subprocess.run([*args,*common,"--export",str(first)],check=True,stdout=subprocess.DEVNULL)
    subprocess.run([BINARY,*shlex.split(shared)[1:],*common,"--export",str(second)],
                   check=True,stdout=subprocess.DEVNULL)
    assert first.read_bytes() == second.read_bytes(), "shared course rendered a different frame"
    return shared


with TemporaryDirectory(dir="target") as folder:
    state = Path(folder) / "state.json"
    run(state, graphics=False)
    run(state, graphics=True, pacing=True)
    run(state, graphics=True)
    cameras = json.loads(state.read_text())
    assert cameras["bookmarks"][0]["camera"] == "landscape"
    assert cameras["ride"]["camera"] == "director"
    listing = subprocess.check_output([BINARY, "--state", str(state), "--list-bookmarks"], text=True)
    assert "1. windowseat train --generation 3 --seed 1984" in listing
    resume = subprocess.check_output([BINARY, "--state", str(state), "--resume", "--share"], text=True)
    assert "windowseat train --generation 3 --seed 1984" in resume
    run(state, interruption=True, seed=None)
    first_seed = json.loads(state.read_text())["ride"]["seed"]
    run(state, interruption=True, seed=None)
    next_seed = json.loads(state.read_text())["ride"]["seed"]
    assert first_seed != next_seed, "fresh launches repeated the same seed"
    resumed = subprocess.check_output([BINARY, "--state", str(state), "--resume", "--share"], text=True)
    assert f"--seed {next_seed} " in resumed
    run(state, exploration=True)
    saved = json.loads(state.read_text())
    course = saved["bookmarks"][1]["navigation"]["course"]
    assert abs(course["throttle"] - 0.6) < 1e-8
    assert (course["start_heading"] - course["heading"]) % 360 > 11.9
    check_shared_frame(state,["--bookmark","2"])
    run(state, obstacle=True)
    saved = json.loads(state.read_text())
    contact = saved["bookmarks"][2]["contact"]
    assert contact["obstacle"] == "building"
    assert saved["ride"].get("contact") is None
    assert 179.0 <= saved["ride"]["navigation"]["course"]["heading"] <= 181.0
    assert "--contact " in check_shared_frame(state,["--bookmark","3"])
    run(state,yielding=True)
    saved = json.loads(state.read_text())
    assert saved["bookmarks"][3]["contact"]["obstacle"] == "car"
    assert saved["bookmarks"][3]["yielding"]
    assert saved["ride"].get("contact") is None
    assert saved["ride"]["navigation"]["course"]["ease_in"]
    assert "--yield " in check_shared_frame(state,["--bookmark","4"])
    boarded = check_shared_frame(state, ["--bookmark", "4", "train"])
    assert "--train-offset " in boarded and "--yield " in boarded
    assert "--ease-in " in check_shared_frame(state,["--resume"])
    assert not list(Path(folder).glob("*.wav")), "silent playback created an audio file"

    corrupt = Path(folder) / "corrupt.json"
    corrupt.write_bytes(b"not a ride history")
    args = [BINARY, "--state", str(corrupt)]
    result = subprocess.run([*args, "--resume"], capture_output=True)
    assert result.returncode == 1
    assert str(corrupt).encode() in result.stderr and b"--state FILE" in result.stderr
    subprocess.run([*args, "--export", str(Path(folder) / "fresh.png")],
                   check=True, stdout=subprocess.DEVNULL)
    assert corrupt.read_bytes() == b"not a ride history"
    result = subprocess.run([*args, "--no-save"], stdin=subprocess.DEVNULL, capture_output=True)
    assert result.returncode == 1
    assert b"Open Windowseat in Ghostty" in result.stderr and not result.stdout

print("PTY smoke passed (graphics negotiation, replacement, paused resize, fresh seeds, bookmarks, snapshots, resume, steering, obstacle stop, turnaround, traffic yielding, shared course, Q, SIGTERM, tty restoration and invalid state recovery)")
