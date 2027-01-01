# Photutils' example images and noise

`photutils.datasets` is the first module of Photutils-Baryon, the port of Photutils 3.1.1 to
Baryon (roadmap 4.7.2). It makes the images Photutils' documentation and tests are written
against, and noise to add to any image. Every name and argument is Photutils'.

```python
from photutils.datasets import apply_poisson_noise, make_100gaussians_image, make_noise_image


def main() -> Raises[None, ValueError]:
    model = make_100gaussians_image(noise=False)
    counts = apply_poisson_noise(model, seed=42)
    readout = make_noise_image((300, 500), distribution="gaussian", mean=0.0, stddev=3.0, seed=7)
    observed = counts + readout
    print(f"{observed.shape[0]} by {observed.shape[1]}, peak {model.max():.3f}")
```

[`synthetic_star_field.byn`](../examples/synthetic_star_field.byn) is the whole program, run in
CI.

## The functions

| Function | Gives |
| --- | --- |
| `make_4gaussians_image(noise=True)` | A 100 by 200 `Array[f64, 2]`: four Gaussian sources on a background of 5, with normal noise of standard deviation 5 when `noise` is true |
| `make_100gaussians_image(noise=True)` | A 300 by 500 image of a hundred Gaussian sources on a background of 5, with normal noise of standard deviation 2 when `noise` is true |
| `make_noise_image(shape, distribution="gaussian", mean=None, stddev=None, seed=None)` | An image of `shape`, a `(rows, columns)` tuple, of normal noise of mean `mean` and standard deviation `stddev`, or with `distribution="poisson"` Poisson counts of mean `mean` |
| `apply_poisson_noise(data, seed=None)` | A new image whose every pixel is a Poisson count with the pixel of `data` as its mean |

The same `seed` gives the same image on every run and every machine; with no seed, each call
differs. The example images' noise is drawn with a fixed seed, so they too are the same on
every call.

`make_noise_image` raises `ValueError` with Photutils' message when `mean` is missing, when
`stddev` is missing for Gaussian noise, or for a distribution other than the two.
`apply_poisson_noise` raises it when a pixel is negative, NaN or infinite.

Cost: an example image takes one pass over each source's box, and noise one pass over the
image.

## A world coordinate system

`make_wcs(shape, galactic=False)` is a simple celestial
[world coordinate system](astrobaryon-wcs.md) for an image of `shape`, `(rows, columns)`, as
Photutils makes it for its examples: a gnomonic (`TAN`) projection of 0.1 arcseconds a pixel,
turned 60 degrees, with reference pixel `(columns / 2, rows / 2)` (1-based, as in FITS) at
`(197.8925, -1.36555556)` degrees, in ICRS, or as Galactic longitude and latitude with
`galactic=True`. It gives the sky apertures, the catalog's sky properties and the pixel areas
something to work through.

```python
from photutils.datasets import make_wcs


def main() -> Raises[None, ValueError]:
    w = make_wcs((100, 100))
    print(w.wcs.crpix)
    sky = w.pixel_to_world(42.0, 57.0)
    print(f"({sky.ra.degree:.8f}, {sky.dec.degree:.8f})")
    galactic = make_wcs((80, 120), galactic=True).pixel_to_world(10.0, 20.0)
    print(f"({galactic.l.degree:.8f}, {galactic.b.degree:.8f})")
```

It prints, as Photutils does:

```text
[50. 50.]
(197.89278975, -1.36561284)
(197.89272355, -1.36699821)
```

## Simulated images

`make_model_image` draws a [model](astrobaryon-modeling.md) once for each row of a table of its
parameters, with known truth to test a measurement against. A table is a `dict` that holds an
`Array[f64, 1]` under each parameter's name; a parameter without a column keeps the model's value.

