"""Writes `analysis_spots.txt`: what `analysis_spots.byn` prints, made by scikit-image 0.26.0 with
the same calls on the same picture. Run it from this directory with scikit-image installed.

Of circles with equally many votes NumPy's sort gives any first; here it is told to keep their
order, which Baryon's does.
"""

import numpy as np
from skimage.draw import circle_perimeter
from skimage.feature import blob_dog, blob_doh, blob_log, canny
from skimage.transform import hough_circle, hough_circle_peaks, hough_line, hough_line_peaks

from record_analysis import coins, line

unordered = np.argsort
np.argsort = lambda values, **options: unordered(values, **{**options, "kind": "stable"})
R = {}  # each result by its name

g = coins(96, 128)
f = g * (1 / 255)
R["log"] = blob_log(g, max_sigma=12, num_sigma=8, threshold=0.05, overlap=0.9)
R["log_scale"] = blob_log(f, 2, 12, 6, None, 0.3, True, threshold_rel=0.2, exclude_border=4)
R["dog"] = blob_dog(g, max_sigma=12, threshold=0.05)
R["dog_ratio"] = blob_dog(f, 1.5, 10, 1.3, None, 1.0, threshold_rel=0.3, exclude_border=2)
R["doh"] = blob_doh(g, max_sigma=16, threshold=0.005)
R["doh_scale"] = blob_doh(f, 3, 15, 7, 0.002, 0.2, True, threshold_rel=0.4)

edges = canny(f, 2.0)
found = hough_line(edges)
R["line"] = found[0]
R["line_peaks"] = np.stack(hough_line_peaks(*found), axis=1)
R["line_few"] = np.stack(hough_line_peaks(*found, 5, 20, 6.0, 4), axis=1)
R["line_angles"] = hough_line(g, np.array([-0.3, 0.0, 0.8]))[0]

radii = np.array([9, 12, 14, 16])
space = hough_circle(edges, radii)
for k in range(4):
    R[f"circle{k}"] = space[k]
R["circle_peaks"] = np.stack(hough_circle_peaks(space, radii, total_num_peaks=9), axis=1)
apart = hough_circle_peaks(space, radii, 10, 8, 0.3, 6, normalize=True)
R["circle_apart"] = np.stack(apart, axis=1)
R["circle_whole"] = hough_circle(edges, 7, False, True)[0]
R["ring"] = np.stack(circle_perimeter(5, 9, 11, shape=(14, 40)), axis=1)

with open("analysis_spots.txt", "w", encoding="utf-8") as file:
    for name, values in R.items():
        file.write(line(name, np.asarray(values, float)))
