"""Builds and runs the `images` benchmark, then times Pillow on the file it wrote.

Run it from this directory with Pillow and NumPy installed and `baryon` on the path; a first
argument names another compiler. It prints the table of README.md.
"""

import pathlib
import subprocess
import sys
import tempfile
import time

import numpy as np
from PIL import Image


def fastest(step):
    """The shortest of three timings of `step`, in seconds, and what it gave last."""
    best = float("inf")
    for _ in range(3):
        start = time.perf_counter()
        result = step()
        best = min(best, time.perf_counter() - start)
    return best, result


here = pathlib.Path(__file__).resolve().parent
compiler = sys.argv[1] if len(sys.argv) > 1 else "baryon"
with tempfile.TemporaryDirectory() as folder:
    program = pathlib.Path(folder) / "images-bench"
    subprocess.run([compiler, "build", "--release", here, program], check=True, stdout=2)
    lines = subprocess.run(
        [program], cwd=folder, check=True, capture_output=True, text=True
    ).stdout.splitlines()
    ours = dict(line.rsplit(" ", 1) for line in lines)
    photo = pathlib.Path(folder) / "photo.png"
    again = pathlib.Path(folder) / "again.png"

    def read():
        """Pillow's picture, its pixels read."""
        image = Image.open(photo)
        image.load()
        return image

    theirs = {}
    theirs["open"], image = fastest(read)
    theirs["save"], _ = fastest(lambda: image.save(again))
    theirs["to_array(f32)"], _ = fastest(lambda: np.asarray(image).astype("f4") / np.float32(255))
    theirs["convert(L)"], _ = fastest(lambda: image.convert("L"))
    print("| Step | Baryon (s) | Pillow (s) | Baryon / Pillow |")
    print("| --- | --- | --- | --- |")
    for step, seconds in ours.items():
        ratio = float(seconds) / theirs[step]
        print(f"| `{step}` | {seconds} | {theirs[step]:.3f} | {ratio:.2f} |")
    sizes = photo.stat().st_size, again.stat().st_size
    print(f"\nFile sizes: {sizes[0]:,} bytes from Baryon, {sizes[1]:,} from Pillow.")
