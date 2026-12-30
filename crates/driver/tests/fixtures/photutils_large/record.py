"""Records what AstroPy 8.0.3 and Photutils 3.2.0 give for the cases of `large.byn`, which reads
the same numbers from whole-number formulas:

    python3 record.py > large.txt
"""

import warnings

import numpy as np
from astropy.stats import sigma_clipped_stats
from photutils.morphology import gini
from photutils.segmentation import detect_threshold
from photutils.utils import ShepardIDWInterpolator, calc_total_error


def show(*values):
    """Prints numbers with every digit."""
    print(*[repr(float(value)) for value in values])


warnings.simplefilter("ignore")
i, j = np.mgrid[:620, :500]
image = ((i * 7919 + j * 104729) % 10007) / 100.0 + ((i * 31 + j * 17) % 997 == 0) * 5000.0
mask = (i + 2 * j) % 5 == 0
show(*sigma_clipped_stats(image, sigma=3.0))
show(*sigma_clipped_stats(image, sigma=1.5, maxiters=4, std_ddof=1))
show(*sigma_clipped_stats(image, sigma=2.0, cenfunc="mean", stdfunc="mad_std"))
image[(i + j) % 701 == 0] = np.nan
show(*sigma_clipped_stats(image, sigma=1.6, maxiters=None))
show(gini(image), gini(image, mask=mask))
show(detect_threshold(image, 2.0)[0, 1], detect_threshold(image, 2.0, mask=mask)[0, 1])
level = np.full(image.shape, 0.5)
total = calc_total_error(image - 50.0, level, 2.5)
show(np.nanmax(total), total[1, 1], total[300, 411])
total = calc_total_error(image, level, ((i + j) % 3).astype(float))
show(np.nanmax(total), total[1, 1], total[300, 411])

k = np.arange(900)
grid = np.transpose((k % 30, k // 30)).astype(float)
scattered = np.transpose((k * 7919 % 10007 / 300.0, k * 104729 % 10009 / 300.0))
values = k * 7919 % 1013 / 10.0
k = np.arange(400)
wanted = np.transpose((k * 37 % 61 / 2.0, k * 53 % 59 / 2.0 + 0.25 * (k % 2)))
found = ShepardIDWInterpolator(grid, values)(wanted)
print(f"{found[0]:.10f} {found[1]:.10f} {found[2]:.10f} {found.sum():.8f}")
found = ShepardIDWInterpolator(scattered, values)(wanted, n_neighbors=5, power=2.0)
show(*found[:3], found.sum())
