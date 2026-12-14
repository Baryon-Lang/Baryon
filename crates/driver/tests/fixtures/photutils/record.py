"""Record Photutils 3.1.1's reference data for Photutils-Baryon's tests (roadmap 4.7.2).

Usage: python3 -I record.py <photutils source directory>

The directory is a checkout of Photutils' tag 3.1.1 (commit 08f0104), from which the public
names are read; the values come from the installed Photutils 3.1.1, which must be the same
release. Run it with Photutils 3.1.1, AstroPy 8.0.2 and NumPy 2.5.5 installed. It writes, beside
itself:

- `public_names.txt`: every name in a literal `__all__` of Photutils' source outside its tests,
  one per line as `<subpackage> <name>`, `(top level)` for the package's own files, sorted: the 197
  names the transition guide's coverage list must account for.
- `gaussians.txt`: the noiseless `make_4gaussians_image` and `make_100gaussians_image`, as
  `<image> <what> <index> <value>` lines: the sum of each row, the sum of each column, and every
  97th pixel in row-major order.

Later rows add their cases here, each to a file of its own, so the files already recorded keep
their values.
"""

import ast
import pathlib
import sys

import numpy as np
import photutils
from photutils.datasets import make_4gaussians_image, make_100gaussians_image

HERE = pathlib.Path(__file__).resolve().parent


def public_names(source):
    """`(subpackage, name)` for every name in an `__all__` of the package `source` outside its
    tests, as the study counted them."""
    names = set()
    for path in sorted(source.rglob("*.py")):
        parts = path.relative_to(source).parts
        if "tests" in parts:
            continue
        key = parts[0] if len(parts) > 1 else "(top level)"
        for node in ast.parse(path.read_text()).body:
            targets = getattr(node, "targets", [])
            if isinstance(node, ast.Assign) and any(
                getattr(target, "id", None) == "__all__" for target in targets
            ):
                try:
                    names.update((key, name) for name in ast.literal_eval(node.value))
                except ValueError:
                    continue  # a computed list, such as psf/matching's sum of its files' lists
    return sorted(names)


def image_lines(name, image):
    """The lines `gaussians.txt` holds for one image."""
    lines = [f"{name} shape {image.shape[0]} {image.shape[1]}"]
    lines += [f"{name} row {i} {float(value)!r}" for i, value in enumerate(image.sum(axis=1))]
    lines += [f"{name} column {j} {float(value)!r}" for j, value in enumerate(image.sum(axis=0))]
    flat = image.ravel()
    lines += [f"{name} pixel {k} {float(flat[k])!r}" for k in range(0, flat.size, 97)]
    return lines


def main():
    if photutils.__version__ != "3.1.1":
        sys.exit(f"Photutils 3.1.1 is needed, not {photutils.__version__}")
    source = pathlib.Path(sys.argv[1]) / "photutils"
    names = public_names(source)
    (HERE / "public_names.txt").write_text("".join(f"{key} {name}\n" for key, name in names))
    lines = image_lines("4gaussians", make_4gaussians_image(noise=False))
    lines += image_lines("100gaussians", make_100gaussians_image(noise=False))
    (HERE / "gaussians.txt").write_text("\n".join(lines) + "\n")
    print(f"{len(names)} names, {len(lines)} image lines")


main()
