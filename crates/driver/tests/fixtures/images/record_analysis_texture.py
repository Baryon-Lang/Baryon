"""Writes `analysis_texture.txt`: what `analysis_texture.byn` prints, made by scikit-image 0.26.0
with the same calls on the same pictures. Run it from this directory with scikit-image installed.
"""

import numpy as np
from skimage.feature import graycomatrix, graycoprops, hog, local_binary_pattern

out = []


def show(name, values):
    """A name and numbers to six places."""
    out.append(" ".join([name, *(f"{value:.6f}" for value in np.ravel(values))]))


small = np.array([[0, 0, 1, 1], [0, 0, 1, 1], [0, 2, 2, 2], [2, 2, 3, 3]])
turns = [0, np.pi / 4, np.pi / 2, 3 * np.pi / 4]
counts = graycomatrix(small, [1], turns, levels=4)
out += [counts[:, :, 0, k] for k in range(4)]

i, j = np.mgrid[:24, :30]
picture = ((i * i + 3 * j * i + 5 * j) % 23 * 11).astype(np.uint8)
layers = [(i * i + (k + 2) * j * i + 5 * j) % 23 * 11 for k in range(3)]
colours = np.stack(layers, axis=-1).astype(np.uint8)
pairs = graycomatrix(picture, [1.0, 2.5], [0.0, 0.7, -2.0], symmetric=True, normed=True)
out.append(f"{pairs.shape} {pairs[0, 55, 1, 2]:.6f} {pairs.sum():.6f}")
for prop in (
    "contrast", "dissimilarity", "homogeneity", "ASM", "energy", "entropy", "mean", "variance",
    "std", "correlation",
):
    show(prop, graycoprops(pairs, prop))
even = graycomatrix(small * 0, [1, 9], [0.0], levels=2)
out.append(f"{graycoprops(even, 'correlation').sum()} {graycoprops(even).sum()}")

out.append(local_binary_pattern(picture[:5, :9], 8, 1))
for method in ("default", "ror", "uniform", "nri_uniform"):
    codes = local_binary_pattern(picture, 16, 2.5, method)
    out.append(f"{method} {codes.sum()} {codes[10, :8]}")
show("var", local_binary_pattern(picture / 255, 8, 1.5, "var")[7, 3:9])

whole = hog(picture)
out.append(len(whole))
show("hog", whole[60:68])
for norm in ("L1", "L1-sqrt", "L2", "L2-Hys"):
    show(norm, hog(colours, 6, (5, 7), (2, 1), norm, transform_sqrt=True, channel_axis=-1)[30:36])
numbers, drawn = hog(picture, 8, (8, 10), (1, 1), visualize=True)
show("drawn", drawn[12, 10:20] / 1000)
out.append(f"sums {numbers.sum():.5f} {drawn.sum():.2f}")

with open("analysis_texture.txt", "w", encoding="utf-8") as text:
    text.write("\n".join(map(str, out)) + "\n")
