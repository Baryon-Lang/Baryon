"""Record Photutils 3.1.1's source catalogs for the tests of `SourceCatalog` (roadmap 4.7.10).

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Run it with Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5 installed. The variable turns off
NumPy's AVX-512 code, whose `exp` can round the last bit differently from the C library's, so
the images are the same on any processor; the script checks that it is off. It writes
`catalog.txt` beside itself: 60 cases on random images, 8 to 40 pixels a side, of two to eight
overlapping Gaussian sources, some faint and some on an edge, on a sky above or below 0,
rounded to 0.001, detected with 2 to 5 pixels and deblended in half the cases. In three cases
of ten some pixels are NaN or infinite; in three of ten there is a mask, which in one of those
covers a whole source; in six of ten an error image `0.05 + 0.01 * row + 0.002 * column`
with, in one of ten, a NaN pixel; in four of ten a background image `0.5 + 0.01 * row - 0.003
* column`; in four of ten convolved data, the image's 3 by 3 box mean with the edges repeated;
a local background annulus 0 to 8 pixels wide; `aperture_mask_method` `"correct"` in half the
cases and `"mask"` or `"none"` in the rest; and Photutils' Kron parameters in half the cases,
two or three others in the rest.

Per case: `catalog rows columns`; the image in row order; the segmentation image's labels;
`None`, or for a deblended image `n_pixels | labels | pixels`, the labels `detect_sources` found
and each pixel made NaN or infinite after deblending as `row,column,value`, its value before,
so that the test deblends the same image and its record sets the deblending flags; the
mask, `0` or `1` per pixel, or `None`; the settings `local_bkg_width error background
convolved aperture_mask_method kron_params radius fraction other`, the second to fourth `0` or
`1` and the lists comma-separated; the convolved data, or `None`; the error image, or `None`;
`quad_partial`, 1 for each source whose quadratic fit drops a masked pixel; then one line per
quantity of `QUANTITIES`, its name and one value per source, a matrix quantity's entries one
source after another in row order; and one line per result of `METHODS`:
`circular_photometry(radius)`, `flux_radius(0.5)`, `flux_radius(fraction)` and
`kron_photometry(other)`; then `cutout_mask`, the mask of the masked cutouts, as `0` or `1`,
and one line per cutout of `CUTOUTS`, each source's after another in row order, None ones left
out; then `make_cutouts_origin:settings`, each cutout's rows, columns and `xyorigin`, four NaNs
for None, and `make_cutouts:settings`, the cutouts' pixels, with `settings`
`rows,columns,mode,fill_value` drawn from a second generator so the earlier lines stay those
of the first. In about half the cases, from the second generator, a line `detection
local_bkg_width aperture_mask_method kron_params` follows, then another image of the same
sources, its mask or `None`, its error image or `None` and the case's `quad_partial` line,
then the same quantity, method and cutout lines for the catalog of that image made with the
case's catalog as its `detection_catalog`. Every float is written with `repr`, so it reads
back to the same bits.

The `gini` and cutout lines of the catalogs with a detection catalog, and the moments of a source
without one good pixel, were recorded with Photutils 3.2.0, which corrects them (roadmap 4.7.64 and
4.7.72). Its other lines are 3.1.1's.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import os
import warnings
from pathlib import Path

import numpy as np
import photutils
from photutils.segmentation import (SegmentationImage, SourceCatalog, deblend_sources,
                                     detect_sources)
from photutils.segmentation._batch_catalog import batch_quad_boxes

HERE = Path(__file__).parent

QUANTITIES = [
    "x_centroid", "y_centroid", "x_centroid_err", "y_centroid_err", "bbox_xmin", "bbox_xmax",
    "bbox_ymin", "bbox_ymax", "min_value", "max_value", "min_value_xindex", "min_value_yindex",
    "max_value_xindex", "max_value_yindex", "segment_flux", "segment_flux_err",
    "background_sum", "background_mean", "background_centroid", "segment_area", "area",
    "equivalent_radius", "perimeter", "covariance_xx", "covariance_yy", "covariance_xy",
    "semimajor_axis", "semiminor_axis", "fwhm", "orientation", "eccentricity", "elongation",
    "ellipticity", "ellipse_cxx", "ellipse_cxy", "ellipse_cyy", "gini", "local_background",
    "moments", "moments_central", "kron_radius_measured", "kron_radius", "kron_flux",
    "kron_flux_err", "flags", "x_centroid_win", "y_centroid_win", "x_centroid_win_err",
    "y_centroid_win_err", "centroid_win_fallback", "x_centroid_quad", "y_centroid_quad",
    "x_centroid_quad_err", "y_centroid_quad_err", "centroid_quad_fallback",
]

CUTOUTS = ["segment_cutout", "data_cutout", "conv_data_cutout", "error_cutout",
           "background_cutout"]

METHODS = ["circular_flux", "circular_flux_err", "flux_radius_half", "flux_radius",
           "kron_photometry_flux", "kron_photometry_flux_err"]


def ints(values):
    """The whole numbers of `values`, in C order."""
    return " ".join(str(int(v)) for v in np.ravel(values))


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def value(quantity):
    """A property's numbers, without a unit."""
    return np.asarray(getattr(quantity, "value", quantity), dtype=float)


