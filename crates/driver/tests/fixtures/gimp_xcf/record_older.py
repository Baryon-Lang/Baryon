"""Writes the files of GIMP 2.8 that `crates/driver/tests/build/gimp_xcf.rs` opens: has GIMP 2.8.22
save them, and keeps them with what GIMP 3.2.2 shows for each. Run it as root, with NumPy, after
`record.py`:

    sh ../gimp/prepare_gimp.sh /opt/gimp28 2.8
    python3 record_older.py /opt/gimp /opt/gimp28

It also prints how far GIMP 2.8 itself is from that. It worked in whole steps of 8 bits, one layer
after the other, and so cannot be the judge.
"""

import importlib.util
import os
import shutil
import subprocess
import sys

import numpy as np

import record

SPECIFICATION = importlib.util.spec_from_file_location(
    "shared", os.path.join(record.HERE, "..", "gimp", "record.py")
)
shared = importlib.util.module_from_spec(SPECIFICATION)
SPECIFICATION.loader.exec_module(shared)

NAMES = ["older-modes", "older-stack", "older-gray", "older-indexed"]


def draw(work):
    """The pictures that the layers are made of, their upper halves opaque. The numbers are those
    of 8 bits."""
    draws = np.random.default_rng(28)
    for name, wide, high in [("ground", 70, 66), ("tile", 14, 13)]:
        picture = draws.integers(0, 256, (high, wide, 4)) * 257
        picture[: high // 2, :, 3] = 65535
        shared.png(f"{work}/{name}.png", picture)


def older_gimp(root):
    """Runs `inside_gimp_2_8.scm`."""
    environment = {"HOME": "/root", "LANG": "C.UTF-8", "PATH": "/usr/bin:/usr/sbin:/bin"}
    command = ["chroot", root, "/usr/bin/gimp-console-2.8", "-i"]
    command += ["-b", '(load "/work/xcf/inside_gimp_2_8.scm")']
    subprocess.run(command, env=environment, check=True, timeout=300)


def main():
    """Runs the older GIMP, then the newer one on what it saved, and keeps the results."""
    new = os.path.join(sys.argv[1], "root")
    old = os.path.join(sys.argv[2], "root")
    ours, theirs = os.path.join(new, "work", "xcf"), os.path.join(old, "work", "xcf")
    shutil.rmtree(theirs, ignore_errors=True)
    os.makedirs(theirs)
    draw(theirs)
    shutil.copy(os.path.join(record.HERE, "inside_gimp_2_8.scm"), theirs)
    older_gimp(old)
    for name in NAMES:
        shutil.copy(f"{theirs}/{name}.xcf", ours)
        shutil.copy(f"{theirs}/{name}.xcf", record.HERE)
        shutil.copy(f"{theirs}/{name}.png", f"{ours}/{name}-seen.png")
    seen = [f"{name}-seen" for name in NAMES]
    record.gimp(new, "view", NAMES + seen)
    views = [np.fromfile(f"{ours}/{name}.view", "<f4").reshape(66, 70, 4) for name in NAMES]
    np.save(f"{record.HERE}/older.npy", np.stack(views))
    for name, view in zip(NAMES, views):
        other = np.fromfile(f"{ours}/{name}-seen.view", "<f4").reshape(66, 70, 4)
        apart = [np.abs(encoded(view) - encoded(other)).max(axis=2)]
        print(name, "steps of 8 bits:", np.percentile(apart, [50, 99, 100]).round(1))


def encoded(view):
    """`view` as sRGB numbers times alpha, and alpha, 0 to 255."""
    color, alpha = np.clip(view[:, :, :3], 0.0, 1.0), view[:, :, 3:]
    number = np.where(color <= 0.0031308, 12.92 * color, 1.055 * color ** (1 / 2.4) - 0.055)
    return np.concatenate([number * alpha, alpha], axis=2) * 255.0


if __name__ == "__main__":
    main()
