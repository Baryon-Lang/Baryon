"""Writes the reference files of `crates/driver/tests/build/gimp_xcf.rs`: has GIMP save XCF files,
and keeps them with what GIMP shows for each. Run it as root, with NumPy, after
`../gimp/prepare_gimp.sh`:

    sh ../gimp/prepare_gimp.sh /opt/gimp
    python3 record.py /opt/gimp

GIMP writes its tiles as runs. The files `zlib.xcf` and `plain.xcf` are `layers.xcf` with the
other two kinds of tile, which this program packs; GIMP opens both and shows the same picture.
"""

import glob
import os
import shutil
import struct
import subprocess
import sys
import zlib

import numpy as np

HERE = os.path.dirname(os.path.abspath(__file__))


def draw(work):
    """The pictures and masks that the layers are made of."""
    draws = np.random.default_rng(18)
    for wide, high in [(70, 66), (30, 20), (9, 7)]:
        picture = np.zeros((high, wide, 4), "<f4")
        rows, columns = np.mgrid[0:high, 0:wide] // 5
        blocks = draws.integers(0, 256, (high, wide, 4)) / 255.0
        picture[:] = blocks[rows, columns]
        picture[: high // 3, :, 3] = 1.0
        picture[high // 3 : high // 2, : wide // 2, 3] = 0.0
        picture.tofile(f"{work}/picture-{wide}x{high}.raw")
    # That of the group is as large as the layers in it together.
    for wide, high in [(30, 20), (9, 7), (55, 57)]:
        slope = np.linspace(0.0, 1.0, wide * high, dtype="<f4").reshape(high, wide)
        slope.tofile(f"{work}/mask-{wide}x{high}.raw")


def run(root, script):
    """Runs the Python `script` inside GIMP."""
    environment = {
        "HOME": "/root",
        "LANG": "C.UTF-8",
        "PATH": "/usr/bin:/usr/sbin",
        "LD_LIBRARY_PATH": "/usr/lib/x86_64-linux-gnu",
    }
    command = ["chroot", root, "/usr/bin/gimp-console", "-i", "-d"]
    command += ["--batch-interpreter=python-fu-eval", "-b", script, "--quit"]
    subprocess.run(command, env=environment, check=True, timeout=300)


def gimp(root, action, names):
    """Runs `inside_gimp.py`, to save files or to look at them."""
    script = f"ACTION={action!r}; NAMES={names!r}; "
    run(root, script + "exec(open('/work/xcf/inside_gimp.py').read())")


def repacked(data, kind):
    """The file `data` of 8-bit samples, whose tiles are runs, with tiles of the compression `kind`.
    The new tiles go at the end, and the pointers to them change."""
    out = bytearray(data)
    size = 8 if int(data[10:13]) >= 11 else 4

    def word(at):
        return struct.unpack_from(">I", data, at)[0]

    def pointer(at):
        return int.from_bytes(data[at : at + size], "big")

    def after_properties(at):
        while word(at):
            if word(at) == 17:
                out[at + 8] = kind
            at += 8 + word(at + 4)
        return at + 8

    def undone(at, count, pixel):
        planes = []
        for _ in range(pixel):
            plane = b""
            while len(plane) < count:
                code, at = data[at], at + 1
                length = code + 1 if code < 127 else 256 - code
                if code in (127, 128):
                    length, at = 256 * data[at] + data[at + 1], at + 2
                if code <= 127:
                    plane, at = plane + data[at : at + 1] * length, at + 1
                else:
                    plane, at = plane + data[at : at + length], at + length
            planes.append(np.frombuffer(plane, "u1"))
        return np.stack(planes, axis=1).tobytes()

    def hierarchy(at):
        wide, high, pixel, level = word(at), word(at + 4), word(at + 8), pointer(at + 12)
        for i in range(((wide + 63) // 64) * ((high + 63) // 64)):
            row, column = divmod(i, (wide + 63) // 64)
            count = min(64, wide - 64 * column) * min(64, high - 64 * row)
            place = level + 8 + i * size
            tile = undone(pointer(place), count, pixel)
            out[place : place + size] = len(out).to_bytes(size, "big")
            out.extend(zlib.compress(tile, 9) if kind == 2 else tile)

    def after_text(at):
        return at + 4 + word(at)

    at = after_properties(30)
    while pointer(at):
        layer = pointer(at)
        inside = after_properties(after_text(layer + 12))
        if word(layer) and word(layer + 4):
            hierarchy(pointer(inside))
        mask = pointer(inside + size)
        if mask:
            hierarchy(pointer(after_properties(after_text(mask + 8))))
        effect = inside + 2 * size
        while int(data[10:13]) >= 22 and pointer(effect):
            place = pointer(effect)
            for _ in range(4):
                place = after_text(place)
            hierarchy(pointer(after_properties(after_text(pointer(after_properties(place)) + 8))))
            effect += size
        at += size
    return bytes(out)


def main():
    """Runs GIMP twice, to save the files and to look at each, and keeps the results."""
    root = os.path.join(sys.argv[1], "root")
    work = os.path.join(root, "work", "xcf")
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    draw(work)
    shutil.copy(os.path.join(HERE, "inside_gimp.py"), work)
    gimp(root, "save", [])
    with open(f"{work}/layers.xcf", "rb") as file:
        data = file.read()
    for name, kind in [("zlib", 2), ("plain", 0)]:
        with open(f"{work}/{name}.xcf", "wb") as file:
            file.write(repacked(data, kind))
    names = sorted(os.path.basename(path)[:-4] for path in glob.glob(f"{work}/*.xcf"))
    gimp(root, "view", names)
    views = {}
    for name in names:
        shutil.copy(f"{work}/{name}.xcf", HERE)
        views[name] = np.fromfile(f"{work}/{name}.view", "<f4")
    assert np.array_equal(views["zlib"], views["layers"])
    assert np.array_equal(views["plain"], views["layers"])
    np.save(f"{HERE}/layers.npy", views["layers"].reshape(66, 70, 4))
    small = [name for name in names if name.startswith(("rgb-", "gray-", "indexed", "extras"))]
    np.save(f"{HERE}/small.npy", np.stack([views[name].reshape(7, 9, 4) for name in small]))
    print("\n".join(small))


if __name__ == "__main__":
    main()
