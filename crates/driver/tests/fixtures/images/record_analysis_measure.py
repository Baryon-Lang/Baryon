"""Writes `analysis_measure.txt`: what `analysis_measure.byn` prints, made by scikit-image 0.26.0
with the same calls on the same picture. Run it from this directory with scikit-image installed.
"""

import warnings

import numpy as np
from skimage.measure import (
    centroid, euler_number, moments, moments_central, moments_hu, moments_normalized, perimeter,
    perimeter_crofton, profile_line,
)
from skimage.restoration import richardson_lucy
from skimage.transform import iradon, radon

warnings.simplefilter("ignore")  # radon warns of pixels outside the circle
out = []


def show(name, values):
    """A name and numbers to eight digits, those that are 0 but for rounding as 0."""
    out.append(" ".join([name, *(f"{v if abs(v) > 1e-9 else 0:.8g}" for v in np.ravel(values))]))


i, j = np.mgrid[:30, :34]
bar = (6 <= i + j // 3) & (i + j // 3 < 17) & (5 <= j) & (j < 26)
bar &= ~((9 <= i) & (i < 12) & (11 <= j) & (j < 14))
corner = (14 <= i + j // 3) & (26 <= j) & (j < 30) & (9 <= i) & (i < 13)
mask = bar | corner | ((i == 25) & (j == 4))
picture = (20 + (i * 7 + j * 13 + i * j) % 23 + 150 * mask).astype(np.uint8)
floats = picture / 255

show("moments", moments(picture))
show("mask", moments(mask.astype(float), 2, spacing=(0.5, 2)))
show("centroid", centroid(picture))
central = moments_central(floats)
show("central", central)
show("about", moments_central(picture, (3, 4.5), 1))
shares = moments_normalized(central)
show("normalized", np.ravel(shares)[2:])
show("spaced", np.ravel(moments_normalized(central, 2, (0.5, 2)))[2:])
show("hu", moments_hu(shares) * 1e6)

show("perimeter", [perimeter(mask), perimeter(mask, 8)])
show("crofton", [perimeter_crofton(mask), perimeter_crofton(mask, 2)])
out.append(f"euler {euler_number(mask)} {euler_number(mask, 1)} {euler_number(picture > 32, 1)}")

show("line", profile_line(floats, (2, 3), (20, 27.5)))
show("bytes", profile_line(picture, (2, 3), (12, 13.5), linewidth=3))
show("upwards", profile_line(floats, (12.5, 30), (4, 38), 4, 3, "constant", 0.5))
show("point", profile_line(floats, (4, 5), (4, 5), linewidth=2, order=0))

angles = np.array([0, 30, 45, 100, 170.5])
for circle in (True, False):
    sums = radon(floats, angles, circle)
    out.append(f"radon {circle} {sums.shape} {sums.sum():.6f}")
    show("  row", sums[sums.shape[0] // 2 + 3])
whole = radon(picture)
out.append(f"whole {whole.shape} {whole.sum():.6f}")
for name in ("ramp", "shepp-logan", "cosine", "hamming", "hann"):
    back = iradon(whole, filter_name=name)
    out.append(f"{name} {back.shape} {back.sum():.6f}")
    show("  row", back[12, 8:14])
show("blurred", iradon(whole, filter_name=None)[12, 8:14])
sums = radon(floats, angles, False)
for way in ("linear", "nearest", "cubic"):
    back = iradon(sums, angles, interpolation=way, circle=False)
    out.append(f"{way} {back.shape} {back.sum():.6f}")
    show("  row", back[14, 8:14])
out.append(f"size {iradon(sums, angles, 21).shape}")

for size in (5, 9):
    a, b = np.mgrid[:size, :size]
    psf = 1.0 + np.minimum(a, size - 1 - a) + b
    psf /= psf.sum()
    show(f"sharp {size}", richardson_lucy(floats, psf, 10)[10, 8:16])
    sharp = richardson_lucy(floats * 9, psf, 5, clip=False, filter_epsilon=0.3)
    show("  counts", sharp[10, 8:16])

with open("analysis_measure.txt", "w", encoding="utf-8") as text:
    text.write("\n".join(out) + "\n")