```python
from astrobaryon.modeling.models import Gaussian2D
from photutils.datasets import make_model_image, make_noise_image, params_table_to_models


def main() -> Raises[None, ValueError]:
    # Three galaxies, each a long Gaussian of its own size and turn.
    galaxies = {
        "x_mean": Array([20.0, 45.5, 61.2]), "y_mean": Array([12.0, 30.4, 8.7]),
        "amplitude": Array([90.0, 40.0, 60.0]), "x_stddev": Array([2.0, 4.0, 3.0]),
        "theta": Array([0.0, 0.8, 1.9]),
    }
    model = Gaussian2D(y_stddev=1.5)
    image = make_model_image(
        (40, 80), model, galaxies, model_shape=(31, 31), x_name="x_mean", y_name="y_mean",
        discretize_method="oversample",
    )
    print(f"{image.sum():.2f} counts, brightest {image.max():.3f}")
    for galaxy in params_table_to_models(galaxies, model):
        print(f"{galaxy.x_stddev.value:.1f} by {galaxy.y_stddev.value:.1f} pixels")
    seen = image + make_noise_image((40, 80), mean=10.0, stddev=2.0, seed=1)
    print(seen.shape)
```

It prints, as Photutils does:

```text
4897.52 counts, brightest 87.473
2.0 by 1.5 pixels
4.0 by 1.5 pixels
3.0 by 1.5 pixels
(40, 80)
```

The same program with Photutils:

```python
import numpy as np
from astropy.modeling.models import Gaussian2D
from astropy.table import QTable
from photutils.datasets import make_model_image, make_noise_image, params_table_to_models

# Three galaxies, each a long Gaussian of its own size and turn.
galaxies = QTable({
    "x_mean": [20.0, 45.5, 61.2], "y_mean": [12.0, 30.4, 8.7],
    "amplitude": [90.0, 40.0, 60.0], "x_stddev": [2.0, 4.0, 3.0],
    "theta": [0.0, 0.8, 1.9],
})
model = Gaussian2D(y_stddev=1.5)
image = make_model_image(
    (40, 80), model, galaxies, model_shape=(31, 31), x_name="x_mean", y_name="y_mean",
    discretize_method="oversample",
)
print(f"{image.sum():.2f} counts, brightest {image.max():.3f}")
for galaxy in params_table_to_models(galaxies, model):
    print(f"{galaxy.x_stddev.value:.1f} by {galaxy.y_stddev.value:.1f} pixels")
seen = image + make_noise_image((40, 80), mean=10.0, stddev=2.0, seed=1)
print(seen.shape)
```

