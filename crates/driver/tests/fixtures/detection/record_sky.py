"""Records what Photutils 3.1.1's `find_peaks` with a `wcs` prints, for `sky.byn`, which makes the
same image and world coordinate systems and prints the same lines.

Run it from this directory with the variables `../rounded/README.md` gives set:

    python record_sky.py > sky.txt

Each call is a line that names it, then a line a peak: the pixel, its value as `repr` writes it, its
position to 11 decimals of a degree, and the centroid and its position where there is one, to 9
decimals, since a fit's last digits depend on the processor.
"""

import math
import warnings

import numpy as np
import photutils
from astropy.wcs import WCS
from photutils.centroids import centroid_2dg, centroid_com
from photutils.detection import find_peaks

# Each star's x, y and height.
STARS = ((9.3, 8.8, 90.0), (30.6, 12.45, 50.0), (22.0, 27.2, 70.0), (41.4, 30.9, 40.0))
ROWS, COLUMNS = 40, 52


def image():
    """Round stars of 2 pixels' sigma on nothing, and one bright pixel in the corner."""
    data = np.zeros((ROWS, COLUMNS))
    for y in range(ROWS):
        for x in range(COLUMNS):
            for (left, up, height) in STARS:
                data[y, x] += height * math.exp(-((x - left) ** 2 + (y - up) ** 2) / 8.0)
    data[1, 1] += 25.0
    return data


def system(axes, frame, centre, step):
    """A world coordinate system of `axes`, with `centre` at the middle and `step` degrees a
    pixel; `frame` is its `RADESYS` and equinox."""
    wcs = WCS(naxis=2)
    wcs.wcs.ctype = axes
    wcs.wcs.crpix = [25.5, 20.5]
    wcs.wcs.crval = centre
    wcs.wcs.cdelt = [-step, step]
    if frame is not None:
        wcs.wcs.radesys, wcs.wcs.equinox = frame
    return wcs


def show(name, peaks):
    """Prints the table of one call."""
    print(name)
    if peaks is None:
        print("none")
        return
    print(" ".join(peaks.colnames))
    for row in peaks:
        fields = [row["x_peak"], row["y_peak"], float(row["peak_value"])]
        fields += place(row["skycoord_peak"], "{:.11f}".format)
        if "x_centroid" in peaks.colnames:
            fields += [f"{row['x_centroid']:.9f}", f"{row['y_centroid']:.9f}"]
            fields += place(row["skycoord_centroid"], "{:.9f}".format)
        print(*fields)


def place(position, written):
    """The name of a position's frame and its two angles, degrees, as `written` writes them."""
    angles = position.data
    return [position.frame.name, written(float(angles.lon.deg)),
            written(float(angles.lat.deg))]


def failing(data, mask=None):
    """A centroid that is NaN about the bright pixel in the corner."""
    if data.max() < 27.0:
        return np.array([np.nan, np.nan])
    return centroid_com(data, mask=mask)


def main():
    """Records the calls."""
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    data = image()
    levels = np.full(data.shape, 20.0)
    levels[:, 35:] = 60.0
    error = np.full(data.shape, 0.5)
    mask = np.zeros(data.shape, dtype=bool)
    mask[27, 22] = True
    icrs = system(["RA---TAN", "DEC--TAN"], None, [10.68, 41.27], 0.001)
    galactic = system(["GLON-SIN", "GLAT-SIN"], None, [359.999, -0.5], 0.01)
    swapped = system(["DEC--TAN", "RA---TAN"], ("FK5", 1987.5), [-30.0, 200.0], 0.02)
    whole = system(["RA---AIT", "DEC--AIT"], ("ICRS", 2000.0), [0.0, 0.0], 9.0)
    show("icrs", find_peaks(data, 20.0, box_size=5, wcs=icrs))
    show("oblong", find_peaks(data, 20.0, box_size=(5, 9), wcs=galactic))
    show("levels", find_peaks(data, levels, box_size=5, wcs=swapped))
    show("levels, oblong", find_peaks(data, levels, box_size=(5, 9), mask=mask, wcs=whole))
    show("nothing", find_peaks(data, 200.0, box_size=5, wcs=icrs))
    show("centroid", find_peaks(data, 20.0, box_size=9, wcs=galactic, centroid_func=failing))
    show("errors", find_peaks(data, 20.0, box_size=9, mask=mask, n_peaks=2, wcs=swapped,
                              centroid_func=centroid_2dg, error=error))
    show("levels, centroid", find_peaks(data, levels, box_size=9, min_separation=6.0, wcs=icrs,
                                        centroid_func=centroid_com))
    show("levels, errors", find_peaks(data, levels, box_size=9, border_width=3, wcs=whole,
                                      centroid_func=centroid_2dg, error=error))
    without = WCS(naxis=2)
    try:
        find_peaks(data, 20.0, box_size=5, wcs=without)
    except ValueError:
        # AstroPy gives two columns of plain numbers for axes that are not on the sky, which the
        # table refuses in words of its own.
        print(
            "the system has no longitude and latitude: set CTYPEi, such as 'RA---TAN' and "
            "'DEC--TAN'"
        )


main()
