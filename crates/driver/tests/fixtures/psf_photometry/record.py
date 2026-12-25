"""Records what Photutils' `PSFPhotometry` gives, for the Baryon test to check against.

Run with Python 3.13, NumPy 2, SciPy 1.18, AstroPy 8.0.3 and Photutils 3.2.0:
`python record.py > photometry.txt`. Each case is ten lines: its name, model and options; the
model's parameters; the parameters that are free; the image; the mask; the errors; the starting
table, a column after another; the results, likewise; the other free parameters' values and
errors; and the model image followed by the residuals. A case ends with what differs from its
usual fitter and finder, and a case of `convert` gives the tables the results turn into. A
line that does not apply is `None`, and an image that is the last case's is `same`.

Photutils' model of a group has no derivatives, so its fitter differences it, which ends a fit
some 1e-8 away from where the exact slope does. Baryon gives a group its exact derivatives, as
Photutils gives a star that is alone; this script adds the same to Photutils' groups, so that the
two take the same steps. `python record.py --plain` records Photutils as it is.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3). Its `erf` is
Baryon's too, read from `special_error.byn` (roadmap 3.18.41): it and SciPy's are both within an
ULP of the true value, but where they differ a fit can stop a step apart.
"""

import ast
import math
import sys
import warnings
from pathlib import Path

import numpy as np
from astropy.modeling.fitting import LevMarLSQFitter, TRFLSQFitter
from astropy.table import QTable
from photutils import psf
from photutils.background import LocalBackground
from photutils.detection import DAOStarFinder
from photutils.psf import _components, functional_models

SEED = 4713
COLUMNS = (
    "id", "group_id", "group_size", "local_bkg", "x_init", "y_init", "flux_init", "x_fit", "y_fit",
    "flux_fit", "x_err", "y_err", "flux_err", "position_err_covariance_xy", "n_pixels_fit", "qfit",
    "cfit", "reduced_chi2", "flags",
)
STARTS = ("x", "y", "flux", "id", "group_id", "local_bkg", "fwhm")
OPTIONS = {
    "fit": (5, 5), "sep": None, "radius": 3.0, "bounds": (None, None), "sky": None, "finder": None,
    "maxiters": 100, "psf_shape": None, "add_sky": False, "passes": None, "mode": "new",
    "sub_shape": None, "fitter": "TRF",
}


class NoSlopes(psf.CircularGaussianPRF):
    """A model without derivatives, which the fitters difference."""

    fit_deriv = None


class LocalPeaks:
    """A star finder of one's own: the pixels above `threshold` and above their neighbours."""

    def __init__(self, threshold):
        self.threshold = threshold

    def __call__(self, data, mask=None):
        rows = []
        for i in range(1, data.shape[0] - 1):
            for j in range(1, data.shape[1] - 1):
                around = data[i - 1:i + 2, j - 1:j + 2]
                if data[i, j] > self.threshold and data[i, j] == np.max(around):
                    rows.append((float(j), float(i)))
        if not rows:
            return None
        return QTable(rows=rows, names=("x_centroid", "y_centroid"))


def numbers(values):
    """The values as text that reads back to the same bits, or `None`."""
    if values is None:
        return "None"
    return " ".join(repr(float(value)) for value in np.ravel(values))


def baryon_erf():
    """Baryon's `erf`, for arrays. Its source, polynomials alone, is Python as it stands."""
    path = Path(__file__).resolve().parents[3] / "library/special_error.byn"
    names = {"_erf_small", "_erfc_middle", "erf"}
    parsed = ast.parse(path.read_text(encoding="utf-8"))
    parsed.body = [item for item in parsed.body if getattr(item, "name", None) in names]
    scope = {"isnan": math.isnan, "nan": math.nan, "f64": float,
             "elementwise": lambda function: function}
    exec(compile(parsed, str(path), "exec"), scope)
    return np.vectorize(scope["erf"], otypes=[float])


