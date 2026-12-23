"""Print Photutils 3.1.1's quadratic centroids in boxes of other rows than columns, for the test
of `CentroidQuadratic` (roadmap 4.7.45).

Usage: python3 -I boxes.py > boxes.txt 2> boxes_warnings.txt
"""

import sys
import warnings

import numpy as np
from photutils.centroids import CentroidQuadratic

warnings.simplefilter("always")
warnings.showwarning = lambda message, category, *_: print(
    f"{category.__name__}: {message}", file=sys.stderr
)
y, x = np.mgrid[0:24, 0:31]
image = 100.0 / (1.0 + ((x - 12.3) / 4.0) ** 2 + ((y - 9.7) / 2.0) ** 2)
image += ((7 * y + 3 * x) % 11) / 4.0
for box in [(3, 5), (5, 3), (3, 9), (9, 5), (1, 7), (41, 3), (5, 61)]:
    xy = CentroidQuadratic(fit_boxsize=box)(image)
    print(f"{box}: {xy[0]:.10f} {xy[1]:.10f}")
for box in [(3, 4), (4, 3), (3, -1), (1, 5)]:
    try:
        CentroidQuadratic(fit_boxsize=box)(image)
    except ValueError as error:
        print(f"{box}: {error}")
