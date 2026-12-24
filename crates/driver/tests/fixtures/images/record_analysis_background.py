"""Writes `analysis_background.txt`: what `analysis_background.byn` prints, made by scikit-image
0.26.0 with the same calls on the same picture. Run it from this directory with scikit-image
installed.
"""

import numpy as np
from skimage.feature import match_template
from skimage.measure import label, regionprops_table
from skimage.restoration import ball_kernel, ellipsoid_kernel, rolling_ball
from skimage.transform import warp_polar

out = []


def show(name, values):
    """A name and numbers to six places."""
    out.append(" ".join([name, *(f"{value:.6f}" for value in np.ravel(values))]))


i, j = np.mgrid[:40, :50]
picture = 20 + 2 * j + (i * 7 + j * 13 + i * j) % 9
picture[5:12, 6:15] += 90
picture[20:33, 10:18] += 90
picture[15:25, 32:45] += 90
picture = picture.astype(np.uint8)
floats = picture / 255

ground = rolling_ball(picture, radius=12)
out.append(f"{ground[22, 8:20]} {ground.astype(int).sum()}")
show("ellipsoid", rolling_ball(floats, kernel=ellipsoid_kernel((24, 30), 0.4))[22, 8:16])
out.append(f"kernels {ball_kernel(2.5, 2)[2, 3]:.6f} {ellipsoid_kernel((5, 8), 2)[1, 3]:.6f}")

corner = picture[3:9, 4:11]
fits = match_template(picture, corner)
out.append(f"{fits.shape} {fits[3, 4]:.6f} {fits.min():.6f} {fits.sum():.6f}")
show("fits", fits[17, 5:12])
for mode in ("constant", "edge", "symmetric", "reflect", "wrap"):
    whole = match_template(floats, corner.astype(float), pad_input=True, mode=mode)
    out.append(
        f"{mode} {whole.shape} {whole[0, 0]:.6f} {whole[39, 49]:.6f} {whole.sum():.6f}"
    )

turned = warp_polar(picture, output_shape=(12, 9))
out.append(f"{turned.shape} {turned.sum():.6f}")
show("turned", turned[3])
out.append(warp_polar(picture, radius=20.5).shape)
settings = {"output_shape": (8, 7), "scaling": "log", "order": 3, "mode": "reflect"}
show("log", warp_polar(floats, (18, 30.5), radius=25, **settings)[5])

names = ["label", "bbox", "area", "centroid", "intensity_mean", "orientation", "inertia_tensor"]
for name, column in regionprops_table(label(picture > 120), picture, names).items():
    show(name, column)
out.append(len(regionprops_table(label(picture > 250))["bbox-3"]))

with open("analysis_background.txt", "w", encoding="utf-8") as text:
    text.write("\n".join(map(str, out)) + "\n")
