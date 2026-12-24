"""Writes `analysis.txt`: what `analysis.byn` prints, made by scikit-image 0.26.0 and SciPy with the
same calls on the same pictures. Run it from this directory with scikit-image installed.
"""

import warnings

import numpy as np
from scipy.ndimage import distance_transform_edt
from skimage import color as C
from skimage import exposure as E
from skimage import feature as T
from skimage import filters as F
from skimage import measure as M
from skimage import morphology as P
from skimage import segmentation as S
from skimage import util as U

warnings.filterwarnings("ignore")
R = {}  # each result by its name

PLACES = [
    (20, 22, 14),
    (24, 52, 12),
    (22, 90, 16),
    (58, 18, 10),
    (60, 44, 13),
    (66, 66, 12),
    (56, 100, 15),
    (94, 30, 12),
    (88, 120, 9),
    (84, 84, 3),
    (40, 70, 2),
]


def coins(rows, columns):
    """The picture `coins` of `analysis.byn` draws."""
    picture = np.zeros((rows, columns), np.uint8)
    for i in range(rows):
        for j in range(columns):
            level = 30 + i // 3 + (i * 73 + j * 151 + i * j * 7) % 23
            for row, column, radius in PLACES:
                if (i - row) ** 2 + (j - column) ** 2 <= radius**2:
                    level = 150 + column // 2 + (i * 31 + j * 17) % 29
            picture[i, j] = level
    return picture


def line(name, a):
    """The line of a result with one axis or two."""
    a = np.atleast_2d(np.asarray(a, float))
    total = float((a.ravel() * (np.arange(a.size) % 97 + 1)).sum())
    return f"{name} {a.shape[0]} {a.shape[1]} {total:.8e}\n"


c = coins(96, 128)
m = coins(61, 83)
f = F.gaussian(m, 1.0)
rgb = np.stack([m, c[:61, :83], c[20:81, 30:113]], axis=-1)
L = []
for a in (c, m, f):
    L += [
        F.threshold_otsu(a),
        F.threshold_isodata(a),
        F.threshold_li(a),
        F.threshold_yen(a),
        F.threshold_triangle(a),
        F.threshold_mean(a),
    ]
L.append(F.threshold_otsu(f, 64))
R["levels"] = np.array(L, float)
for x in ("gaussian", "mean", "median"):
    R["local_" + x] = F.threshold_local(c, 35, x, 10)