def drawn_numbers(values):
    """The values to 12 digits, enough to compare drawn images that a fit's last digits move."""
    return " ".join(f"{float(value):.12g}" for value in np.ravel(values))


def with_derivatives(make_class):
    """Photutils' `_create_flat_model_class`, whose class also has its stars' derivatives."""

    def make(n_sources, psf_model):
        made = make_class(n_sources, psf_model)
        if psf_model.fit_deriv is None:
            return made
        count = len(psf_model.param_names)

        def fit_deriv(x, y, *values):
            slopes = []
            for first in range(0, n_sources * count, count):
                slopes.extend(psf_model.fit_deriv(x, y, *values[first:first + count]))
            return slopes

        made.fit_deriv = staticmethod(fit_deriv)
        made.col_fit_deriv = True
        return made

    return make


def scene(rng, model, shape, stars, noise, sky=0.0):
    """An image of `stars`, rows of `x`, `y` and flux, rounded to keep the record short."""
    y, x = np.mgrid[:shape[0], :shape[1]]
    image = np.full(shape, sky) + rng.normal(0.0, noise, shape)
    for x_0, y_0, flux in stars:
        star = model.copy()
        star.x_0, star.y_0, star.flux = x_0, y_0, flux
        image += star(x, y)
    return np.round(image, 3)


def record(name, model, data, start, *, last=[""], mask=None, error=None, image=False, **options):
    """Prints one case."""
    options = {**OPTIONS, **options}
    sky = options["sky"]
    finder = options["finder"]
    keywords = {}
    make = psf.PSFPhotometry
    if options["passes"] is not None:
        make = psf.IterativePSFPhotometry
        keywords = {"maxiters": options["passes"], "mode": options["mode"],
                    "sub_shape": options["sub_shape"]}
    if finder is None:
        found = None
    elif finder[0] == "own":
        found = LocalPeaks(finder[1])
    else:
        found = DAOStarFinder(threshold=finder[0], fwhm=finder[1])
    photometry = make(
        model, options["fit"], finder=found,
        fitter=LevMarLSQFitter() if options["fitter"] == "LevMar" else TRFLSQFitter(),
        grouper=None if options["sep"] is None else psf.SourceGrouper(options["sep"]),
        fitter_maxiters=options["maxiters"], aperture_radius=options["radius"],
        xy_bounds=options["bounds"],
        local_bkg_estimator=None if sky is None else LocalBackground(*sky),
        **keywords,
    )
    init = None if start is None else QTable(start)
    table = photometry(data, mask=mask, error=error, init_params=init)
    words = [name, type(model).__name__, *data.shape, *options["fit"], options["sep"]]
    words += [options["radius"], *options["bounds"], *(sky or (None, None))]
    words += [*(finder or (None, None)), options["maxiters"]]
    words += options["psf_shape"] or (None, None)
    words += [int(options["add_sky"]), options["passes"], options["mode"]]
    words += options["sub_shape"] or (None, None)
    print(*words, *(["LevMar"] if options["fitter"] == "LevMar" else []))
    print(numbers(model.parameters))
    print(*(name for name in model.param_names if not getattr(model, name).fixed))
    text = numbers(data)
    print("same" if text == last[0] else text)
    last[0] = text
    print("None" if mask is None else "".join(str(int(value)) for value in np.ravel(mask)))
    print(numbers(error))
    if start is None:
        print("None")
    else:
        given = [name for name in STARTS if name in start]
        print(*given, numbers(np.concatenate([start[name] for name in given])))
    columns = [np.asarray(table[name], float) for name in COLUMNS]
    if options["passes"] is not None:
        columns.append(np.asarray(table["iter_detected"], float))
    print(numbers(np.concatenate(columns)))
    others = [name for name in model.param_names if not getattr(model, name).fixed]
    others = [name for name in others if name not in ("x_0", "y_0", "flux")]
    columns = [table[f"{name}_{end}"] for name in others for end in ("init", "fit", "err")]
    print(numbers(np.concatenate(columns)) if columns else "None")
    if image:
        keywords = {"psf_shape": options["psf_shape"], "include_local_bkg": options["add_sky"]}
        drawn = photometry.make_model_image(data.shape, **keywords)
        left = photometry.make_residual_image(data, **keywords)
        print(drawn_numbers(np.concatenate([drawn, left])))
    else:
        print("None")


