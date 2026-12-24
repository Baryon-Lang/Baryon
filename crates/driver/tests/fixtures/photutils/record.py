"""Record Photutils 3.1.1's reference data for Photutils-Baryon's tests (roadmap 4.7.2).

Usage: python3 -I record.py <photutils source directory>

The directory is a checkout of Photutils' tag 3.1.1 (commit 08f0104), from which the public
names are read; the values come from the installed Photutils 3.1.1, which must be the same
release. Run it with Photutils 3.1.1, AstroPy 8.0.2 and NumPy 2.5.5 installed. It writes, beside
itself:

- `public_names.txt`: every name in a literal `__all__` of Photutils' source outside its tests,
  one per line as `<subpackage> <name>`, `(top level)` for the package's own files, sorted: the 197
  names the transition guide's coverage list must account for.
- `circle_overlap.txt`: `photutils.geometry.circular_overlap_grid` on 120 random grids around
  circles of random radius, exactly and with 1 to 7 subpixels: per case one line of its
  arguments, `xmin xmax ymin ymax nx ny r use_exact subpixels`, then one line of every fraction
  in row-major order.
- `aperture.txt`: `photutils.aperture.aperture_photometry` with a `CircularAperture` of five
  random positions, some partly or wholly off the image, on the 37 by 53 image whose pixel
  `[i, j]` is `((31 * i + 17 * j) % 101) / 4`, in 60 calls: per call one line of its arguments,
  `r method subpixels error mask x1 y1 ... x5 y5`, where `error` and `mask` are 1 when the error
  image `0.5 + ((7 * i + 3 * j) % 13) / 8` or the mask `(5 * i + 11 * j) % 23 == 0` is passed,
  then one line of the five sums followed, with an error image, by the five errors.
- `annulus.txt`, `ellipse.txt`, `elliptical_annulus.txt`, `rectangle.txt` and
  `rectangular_annulus.txt`: the same for a `CircularAnnulus`, an `EllipticalAperture`, an
  `EllipticalAnnulus`, a `RectangularAperture` and a `RectangularAnnulus`, their arguments lines
  starting with the shape's own arguments in Photutils' order: `r_in r_out`, `a b theta`,
  `a_in a_out b_out b_in theta`, `w h theta` and `w_in w_out h_out h_in theta`, `theta` in
  radians.
- `polygon.txt`: the same for a `PolygonAperture` of 3 to 20 corners, convex or star-shaped, as
  `polygon_aperture` draws them, its arguments line starting `n dx1 dy1 ... dxn dyn`.
- `masks.txt`: `to_mask` of 12 random one-position apertures of each of the seven shapes, as
  `mask_lines` describes.
- `flags.txt`: `AperturePhotometry` of 20 random apertures of five positions for each of the
  seven shapes on images with NaN and infinite pixels, as `flag_lines` describes: fluxes,
  errors, areas and quality flags.
- `aperture_stats.txt`: `ApertureStats` of 8 random apertures of five positions for each of
  the seven shapes on the images of `flags.txt`, as `stats_lines` describes: every statistic
  Photutils-Baryon builds (roadmap 4.7.5). Recorded with AstroPy 8.0.3, whose `SigmaClip` this
  uses.
- `gaussians.txt`: the noiseless `make_4gaussians_image` and `make_100gaussians_image`, as
  `<image> <what> <index> <value>` lines: the sum of each row, the sum of each column, and every
  97th pixel in row-major order.

Later rows add their cases here, each to a file of its own, so the files already recorded keep
their values.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import ast
import pathlib
import sys

import numpy as np
import photutils
from astropy.stats import SigmaClip
from photutils.aperture import (
    AperturePhotometry, ApertureStats, CircularAnnulus, CircularAperture, EllipticalAnnulus,
    EllipticalAperture, PolygonAperture, RectangularAnnulus, RectangularAperture,
    aperture_photometry,
)
from photutils.datasets import make_4gaussians_image, make_100gaussians_image
from photutils.geometry import circular_overlap_grid

HERE = pathlib.Path(__file__).resolve().parent
STATISTICS = (
    "sum", "sum_err", "sum_aper_area", "center_aper_area", "min", "max", "mean", "median",
    "mode", "std", "var", "mad_std", "mean_err", "median_err", "biweight_location",
    "biweight_midvariance", "gini", "x_centroid", "y_centroid", "covariance_xx",
    "covariance_xy", "covariance_yy", "semimajor_axis", "semiminor_axis", "fwhm",
    "orientation", "eccentricity", "elongation", "ellipticity", "ellipse_cxx", "ellipse_cxy",
    "ellipse_cyy",
)
KINDS = (
    "aperture", "annulus", "ellipse", "elliptical_annulus", "rectangle", "rectangular_annulus",
    "polygon",
)


def public_names(source):
    """`(subpackage, name)` for every name in an `__all__` of the package `source` outside its
    tests, as the study counted them."""
    names = set()
    for path in sorted(source.rglob("*.py")):
        parts = path.relative_to(source).parts
        if "tests" in parts:
            continue
        key = parts[0] if len(parts) > 1 else "(top level)"
        for node in ast.parse(path.read_text()).body:
            targets = getattr(node, "targets", [])
            if isinstance(node, ast.Assign) and any(
                getattr(target, "id", None) == "__all__" for target in targets
            ):
                try:
                    names.update((key, name) for name in ast.literal_eval(node.value))
                except ValueError:
                    continue  # a computed list, such as psf/matching's sum of its files' lists
    return sorted(names)


def image_lines(name, image):
    """The lines `gaussians.txt` holds for one image."""
    lines = [f"{name} shape {image.shape[0]} {image.shape[1]}"]
    lines += [f"{name} row {i} {float(value)!r}" for i, value in enumerate(image.sum(axis=1))]
    lines += [f"{name} column {j} {float(value)!r}" for j, value in enumerate(image.sum(axis=0))]
    flat = image.ravel()
    lines += [f"{name} pixel {k} {float(flat[k])!r}" for k in range(0, flat.size, 97)]
    return lines


def circle_overlap_lines():
    """The lines of `circle_overlap.txt`: a fixed seed, so a run writes the same file."""
    rng = np.random.default_rng(4702)
    lines = []
    for case in range(120):
        r = float(rng.uniform(0.2, 6.0))
        half = r + float(rng.uniform(-1.0, 2.0))
        xmin = float(rng.uniform(-half - 1.0, -half + 1.0))
        ymin = float(rng.uniform(-half - 1.0, -half + 1.0))
        nx = int(rng.integers(1, 12))
        ny = int(rng.integers(1, 12))
        xmax = xmin + float(rng.uniform(0.5, 1.5)) * nx
        ymax = ymin + float(rng.uniform(0.5, 1.5)) * ny
        use_exact = case % 3 != 0
        subpixels = 1 + case % 7
        grid = circular_overlap_grid(xmin, xmax, ymin, ymax, nx, ny, r, int(use_exact), subpixels)
        arguments = (xmin, xmax, ymin, ymax, nx, ny, r, int(use_exact), subpixels)
        lines.append(" ".join(repr(value) for value in arguments))
        lines.append(" ".join(repr(float(value)) for value in grid.ravel()))
    return lines


def aperture_images():
    """The image, error image and mask of `aperture.txt`, from whole-number formulas so both
    sides build them exactly."""
    i, j = np.mgrid[0:37, 0:53]
    data = ((31 * i + 17 * j) % 101) / 4.0
    error = 0.5 + ((7 * i + 3 * j) % 13) / 8.0
    mask = (5 * i + 11 * j) % 23 == 0
    return data, error, mask


def make_aperture(kind, rng, positions, r):
    """The aperture of `kind` about `positions` whose largest size is near `r`, its other sizes
    and angle drawn from `rng`: its arguments after the positions, and the aperture."""
    if kind == "aperture":
        return [r], CircularAperture(positions, r)
    if kind == "annulus":
        radii = [float(rng.uniform(0.1, 0.9)) * r, r]
        return radii, CircularAnnulus(positions, *radii)
    if kind == "ellipse":
        radii = [r, float(rng.uniform(0.1, 1.0)) * r, float(rng.uniform(-4.0, 4.0))]
        return radii, EllipticalAperture(positions, *radii)
    if kind == "elliptical_annulus":
        a_in = float(rng.uniform(0.1, 0.9)) * r
        b_out = float(rng.uniform(0.2, 1.0)) * r
        b_in = float(rng.uniform(0.1, 0.9)) * b_out
        radii = [a_in, r, b_out, b_in, float(rng.uniform(-4.0, 4.0))]
        return radii, EllipticalAnnulus(positions, *radii)
    if kind == "rectangle":
        radii = [2.0 * r, float(rng.uniform(0.1, 2.0)) * r, float(rng.uniform(-4.0, 4.0))]
        return radii, RectangularAperture(positions, *radii)
    if kind == "polygon":
        return polygon_aperture(rng, positions, r)
    w_in = float(rng.uniform(0.1, 0.9)) * 2.0 * r
    h_out = float(rng.uniform(0.2, 2.0)) * r
    h_in = float(rng.uniform(0.1, 0.9)) * h_out
    radii = [w_in, 2.0 * r, h_out, h_in, float(rng.uniform(-4.0, 4.0))]
    return radii, RectangularAnnulus(positions, *radii)


def polygon_aperture(rng, positions, r):
    """A `PolygonAperture` of 3 to 20 corners at random angles about a point shifted from the
    position by up to `r / 2`: convex, with every corner `r` from that point, or star-shaped,
    each corner its own distance up to `r`, so not convex but never crossing itself; half are
    given clockwise. Its arguments are `n dx1 dy1 ... dxn dyn`."""
    count = int(rng.integers(3, 21))
    angles = np.sort(rng.uniform(0.0, 2.0 * np.pi, count))
    convex = bool(rng.integers(0, 2))
    lengths = np.full(count, r) if convex else rng.uniform(0.3, 1.0, count) * r
    shift = rng.uniform(-0.5 * r, 0.5 * r, 2)
    offsets = np.column_stack(
        [lengths * np.cos(angles) + shift[0], lengths * np.sin(angles) + shift[1]]
    )
    if rng.integers(0, 2):
        offsets = offsets[::-1].copy()
    flat = [float(value) for value in offsets.ravel()]
    return [count] + flat, PolygonAperture(positions, offsets)


def mask_lines():
    """The lines of `masks.txt`: for each of the seven shapes, 12 one-position apertures and
    their `to_mask`, as `kind sizes... method subpixels x y`, then `ixmin ixmax iymin iymax`
    followed by every weight in row-major order."""
    rng = np.random.default_rng(4710)
    methods = ("exact", "center", "subpixel")
    lines = []
    for kind in KINDS:
        for case in range(12):
            r = float(rng.uniform(0.3, 9.0))
            method = methods[case % 3]
            subpixels = int(rng.integers(1, 9))
            position = (float(rng.uniform(-20.0, 20.0)), float(rng.uniform(-20.0, 20.0)))
            radii, aperture = make_aperture(kind, rng, position, r)
            mask = aperture.to_mask(method=method, subpixels=subpixels)
            box = mask.bbox
            arguments = [kind] + [repr(value) for value in radii]
            arguments += [method, str(subpixels), repr(position[0]), repr(position[1])]
            lines.append(" ".join(arguments))
            weights = [repr(float(value)) for value in mask.data.ravel()]
            bounds = [str(box.ixmin), str(box.ixmax), str(box.iymin), str(box.iymax)]
            lines.append(" ".join(bounds + weights))
    return lines


def aperture_lines(kind):
    """The lines of `<kind>.txt`: a fixed seed for each kind, so a run writes the same file."""
    data, error, mask = aperture_images()
    seeds = {
        "aperture": 4704, "annulus": 4705, "ellipse": 4706, "elliptical_annulus": 4707,
        "rectangle": 4708, "rectangular_annulus": 4709, "polygon": 4711,
    }
    rng = np.random.default_rng(seeds[kind])
    methods = ("exact", "center", "subpixel")
    lines = []
    for case in range(60):
        r = float(rng.uniform(0.2, 14.0))
        method = methods[case % 3]
        subpixels = int(rng.integers(1, 9))
        with_error = case % 2 == 0
        with_mask = case % 5 < 2
        positions = [
            (float(rng.uniform(-r - 3.0, 56.0 + r)), float(rng.uniform(-r - 3.0, 40.0 + r)))
            for _ in range(5)
        ]
        radii, aperture = make_aperture(kind, rng, positions, r)
        table = aperture_photometry(
            data, aperture, error=error if with_error else None,
            mask=mask if with_mask else None, method=method, subpixels=subpixels,
        )
        flat = [value for position in positions for value in position]
        flags = [str(int(with_error)), str(int(with_mask))]
        arguments = [repr(value) for value in radii] + [method, str(subpixels)] + flags
        lines.append(" ".join(arguments + [repr(value) for value in flat]))
        values = [float(value) for value in table["aperture_sum"]]
        if with_error:
            values += [float(value) for value in table["aperture_sum_err"]]
        lines.append(" ".join(repr(value) for value in values))
    return lines


def flag_images():
    """The images of `flags.txt`: those of `aperture.txt` with NaN data where
    `(7 * i + 5 * j) % 41 == 0`, infinite data where `(3 * i + 13 * j) % 59 == 0` and NaN errors
    where `(11 * i + 2 * j) % 67 == 0`."""
    data, error, mask = aperture_images()
    i, j = np.mgrid[0:37, 0:53]
    data[(7 * i + 5 * j) % 41 == 0] = np.nan
    data[(3 * i + 13 * j) % 59 == 0] = np.inf
    error[(11 * i + 2 * j) % 67 == 0] = np.nan
    return data, error, mask


def flag_lines():
    """The lines of `flags.txt`: for each of the seven shapes, 20 calls of `AperturePhotometry`
    on `flag_images`, arguments as in `aperture_lines` with the kind first, then one line of the
    five fluxes, five errors (NaN without an error image), five areas and five flags."""
    data, error, mask = flag_images()
    rng = np.random.default_rng(4712)
    methods = ("exact", "center", "subpixel")
    lines = []
    for kind in KINDS:
        for case in range(20):
            r = float(rng.uniform(0.2, 14.0))
            method = methods[case % 3]
            subpixels = int(rng.integers(1, 9))
            with_error = case % 2 == 0
            with_mask = case % 5 < 2
            positions = [
                (float(rng.uniform(-r - 3.0, 56.0 + r)), float(rng.uniform(-r - 3.0, 40.0 + r)))
                for _ in range(5)
            ]
            radii, aperture = make_aperture(kind, rng, positions, r)
            phot = AperturePhotometry(
                data, aperture, error=error if with_error else None,
                mask=mask if with_mask else None, method=method, subpixels=subpixels,
            )
            flat = [value for position in positions for value in position]
            flags = [str(int(with_error)), str(int(with_mask))]
            arguments = [kind] + [repr(value) for value in radii] + [method, str(subpixels)]
            lines.append(" ".join(arguments + flags + [repr(value) for value in flat]))
            values = [repr(float(value)) for value in phot.flux]
            values += [repr(float(value)) for value in phot.flux_err]
            values += [repr(float(value)) for value in phot.area.value]
            values += [str(int(value)) for value in phot.flags]
            lines.append(" ".join(values))
    return lines


def stats_lines():
    """The lines of `aperture_stats.txt`: for each of the seven shapes, 8 calls of
    `ApertureStats` on `flag_images`. Each call's arguments line is the kind, the shape's
    arguments as in `aperture_lines`, then `sum_method subpixels error mask clip sigma maxiters
    cenfunc stdfunc ddof background b1 ... b5 x1 y1 ... x5 y5`: `clip` 1 for a `SigmaClip` of
    those four arguments, `background` 0 for no `local_bkg`, 1 for the one value `b1`, 5 for
    all five. Then one line per position: the `STATISTICS` in that order, the two
    `covariance_eigvals`, the 16 `moments` and 16 `moments_central` in row-major order, the
    bounding box `xmin xmax ymin ymax` and the flags. The moments of an aperture with no pixel
    left are NaN, as Photutils 3.2.0 records them; 3.1.1 writes 0 (roadmap 4.7.72)."""
    data, error, mask = flag_images()
    rng = np.random.default_rng(4751)
    methods = ("exact", "center", "subpixel")
    lines = []
    for kind in KINDS:
        for case in range(8):
            r = float(rng.uniform(0.4, 12.0))
            method = methods[case % 3]
            subpixels = int(rng.integers(1, 9))
            with_error = case % 2 == 0
            with_mask = case % 4 < 2
            clip = [case % 4 != 3, float(rng.uniform(1.0, 3.0)), int(rng.integers(1, 11))]
            clip += [("median", "mean")[case % 2], ("std", "mad_std")[case // 4]]
            ddof = int(rng.integers(0, 3))
            background = (0, 1, 5)[case % 3]
            levels = [float(value) for value in rng.uniform(-2.0, 2.0, 5)]
            positions = [
                (float(rng.uniform(-r - 3.0, 56.0 + r)), float(rng.uniform(-r - 3.0, 40.0 + r)))
                for _ in range(5)
            ]
            radii, aperture = make_aperture(kind, rng, positions, r)
            clipper = None
            if clip[0]:
                clipper = SigmaClip(
                    sigma=clip[1], maxiters=clip[2], cenfunc=clip[3], stdfunc=clip[4],
                )
            local_bkg = None if background == 0 else np.array(levels[:background])
            stats = ApertureStats(
                data, aperture, error=error if with_error else None,
                mask=mask if with_mask else None, sigma_clip=clipper, sum_method=method,
                subpixels=subpixels, ddof=ddof, local_bkg=local_bkg,
            )
            flat = [value for position in positions for value in position]
            arguments = [kind] + [repr(value) for value in radii] + [method, str(subpixels)]
            arguments += [str(int(with_error)), str(int(with_mask)), str(int(clip[0]))]
            arguments += [repr(clip[1]), str(clip[2]), clip[3], clip[4], str(ddof)]
            arguments += [str(background)] + [repr(value) for value in levels]
            lines.append(" ".join(arguments + [repr(value) for value in flat]))
            columns = [np.asarray(getattr(stats, name)).ravel() for name in STATISTICS]
            eigvals = np.asarray(stats.covariance_eigvals)
            moments = np.asarray(stats.moments).reshape(5, 16)
            central = np.asarray(stats.moments_central).reshape(5, 16)
            for k in range(5):
                values = [float(column[k]) for column in columns]
                values += [float(value) for value in eigvals[k]]
                values += [float(value) for value in moments[k]]
                values += [float(value) for value in central[k]]
                line = [repr(value) for value in values]
                line += [str(int(getattr(stats, name)[k])) for name in (
                    "bbox_xmin", "bbox_xmax", "bbox_ymin", "bbox_ymax", "flags",
                )]
                lines.append(" ".join(line))
    return lines


def main():
    if photutils.__version__ != "3.1.1":
        sys.exit(f"Photutils 3.1.1 is needed, not {photutils.__version__}")
    source = pathlib.Path(sys.argv[1]) / "photutils"
    names = public_names(source)
    (HERE / "public_names.txt").write_text("".join(f"{key} {name}\n" for key, name in names))
    lines = image_lines("4gaussians", make_4gaussians_image(noise=False))
    lines += image_lines("100gaussians", make_100gaussians_image(noise=False))
    (HERE / "gaussians.txt").write_text("\n".join(lines) + "\n")
    circles = circle_overlap_lines()
    (HERE / "circle_overlap.txt").write_text("\n".join(circles) + "\n")
    for kind in KINDS:
        (HERE / f"{kind}.txt").write_text("\n".join(aperture_lines(kind)) + "\n")
    (HERE / "masks.txt").write_text("\n".join(mask_lines()) + "\n")
    (HERE / "flags.txt").write_text("\n".join(flag_lines()) + "\n")
    (HERE / "aperture_stats.txt").write_text("\n".join(stats_lines()) + "\n")
    print(f"{len(names)} names, {len(lines)} image lines")


main()
