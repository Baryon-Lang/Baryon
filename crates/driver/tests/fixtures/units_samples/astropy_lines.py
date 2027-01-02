"""The lines of `main.byn` in Python, with AstroPy 8.0.3 and NumPy: writes `expected.txt`."""

import numpy as np
from astropy import units as u

flux = np.array([3.5, 1.25, 8.0, 2.0, 7.5, 4.0]) * u.Jy
print(np.median(flux), np.median(a=flux).to(u.mJy))
print(np.percentile(flux, 25.0), np.quantile(flux, 0.1))
print(np.percentile(flux, [16.0, 84.0]))
print(np.average(flux, weights=np.array([1.0, 2.0, 1.0, 1.0, 2.0, 1.0])))
image = flux.reshape(2, 3)
print(np.median(image), np.median(image, axis=0), np.median(image, axis=1))
holes = np.array([3.5, np.nan, 8.0, 2.0, np.nan, 4.0]) * u.km / u.s
print(np.nanmedian(holes), np.nanmean(holes), np.nanmin(holes), np.nanmax(holes))
print(np.nansum(holes), np.nanstd(holes), np.nanpercentile(holes, 50.0))
print(np.median(flux.value), np.median(flux) + 1.0 * u.mJy)