def record_fit(name, data, *, xypos=None, fwhm=None, fit_shape=None, mask=None, error=None):
    """Prints one case of `fit_2dgaussian`, with the width held and then free, and `fit_fwhm`,
    in ten lines: its name and options; the places; the image, mask and errors; each table's
    places, fluxes, flags and, when free, widths; the widths; and two of `None`."""
    keywords = {"xypos": xypos, "fwhm": fwhm, "fit_shape": fit_shape, "mask": mask, "error": error}
    print(name, "fit", *data.shape, *(fit_shape or (None, None)), fwhm)
    print(numbers(xypos))
    print(numbers(data))
    print("None" if mask is None else "".join(str(int(value)) for value in np.ravel(mask)))
    print(numbers(error))
    for fixed in (True, False):
        photometry = psf.fit_2dgaussian(data, fix_fwhm=fixed, **keywords)
        table = photometry.results
        names = ["x_init", "y_init", "flux_init", "x_fit", "y_fit", "flux_fit", "flags"]
        names += [] if fixed else ["fwhm_fit", "fwhm_err"]
        print(numbers(np.concatenate([np.asarray(table[name], float) for name in names])))
    print(numbers(psf.fit_fwhm(data, **keywords)))
    print("None")
    print("None")


def record_converted(name, model, data, start):
    """Prints one case of `results_to_init_params` and `results_to_model_params`, in ten lines:
    its name; the model's parameters; the free ones; the image; the start; and for each choice of
    `remove_invalid` and `reset_ids`, both true, the second false, the first false, the numbers,
    then the values of both tables, which must be the same; and two of `None`."""
    photometry = psf.PSFPhotometry(model, (5, 5), aperture_radius=3.0)
    photometry(data, init_params=QTable(start))
    print(name, "convert", *data.shape)
    print(numbers(model.parameters))
    print(*(name for name in model.param_names if not getattr(model, name).fixed))
    print(numbers(data))
    print(*start, numbers(np.concatenate([start[name] for name in start])))
    for removed, renumbered in ((True, True), (True, False), (False, True)):
        keywords = {"remove_invalid": removed, "reset_ids": renumbered}
        first = photometry.results_to_init_params(**keywords)
        named = photometry.results_to_model_params(**keywords)
        assert first.colnames == ["id", "x_init", "y_init", "flux_init", "fwhm_init"]
        assert named.colnames == ["id", "x_0", "y_0", "flux", "fwhm"]
        for one, other in zip(first.colnames, named.colnames):
            np.testing.assert_array_equal(first[one], named[other])
        print(numbers(np.concatenate([np.asarray(first[name], float) for name in first.colnames])))
    print("None")
    print("None")


def spread(rng, count, shape, edge, gap):
    """Places at least `gap` apart and `edge` inside the image, with fluxes."""
    stars = []
    while len(stars) < count:
        x, y = rng.uniform(edge, shape[1] - 1 - edge), rng.uniform(edge, shape[0] - 1 - edge)
        if all(np.hypot(x - a, y - b) >= gap for a, b, _ in stars):
            stars.append((x, y, rng.uniform(300.0, 3000.0)))
    return np.array(stars)


def near(rng, stars, reach=0.4):
    """A starting table some way off the true places."""
    offsets = np.round(rng.uniform(-reach, reach, (len(stars), 2)), 3)
    return {"x": np.round(stars[:, 0] + offsets[:, 0], 3),
            "y": np.round(stars[:, 1] + offsets[:, 1], 3)}


