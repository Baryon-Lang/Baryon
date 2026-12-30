"""Prints Photutils' estimates of the background of an image of 300 by 1,000 pixels, whose digits
`estimates.byn` prints too. Run with Photutils 3.2.0 and NumPy."""

import numpy as np
from photutils.background import (
    BiweightLocationBackground, BiweightScaleBackgroundRMS, MADStdBackgroundRMS, MeanBackground,
    MedianBackground, MMMBackground, ModeEstimatorBackground, SExtractorBackground,
    StdBackgroundRMS,
)

rows, columns = np.mgrid[0:300, 0:1000].astype(float)
place = rows * 1000.0 + columns
image = 50.0 + (place * 7919.0 % 10007.0) / 999.0 + (place * 104729.0 % 1299709.0) / 1e6
image[place % 211.0 == 0.0] += 400.0
for gaps in (False, True):
    if gaps:
        image[place % 1009.0 == 5.0] = np.nan
    for estimator in (
        MeanBackground, MedianBackground, ModeEstimatorBackground, MMMBackground,
        SExtractorBackground, BiweightLocationBackground, StdBackgroundRMS, MADStdBackgroundRMS,
        BiweightScaleBackgroundRMS,
    ):
        print(repr(float(estimator()(image))))
    if not gaps:
        print(repr(float(StdBackgroundRMS(sigma_clip=None)(image))))