R["niblack"] = F.threshold_niblack(c, 25, 0.8)
R["sauvola"] = F.threshold_sauvola(c, 25)
R["sauvola_f"] = F.threshold_sauvola(f)
R["hyst"] = F.apply_hysteresis_threshold(F.sobel(c), 0.1, 0.35)
R["hist_f"], R["mid_f"] = E.histogram(f)
R["hist_u"], R["mid_u"] = E.histogram(c)
R["eq_u"] = E.equalize_hist(c)
R["eq_f"] = E.equalize_hist(f)
R["resc_u"] = E.rescale_intensity(c, (40, 200))
R["resc_d"] = E.rescale_intensity(c)
R["resc_f"] = E.rescale_intensity(f, (0.2, 0.7))
R["resc_o"] = E.rescale_intensity(c, out_range=(0, 1.0))
R["gamma"] = E.adjust_gamma(c, 2)
R["gamma_f"] = E.adjust_gamma(f, 0.5, 1.2)
R["log"] = E.adjust_log(c, 1)
R["loginv"] = E.adjust_log(c, 1, True)
R["sig"] = E.adjust_sigmoid(c)
R["sig_f"] = E.adjust_sigmoid(f, 0.4, 5, True)
R["ubyte"] = U.img_as_ubyte(f * 0.77)
R["gray"] = C.rgb2gray(rgb)
R["gauss_u"] = F.gaussian(c, 2)
R["gauss_f"] = F.gaussian(f, 1.5)
R["sobel"] = F.sobel(c)
R["sobel0"] = F.sobel(f, axis=0)
R["sobel1"] = F.sobel(f, axis=1)
R["scharr"] = F.scharr(c)
R["prewitt"] = F.prewitt(c)
R["roberts"] = F.roberts(c)
R["canny"] = T.canny(c)
R["canny_f"] = T.canny(f, 2)
R["canny_f0"] = T.canny(f, 1, 0, 0.05)
R["canny_c"] = T.canny(m, 3)
R["canny_t"] = T.canny(m, 2, 20, 60)
R["canny_q"] = T.canny(m, 2, 0.7, 0.9, use_quantiles=True)
R["canny_m"] = T.canny(c, 1, mask=c > 60)
d3 = P.disk(3)
odd = np.array([[1, 1, 0, 1], [0, 1, 1, 0]])
R["ero"] = P.erosion(c, d3)
R["dil"] = P.dilation(c, d3)
R["ero_e"] = P.erosion(c, odd)
R["dil_e"] = P.dilation(c, odd)
R["ope_e"] = P.opening(c, odd)
R["clo_e"] = P.closing(c, odd)
R["clo"] = P.closing(c > 120, P.footprint_rectangle((3, 3)))
R["ope"] = P.opening(f, P.diamond(2))
R["wth"] = P.white_tophat(c, d3)
R["bth"] = P.black_tophat(c)
R["wth_b"] = P.white_tophat(c > 120, d3)
mask = c > 107
lab = M.label(mask)
R["lab"] = lab
R["lab1"] = M.label(mask, connectivity=1)
R["lab_i"] = M.label((c / 60.0).astype(int))
R["clear"] = S.clear_border(mask)
R["clear_l"] = S.clear_border(lab, 3)
R["small"] = P.remove_small_objects(mask, max_size=21)
R["small_o"] = P.remove_small_objects(mask, 21)
R["small_l"] = P.remove_small_objects(lab, 50)
R["holes"] = P.remove_small_holes(mask, connectivity=2, max_size=30)
mk = np.zeros(c.shape, int)
mk[c < 30] = 1
mk[c > 150] = 2
seg = S.watershed(F.sobel(c), mk)
R["ws"] = seg
R["ws2"] = S.watershed(c, mk, 2, mask=c > 20)
clean = P.remove_small_objects(P.remove_small_holes(seg == 2, 200), 50)
dist = distance_transform_edt(clean)
R["dist"] = dist
R["peaks_l"] = T.peak_local_max(dist, min_distance=7, labels=M.label(clean))
R["peaks"] = T.peak_local_max(c, min_distance=10)
R["peaks3"] = T.peak_local_max(f, min_distance=3, threshold_rel=0.5)
R["peaks1"] = T.peak_local_max(f)
R["peaksn"] = T.peak_local_max(f, min_distance=5, exclude_border=False, num_peaks=20)
R["exp"] = S.expand_labels(M.label(clean), 5)
for x in ("thick", "inner", "outer"):
    R["bound_" + x] = S.find_boundaries(lab, mode=x)
th = M.label(clean)
rows = []
for r in M.regionprops(th, c):
    I = r.inertia_tensor
    rows.append(
        [
            r.label,
            r.area,
            r.area_bbox,
            r.extent,
            r.area_filled,
            r.area_convex,
            r.solidity,
            r.equivalent_diameter_area,
            *r.centroid,
            I[0, 0],
            I[0, 1],
            I[1, 1],
            *r.inertia_tensor_eigvals,
            r.axis_major_length,
            r.axis_minor_length,
            r.eccentricity,
            r.orientation,
            r.perimeter,
            r.intensity_mean,
            r.intensity_max,
            r.intensity_min,
            *r.centroid_weighted,
            r.bbox[0],
            len(r.coords),
        ]
    )
R["regions"] = np.array(rows, float)
R["noisy"] = np.array(
    [[r.area_convex, r.perimeter, r.orientation, r.area_filled] for r in M.regionprops(lab)], float
)
n = 0
for x, cs in (
    ("cont", M.find_contours(f, 0.5)),
    ("conh", M.find_contours(c, 100, "high", "high")),
    ("conb", M.find_contours(clean)),
):
    for a in cs:
        R[f"{x}_{n}"] = a
        n += 1
R["l2r"] = C.label2rgb(th, c)
R["l2r0"] = C.label2rgb(th)
R["l2rn"] = C.label2rgb(th, c, alpha=0.4, bg_color=None)
R["mark"] = S.mark_boundaries(c, th)

if __name__ == "__main__":
    with open("analysis.txt", "w", encoding="utf-8") as file:
        for name, a in R.items():
            if name in ("l2r", "l2r0", "l2rn", "mark"):
                for channel in range(3):
                    file.write(line(f"{name}{channel}", a[:, :, channel]))
            else:
                file.write(line(name, a))