def choices(rng):
    """Prints the cases of the other fitter, a finder of one's own, a model without derivatives
    and the tables the results turn into (roadmap 4.7.30)."""
    gauss = psf.CircularGaussianPRF(fwhm=2.7)
    stars = np.array([
        [9.2, 8.1, 900.0], [11.9, 9.3, 700.0], [27.3, 25.1, 1500.0], [30.0, 26.2, 400.0],
        [32.4, 24.4, 800.0], [9.7, 30.3, 1000.0],
    ])
    data = scene(rng, gauss, (40, 42), stars, 0.6)
    error = np.round(rng.uniform(0.5, 0.8, data.shape), 3)
    start = near(rng, stars, 0.2)
    levmar = {"fitter": "LevMar"}
    record("levmar", gauss, data, start, image=True, psf_shape=(5, 5), **levmar)
    record("levmar-errors", gauss, data, start, error=error, sep=4.0, **levmar)
    wide = gauss.copy()
    wide.fwhm.fixed = False
    wide.fwhm = 3.0
    record("levmar-width", wide, data, start, fit=(7, 7), sep=4.0, **levmar)
    held = wide.copy()
    held.fwhm.bounds = (2.9, 4.0)
    held.x_0.fixed = True
    record("width-bound", held, data, start, fit=(7, 7), sep=4.0, **levmar)
    off = {"x": start["x"] + 0.9, "y": start["y"] - 0.7}
    record("levmar-bounds", gauss, data, off, bounds=(0.5, 0.6), error=error, **levmar)
    record("levmar-two-steps", gauss, data, off, maxiters=2, sep=4.0, **levmar)
    edges = {"x": np.array([9.2, -2.6, 60.0, 9.6]), "y": np.array([8.1, 5.0, 12.0, 30.2]),
             "flux": np.full(4, 100.0)}
    record("levmar-edges", gauss, data, edges, **levmar)

    plain = NoSlopes(fwhm=2.7)
    record("plain", plain, data, start, sep=4.0, error=error)
    record("levmar-plain", plain, data, start, sep=4.0, error=error, **levmar)

    peaks = {"finder": ("own", 60.0)}
    record("own-finder", gauss, data, None, error=error, sep=4.0, **peaks)
    stars = np.array([
        [12.2, 11.7, 4000.0], [15.1, 12.4, 420.0], [30.6, 14.3, 5000.0], [33.0, 16.4, 600.0],
        [20.4, 33.8, 3000.0], [22.9, 35.7, 380.0],
    ])
    faint = scene(rng, gauss, (50, 52), stars, 0.5)
    peaks = {"finder": ("own", 25.0), "passes": 3, "sep": 5.0}
    record("own-again", gauss, faint, None, **peaks)
    record("own-again-all", gauss, faint, None, mode="all", **peaks, **levmar)
    record("own-again-given", gauss, faint, near(rng, stars[[0, 2, 4]]), **peaks)

    given = {"x": edges["x"], "y": edges["y"], "id": np.array([7, 3, 12, 5]),
             "group_id": np.array([1, 2, 3, 4]), "local_bkg": np.zeros(4)}
    record_converted("converted", wide, data, given)


