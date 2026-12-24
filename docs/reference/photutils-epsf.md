# Building an effective PSF from stars

An effective PSF, or ePSF, is a picture of the image one star makes, drawn finer than the
detector's pixels and measured from the stars of an image, for when no formula fits their shape. A
star's centre falls on a different part of a pixel each time, so many stars together show the
shape between the pixels. `photutils.psf` of Photutils-Baryon builds one as Photutils 3.1.1 does,
after Anderson and King (2000) and Anderson (2016) (roadmap 4.7.12): `extract_stars` cuts the
stars out, `EPSFBuilder` makes the model, and [`PSFPhotometry`](photutils-psf-photometry.md)
measures an image with it.

```python
from astrobaryon.modeling.fitting import NonFiniteValueError
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, EPSFBuilder, PSFInitParams, PSFPhotometry
from photutils.psf import extract_stars


def main() -> Raises[None, RuntimeError | ValueError | NonFiniteValueError]:
    # 36 stars whose places fall on the pixels in different ways.
    image: Array[f64, 2] = Array.zeros((190, 190))
    for k in range(36):
        x = f64(20 + 30 * (k % 6)) + 0.37 * f64(k % 5 - 2)
        y = f64(20 + 30 * (k // 6)) + 0.29 * f64(k % 4 - 1)
        star = CircularGaussianPRF(flux=f64(3000 + 100 * k), x_0=x, y_0=y, fwhm=2.4)
        for i in range(190):
            for j in range(190):
                image[i, j] += star(f64(j), f64(i))
    for i in range(190):
        for j in range(190):
            image[i, j] += 0.5 * f64((7 * i + 3 * j + i * j) % 11 - 5)  # stands in for noise

    found = DAOStarFinder(20.0, 2.4)(image)
    if found is None:
        return
    places = PSFInitParams(found["x_centroid"].copy(), found["y_centroid"].copy())
    stars = extract_stars(image, places, size=25)
    result = EPSFBuilder(oversampling=4)(stars)
    rows, columns = result.epsf.shape
    print(f"{stars.n_stars} stars, a model of {rows} by {columns}")
    print(f"settled: {result.converged}, after {result.iterations} passes")
    centre = result.fitted_stars[0].center
    print(f"first star at ({centre[0]:.2f}, {centre[1]:.2f})")
    truth = CircularGaussianPRF(flux=1.0, fwhm=2.4)
    print(f"middle of the model {result.epsf(0.0, 0.0):.3f}, of a star {truth(0.0, 0.0):.3f}")

    photometry = PSFPhotometry(result.epsf, (5, 5), aperture_radius=4.0)
    table = photometry(image, init_params=places)
    if table is not None:
        for row in table.head(3).itertuples():
            print(f"{row.id}: ({row.x_fit:.2f}, {row.y_fit:.2f}) flux {row.flux_fit:.0f}")
```

It prints, as Photutils does:

```text
36 stars, a model of 101 by 101
settled: True, after 10 passes
first star at (19.26, 19.71)
middle of the model 0.145, of a star 0.142
1: (19.26, 19.71) flux 2907
2: (49.63, 20.00) flux 2989
3: (79.99, 20.30) flux 3107
```

The same program with Photutils:

