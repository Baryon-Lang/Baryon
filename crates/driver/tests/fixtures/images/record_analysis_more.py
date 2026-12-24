"""Writes `analysis_more.txt`: what `analysis_more.byn` prints, made by scikit-image 0.26.0 with the
same calls on the same pictures. Run it from this directory with scikit-image installed.
"""

import warnings

import numpy as np
from skimage import color as C
from skimage import feature as T
from skimage import filters as F
from skimage import metrics as M
from skimage import morphology as P
from skimage import restoration as N
from skimage import transform as W
from skimage import util as U

from record_analysis import coins, line

warnings.filterwarnings("ignore")
R = {}  # each result by its name

c = coins(96, 128)
m = coins(61, 83)
f = F.gaussian(m, 1.0)
rgb = np.stack([m, c[:61, :83], c[20:81, 30:113]], axis=-1)
dim = (m * 0.8).astype(np.uint8)
veiled = F.gaussian(m, 1.5)
soft = C.gray2rgb(F.gaussian(c, 2.0)[: m.shape[0], : m.shape[1]])
minimum = c
psnr, ssim = M.peak_signal_noise_ratio, M.structural_similarity
R["mse"] = [M.mean_squared_error(m, dim), M.mean_squared_error(f, veiled)]
R["nrmse"] = [
    M.normalized_root_mse(m, dim),
    M.normalized_root_mse(f, veiled, normalization="min-max"),
    M.normalized_root_mse(f, veiled, normalization="mean"),
]
R["psnr"] = [psnr(m, dim), psnr(f, veiled), psnr(f, veiled, data_range=0.5)]
R["ssim"] = [
    ssim(m, dim),
    ssim(f, veiled, data_range=1),
    ssim(f, veiled, win_size=11, data_range=0.8),
    ssim(m, dim, gaussian_weights=True),
    ssim(soft, C.gray2rgb(veiled), data_range=1, channel_axis=-1),
]
R["otsu3"] = F.threshold_multiotsu(c)
R["otsu4"] = F.threshold_multiotsu(c, 4)
R["otsu3f"] = F.threshold_multiotsu(f)
R["otsu5f"] = F.threshold_multiotsu(f, 5, 48)
R["otsu2"] = F.threshold_multiotsu(m, 2)
R["minimum"] = [
    F.threshold_minimum(minimum),
    F.threshold_minimum(F.gaussian(minimum, 1.0), 64),
]
R["skeleton"] = P.skeletonize(c > 107)
R["skeleton_holes"] = P.skeletonize(c < 145)
R["skeleton_f"] = P.skeletonize(f > 0.4)
down, mixed, along = T.structure_tensor(c, 1.5)
R["tensor"] = down + 2 * mixed + 3 * along
R["harris"] = T.corner_harris(c)
R["noble"] = T.corner_harris(f, "eps", sigma=2)
R["corners"] = T.corner_peaks(T.corner_harris(c), 5, threshold_rel=0.02)
R["corners1"] = T.corner_peaks(T.corner_harris(f), num_peaks=30)
R["hsv"] = C.rgb2hsv(rgb)
R["back"] = C.hsv2rgb(C.rgb2hsv(rgb))
R["wide"] = C.hsv2rgb(C.rgb2hsv(rgb) * [5, 1, 1] - [2, 0, 0])
R["inverse"] = U.invert(c)
R["inverse_f"] = U.invert(f) + U.invert(f, signed_float=True)
R["dog"] = F.difference_of_gaussians(c, 1)
R["dog2"] = F.difference_of_gaussians(f, 1, 5)
R["tv"] = N.denoise_tv_chambolle(c, 0.1)
R["tv2"] = N.denoise_tv_chambolle(f, 0.3, eps=1e-5)
R["tvc"] = N.denoise_tv_chambolle(rgb, 0.2, channel_axis=-1)
R["hull"] = P.convex_hull_image(c > 170)
R["hull_f"] = P.convex_hull_image(f > 0.55)
R["turned"] = W.rotate(c, 15)
R["turned_whole"] = W.rotate(c, -37.5, True, order=3)
R["turned_about"] = W.rotate(f, 100, center=(20, 11.5), mode="symmetric", cval=0.4)
R["turned_near"] = W.rotate(f, 33, order=0, mode="edge")
R["turned_light"] = W.rotate(f, 30, True, cval=1)
R["turned_rgb"] = W.rotate(rgb, 45, mode="reflect")
shear = W.AffineTransform(scale=(1.3, 0.9), rotation=0.2, shear=0.3, translation=(12, -7))
R["sheared"] = W.warp(c, shear.inverse)
R["sheared_wrap"] = W.warp(c, shear, output_shape=(50, 170), order=3, mode="wrap")
R["sheared_far"] = W.warp(f, shear + shear + shear, order=3, mode="reflect")
tilt = shear.params.copy()
tilt[2, :2] = 0.002, -0.001
R["tilted"] = W.warp(c, W.ProjectiveTransform(tilt), mode="edge")
R["moved"] = shear([[1, 2], [30, -4]])
R["undone"] = W.ProjectiveTransform(tilt).inverse.params
R["smaller"] = W.resize(c, (40, 51))
R["larger"] = W.resize(c, (111, 200), 3, "edge")
R["uneven"] = W.resize(f, (20, 170), mode="symmetric")
R["sharp"] = W.resize(f, (20, 30), 0, anti_aliasing=False)
R["dark"] = W.resize(f, (33, 34), mode="constant", cval=0.1)
R["round"] = W.resize(f, (70, 30), mode="wrap")
R["smaller_rgb"] = W.resize(rgb, (30, 31))
R["half"] = W.rescale(c, 0.5)
R["double"] = W.rescale(f, 2.1, 1, "constant")
R["quarter_rgb"] = W.rescale(rgb, 0.25, anti_aliasing=False, channel_axis=-1)
same = W.SimilarityTransform(scale=1.5, rotation=np.pi / 6, translation=(3, 4))
R["same"] = W.warp(f, same.inverse)
with open("analysis_more.txt", "w") as file:
    for name, values in R.items():
        values = np.asarray(values, float)
        if values.ndim == 3:
            for k in range(3):
                file.write(line(f"{name}{k}", values[..., k]))
        else:
            file.write(line(name, values))
