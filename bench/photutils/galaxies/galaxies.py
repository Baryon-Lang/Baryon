"""The galaxy field of `run.py` (roadmap 4.7.41), measured in Photutils and AstroPy step for step as
`main.byn` measures it in Baryon.

Usage: python3 galaxies.py <directory of the field> [keep]

Prints each step's name and seconds. With `keep`, each step's results are saved in the directory
as `photutils_<name>.npy`, outside the time.
"""

import pathlib
import sys
import warnings

import numpy as np
from astropy.modeling.fitting import TRFLSQFitter
from astropy.modeling.models import Sersic2D
from photutils.isophote import Ellipse, EllipseGeometry, build_ellipse_model
from photutils.profiles import CurveOfGrowth, EllipticalCurveOfGrowth, RadialProfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from side_by_side import Steps  # noqa: E402

COLUMNS = ("sma", "intens", "int_err", "eps", "ellip_err", "pa", "pa_err", "x0", "y0", "rms",
           "grad", "a3", "b3", "a4", "b4", "tflux_e", "tflux_c", "n_data", "n_iter", "stop_code")
FITTED = ("amplitude", "r_eff", "n", "x_0", "y_0", "ellip", "theta")


class Galaxy:
    """One galaxy's part of the field, and the first guess of its shape."""

    def __init__(self, data, error, mask, row):
        x, y, self.reach, self.amplitude, self.r_eff, self.n, self.eps, self.pa = row
        half = int(self.reach) + 20
        left, bottom = max(int(x) - half, 0), max(int(y) - half, 0)
        part = (slice(bottom, int(y) + half + 1), slice(left, int(x) + half + 1))
        self.data, self.error, self.mask = data[part], error[part], mask[part]
        self.x, self.y = x - left, y - bottom


def main():
    """Measures the field in the directory of the first argument."""
    warnings.simplefilter("ignore")
    folder = pathlib.Path(sys.argv[1])
    data, error = np.load(folder / "field.npy"), np.load(folder / "error.npy")
    mask = np.load(folder / "mask.npy") != 0
    galaxies = [Galaxy(data, error, mask, row) for row in np.load(folder / "galaxies.npy")]
    steps = Steps(folder, len(sys.argv) > 2)

    fitted = []
    for galaxy in galaxies:
        guess = EllipseGeometry(galaxy.x, galaxy.y, 0.75 * galaxy.r_eff,
                                min(galaxy.eps + 0.05, 0.8), galaxy.pa + 0.1)
        image = np.ma.masked_array(galaxy.data, galaxy.mask)
        fitted.append(Ellipse(image, guess).fit_image(maxsma=galaxy.reach))
    steps.done("isophotes", isophotes=np.concatenate([
        np.array([getattr(rings, name) for name in COLUMNS], dtype=float) for rings in fitted
    ], axis=1))

    drawn = [build_ellipse_model(galaxy.data.shape, rings)
             for galaxy, rings in zip(galaxies, fitted)]
    steps.done("ellipse_model", ellipse_model=np.concatenate([
        image[::7, ::7].ravel() for image in drawn
    ]))

    profiles = []
    for galaxy in galaxies:
        edges = np.arange(galaxy.reach + 1)
        profile = RadialProfile(galaxy.data, (galaxy.x, galaxy.y), edges, error=galaxy.error,
                                mask=galaxy.mask)
        profiles.append([profile.profile, profile.profile_error, profile.area])
    steps.done("radial", radial=np.concatenate(profiles, axis=1))

    curves, halves = [], []
    for galaxy in galaxies:
        center, radii = (galaxy.x, galaxy.y), np.arange(1.0, galaxy.reach + 1)
        round_ = CurveOfGrowth(galaxy.data, center, radii, error=galaxy.error, mask=galaxy.mask)
        flat = EllipticalCurveOfGrowth(galaxy.data, center, radii, 1.0 - galaxy.eps,
                                       theta=galaxy.pa, error=galaxy.error, mask=galaxy.mask)
        for curve in (round_, flat):
            curves.append([curve.profile, curve.profile_error, curve.area])
            curve.normalize()
            halves.append(curve.calc_radius_at_ee([0.2, 0.5, 0.8]))
    steps.done("growth", growth=np.concatenate(curves, axis=1), half_light=np.array(halves).T)

    parameters = []
    for galaxy in galaxies:
        rows, columns = np.indices(galaxy.data.shape).astype(float)
        good = ~galaxy.mask
        start = Sersic2D(galaxy.amplitude * 1.2, galaxy.r_eff * 0.9, galaxy.n, galaxy.x, galaxy.y,
                         galaxy.eps, galaxy.pa,
                         bounds={"r_eff": (0.5, 200.0), "n": (0.3, 8.0), "ellip": (0.0, 0.95)})
        model = TRFLSQFitter()(start, columns[good], rows[good], galaxy.data[good],
                               weights=1.0 / galaxy.error[good])
        parameters.append([getattr(model, name).value for name in FITTED])
    steps.done("sersic", sersic=np.array(parameters).T)


if __name__ == "__main__":
    main()