```python
import numpy as np
from astropy.table import Table
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF, EPSFBuilder, PSFPhotometry, extract_stars

# 36 stars whose places fall on the pixels in different ways.
i, j = np.mgrid[:190, :190]
image = np.zeros((190, 190))
for k in range(36):
    x = 20 + 30 * (k % 6) + 0.37 * (k % 5 - 2)
    y = 20 + 30 * (k // 6) + 0.29 * (k % 4 - 1)
    image += CircularGaussianPRF(flux=3000 + 100 * k, x_0=x, y_0=y, fwhm=2.4)(j, i)
image += 0.5 * ((7 * i + 3 * j + i * j) % 11 - 5)  # stands in for noise

found = DAOStarFinder(20.0, 2.4)(image)
places = Table({"x": found["x_centroid"], "y": found["y_centroid"]})
stars = extract_stars(image, places, size=25)
result = EPSFBuilder(oversampling=4, progress_bar=False)(stars)
rows, columns = result.epsf.shape
print(f"{len(stars)} stars, a model of {rows} by {columns}")
print(f"settled: {result.converged}, after {result.iterations} passes")
x, y = result.fitted_stars[0].center
print(f"first star at ({x:.2f}, {y:.2f})")
truth = CircularGaussianPRF(flux=1.0, fwhm=2.4)
print(f"middle of the model {result.epsf(0.0, 0.0):.3f}, of a star {truth(0.0, 0.0):.3f}")

photometry = PSFPhotometry(result.epsf, (5, 5), aperture_radius=4.0)
for star in photometry(image, init_params=places)[:3]:
    print(f"{star['id']}: ({star['x_fit']:.2f}, {star['y_fit']:.2f}) flux {star['flux_fit']:.0f}")
```

## Choosing the stars

Use bright stars that stand alone, with the sky already subtracted: whatever else is in a cutout
goes into the model. They should fall on the pixels in every way, which takes some 25 stars or
more at 4 times oversampling. With fewer, parts of the model are guessed from what surrounds them.

`extract_stars(data, catalogs, size=(11, 11))` cuts a box of `size`, `(rows, columns)` or one
number for both, odd, around each place. The box should hold the star's wings; 25 by 25 suits a star 3 pixels wide.

| `data` | `catalogs` | Result |
| --- | --- | --- |
| An array | A `PSFInitParams(x, y)`, of floats or the whole pixels of `find_peaks`, with `flux=` where you have it | The stars of one image, every pixel with the weight 1 |
| An `NDData` or `CCDData` | The same | Each pixel's weight is one over its standard deviation, and 0 where masked |
| A list of `CCDData` | A list with a `PSFInitParams` for each | The stars of several images, all different |
| A list of `CCDData`, each with a `wcs` | A `list[SkyCoord]`, one for each star | The same stars in every image, linked: each has one place on the sky and one flux |

A star is left out when its box leaves the image, its place or flux is not finite, or no pixel of
it is good. `not_extracted` lists which, by their places in the catalog.

The result, an `EPSFStars`, has `all_stars`, the list of `EPSFStar`; `n_stars`, which counts a
linked star once, and `n_all_stars`, which counts its images; and `center_flat`,
`cutout_center_flat` and `flux`, with a row or value for each image. `n_good_stars` counts those
that `EPSFBuilder` has not given up. `stars[0]` is its first `EPSFStar`, and `for star in stars:`
goes through `all_stars`. An `EPSFStar` has its `data`, `weights` and `mask`, its `flux`, its
`center` in the image, `cutout_center` in the box, and `id_label`, its number, or `None` without
one. After a build its `fit_status` says how its last fit ended: 0 when it found a place, 1 when the
box to fit left the cutout, 3 when the place found lay outside it, and 4 when the box had no good
pixel. `register_epsf(epsf)` draws the model at the star's place, and `compute_residual_image(epsf)`
gives the star less it. A star without a flux in the catalog has the sum of its box, with its masked
pixels filled from those around them.

## Building the model

`EPSFBuilder(...)` holds the settings; calling it on the stars builds. Each pass adds to the model
the median of what the stars differ from it by, smooths it, removes detail finer than the pixels
can show, centres it, scales it so that a star of flux 1 sums to 1, and fits it to each star for a
better place. Passes repeat until the places stop moving, then five more sharpen the model.

