"""Record Photutils 3.1.1's photometry of several apertures in one call for the tests of
`photutils.aperture` (roadmap 4.7.24).

Usage: python3 -I several.py

Run it with Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5 installed, on Baryon's correctly
rounded functions as `../rounded/README.md` says. It writes `several.txt`
beside itself: 48 calls of `AperturePhotometry` with a list of apertures at the same five
positions, on the images `images` describes. Per call, every float by `repr`:

- its arguments, `mixed n r1 ... rn method subpixels error mask masking l1 ... l5 x1 y1 ... x5
  y5`: `mixed` 0 for `n` circles of radii `r1` to `rn`, 1 for the four apertures `mixture` makes
  of `r1`; `error` and `mask` 1 when the error image or the mask is passed; `masking` the
  `mask_method`, `none` without a segmentation image; `l1` to `l5` the labels;
- the fluxes, then the errors, the areas and the flags, each a row per position and a column per
  aperture, row by row.
"""

import pathlib

import numpy as np
import photutils
from photutils.aperture import (
    AperturePhotometry, CircularAnnulus, CircularAperture, EllipticalAperture,
    RectangularAperture,
)
from photutils.segmentation import SegmentationImage


def images():
    """A 37 by 53 image with NaN pixels, its error image, a mask, and a segmentation image of
    sources 8 rows by 9 columns, 4 pixels apart, labelled 1 to 20 row by row: whole-number
    formulas, so that both languages make the same bits."""
    i, j = np.mgrid[0:37, 0:53]
    data = ((31 * i + 17 * j) % 101) / 4.0
    data[(7 * i + 5 * j) % 41 == 0] = np.nan
    error = 0.5 + ((7 * i + 3 * j) % 13) / 8.0
    mask = (5 * i + 11 * j) % 23 == 0
    labels = np.where((i % 12 < 8) & (j % 13 < 9), 1 + 5 * (i // 12) + j // 13, 0)
    return data, error, mask, SegmentationImage(labels)


def mixture(positions, r):
    """Four apertures of different shapes, sized by `r`."""
    return [
        CircularAperture(positions, r),
        CircularAnnulus(positions, r, 1.5 * r),
        EllipticalAperture(positions, 1.5 * r, 0.5 * r, theta=0.25),
        RectangularAperture(positions, 2.0 * r, r, theta=0.5),
    ]


def lines():
    """The lines of `several.txt`."""
    data, error, mask, segmentation = images()
    rng = np.random.default_rng(4724)
    maskings = ("none", "mask", "source_only", "background_only", "correct")
    found = []
    for case in range(48):
        mixed = case % 3 == 2
        count = 1 if mixed else int(rng.integers(1, 5))
        radii = [float(rng.uniform(0.3, 10.0)) for _ in range(count)]
        method = ("exact", "center", "subpixel")[case % 4 % 3]
        subpixels = int(rng.integers(1, 9))
        with_error = case % 2 == 0
        with_mask = case % 5 < 2
        masking = maskings[case % 5] if case % 7 < 5 else "none"
        labels = [int(label) for label in rng.integers(1, 21, 5)]
        positions = [
            (float(rng.uniform(-6.0, 58.0)), float(rng.uniform(-6.0, 42.0))) for _ in range(5)
        ]
        apertures = mixture(positions, radii[0]) if mixed else [
            CircularAperture(positions, r) for r in radii
        ]
        masked = {} if masking == "none" else {
            "segmentation_image": segmentation, "labels": labels, "mask_method": masking,
        }
        phot = AperturePhotometry(
            data, apertures, error=error if with_error else None,
            mask=mask if with_mask else None, method=method, subpixels=subpixels, **masked,
        )
        arguments = [int(mixed), count, *map(repr, radii), method, subpixels, int(with_error)]
        arguments += [int(with_mask), masking, *labels]
        arguments += [repr(value) for position in positions for value in position]
        found.append(" ".join(map(str, arguments)))
        area = getattr(phot.area, "value", phot.area)
        for values in (phot.flux, phot.flux_err, area):
            found.append(" ".join(repr(float(value)) for value in np.ravel(values)))
        found.append(" ".join(str(int(value)) for value in np.ravel(phot.flags)))
    return found


def main():
    """Writes the file."""
    if photutils.__version__ != "3.1.1":
        raise SystemExit(f"Photutils 3.1.1 is needed, not {photutils.__version__}")
    path = pathlib.Path(__file__).with_name("several.txt")
    path.write_text("\n".join(lines()) + "\n")


main()