def blend(rng):
    """A random image of two to eight overlapping Gaussian sources, and its sky."""
    rows = int(rng.integers(8, 41))
    columns = int(rng.integers(8, 41))
    y, x = np.mgrid[0:rows, 0:columns]
    sky = float(rng.choice([rng.uniform(0.5, 3), rng.uniform(-3, -0.5)]))
    data = rng.normal(sky, rng.uniform(0.01, 0.5), (rows, columns))
    for _ in range(int(rng.integers(2, 9))):
        x0 = rng.uniform(-1, columns)
        y0 = rng.uniform(-1, rows)
        sigma = rng.uniform(0.6, 4)
        flux = rng.uniform(1, 80)
        data = data + flux * np.exp(-((x - x0) ** 2 + (y - y0) ** 2) / (2 * sigma * sigma))
    return np.round(data, 3), round(sky + float(rng.uniform(0.5, 3)), 3)


def box_mean(data):
    """The 3 by 3 box mean of `data`, edges repeated, NaN and infinities kept."""
    padded = np.pad(data, 1, mode="edge")
    rows, columns = data.shape
    total = np.zeros(data.shape)
    for dy in range(3):
        for dx in range(3):
            total = total + padded[dy:dy + rows, dx:dx + columns]
    return total / 9.0


def catalog_case(rng, extra):
    """One case's lines; `extra` draws the settings of `make_cutouts`."""
    while True:
        data, threshold = blend(rng)
        n_pixels = int(rng.integers(2, 6))
        segm = detect_sources(data, threshold, n_pixels)
        if segm is not None:
            break
    deblended = "None"
    if rng.random() < 0.5:
        detected = ints(segm.data)
        segm = deblend_sources(data, segm, n_pixels)
        deblended = f"{n_pixels} | {detected} |"
    rows, columns = data.shape
    if rng.random() < 0.3:
        for _ in range(int(rng.integers(1, 4))):
            # The value is drawn before the place, as Python evaluates an assignment.
            bad = rng.choice([np.nan, np.inf])
            row = rng.integers(rows)
            column = rng.integers(columns)
            if deblended != "None":
                deblended += f" {row},{column},{float(data[row, column])!r}"
            data[row, column] = bad
    mask = None
    if rng.random() < 0.3:
        mask = rng.random(data.shape) < 0.1
        if rng.random() < 0.34:
            mask |= segm.data == int(rng.choice(segm.labels))
    y, x = np.mgrid[0:rows, 0:columns]
    error = None
    if rng.random() < 0.6:
        error = 0.05 + 0.01 * y + 0.002 * x
        if rng.random() < 0.1:
            error[rng.integers(rows), rng.integers(columns)] = np.nan
    background = None
    if rng.random() < 0.4:
        background = 0.5 + 0.01 * y - 0.003 * x
    convolved = None
    if rng.random() < 0.4:
        convolved = box_mean(data)
    width = int(rng.choice([0, 0, int(rng.integers(1, 9))]))
    method = str(rng.choice(["correct", "correct", "mask", "none"]))
    kron_params = [2.5, 1.4, 0.0]
    if rng.random() < 0.5:
        kron_params = [round(float(rng.uniform(1, 3)), 2), round(float(rng.uniform(0.5, 2)), 2)]
        if rng.random() < 0.5:
            kron_params.append(round(float(rng.uniform(0, 4)), 2))
    radius = round(float(rng.uniform(0.5, 8)), 2)
    fraction = round(float(rng.uniform(0.05, 1)), 2)
    other = [round(float(rng.uniform(1, 3)), 2), round(float(rng.uniform(0.5, 2)), 2),
             round(float(rng.uniform(0, 4)), 2)]
    catalog = SourceCatalog(data, segm, convolved_data=convolved, error=error, mask=mask,
                            background=background, local_bkg_width=width,
                            aperture_mask_method=method, kron_params=kron_params)
    lines = [f"catalog {rows} {columns}", floats(data), ints(segm.data), deblended,
             "None" if mask is None else ints(mask),
             f"{width} {int(error is not None)} {int(background is not None)} "
             f"{int(convolved is not None)} {method} "
             f"{','.join(repr(v) for v in kron_params)} {radius!r} {fraction!r} "
             f"{','.join(repr(v) for v in other)}",
             "None" if convolved is None else floats(convolved),
             "None" if error is None else floats(error),
             f"quad_partial {ints(partial_boxes(catalog))}"]
    for name in QUANTITIES:
        lines.append(f"{name} {floats(value(getattr(catalog, name)))}")
    flux, flux_err = catalog.circular_photometry(radius)
    kron_flux, kron_flux_err = catalog.kron_photometry(other)
    results = [flux, flux_err, catalog.flux_radius(0.5), catalog.flux_radius(fraction),
               kron_flux, kron_flux_err]
    for name, found in zip(METHODS, results):
        lines.append(f"{name} {floats(value(found))}")
    lines += cutout_lines(catalog, extra)
    if extra.random() < 0.5:
        lines += detection_lines(catalog, data, segm, (radius, fraction, other), lines[8], extra)
    return lines