| Argument | What it is |
| --- | --- |
| `oversampling`, `oversampling_yx` | The model's pixels to one of the detector's along each axis, 4, or `(y, x)` where they differ |
| `shape` | The model's rows and columns; without it, enough to hold the cutouts |
| `smoothing_kernel`, `kernel` | `"auto"`, which suits the star's width, `"quartic"`, `"quadratic"` or `None`; or weights of your own |
| `alias_passband`, `passband` | `"auto"` or `None`; or the highest frequency kept, a share of the detector's own limit between 0 and 1 |
| `sigma_clip` | What drops outliers before each median: 3 sigma, 10 passes; `None` drops none |
| `recentering_func`, `recentering_boxsize`, `recentering_maxiters` | The centroid that centres the model, `"centroid_symmetry"`, `"centroid_com"` or `"centroid_quadratic"`, the box it reads, in detector pixels, and the most steps |
| `center_accuracy`, `converged_fraction` | The stars have settled when this share of them, 0.95, moves by less than this many pixels, 0.001 |
| `fit_shape`, `fit_box` | `"auto"`, twice the star's width, or `None` for whole cutouts; or a box `(rows, columns)` |
| `fitter_maxiters` | The most evaluations of a fit, 100 |
| `constrain_fluxes` | Whether the images of a linked star share one flux |
| `maxiters`, `refinement_iters` | The most passes until the places settle, 10, and those that sharpen the model, 5 |
| `wing_smoothing` | Whether the faint wings are smoothed at the end |

`builder(stars, epsf=model)` starts from a model you have. The result has:

