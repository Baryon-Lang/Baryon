"""Writes `analysis_match.txt`: what `analysis_match.byn` prints, made by scikit-image 0.26.0 with
the same calls on the same pictures. Run it from this directory with scikit-image installed.
"""

import warnings

import numpy as np
from skimage import exposure as E
from skimage import filters as F
from skimage import morphology as P
from skimage import registration as G
from skimage import transform as W

from record_analysis import coins, line

warnings.filterwarnings("ignore")
R = {}  # each result by its name

c = coins(96, 128)
m = coins(61, 83)
f = F.gaussian(m, 1.0)
rgb = np.stack([m, c[:61, :83], c[20:81, 30:113]], axis=-1)
R["adapt"] = E.equalize_adapthist(c)
R["adapt_f"] = E.equalize_adapthist(f, clip_limit=0.03)
R["adapt_k"] = E.equalize_adapthist(c, (17, 40), 0.02, 100)
R["adapt_free"] = E.equalize_adapthist(f, 8, 0)
R["adapt_large"] = E.equalize_adapthist(m, (200, 7))
R["adapt_even"] = E.equalize_adapthist(f * 0 + 0.3)
R["match"] = E.match_histograms(c, m)
R["match_f"] = E.match_histograms(f, c * (1 / 255))
R["match_rgb"] = E.match_histograms(rgb, rgb[:, :, ::-1], channel_axis=-1)
smooth = F.gaussian(c, 1)
R["peaks"] = P.reconstruction(smooth - 0.1, smooth)
edge = m.copy()
edge[1:-1, 1:-1] = m.max()
R["filled"] = P.reconstruction(edge, m, "erosion")
R["seeded"] = P.reconstruction((m - 40.0).clip(0), m) + m.max()
moved = W.warp(f, W.SimilarityTransform(translation=(-3, 5)), mode="wrap")
slight = W.warp(f, W.SimilarityTransform(translation=(2.4, -1.3)), mode="wrap", order=3)
shifts = G.phase_cross_correlation
R["shifts"] = [
    [*shift, np.round(error, 3), np.round(phase, 3)]
    for shift, error, phase in [
        shifts(f, moved),
        shifts(f, slight, upsample_factor=100),
        shifts(f, slight, upsample_factor=20, normalization=None),
        shifts(m, m),
        shifts(slight, f, upsample_factor=7),
    ]
]
points = np.array([[10, 20], [80, 15], [95, 70], [12, 88], [50, 41], [33, 77.0]])
goals = np.array([[22, 9], [90, 26], [83, 90], [4, 79], [55, 48], [27, 73.0]])
for kind in ("euclidean", "similarity", "affine", "projective"):
    R[kind] = W.estimate_transform(kind, points, goals).params
R["three"] = W.estimate_transform("affine", points[:3], goals[:3]).params
R["four"] = W.estimate_transform("projective", points[:4], goals[:4]).params
R["two"] = W.estimate_transform("similarity", points[:2], goals[:2]).params
with open("analysis_match.txt", "w", encoding="utf-8") as file:
    for name, values in R.items():
        values = np.asarray(values, float)
        if values.ndim == 3:
            for k in range(3):
                file.write(line(f"{name}{k}", values[..., k]))
        else:
            file.write(line(name, values))
