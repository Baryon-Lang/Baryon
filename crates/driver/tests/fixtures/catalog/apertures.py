"""Record Photutils 3.1.1's per-source apertures for the tests of `SourceCatalog` (roadmap
4.7.20).

Usage: python3 -I apertures.py

Run it with Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5 installed, on Baryon's correctly
rounded functions as `../rounded/README.md` says. It writes `apertures.txt` beside itself: 24
catalogs of images of 45 by 60 pixels with 12 Gaussian sources, some at the edge, on noise
rounded to 0.001. In half the cases a mask covers one whole source and scattered pixels; in a
third a second image is measured with the first catalog as its detection catalog. Per case, every
float by `repr`:

- the settings `masked detected local_bkg_width radius`, the first two `0` or `1`;
- `kron_params`, then other ones for `make_kron_apertures`, the third often a few pixels so that
  small sources take the circle;
- the image, its labels, the mask as `0` or `1`, and the second image or `None`,
  each row by row;
- per source, `None` or `x y a b theta` of `kron_aperture`, then the same of
  `make_kron_apertures`; a circle has both axes its radius and `theta` 0;
- per source, `None` or `x y r` of `make_circular_apertures(radius)`, then the same with half of
  each `flux_radius(0.5)`;
- per source, `None` or `x y w_in w_out h_in h_out` of `local_background_aperture`;
- per Kron aperture there is, the flux, error, area and flags `AperturePhotometry` measures in it
  with each method, `exact`, `center` and `subpixel`, with the mask and an error image of 1.5. A
  circle is measured as the `EllipticalAperture` of equal axes that Baryon gives in its place.

Sources are separated by `|`.
"""

import pathlib
import warnings

import numpy as np
import photutils
from photutils.aperture import AperturePhotometry, CircularAperture, EllipticalAperture
from photutils.segmentation import SourceCatalog, detect_sources

ROWS, COLUMNS = 45, 60


def numbers(values):
    """The values with `repr`, separated by spaces."""
    return " ".join(repr(float(value)) for value in np.ravel(values))


def image(rng, sources, noise):
    """`sources`, `(flux, x, y, sigma_x, sigma_y, angle)` each, on Gaussian noise."""
    y, x = np.mgrid[0:ROWS, 0:COLUMNS]
    data = rng.normal(0.0, noise, (ROWS, COLUMNS))
    for flux, x0, y0, sx, sy, angle in sources:
        dx = (x - x0) * np.cos(angle) + (y - y0) * np.sin(angle)
        dy = (y - y0) * np.cos(angle) - (x - x0) * np.sin(angle)
        data += flux * np.exp(-0.5 * ((dx / sx) ** 2 + (dy / sy) ** 2))
    return np.round(data, 3)


def as_ellipse(aperture):
    """A Kron aperture as Baryon gives it, always an ellipse."""
    if isinstance(aperture, CircularAperture):
        return EllipticalAperture(aperture.positions, aperture.r, aperture.r, theta=0.0)
    return aperture


def ellipses(apertures):
    """The line of a list of Kron apertures."""
    found = []
    for aperture in map(as_ellipse, apertures):
        found.append("None" if aperture is None else numbers(
            [*aperture.positions, aperture.a, aperture.b, getattr(aperture.theta, "value",
                                                                  aperture.theta)]))
    return "|".join(found)


def circles(apertures):
    """The line of a list of circles."""
    return "|".join("None" if a is None else numbers([*a.positions, a.r]) for a in apertures)


def rings(apertures):
    """The line of a list of rectangular rings."""
    return "|".join("None" if a is None else numbers(
        [*a.positions, a.w_in, a.w_out, a.h_in, a.h_out]) for a in apertures)


def photometry(data, mask, apertures):
    """What each method measures in each aperture there is."""
    error = np.full(data.shape, 1.5)
    found = []
    for aperture in map(as_ellipse, apertures):
        if aperture is None:
            continue
        for method in ("exact", "center", "subpixel"):
            phot = AperturePhotometry(data, aperture, error=error, mask=mask, method=method)
            area = getattr(phot.area, "value", phot.area)
            found.append(numbers([phot.flux, phot.flux_err, area, phot.flags]))
    return "|".join(found)


def lines():
    """The lines of `apertures.txt`."""
    rng = np.random.default_rng(4720)
    found = []
    round_ones = 0
    for case in range(24):
        sources = [
            (float(rng.uniform(4.0, 60.0)), float(rng.uniform(-1.0, COLUMNS)),
             float(rng.uniform(-1.0, ROWS)), float(rng.uniform(0.7, 2.5)),
             float(rng.uniform(0.7, 2.5)), float(rng.uniform(0.0, 3.0))) for _ in range(12)
        ]
        data = image(rng, sources, 0.5)
        segm = detect_sources(data, 1.5, 5)
        masked, detected = case % 2 == 1, case % 3 == 2
        mask = np.zeros(data.shape, bool)
        if masked:
            mask = rng.random(data.shape) < 0.05
            mask |= segm.data == int(rng.choice(segm.labels))
        params = [2.5, 1.4, 0.0] if case % 4 == 0 else [
            float(rng.uniform(1.0, 3.0)), float(rng.uniform(0.5, 2.0)),
            float(rng.uniform(2.0, 6.0))]
        other = [float(rng.uniform(1.0, 3.0)), float(rng.uniform(0.5, 2.0))]
        if case % 3:
            other.append(float(rng.uniform(2.0, 6.0)))
        width = int(rng.integers(0, 6)) if case % 5 else 0
        radius = float(rng.uniform(1.0, 8.0))
        catalog = SourceCatalog(
            data, segm, mask=None if detected else mask, kron_params=params,
            local_bkg_width=width,
        )
        second = image(rng, sources, 0.8)
        if detected:
            catalog = SourceCatalog(
                second, segm, mask=mask, detection_catalog=catalog, local_bkg_width=width,
            )
        kron = catalog.kron_aperture
        round_ones += sum(isinstance(aperture, CircularAperture) for aperture in kron)
        found.append(f"{int(masked)} {int(detected)} {width} {radius!r}")
        found += [numbers(params), numbers(other), numbers(data)]
        found.append(" ".join(str(label) for label in segm.data.ravel()))
        found.append("".join(str(int(value)) for value in mask.ravel()))
        found.append(numbers(second) if detected else "None")
        found += [ellipses(kron), ellipses(catalog.make_kron_apertures(other))]
        found.append(circles(catalog.make_circular_apertures(radius)))
        half = 0.5 * np.asarray(getattr(catalog.flux_radius(0.5), "value"))
        found.append(circles(catalog.make_circular_apertures(half)))
        found.append(rings(catalog.local_background_aperture))
        found.append(photometry(second if detected else data, mask, kron))
    print(f"{round_ones} of the Kron apertures are Photutils circles")
    return found


def main():
    """Writes the file."""
    if photutils.__version__ != "3.1.1":
        raise SystemExit(f"Photutils 3.1.1 is needed, not {photutils.__version__}")
    warnings.simplefilter("ignore")
    path = pathlib.Path(__file__).with_name("apertures.txt")
    path.write_text("\n".join(lines()) + "\n")


main()
