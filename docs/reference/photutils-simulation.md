# Photutils' simulated images

`photutils.simulation` makes images of random stars and galaxies, with their true places and fluxes,
to test a measurement on. It is Photutils-Baryon's port of the subpackage that Photutils 3.2.0
added (roadmap 4.7.81). Random numbers come from NumPy's `default_rng(rng)` in Photutils' order, so
a seed gives Photutils' sources. The simulations are simple: they stand for no real telescope or
detector.

This makes a field of stars and blurred galaxies on a sky of 5, and looks for them:

```python
from photutils.detection import DAOStarFinder
from photutils.psf import CircularGaussianPRF
from photutils.simulation import (
    PowerLaw, SersicSource, make_galaxy_sources, make_gaussian_noise, make_image,
    make_random_image,
)


def main() -> Raises[None, ValueError | RuntimeError]:
    shape = (200, 300)
    star = CircularGaussianPRF(fwhm=2.5)
    stars, table = make_random_image(
        shape, star, 40, params={"flux": PowerLaw(500.0, 1e4, index=-2.0)}, min_separation=12.0,
        rng=1,
    )
    galaxies = make_galaxy_sources(25, shape=shape, rng=2)
    image = 5.0 + stars + make_image(shape, SersicSource(), galaxies, psf_model=star)
    image += make_gaussian_noise(shape, sigma=1.0, rng=3)
    found = DAOStarFinder(threshold=8.0, fwhm=2.5)(image - 5.0)
    print(f"{len(table['flux'])} stars from {table['flux'].min():.0f} to {table['flux'].max():.0f}")
    print(f"{len(galaxies['n'])} galaxies, {(galaxies['n'] == 4.0).sum()} of them elliptical")
    print(f"brightest pixel {image.max():.1f}")
    if found is not None:
        print(f"{len(found)} sources found")
```

It prints

```text
40 stars from 503 to 6466
25 galaxies, 5 of them elliptical
brightest pixel 778.4
55 sources found
```

## The parts

| Form | Gives |
| --- | --- |
| `make_sources(n_sources, *, shape=None, params={}, density=None, min_separation=0.0, border=(0, 0), rng=None)` | A table of random sources: places under `"x"` and `"y"`, and a column for each distribution of `params` |
| `make_galaxy_sources(n_sources, *, shape=None, flux=None, density=None, min_separation=0.0, border=(0, 0), rng=None)` | The same for `SersicSource`: brighter galaxies are larger, and one in five is elliptical |
| `make_image(shape, model, sources, *, oversample=None, x_name=None, y_name=None, column_map=None)` | The image: `model` drawn for each row of the table |
| `make_image(..., psf_model=star)` | Every source blurred by a star's image |
| `make_image(..., model_shape=(rows, columns))` | Every source drawn on that many pixels, not on its bounding box; with or without `psf_model` |
| `make_random_image(shape, model, n_sources, *, params=None, density=None, x_name=None, y_name=None, model_shape=None, min_separation=0.0, border=None, rng=None)` | `make_sources`, then `make_image`: the image and the table |
| `make_galaxy_image(shape, psf_model, n_sources, *, rng=None)` | `make_galaxy_sources`, then `make_image`: the image and the table |
| `make_source_models(model, sources, *, x_name=None, y_name=None, column_map=None)` | A list of models, one for each source |
| `SersicSource(*, flux=1.0, x_0=0.0, y_0=0.0, r_eff=1.0, n=1.0, ellip=0.0, theta=0.0)` | A galaxy's Sersic profile by its total flux; `theta` in degrees, or an angle with a unit |
| `make_gaussian_noise(shape, *, sigma, mean=0.0, rng=None)` | Normal noise; `sigma` is one number or an image of them |
| `apply_poisson_noise(data, *, rng=None)` | Each pixel replaced by a Poisson number with that mean |
| `make_wcs(shape, *, sky_center=None, pixel_scale=0.1 * u.arcsec, position_angle=0.0 * u.deg)` | A celestial coordinate system with `sky_center` at the middle of the image |

A table is a `dict` with an array under each name, a row for each source. Read a column as
`table["flux"]`, and add one the same way: `table["y_fwhm"] = 2.0 * table["x_fwhm"]`.

### Distributions

| Form | Values |
| --- | --- |
| `Uniform(lower, upper)` | Each as likely as another |
| `LogUniform(lower, upper)` | Logarithms spread evenly, so magnitudes are too |
| `PowerLaw(lower, upper, index)` | A density proportional to `x**index` |
| `Normal(mean, sigma, *, lower=None, upper=None)` | Normal values, none outside the cuts |
| `LogNormal(median, sigma)` | Scattered about `median` by a factor of about `exp(sigma)` |

`distribution.sample(shape=100, rng=0)` draws 100 values and `distribution.sample(rng=0)` one.
`Distribution` is the type of any of the five:
`params: dict[str, Distribution] = {...}` names a dict that holds more than one kind.

