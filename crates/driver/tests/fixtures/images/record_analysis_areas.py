"""Writes `analysis_areas.txt`: what `analysis_areas.byn` prints, made by scikit-image 0.26.0 with
the same calls on the same picture. Run it from this directory with scikit-image installed.
"""

import numpy as np
from skimage.segmentation import (
    chan_vese, felzenszwalb, flood, flood_fill, join_segmentations, relabel_sequential,
)

out = []


def rows(name, mask):
    """A mask as rows of dots and hashes."""
    out.append(name)
    out.extend("".join("#" if pixel else "." for pixel in row) for row in mask)



i, j = np.mgrid[:24, :36]
labels = np.zeros((24, 36), dtype=np.int64)
labels[3:14, 4:15] = 40
labels[9:20, 11:22] = 7
labels[(10 <= i + j // 2) & (i + j // 2 < 14) & (j >= 24)] = 19
picture = (20 + j + 4 * labels + (i * 7 + j * 13 + i * j) % 5).astype(np.uint8)
green = (200 - 3 * labels + (i * 5 + j * 3) % 7).astype(np.uint8)
blue = (30 + 2 * i + (i * i + j * 11) % 6).astype(np.uint8)
colors = np.dstack([picture, green, blue])
floats = picture / 255

rows("flood", flood(labels, (0, 0), connectivity=1))
mask = labels > 0
out.append(f"corners {flood(labels, (-1, -1)).sum()} {flood(mask, (5, 5), connectivity=1).sum()}")
out.append(f"within {flood(picture, (0, 0), tolerance=6).sum()} {flood(picture, (4, 5)).sum()}")
out.append(f"floats {flood(floats, (12, 12), tolerance=-0.05, connectivity=1).sum()}")
out.append(f"fill {flood_fill(picture, (4, 5), 9, tolerance=9).astype(int).sum()}")
out.append(f"fill {flood_fill(labels, (-4, 12), 3)[12, 8:14]}")
out.append(f"fill {flood_fill(floats, (0, 0), 1.0, tolerance=0.1).sum():.6f}")

fresh, forward, backward = relabel_sequential(labels, 5)
out.append(f"relabelled {fresh[12, 2:26]}")
for old in (0, 7, 19, 40):
    out.append(f"{old} {forward[old]} {backward[forward[old]]}")
# Labels up to the largest there is.
far = labels.copy()
far[:, 3] = 9223372036854775807 - np.arange(24) % 2
near, forward, backward = relabel_sequential(far)
out.append(f"far {near[10:14, 2:14]} {len(np.unique(far))}")
largest = 9223372036854775807
out.append(f"{forward[largest]} {backward[forward[largest - 1]]} {backward[1]}")
halves = np.where(i < 12, 6, 2)
out.append(f"joined {join_segmentations(labels, halves)[10:14, 12]}")
out.append(str(join_segmentations(labels, halves)[12]))

# Steps of the same size may be taken in any order, so make no two alike.
uneven = floats + (i * i * 17 + j * j * 29 + i * j * 7) % 97 * 1e-4
for scale, sigma, least in ((1, 0.8, 20), (50, 0.5, 10), (400, 1.5, 1)):
    parts = felzenszwalb(colors, scale, sigma, least)
    out.append(f"patches {parts.max() + 1} {parts[12]}")
    parts = felzenszwalb(uneven, scale, sigma, least, channel_axis=None)
    out.append(f"  grey {parts.max() + 1} {parts[:, 12]}")

rows("outline", chan_vese(picture, mu=0.1))
for start in ("checkerboard", "disk", "small disk"):
    mask = chan_vese(floats, 0.3, 1, 2, 1e-4, 60, 0.4, start)
    out.append(f"{start} {mask.sum()} {mask[12, 12]} {mask[0, 0]}")
out.append(f"own {chan_vese(floats, max_num_iter=5, init_level_set=floats - 0.4).sum()}")

with open("analysis_areas.txt", "w", encoding="utf-8") as text:
    text.write("\n".join(out) + "\n")
