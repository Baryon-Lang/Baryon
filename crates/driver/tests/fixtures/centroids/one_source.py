"""Prints with Photutils what `one_source.byn` prints: `python3 one_source.py > one_source.txt`."""

import numpy as np
from photutils.centroids import CentroidQuadratic, centroid_2dg, centroid_sources


def show(found):
    """Prints how many centroids there are, and the first."""
    x, y = found
    print(f"{len(x)} {x[0]:.9f} {y[0]:.9f}")


rows, columns = np.mgrid[:40, :40]
image = 10.0 * np.exp(-((columns - 20.3) ** 2 + (rows - 17.8) ** 2) / 8.0)
show(centroid_sources(image, 20.0, 18.0))
show(centroid_sources(image, 20, 18, box_size=7, mask=image > 9.5))
show(centroid_sources(image, 21.0, 17.0, error=np.full(image.shape, 0.5),
                      centroid_func=centroid_2dg))
show(centroid_sources(image, 21.0, 17.0, centroid_func=CentroidQuadratic(fit_boxsize=3)))
for place in [np.nan, 50.0]:
    try:
        centroid_sources(image, place, 18.0)
    except ValueError as error:
        print(error)
