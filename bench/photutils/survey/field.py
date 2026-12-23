"""Writes the field of the survey benchmark (roadmap 4.7.37), drawn by Photutils and NumPy from a
fixed seed: `field.npy`, the image in counts, and `mask.npy`, 1 where a pixel is bad.

One star for every 1,500 pixels, their fluxes a power law up to 400,000 counts and 3 pixels wide;
one exponential galaxy for every 4,000 pixels, of any shape and angle; a sky of about 200 to 265
counts, sloped and gently waved; photon noise and a read noise of 5; and bad pixels, 1 in 5,000
and one whole column, that read 0 or 65,535.
"""

import numpy as np

STAR_BOX = 25  # pixels on a side within which a star is drawn


def write_field(directory, side):
    """Writes the field, `side` pixels square, into `directory`."""
    from astropy.modeling.models import Sersic2D
    from astropy.table import QTable
    from photutils.datasets import make_model_image
    from photutils.psf import CircularGaussianPRF

    random = np.random.default_rng(4)
    stars = side * side // 1500
    galaxies = side * side // 4000
    flux = np.minimum(300 * random.pareto(0.9, stars) + 300, 4e5)
    table = QTable({
        "x_0": random.uniform(0, side - 1, stars),
        "y_0": random.uniform(0, side - 1, stars),
        "flux": flux,
    })
    image = make_model_image(
        (side, side), CircularGaussianPRF(fwhm=3.0), table, model_shape=(STAR_BOX, STAR_BOX))
    y, x = np.mgrid[:side, :side]
    for _ in range(galaxies):
        column, row = random.uniform(0, side - 1, 2)
        radius = random.uniform(2, 7)
        half = int(8 * radius)
        near = (slice(max(int(row) - half, 0), int(row) + half + 1),
                slice(max(int(column) - half, 0), int(column) + half + 1))
        galaxy = Sersic2D(random.uniform(5, 60), radius, 1.0, column, row,
                          random.uniform(0, 0.7), random.uniform(0, np.pi))
        image[near] += galaxy(x[near], y[near])
    sky = 200 + 40 * x / side + 25 * np.sin(3 * y / side)
    image = random.poisson(image + sky) + random.normal(0, 5, (side, side))
    mask = random.random((side, side)) < 2e-4
    mask[:, side // 3] = True
    image[mask] = random.choice([0.0, 65535.0], mask.sum())
    np.save(directory / "field.npy", image)
    np.save(directory / "mask.npy", mask.astype(np.uint8))
