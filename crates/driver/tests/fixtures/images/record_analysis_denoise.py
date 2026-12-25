"""Writes `analysis_denoise.txt`: what `analysis_denoise.byn` prints, made by scikit-image 0.26.0
and PyWavelets with the same calls on the same pictures. Run it from this directory with both
installed.
"""

import warnings

import numpy as np
from skimage.restoration import denoise_nl_means as patches
from skimage.restoration import denoise_wavelet as wavelet
from skimage.restoration import estimate_sigma

from record_analysis import coins, line

warnings.filterwarnings("ignore")
R = {}  # each result by its name

g = coins(96, 128)
rgb = np.stack([g[:61, :83], g[20:81, 30:113], g[35:, 45:]], axis=-1)
f = rgb * (1 / 255)
s = f[..., 1]
each = estimate_sigma(rgb, channel_axis=-1)
sigmas = f"sigma {estimate_sigma(g):.8e} {estimate_sigma(s):.8e}\n"
sigmas += "sigmas " + " ".join(f"{sigma:.8e}" for sigma in each) + "\n"

R["wavelet"] = wavelet(g)
R["wavelet_db2"] = wavelet(s, wavelet="db2")
R["wavelet_hard"] = wavelet(s, 0.04, mode="hard", wavelet_levels=4)
R["wavelet_visu"] = wavelet(g, 9.0, "db2", method="VisuShrink")
R["wavelet_raw"] = wavelet(g, 0.05, rescale_sigma=False)
R["wavelet_line"] = wavelet(s[:1], 0.05, "db2")
R["wavelet_rgb"] = wavelet(rgb, channel_axis=-1)
R["wavelet_ycc"] = wavelet(rgb, 9.0, convert2ycbcr=True, channel_axis=-1)
R["wavelet_yccf"] = wavelet(f, wavelet="db2", convert2ycbcr=True, channel_axis=-1)

R["patches"] = patches(g)
R["patches_sigma"] = patches(s, 5, 6, 0.08, sigma=0.04)
R["patches_even"] = patches(s, 4, 3, 0.2)
R["patches_slow"] = patches(s, 5, 4, 0.1, fast_mode=False)
R["patches_slow_sigma"] = patches(s, 3, 5, 0.05, False, 0.04)
R["patches_rgb"] = patches(rgb, 5, 6, channel_axis=-1)
R["patches_rgb_slow"] = patches(f, 3, 3, fast_mode=False, channel_axis=-1)
with open("analysis_denoise.txt", "w", encoding="utf-8") as file:
    file.write(sigmas)
    for name, values in R.items():
        values = np.asarray(values, float)
        if values.ndim == 3:
            for k in range(3):
                file.write(line(f"{name}{k}", values[..., k]))
        else:
            file.write(line(name, values))
