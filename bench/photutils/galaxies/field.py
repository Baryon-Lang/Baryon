"""Writes the field of the galaxy benchmark (roadmap 4.7.41), drawn by AstroPy and NumPy from a
fixed seed: `field.npy`, the image in electrons with its sky taken away, `error.npy`, the error of
every pixel, `mask.npy`, 1 where a pixel is left out, and `galaxies.npy`, a row for each galaxy.

Each galaxy is one or two Sersic profiles, blurred as by the atmosphere to stars 3 pixels wide, on
a sky of 100 electrons with photon noise and a read noise of 5. `GALAXIES` holds the ordinary ones
and the awkward: cut by the edge, a star on the disc, nearly round, very flat, faint, and one with
a companion close by. The star on the disc is masked, as an astronomer would; the companion is not.
"""

import numpy as np

SKY = 100.0  # electrons in a pixel
READ_NOISE = 5.0  # electrons

# Where each galaxy lies in a field of 1024 pixels, how far its ellipses go, and its parts:
# the brightness at the half-light radius, that radius, the Sersic index, ellipticity and angle.
GALAXIES = {
    "spiral": (180, 190, 80, [(60, 24, 1.0, 0.45, 0.6), (150, 5, 2.5, 0.10, 0.6)]),
    "elliptical": (480, 170, 110, [(50, 30, 3.5, 0.30, 2.2)]),
    "nearly round": (800, 180, 70, [(80, 14, 4.0, 0.03, 1.0)]),
    "very flat": (190, 500, 90, [(70, 30, 1.0, 0.85, 0.3)]),
    "cut by the edge": (1009, 480, 70, [(80, 20, 1.0, 0.40, 1.1)]),
    "star on the disc": (520, 510, 80, [(50, 25, 1.0, 0.30, 2.6), (90, 6, 2.0, 0.05, 2.6)]),
    "faint": (180, 820, 50, [(30, 16, 0.8, 0.25, 0.9)]),
    "companion": (500, 820, 80, [(60, 20, 1.5, 0.35, 1.8)]),
    "boxy bulge": (820, 800, 90, [(40, 28, 1.0, 0.60, 0.0), (120, 9, 1.5, 0.30, 0.0)]),
}
STAR = (537, 521, 40000.0)  # the star on the disc: its place and its electrons
COMPANION = (532, 838, [(70, 7, 2.0, 0.20, 0.5)])


def write_field(directory):
    """Writes the field into `directory`."""
    from astropy.convolution import Gaussian2DKernel, convolve_fft
    from astropy.modeling.models import Sersic2D

    side = 1024
    y, x = np.mgrid[:side, :side].astype(float)
    light = np.zeros((side, side))
    placed = [(name, x_0, y_0, parts) for name, (x_0, y_0, _, parts) in GALAXIES.items()]
    placed.append(("", *COMPANION))
    for _, x_0, y_0, parts in placed:
        for amplitude, r_eff, n, ellip, theta in parts:
            light += Sersic2D(amplitude, r_eff, n, x_0 + 0.3, y_0 - 0.2, ellip, theta)(x, y)
    light[STAR[1], STAR[0]] += STAR[2]
    light = convolve_fft(light, Gaussian2DKernel(3.0 / 2.3548), boundary="wrap")
    random = np.random.default_rng(7)
    data = random.poisson(light + SKY) + random.normal(0.0, READ_NOISE, light.shape) - SKY
    mask = (x - STAR[0]) ** 2 + (y - STAR[1]) ** 2 < 8.0 ** 2
    np.save(directory / "field.npy", data)
    np.save(directory / "error.npy", np.sqrt(light + SKY + READ_NOISE ** 2))
    np.save(directory / "mask.npy", mask.astype(np.uint8))
    rows = [(x_0, y_0, reach, *parts[0]) for x_0, y_0, reach, parts in GALAXIES.values()]
    np.save(directory / "galaxies.npy", np.array(rows, dtype=float))