def main():
    """Prints every case."""
    warnings.simplefilter("ignore")
    if "--plain" not in sys.argv:
        _components._create_flat_model_class = with_derivatives(
            _components._create_flat_model_class
        )
        functional_models.erf = baryon_erf()
    rng = np.random.default_rng(SEED)
    gauss = psf.CircularGaussianPRF(fwhm=2.7)

    # One star, with no noise and with some.
    stars = np.array([[10.3, 8.8, 500.0]])
    for noise in (0.0, 0.5):
        data = scene(rng, gauss, (21, 19), stars, noise)
        record(f"one-{noise}", gauss, data, near(rng, stars), image=True, psf_shape=(7, 9))

    # Stars apart, with errors, a sky and a box that is not square.
    stars = spread(rng, 8, (45, 50), 6.0, 9.0)
    data = scene(rng, gauss, (45, 50), stars, 0.8, sky=12.0)
    error = np.round(rng.uniform(0.7, 1.3, data.shape), 3)
    record("sky", gauss, data, near(rng, stars), sky=(5.0, 9.0), fit=(5, 7), image=True,
           add_sky=True)
    record("errors", gauss, data, near(rng, stars), sky=(5.0, 9.0), error=error)

    # Groups: a pair, a chain of three and a star alone.
    stars = np.array([
        [9.2, 8.1, 900.0], [11.9, 9.3, 700.0], [27.3, 25.1, 1500.0], [30.0, 26.2, 400.0],
        [32.4, 24.4, 800.0], [9.7, 30.3, 1000.0],
    ])
    data = scene(rng, gauss, (40, 42), stars, 0.6)
    error = np.round(rng.uniform(0.5, 0.8, data.shape), 3)
    start = near(rng, stars, 0.2)
    record("groups", gauss, data, start, sep=4.0, error=error, image=True)
    record("groups-apart", gauss, data, start)
    given = {**start, "flux": np.round(stars[:, 2] * 0.9, 1), "id": np.array([7, 3, 12, 5, 4, 1]),
             "group_id": np.array([2, 2, 9, 9, 9, 4]),
             "local_bkg": np.array([0.1, 0.2, 0.0, np.nan, 0.3, -0.1])}
    record("given", gauss, data, given, radius=None, image=True, add_sky=True, psf_shape=(9, 9))
    # A free width, alone and in groups.
    wide = gauss.copy()
    wide.fwhm.fixed = False
    wide.fwhm = 3.0
    record("free-width", wide, data, start, fit=(7, 7), error=error)
    record("free-width-groups", wide, data, start, fit=(7, 7), sep=4.0)
    record("start-width", wide, data, {**start, "fwhm": np.linspace(2.2, 3.4, 6)}, fit=(7, 7))
    held = wide.copy()
    held.fwhm.bounds = (2.9, 4.0)
    held.x_0.fixed = True
    record("width-bound", held, data, start, fit=(7, 7), sep=4.0)

    # Bounds on the places, some reached, and too few evaluations.
    off = {"x": start["x"] + 0.9, "y": start["y"] - 0.7}
    record("bounds", gauss, data, off, bounds=(0.5, 0.6), error=error)
    record("bounds-x", gauss, data, off, bounds=(0.5, None), sep=4.0)
    record("bounds-y", gauss, data, off, bounds=(None, 0.4))
    record("two-steps", gauss, data, off, maxiters=2, sep=4.0)

    # Masked and missing pixels, and stars that cannot be fitted.
    mask = np.zeros(data.shape, bool)
    mask[8, 9] = mask[7, 8] = True  # the first star's centre and a neighbour
    mask[24:27, 25:29] = True
    mask[27:34, 6:13] = True  # the whole box of the last star
    holed = data.copy()
    holed[9, 13] = np.nan
    holed[24, 33] = np.inf
    record("masked", gauss, holed, start, mask=mask, image=True, psf_shape=(5, 5))
    record("masked-groups", gauss, holed, start, mask=mask, sep=4.0)
    edges = {"x": np.array([9.2, -1.0, 60.0, 41.3, 0.2, -2.6]),
             "y": np.array([8.1, 5.0, 12.0, 20.0, -0.4, -2.6]), "flux": np.full(6, 100.0)}
    record("edges", gauss, data, edges)
    record("edges-groups", gauss, data, edges, sep=6.0)
    few = np.ones(data.shape, bool)
    few[8, 9] = few[9, 9] = False
    record("few-pixels", gauss, data, {name: start[name][:1] for name in start}, mask=few)

    # Stars that are not there, whose fluxes can end below 0.
    empty = scene(rng, gauss, (30, 30), np.empty((0, 3)), 1.0)
    nothing = spread(rng, 5, (30, 30), 4.0, 5.0)
    record("nothing", gauss, empty, near(rng, nothing), bounds=(1.0, 1.0))

    # Other models: one with four parameters free, and an image.
    moffat = psf.MoffatPSF(alpha=2.6, beta=2.9)
    stars = np.array([[8.6, 9.4, 2000.0], [19.8, 10.1, 1500.0], [22.9, 11.2, 900.0]])
    data = scene(rng, moffat, (22, 32), stars, 0.4)
    record("moffat", moffat, data, near(rng, stars), sep=5.0, image=True, psf_shape=(11, 11))
    moffat.alpha.fixed = False
    record("moffat-free", moffat, data, near(rng, stars), fit=(9, 9))

    # The places from a finder, and enough stars for several threads.
    stars = spread(rng, 150, (110, 110), 4.0, 5.0)
    data = scene(rng, gauss, (110, 110), stars, 0.5)
    data = np.round(data, 1)
    record("finder", gauss, data, None, finder=(8.0, 2.7), sep=5.5)

    # Faint stars beside bright ones, found once those are subtracted.
    stars = np.array([
        [12.2, 11.7, 4000.0], [15.1, 12.4, 420.0], [30.6, 14.3, 5000.0], [33.0, 16.4, 600.0],
        [28.1, 12.9, 500.0], [20.4, 33.8, 3000.0], [22.9, 35.7, 380.0], [40.3, 38.2, 900.0],
    ])
    data = scene(rng, gauss, (50, 52), stars, 0.5, sky=3.0)
    passes = {"finder": (6.0, 2.7), "sky": (6.0, 10.0), "passes": 3}
    record("again", gauss, data, None, image=True, **passes)
    record("again-groups", gauss, data, None, sep=5.0, sub_shape=(9, 9), **passes)
    record("again-all", gauss, data, None, sep=5.0, mode="all", image=True, add_sky=True, **passes)
    record("again-given", wide, data, near(rng, stars[[0, 2, 5]]), sep=5.0, mode="all",
           sub_shape=(11, 11), fit=(7, 7), **passes)
    record("again-one-pass", gauss, data, None, sep=5.0, **{**passes, "passes": 1})

    # `fit_2dgaussian` and `fit_fwhm`.
    one = scene(rng, gauss, (20, 17), np.array([[8.3, 9.6, 400.0]]), 0.02)
    record_fit("fit-cutout", one)
    record_fit("fit-cutout-width", one, fwhm=2.0)
    places = np.array([[12.0, 12.0], [40.0, 38.0], [-0.3, 20.0], [70.0, 10.0]])
    mask = np.zeros(data.shape, bool)
    mask[10, 11:14] = True
    holed = data - 3.0
    holed[39, 40] = np.nan
    record_fit("fit-places", holed, xypos=places, fit_shape=(5, 7), mask=mask)
    error = np.round(rng.uniform(0.4, 0.6, data.shape), 3)
    record_fit("fit-errors", holed, xypos=places, fit_shape=(7, 7), fwhm=3.0, error=error)

    # Stars narrower than a pixel. The second is off the image, where none of its light falls on
    # a pixel, beside one that is not; the fourth is far below the noise, beside a bright one.
    narrow = psf.CircularGaussianPRF(fwhm=0.8)
    stars = np.array([
        [2.3, 9.2, 600.0], [-3.4, 8.7, 500.0], [18.2, 12.4, 900.0], [21.7, 13.6, 0.05],
        [11.4, 20.3, 0.05],
    ])
    data = scene(rng, narrow, (28, 30), stars, 0.4)
    error = np.full(data.shape, 0.4)
    start = {**near(rng, stars, 0.2), "flux": np.array([500.0, 400.0, 800.0, 0.1, 0.1])}
    keywords = {"fit": (7, 7), "bounds": (1.0, 1.0)}
    record("unseen", narrow, data, start, **keywords)
    record("unseen-groups", narrow, data, start, sep=7.0, error=error, **keywords)
    choices(np.random.default_rng(SEED + 1))


if __name__ == "__main__":
    main()