| Field | What it holds |
| --- | --- |
| `epsf` | The model, an [`ImagePSF`](photutils-psf.md#models-from-images), ready for `PSFPhotometry` |
| `fitted_stars` | The stars with their fitted places and fluxes; those you gave are unchanged |
| `iterations`, `converged` | The passes until the places settled, and whether they had by the end |
| `final_center_accuracy`, `final_converged_fraction` | How far the last pass moved a star, in pixels, and the share that had settled |
| `excluded_star_indices`, `n_excluded_stars` | The stars whose fits failed from the fourth pass on and that were given up |
| `iteration_info`, `iteration_epsfs` | A table with a row for each pass, a `DataFrame[EPSFIteration]`, and the model after each |
| `initial_epsf` | The image the build started from, or `None` for nothing |
| `smoothing_kernel`, `fit_shape` | The weights and box last used, whether chosen or given |
| `center_asymmetry` | How far the model's centre of mass is from its centre of symmetry, in pixels, or `None` where it cannot be measured |
| `nonuniform_phases` | Whether the fitted places crowd on one part of a pixel, a sign that they are wrong; judged for 32 stars or more |

The columns of `iteration_info` are `iteration`, from 1; `stage`, `"build"` or `"refine"`;
`converged` and `converged_fraction`; `max_center_shift`, how far the star that moved most did, less
what all moved together, `common_center_shift`, both in pixels; `n_fit_failed`; and
`max_epsf_change`, the model's largest change as a share of its last peak.

`result.plot_iterations()` gives a [figure](plotting.md#grids-of-plots) to save, a row for each
pass: the model on a logarithmic scale, and its change from the pass before as a share of the last
pass's peak. A good build's changes shrink until they are noise. `iterations=[1, 5]` draws only
those passes, and `show_smoothed` says whether a model smoothed after the last pass gets a row.

A star's image that changes across the detector needs a model for each part of it: build one from
the stars of each part and give their images to
[`GriddedPSFModel`](photutils-psf.md#models-from-images).

## From a finely drawn PSF

`make_epsf_from_psf(data, oversampling=4)` turns a PSF, such as an optical model's, into an ePSF
by averaging it over a detector pixel around each of its points, which `ImagePSF` expects. An
array of three dimensions is a list of PSFs. `midpoints=True` puts the results between the points,
which gives an even side its centre.

## How gaps are filled

Pixels of the model that no star reached, and a star's masked pixels when its flux is summed, are
filled by a smooth surface over triangles between the known pixels, SciPy's
`CloughTocher2DInterpolator`. On a grid many sets of triangles are equally good. SciPy's pick
depends on the order its points come in; Baryon's follows a fixed rule, that all the triangles
around one circle meet at its first pixel in reading order. The models then differ from stock
Photutils', without being nearer to the truth or farther from it. In 116 simulated fields of a
known star, with errors as shares of the model's peak:

| Stars | Error against the true star, median: Photutils | Photutils-Baryon's fill | Their difference, median | Largest |
| --- | --- | --- | --- | --- |
| 8 | 2.6e-3 | 2.6e-3 | 6e-5 | 2.0e-3 |
| 12 | 1.8e-3 | 1.8e-3 | 2e-5 | 1.2e-3 |
| 25 | 1.3e-3 | 1.3e-3 | 5e-6 | 7.5e-4 |
| 100 | 7e-4 | 7e-4 | 3e-6 | 7e-6 |
| 25, only 1.6 pixels wide | 3.6e-2 | 3.5e-2 | 1.9e-3 | 4.7e-3 |

In every field the difference was under 0.6 of Photutils' own error. An image turned by a quarter
gives a model that differs by amounts of the same size, in Photutils too.

## Cost

Each pass reads every pixel of every star and keeps 8 bytes for each star and pixel of the model
until the median is taken: 100 stars of 25 by 25 pixels at 4 times oversampling need 8 MB. The
fits and medians run on every core.

Building at 4 times oversampling from cutouts of 15 by 15 pixels, ten passes and five to sharpen, on
four cores, release build, Linux (Photutils 3.1.1 uses one):

| Stars | Photutils | Photutils-Baryon |
| --- | --- | --- |
| 25 | 1.4 to 1.8 s | 0.20 to 0.30 s |
| 100 | 3.5 to 4.3 s | 0.29 to 0.42 s |

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `extract_stars(NDData(image), table, size=25)` | `extract_stars(image, PSFInitParams(x, y), size=25)` | An array works too; a struct, not a table |
| One table with a `skycoord` column and several images | `extract_stars(images, places, flux=...)` | `places` is a `list[SkyCoord]`, one for each star |
| `stars[0]`, `len(stars)` | The same | They go by image: a star linked across three images counts three times, where Photutils counts it once, as `n_stars` does |
| `stars[2:5]`, `del stars[0]` | `EPSFStars([EPSFStar(star) for star in chosen])` | Make a new one of the stars wanted |
| `LinkedEPSFStar` | `EPSFStars.linked` and `EPSFStars.wcs` | The groups are lists of places in `all_stars` |
| `oversampling=(4, 2)` | `oversampling_yx=(4, 2)` | A setting that takes a word or a value is two arguments |
| `smoothing_kernel=weights`, `alias_passband=0.8`, `fit_shape=5` | `kernel=weights`, `passband=0.8`, `fit_box=(5, 5)` | The same |
| `recentering_func=` a function | Its name, of the three above | A function of your own is not taken |
| `fitter=`, `EPSFFitter` | Not taken | Always `TRFLSQFitter`, Photutils' default; `EPSFFitter` is deprecated |
| `grid_from_epsfs` | Not provided | Deprecated in Photutils 3.0: use `GriddedPSFModel` |
| `builder.build_epsf(stars, epsf=model)` | `builder(stars, epsf=model)` | The same |
| `iteration_info` | The same | Read it once: each read makes the table |
| `result.plot_iterations()` | The same | Its colorbars are ticked at even steps of color, its rows are 3.4 inches high instead of 2.6, and the converged fraction is in `iteration_info` alone |
| Photutils' warnings | The same `AstropyUserWarning`s | An empty `PSFInitParams` raises `ValueError` where Photutils warns and gives no stars. The results say the same: `not_extracted`, `excluded_star_indices`, `converged` and `nonuniform_phases` |
| `progress_bar` | Not taken | |

## Validation

`crates/driver/tests/build/photutils_epsf.rs` checks ten builds that
`tests/fixtures/epsf/record.py` recorded with Photutils 3.1.1: 8 and 25 stars, cutouts of 11 to 21
pixels, oversampling of 1 to 4 and by axis, every automatic setting chosen, given and turned off,
a starting model, stars given up, and stars linked between two images. The script gives Photutils
Baryon's choice of triangles (`one_triangulation.py`). Every model then agrees to 1e-8 of its peak
and every place to 1e-7 pixels. `make_epsf_from_psf` agrees to the last digit shown, Photutils'
error messages are checked too, and the example above prints what Photutils prints.
