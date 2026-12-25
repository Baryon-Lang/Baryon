"""Writes `analysis_superpixels.txt`: what `analysis_superpixels.byn` prints, made by scikit-image
0.26.0 with the same calls on the same pictures. Run it from this directory with scikit-image
installed.
"""

import warnings

import numpy as np
from skimage.color import lab2rgb, rgb2lab
from skimage.segmentation import slic

from record_analysis import coins, line

warnings.filterwarnings("ignore")
R = {}  # each result by its name

g = coins(96, 128)
rgb = np.stack([g[:61, :83], g[20:81, 30:113], g[35:, 45:]], axis=-1)
f = rgb * (1 / 255)
lab = rgb2lab(rgb)
R["lab"] = lab
R["lab_f"] = rgb2lab(f * 1.2 - 0.1)
R["back"] = lab2rgb(lab)
R["beyond"] = lab2rgb(lab * 1.5)

R["slic"] = slic(rgb)
R["few"] = slic(rgb, 5)
R["strict"] = slic(f, 40, 50.0, sigma=1.0, start_label=0)
R["loose"] = slic(rgb, 60, 5.0, enforce_connectivity=False)
R["plain"] = slic(rgb, 60, 0.1, convert2lab=False)
R["zero"] = slic(rgb, 60, slic_zero=True)
R["sizes"] = slic(rgb, 30, 1.0, 3, min_size_factor=0.1, max_size_factor=1.2)
R["grey"] = slic(g, 80, 0.1, channel_axis=None)
R["grey_f"] = slic(g * (1 / 255), 80, 0.02, sigma=0.8, channel_axis=None)
R["grey_zero"] = slic(g, 33, 0.1, slic_zero=True, channel_axis=None)
R["wide"] = slic(g[:4], 9, 0.1, channel_axis=None)
R["pixels"] = slic(g[:4, :5], 100, 0.1, channel_axis=None)
with open("analysis_superpixels.txt", "w", encoding="utf-8") as file:
    for name, values in R.items():
        values = np.asarray(values, float)
        if values.ndim == 3:
            for k in range(3):
                file.write(line(f"{name}{k}", values[..., k]))
        else:
            file.write(line(name, values))
