"""Records what Photutils' `ImagePSF`, `GriddedPSFModel` and its two readers give, for the Baryon
test to check against.

Run with Python 3.13, NumPy 2, SciPy 1.18, AstroPy 8.0.3 and Photutils 3.1.1:
`python record.py > images.txt`. Each case is seven lines: what makes the model, its images (or
nothing for a file), its places, its parameters, the points' x and y in one line, its bounding
box, and the values and then the derivatives, one parameter after another. The FITS files are
Photutils' own test files.
"""

import warnings

import numpy as np
from astropy.nddata import NDData
from photutils import psf

SEED = 4712
POINTS = 12


def numbers(values):
    """The values as text that reads back to the same bits."""
    return " ".join(repr(float(value)) for value in np.ravel(values))


def finish(model, x, y):
    """Prints the last four lines of a case."""
    (y_low, y_high), (x_low, x_high) = model.bounding_box.bounding_box()
    print(numbers(model.parameters))
    print(numbers([x, y]))
    print(numbers([y_low, y_high, x_low, x_high]))
    derivatives = model.fit_deriv(x, y, *model.parameters)
    print(numbers(np.concatenate([model(x, y), *derivatives])))


def star(rng, rows, columns):
    """A lopsided star with noise, to four digits so that the file stays small."""
    y, x = np.mgrid[:rows, :columns]
    x_0 = columns / 2 + rng.uniform(-1, 1)
    y_0 = rows / 2 + rng.uniform(-1, 1)
    radius = ((x - x_0) / rng.uniform(1.5, 3)) ** 2 + ((y - y_0) / rng.uniform(1.5, 3)) ** 2
    return np.round(np.exp(-radius) + rng.normal(0, 0.02, (rows, columns)), 4)


def points(rng, model, half):
    """Points around the star, some of them outside its images, the first at its middle."""
    x = model.x_0.value + rng.uniform(-half, half, POINTS)
    y = model.y_0.value + rng.uniform(-half, half, POINTS)
    x[0], y[0] = model.x_0.value, model.y_0.value
    return x, y


def main():
    """Prints every case."""
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(SEED)
    for case in range(12):
        rows, columns = rng.integers(4, 12, 2)
        factors = (1, 1) if case % 3 == 0 else tuple(int(n) for n in rng.integers(1, 5, 2))
        fill = [0.0, None, -1.5, np.nan][case % 4]
        origin = None if case % 2 else (rng.uniform(0, columns), rng.uniform(0, rows))
        model = psf.ImagePSF(
            star(rng, rows, columns), flux=rng.uniform(1, 1e4), x_0=rng.uniform(0, 50),
            y_0=rng.uniform(0, 50), origin=origin, oversampling=factors, fill_value=fill,
        )
        print("image", rows, columns, *factors, fill)
        print(numbers(model.data))
        print(numbers(model.origin))
        finish(model, *points(rng, model, 6.0 / min(factors)))
    for case in range(12):
        rows, columns = rng.integers(4, 9, 2)
        factors = tuple(int(n) for n in rng.integers(1, 5, 2))
        fill = [0.0, None, 2.0][case % 3]
        across = np.sort(rng.choice(200, rng.integers(2, 4), replace=False))
        up = np.sort(rng.choice(200, rng.integers(2, 4), replace=False))
        if case == 0:
            across, up = across[:1], up[:1]
        places = rng.permutation([(x, y) for y in up for x in across])
        images = np.array([star(rng, rows, columns) for _ in places])
        meta = {"grid_xypos": places, "oversampling": factors}
        # Between the places, on one of them, and outside the grid on each side.
        x_0, y_0 = rng.uniform(-20, 220, 2)
        if case % 4 == 1:
            x_0, y_0 = places[-1]
        if case % 4 == 2:
            x_0, y_0 = rng.uniform(across[0], across[-1]), rng.uniform(up[0], up[-1])
        model = psf.GriddedPSFModel(
            NDData(images, meta=meta), flux=rng.uniform(1, 1e4), x_0=x_0, y_0=y_0,
            fill_value=fill,
        )
        print("grid", rows, columns, *factors, fill)
        print(numbers(images))
        print(numbers(places))
        finish(model, *points(rng, model, 4.0 / min(factors)))
    files = [
        ("STDPSF_NRCA1_F150W_mock.fits", None), ("STDPSF_ACSWFC_F814W_mock.fits", 1),
        ("STDPSF_ACSWFC_F814W_mock.fits", 2), ("STDPSF_WFC3UV_F814W_mock.fits", 2),
        *[("STDPSF_WFPC2_F814W_mock.fits", chip) for chip in (1, 2, 3, 4)],
        *[("STDPSF_NRCSW_F150W_mock.fits", chip) for chip in range(1, 9)],
        ("nircam_nrca1_f200w_fovp101_samp4_npsf16_mock.fits", None),
        ("nircam_nrcb4_f150w_fovp101_samp4_npsf1_mock.fits", None),
    ]
    for name, chip in files:
        if name.startswith("STDPSF"):
            model = psf.stdpsf_reader(name, detector_id=chip)
        else:
            model = psf.webbpsf_reader(name)
        places = model.grid_xypos
        model.flux = 100.0
        model.x_0 = rng.uniform(places[:, 0].min(), places[:, 0].max() + 1)
        model.y_0 = rng.uniform(places[:, 1].min(), places[:, 1].max() + 1)
        print("file", name, chip, model.meta.get("detector"), model.meta.get("filter"))
        print()
        print(numbers(places))
        finish(model, *points(rng, model, 0.8))


if __name__ == "__main__":
    main()
