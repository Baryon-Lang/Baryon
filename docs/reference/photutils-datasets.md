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

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.datasets import make_4gaussians_image` | The same | None |
| `make_4gaussians_image(noise=False)`, `make_100gaussians_image(noise=False)` | The same | None: the same image to within 1e-14 |
| `make_4gaussians_image()`, `make_100gaussians_image()` | The same | Other noise of the same distribution (below) |
| `make_noise_image((100, 200), distribution="gaussian", mean=5.0, stddev=2.0, seed=1)` | The same | Other draws of the same distribution |
| `make_noise_image(..., distribution="poisson", mean=5.0)` | The same | Counts come back as `f64`, where Photutils gives integers |
| `apply_poisson_noise(data, seed=1)` | The same | Other draws; `data` is an `Array[f64, 2]` |
| `make_wcs(shape, galactic=False)` | The same | None |
| `make_model_image`, `make_model_params`, `make_random_models_table`, `params_table_to_models` | Not yet built | They wait for the 2-D models of row 4.2.7.1 |
| `load_spitzer_image`, `load_star_image` and the other loaders, `get_path` | Not provided | They download files whose licences do not allow copying; use the generated images |
| `make_gwcs` | Not provided | GWCS is a different standard from FITS WCS |

**The noise is not Photutils' noise.** Photutils draws from NumPy's `default_rng(seed)`, a PCG64
generator; Baryon draws from its own `Philox` ([random numbers](array-functions.md#random-numbers)),
normal numbers by Marsaglia's polar method and Poisson counts by NumPy's own two methods. A
seed gives the same distribution in both, not the same numbers, so a statistic of a noisy image
agrees with Photutils' to within its noise, not to the digit. To compare a result with
Photutils' to the digit, run both on the noiseless image.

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
messages.

## Not built yet

- The model-image functions, as the table says.
- Noise that is Photutils' own number for number, which needs NumPy's PCG64 generator and its
  normal and Poisson samplers ported.