| Function | Gives |
| --- | --- |
| `make_model_image(shape, model, params_table)` | The image, each source drawn on its own [box](#the-box-of-each-source), cut at the image's edges. `x_name` and `y_name` name the model's place, `"x_0"` and `"y_0"` unless given; `params_map={"amplitude": "peak"}` reads a parameter from a column of another name; a column `local_bkg` is a level added over each box, and where boxes overlap [the mean of theirs](photutils-coverage.md#faults-fixed-in-photutils-320) |
| `make_model_params(shape, n_sources, ranges)` | A table of sources at random places, at least `min_separation` pixels apart, 1 unless given, and `border_size` pixels, one number or `(rows, columns)`, from the edges, with a column for each name in `ranges`, such as `{"flux": (100.0, 500.0)}`, drawn evenly between its limits |
| `make_random_models_table(n_sources, param_ranges)` | A table of values drawn evenly between the limits of each name, places included |
| `params_table_to_models(params_table, model)` | A list with a copy of the model for each source |

`discretize_method` says what a pixel is: the model at its centre (`"center"`), the mean at its
four corners (`"interp"`), the mean over `discretize_oversample` points along each side, 10
unless given (`"oversample"`), or the model integrated over the pixel (`"integrate"`). A source only
a few pixels wide needs `"oversample"` or `"integrate"`; a `...PRF` model is already the mean over a
pixel, so leave it at `"center"`. A source with a value that is NaN or infinite is left out. The
cost is one evaluation of the model for each point of each box, on every core.

`"integrate"` gives every pixel's true flux, to 1.49e-8, at 441 evaluations a pixel and more where
the model has an edge: 1,000 Moffat sources in boxes of 25 by 25 pixels take 2.8 s on 4 cores,
against 0.6 s for `"oversample"`. Photutils integrates one pixel after another through SciPy, about
25 ms each, hours for the same image.

### The box of each source

| Form | The box |
| --- | --- |
| `make_model_image(shape, model, params_table)` | Each source's own bounding box, from its own widths: `Gaussian2D`, `Box2D`, the models of [`photutils.psf`](photutils-psf.md) and any model of yours with the trait `Bounded2DModel` |
| `make_model_image(..., bbox_factor=3.0)` | The bounding box out to 3 standard deviations, 5.5 unless given: `Gaussian2D`, and models with the trait `Scaled2DModel` |
| `make_model_image(..., model_shape=(25, 25))` | One box, `(rows, columns)`, for every source |
| `make_model_image(..., model_shapes=[(25, 25), (9, 11)])` | A box for each source, in the order of the table |

`Moffat2D`, `Sersic2D` and `AiryDisk2D` have no bounding box, in AstroPy too, as their light has no
clear end; they need `model_shape` or `model_shapes`, and leaving both out is a compile error.

A box is centred on its source, so for a model whose light lies to one side of its place, such as
an `ImagePSF` with an `origin` near a corner, it is as large as it takes to hold the whole model.

```python
from astrobaryon.modeling.models import Gaussian2D
from photutils.datasets import make_model_image


def main() -> Raises[None, ValueError]:
    # A faint wide galaxy and a bright narrow star, each on a box of its own.
    sources = {
        "x_mean": Array([40.0, 100.0]), "y_mean": Array([40.0, 60.0]),
        "amplitude": Array([5.0, 900.0]), "x_stddev": Array([9.0, 1.2]),
        "y_stddev": Array([5.0, 1.2]),
    }
    image = make_model_image((90, 130), Gaussian2D(), sources, x_name="x_mean", y_name="y_mean")
    print(f"{image.sum():.3f}")
    near = make_model_image(
        (90, 130), Gaussian2D(), sources, x_name="x_mean", y_name="y_mean", bbox_factor=2.0,
        discretize_method="integrate",
    )
    print(f"{near.sum():.3f}")
```

It prints `9556.720` and `8834.197`, as Photutils does.

For stars, `photutils.psf` has it in one step, which takes the box from the model:

```python
from photutils.psf import CircularGaussianPRF, make_psf_model_image


def main() -> Raises[None, ValueError]:
    model = CircularGaussianPRF(fwhm=2.7)
    image, truth = make_psf_model_image(
        (500, 500), model, 200, {"flux": (500.0, 5000.0)}, min_separation=12.0
    )
    print(image.shape, len(truth["x_0"]), len(truth["flux"]))
```

When no more sources fit, the table has fewer than asked, with an `AstropyUserWarning`. The same
`seed`, 0 unless given, gives the same sources; `seed=None` gives others on each call.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.datasets import make_4gaussians_image` | The same | None |
| `make_4gaussians_image(noise=False)`, `make_100gaussians_image(noise=False)` | The same | None: the same image to within 1e-14 |
| `make_4gaussians_image()`, `make_100gaussians_image()` | The same | None: the same noise too |
| `make_noise_image((100, 200), distribution="gaussian", mean=5.0, stddev=2.0, seed=1)` | The same | None: the same numbers for a seed |
| `make_noise_image(..., distribution="poisson", mean=5.0)` | The same | The same counts as `f64`, where Photutils gives integers |
| `apply_poisson_noise(data, seed=1)` | The same | The same counts for a seed; `data` is an `Array[f64, 2]` |
| `make_wcs(shape, galactic=False)` | The same | None |
| `QTable({"x_0": x, "flux": flux})` for the functions below | `{"x_0": x, "flux": flux}` | A `dict` of arrays, without units; tables made at random have no `id` column |
| `make_model_image(shape, model, table)` | `make_model_image(shape, model, params_table)`, with `model_shape=` or `bbox_factor=` as in Photutils | `model_shape` is a pair; `bbox_factor` with a model whose box takes none is a compile error, where Photutils ignores it; no `progress_bar` |
| A column `model_shape` in the table | `model_shapes=[(25, 25), (9, 11)]` | A `dict` of numbers cannot hold pairs |
| `make_model_params(shape, n, flux=(100, 500))` | `make_model_params(shape, n, {"flux": (100.0, 500.0)})` | The ranges in a `dict`; the same sources for a seed |
| `make_random_models_table(n, ranges)` | The same | None: the same numbers for a seed |
| `params_table_to_models(table, model)` | `params_table_to_models(params_table, model)` | A `name` column is not read |
| `make_psf_model_image(shape, model, n, flux=(100, 500))` of `photutils.psf` | `make_psf_model_image(shape, model, n, {"flux": (100.0, 500.0)})` | As for `make_model_params` |
| `load_spitzer_image`, `load_star_image` and the other loaders, `get_path` | Not provided | They download files whose licences do not allow copying; use the generated images |
| `make_gwcs` | Not provided | It waits for a GWCS library: GWCS is a different standard from FITS WCS (roadmap 4.7.66) |

**A seed gives Photutils' own numbers.** The noise, the random sources and their separations are
drawn by NumPy's `default_rng(seed)`, as in Photutils ([random numbers](random-numbers.md)), so a
noisy image and everything measured on it can be compared with Photutils' to the digit. Baryon
1.0.0 brought this: before it, a seed gave other draws of the same distribution.

[Photutils-Baryon coverage](photutils-coverage.md) lists every one of Photutils' public names
and what Baryon has for it.

## Side by side with Photutils

```python
# Photutils
from photutils.datasets import make_100gaussians_image

image = make_100gaussians_image(noise=False)
print(image.shape, f"{image.max():.3f}", f"{(image - 5.0).sum():.3f}")
```

```python
# Photutils-Baryon
from photutils.datasets import make_100gaussians_image


def main():
    image = make_100gaussians_image(noise=False)
    print(image.shape[0], image.shape[1], f"{image.max():.3f}", f"{(image - 5.0).sum():.3f}")
```

Both print a 300 by 500 image, a peak of 111.399 and a flux of 76315.909 above the background.

## Validation

`crates/driver/tests/build/photutils.rs` checks the noiseless images against Photutils 3.1.1:
the sum of every row and every column of both images and every 97th pixel, 2,854 values that
`tests/fixtures/photutils/record.py` recorded with Photutils running on Baryon's
[correctly rounded functions](array-functions.md#correct-rounding). Every pixel and every row's sum
agrees to the last bit. Each column's sum agrees to within 1e-14 of the recorded value or of 1,
whichever is larger, as NumPy adds a column's values in another order. An ordinary Photutils' `exp`
can round a pixel's last bit differently.

The noise is checked for its distribution: the mean and standard deviation of 200,000 normal
draws, the mean and variance of 200,000 Poisson counts at seven means from 0 to 400 across both
of NumPy's methods, that the same seed repeats and another does not, and Photutils' four error
messages. `tests/fixtures/photutils/seeded.byn` then prints noise, noisy images, random sources and
random tables for several seeds, and every digit is what Photutils 3.1.1 prints.

`tests/build/photutils_model_images.rs` checks 12 images that
`tests/fixtures/model_images/record.py` recorded with Photutils 3.2.0, of five models, each way of
making a pixel and of choosing the boxes, sources off the edges and with missing values, and columns under other names:
every pixel agrees to 1e-14 of the largest. The random tables are checked for their limits,
separations and seeds, and the messages of the errors are Photutils'.
