"""Writes `analysis_lines.txt`: what `analysis_lines.byn` prints, made by scikit-image 0.26.0 with
the same calls on the same picture. Run it from this directory with scikit-image installed.
"""

import numpy as np
from skimage.filters import frangi, hessian, meijering, sato
from skimage.morphology import medial_axis, thin

out = []


def rows(name, mask):
    """A mask as rows of dots and hashes."""
    out.append(name)
    out.extend("".join("#" if pixel else "." for pixel in row) for row in mask)


def show(name, values):
    """A name, the sum of a table and a part of one row, to eight digits."""
    part = " ".join(f"{value:.8g}" for value in values[12, 8:16])
    out.append(f"{name} {values.sum():.8g} {part}")


i, j = np.mgrid[:24, :36]
square = (3 <= i) & (i < 18) & (4 <= j) & (j < 19)
square &= ~((8 <= i) & (i < 11) & (8 <= j) & (j < 12))
shape = square | ((12 <= i + j // 3) & (i + j // 3 < 17) & (j >= 12))
dark = (abs(i - 12) <= 1) | (abs(i - j) <= 2)
picture = (180 + j + (i * 7 + j * 13 + i * j) % 9 - 90 * dark).astype(np.uint8)
floats = picture / 255

rows("thin", thin(shape))
rows("twice", thin(shape, 2))
rows("axis", medial_axis(shape, rng=0))
left = j < 20
out.append(f"others {medial_axis(shape, rng=7).sum()} {medial_axis(shape, left, rng=3).sum()}")

show("sato", sato(picture))
show("  two", sato(floats, [1, 2.5], black_ridges=False, mode="constant", cval=0.5))
show("frangi", frangi(picture))
show("  set", frangi(floats, [2], beta=1.5, gamma=0.05, mode="nearest"))
show("meijering", meijering(picture))
show("  bright", meijering(floats, [1.5, 3], -0.25, False))
show("hessian", hessian(picture, [1, 2]))
show("  floats", hessian(floats, gamma=0.1))

with open("analysis_lines.txt", "w", encoding="utf-8") as text:
    text.write("\n".join(out) + "\n")
