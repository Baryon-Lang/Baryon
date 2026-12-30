"""Prints Photutils' peaks of images of 300 by 500 pixels, which `wide.byn` prints too. Run with
Photutils 3.2.0 and NumPy."""

import warnings

import numpy as np
from photutils.detection import find_peaks

warnings.simplefilter("ignore")


def show(name, image, threshold, **settings):
    """Prints how many peaks there are, the sum of their values and one of their places."""
    peaks = find_peaks(image, threshold, **settings)
    if peaks is None:
        print(name, 0)
        return
    places = 0
    total = 0.0
    for i, (y, x, value) in enumerate(
        zip(peaks["y_peak"], peaks["x_peak"], peaks["peak_value"])
    ):
        places += (i + 1) * (int(y) * 500 + int(x)) % 1000003
        total += float(value)
    print(name, len(peaks), places, f"{total:.6f}")


rows, columns = np.mgrid[0:300, 0:500]
place = rows * 500 + columns
noise = (place * place * 7919 % 1299709) / 13000.0
gaps = noise.copy()
gaps[np.arange(300), np.arange(300) * 7 % 500] = np.nan
corner = np.ones((4, 5), dtype=bool)
corner[2, 2] = False
for name, image, middle, high in (
    ("noise", noise, 40.0, 97.0),
    ("counts", np.round(noise / 10.0), 4.0, 9.5),
    ("gaps", gaps, 40.0, 97.0),
    ("below", noise - 200.0, -160.0, -103.0),
):
    for box in (1, 2, 3, 5, 25):
        show(f"{name} {box}", image, high, box_size=box)
        show(f"{name} {box} low", image, middle, box_size=box)
    for separation in (0.5, 1.0, 1.5, 3.0, 4.0, 9.5, 60.0):
        show(f"{name} {separation}", image, high, box_size=3, min_separation=separation)
        show(f"{name} {separation} low", image, middle, box_size=3, min_separation=separation)
    show(f"{name} corner", image, high, footprint=corner)