### Random numbers

`rng` is a seed, which gives the same numbers each time, or None for others at each call.
`make_gaussian_noise` and `sample` with a `shape` also take a generator of `random.default_rng`,
which each goes on from where the last one left it. The other functions take a seed alone. For
Poisson noise from a shared generator, call its own `poisson`, which draws the numbers that
`apply_poisson_noise` with that generator draws in Photutils:

```python
from photutils.psf import CircularGaussianPRF
from photutils.simulation import (
    SersicSource, make_galaxy_sources, make_gaussian_noise, make_image,
)
from random import default_rng


def main() -> Raises[None, ValueError]:
    shape = (200, 300)
    galaxies = make_galaxy_sources(30, shape=shape, rng=0)
    image = make_image(shape, SersicSource(), galaxies, psf_model=CircularGaussianPRF(fwhm=2.5))
    rng = default_rng(1)
    image = rng.poisson(image + 4.0).astype(f64)
    image += make_gaussian_noise(shape, sigma=2.0, rng=rng)
    print(f"{image.mean():.6f}")
```

It prints

```text
4.488066
```

The first two steps are what `make_galaxy_image(shape, psf_model, 30, rng=0)` does.

### How a pixel is worked out

- A model drawn alone is taken at the pixel's centre. That is right for the models of
  `photutils.psf` that are averaged over the pixel already: those whose names end in `PRF`,
  `ImagePSF` and `GriddedPSFModel`. Those raise `ValueError` with `oversample` or `psf_model`, which
  would average them twice.
- With `oversample`, a pixel is the mean at that many points along each side, and the nine pixels
  around a source's centre are integrated. A `SersicSource` peaks too sharply for one point, so it
  is drawn with 5 unless told otherwise.
- With `psf_model`, one of those same seven, each source is sampled `oversample` times finer than the pixels, 5
  unless given, and convolved with the star's image at its own place. The flux and place of
  `psf_model` do not matter.

A galaxy has no edge, and is drawn on a square of ten half-light radii each way. A round one loses
0.3% of its flux outside it for an index of 2, and 3.9% for 4.

## What differs from Photutils

| Photutils 3.2.0 | Photutils-Baryon |
| --- | --- |
| A table is a `QTable` with an `id` column | A `dict` of arrays without one: a source's number is its row |
| `params` may hold a number or an array | Distributions alone. Set a number on the model, `GaussianPSF(x_fwhm=2.0)`, or add the column to the table |
| `params` may hold any object with `sample` or `rvs` | The five distributions. Add a column of other values to the table |
| `density` may be a model or a function | An image: `density = model(x, y)` on a grid gives one |
| `rng` may be a generator everywhere | In `make_gaussian_noise` and `sample`; elsewhere it is a seed: [random numbers](#random-numbers) |
| `border` and `shape` may be one number | A pair, `(rows, columns)` |
| A `model_shape` column sets each source's box | `model_shape=` is one box for all |
| `make_random_image` takes a model without a bounding box | Call `make_sources`, then `make_image` with `model_shape` |
| `oversample` or `psf_model` with a model averaged over the pixel raises `TypeError` | `ValueError`, with the same message, for the models of `photutils.psf`. Such a model of your own cannot be told apart and is averaged twice: leave both out |
| `psf_model` may be a model of your own marked as averaged over the pixel; another raises `TypeError` | The seven of `photutils.psf` alone; your own model is not supported there yet. Another raises `ValueError` |
| Models and columns with units | Numbers alone |
| `make_gwcs` | Not built: it waits for a GWCS library, which Baryon does not have (roadmap 4.7.66) |

[`photutils.datasets`](photutils-datasets.md) has older functions with the names `make_wcs` and
`apply_poisson_noise`. The two `make_wcs` differ: the older one has a fixed centre, half a pixel
from the middle of the image, as in Photutils.

## Agreement with Photutils

For the same seeds, sources, noise and Poisson counts are Photutils' to the last digit; truncated
normal values and the Sersic profile are within 1e-14 of themselves. Images of galaxies, blurred or
not, are within 1e-13 of the brightest pixel. The errors have Photutils' messages. All of this is
checked against 3.2.0 in CI.

Times in seconds on one core, release build, the median of three runs. The machine was shared, so
read them to about a fifth:

| Step | Photutils 3.2.0 | Photutils-Baryon |
| --- | --- | --- |
| 200 galaxies on 500 by 500 pixels | 0.47 | 0.20 |
| The same, blurred by a star 2.5 pixels wide | 0.75 | 0.59 |
| 5,000 places at least 10 pixels apart | 0.05 | 0.001 |
| 5,000 stars on 2,000 by 2,000 pixels | 1.2 | 0.06 |

`make_image` shares the sources out between the cores; the result does not depend on how many.