def detection_lines(detection, data, segm, settings, partial, extra):
    """The lines of a catalog of another image of the same sources, made with `detection` as
    its detection catalog: its own local background width, aperture mask method and Kron
    parameters, which the detection catalog's replace; the image; its mask; its error image;
    the detection catalog's `partial` line; and the quantities, methods with the detection
    case's `settings` and cutouts, as for a catalog."""
    rows, columns = data.shape
    image = np.round(data * extra.uniform(0.3, 2.0) + extra.normal(0.0, 0.05, data.shape), 3)
    if extra.random() < 0.3:
        image[extra.integers(rows), extra.integers(columns)] = np.nan
    mask = None
    if extra.random() < 0.5:
        mask = extra.random(data.shape) < 0.1
        if extra.random() < 0.34:
            mask |= segm.data == int(extra.choice(segm.labels))
    error = None
    if extra.random() < 0.5:
        y, x = np.mgrid[0:rows, 0:columns]
        error = 0.03 + 0.02 * y + 0.001 * x
    width = int(extra.choice([0, int(extra.integers(1, 9))]))
    method = str(extra.choice(["correct", "mask", "none"]))
    kron_params = [round(float(extra.uniform(1, 3)), 2), round(float(extra.uniform(0.5, 2)), 2)]
    catalog = SourceCatalog(image, segm, error=error, mask=mask, local_bkg_width=width,
                            aperture_mask_method=method, kron_params=kron_params,
                            detection_catalog=detection)
    lines = [f"detection {width} {method} {','.join(repr(v) for v in kron_params)}",
             floats(image), "None" if mask is None else ints(mask),
             "None" if error is None else floats(error), partial]
    for name in QUANTITIES:
        lines.append(f"{name} {floats(value(getattr(catalog, name)))}")
    radius, fraction, other = settings
    flux, flux_err = catalog.circular_photometry(radius)
    kron_flux, kron_flux_err = catalog.kron_photometry(other)
    results = [flux, flux_err, catalog.flux_radius(0.5), catalog.flux_radius(fraction),
               kron_flux, kron_flux_err]
    for name, found in zip(METHODS, results):
        lines.append(f"{name} {floats(value(found))}")
    return lines + cutout_lines(catalog, extra)


def cutout_lines(catalog, extra):
    """The lines of `CUTOUTS`, each source's cutout after another in row order, then those of
    `make_cutouts` with settings from `extra`."""
    masks = [cutout.mask for cutout in catalog.data_cutout_masked]
    lines = [f"cutout_mask {ints(np.concatenate([m.ravel() for m in masks]))}"]
    for name in CUTOUTS:
        cutouts = [c for c in getattr(catalog, name) if c is not None]
        flat = np.concatenate([np.ravel(c) for c in cutouts]) if cutouts else []
        lines.append(f"{name} {floats(flat)}".rstrip())
    shape = (int(extra.integers(1, 12)), int(extra.integers(1, 12)))
    mode = str(extra.choice(["partial", "trim"]))
    fill = float(extra.choice([np.nan, 0.0, -1.5]))
    cutouts = catalog.make_cutouts(shape, mode=mode, fill_value=fill)
    origins = []
    flat = []
    for cutout in cutouts:
        if cutout is None:
            origins += [np.nan] * 4
            continue
        origins += [cutout.shape[0], cutout.shape[1], *cutout.xyorigin]
        flat += list(np.ravel(cutout.data))
    settings = f"{shape[0]},{shape[1]},{mode},{fill!r}"
    lines.append(f"make_cutouts_origin:{settings} {floats(origins)}")
    lines.append(f"make_cutouts:{settings} {floats(flat)}".rstrip())
    return lines


def partial_boxes(catalog):
    """1 for each source whose quadratic fit drops a masked pixel, whose pseudo-inverse comes
    from LAPACK's SVD, which Baryon's matches to about 1e-15 rather than to the bit; else 0."""
    arrays = catalog._get_batch_arrays()
    status, _, _, _, fitted = batch_quad_boxes(
        arrays["data"], error=arrays["error"], mask=arrays["mask"], segm=arrays["segm"],
        compute_err=int(arrays["error"] is not None), **catalog._batch_bbox_args())
    return (status == 0) & ~np.all(fitted, axis=1)


def main():
    """Writes `catalog.txt`."""
    assert os.environ.get("NPY_DISABLE_CPU_FEATURES"), "turn off AVX-512 (see the docstring)"
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261226)
    extra = np.random.default_rng(20261227)
    lines = []
    for _ in range(60):
        lines += catalog_case(rng, extra)
    (HERE / "catalog.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
