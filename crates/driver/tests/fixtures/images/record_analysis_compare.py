"""Writes `analysis_compare.txt`: what `analysis_compare.byn` prints, made by scikit-image 0.26.0
with the same calls on the same pictures. Run it from this directory with scikit-image installed.
"""

import numpy as np
from skimage.measure import (
    blur_effect, intersection_coeff, manders_coloc_coeff, manders_overlap_coeff,
    pearson_corr_coeff, shannon_entropy,
)
from skimage.metrics import (
    adapted_rand_error, hausdorff_distance, normalized_mutual_information,
    variation_of_information,
)

out = []


def show(name, *values):
    """A name and numbers to ten digits."""
    out.append(" ".join([name, *(f"{value:.10g}" for value in values)]))


i, j = np.mgrid[:24, :36]
red = 10 + np.maximum(0, 120 - (i - 11) ** 2 - (j - 14) ** 2) + (i * 7 + j * 13 + i * j) % 9
green = 5 + np.maximum(0, 100 - (i - 13) ** 2 - (j - 18) ** 2) + (i * 5 + j * 3) % 7
red, green = red.astype(np.uint8), green.astype(np.uint8)
true = (3 * (i // 8) + j // 12) * ((i + j) % 11 != 0)
test = (4 * (i // 7) + j // 11) * 5
colors = np.dstack([red, green, (3 * i + j).astype(np.uint8)])
left = j < 18
light, other = red / 255, green / 255
high, most = red > 60, green > 60

show("pearson", *pearson_corr_coeff(red, green))
show("  left", *pearson_corr_coeff(light, other, left))
show("manders", manders_coloc_coeff(red, most), manders_coloc_coeff(light, most, left))
# Squares of bytes overflow in scikit-image, so it is given floats.
show("overlap", manders_overlap_coeff(red * 1.0, green * 1.0),
     manders_overlap_coeff(light, other, left))
show("share", intersection_coeff(high, most), intersection_coeff(high, most, left))
show("apart", hausdorff_distance(high, most), hausdorff_distance(high, most, "modified"))
show("rand", *adapted_rand_error(true, test))
show("  weighed", *adapted_rand_error(true, test, ignore_labels=[1, 4], alpha=0.2))
show("variation", *variation_of_information(true, test))
show("  ignoring", *variation_of_information(true, test, ignore_labels=[0]))
show("mutual", normalized_mutual_information(red, green),
     normalized_mutual_information(light, other[:20, :30], bins=16))
show("entropy", shannon_entropy(red), shannon_entropy(light, np.e))
show("blur", blur_effect(red), blur_effect(other, 5), blur_effect(colors, channel_axis=2))

with open("analysis_compare.txt", "w", encoding="utf-8") as text:
    text.write("\n".join(out) + "\n")
