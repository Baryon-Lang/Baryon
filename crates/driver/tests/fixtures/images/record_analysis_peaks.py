"""Writes `analysis_peaks.txt`: what `analysis_peaks.byn` prints, made by scikit-image 0.26.0 with
the same calls on the same picture. Run it from this directory with scikit-image installed.
"""

import numpy as np
from skimage.morphology import h_maxima, h_minima, local_maxima, local_minima
from skimage.transform import downscale_local_mean, integral_image

out = []


def rows(name, mask):
    """A mask as rows of dots and hashes."""
    out.append(name)
    out.extend("".join("#" if pixel else "." for pixel in row) for row in mask)


def show(name, *values):
    """A name and whole numbers."""
    out.append(" ".join([name, *(str(value) for value in values)]))


i, j = np.mgrid[:14, :34]
picture = 40 + (i * 7 + j * 13 + i * j) % 5
picture += np.maximum(0, 90 - 6 * (i - 6) ** 2 - 4 * (j - 8) ** 2)
picture += np.maximum(0, 60 - 8 * abs(i - 1) - 9 * abs(j - 32))
picture[7:11, 18:24] = 110
picture = picture.astype(np.uint8)
floats = picture / 255

rows("maxima", local_maxima(picture))
show("others", local_maxima(floats, connectivity=1).sum(),
     local_maxima(picture, connectivity=1, allow_borders=False).sum())
rows("minima", local_minima(floats, allow_borders=False))
show("others", local_minima(picture).sum(), local_minima(floats, connectivity=1).sum())
rows("high", h_maxima(picture, 10))
show("others", *(h_maxima(image, h).sum() for image, h in [
    (picture, 2), (picture.astype(float), 2.5), (floats, 0.01), (floats, 2)]))
show("deep", h_minima(picture, 3).sum(), h_minima(floats, 0.01).sum())

sums = integral_image(picture)
show("sums", sums[-1, -1], sums[9, 20], picture[4:10, 5:21].sum())
out.append(f"{integral_image(floats)[-1, -1]:.10g}")
for row in downscale_local_mean(picture, (4, 7)):
    out.append(" ".join(f"{value:.8g}" for value in row))
out.append(f"filled {downscale_local_mean(floats, (5, 9), 1).sum():.10g}")

with open("analysis_peaks.txt", "w", encoding="utf-8") as text:
    text.write("\n".join(out) + "\n")
