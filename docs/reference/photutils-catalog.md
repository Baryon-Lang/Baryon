# Photutils' source catalog

`SourceCatalog`, in `photutils.segmentation`, is Photutils-Baryon's port of Photutils' source
catalog (roadmap 4.7.10), with what 3.2.0 adds to it. Given an image and a *segmentation image*, an
image of labels that says which pixels belong to which source (as
[`detect_sources`](photutils-segmentation.md) makes), it measures each source: its centroid, shape,
fluxes, background and quality flags. This page describes what it measures, how, what it costs, and
what differs from Photutils. What it leaves out is listed under [Not provided](#not-provided).
[Photutils-Baryon coverage](photutils-coverage.md) lists every public name of Photutils and what
Baryon has for it.

```python
from math import exp

from photutils.segmentation import SourceCatalog, detect_sources


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((40, 60))
    for i in range(40):
        for j in range(60):
            first = (f64(j) - 18.3) ** 2 / 8.0 + (f64(i) - 20.6) ** 2 / 3.0
            second = (f64(j) - 41.7) ** 2 / 4.0 + (f64(i) - 14.2) ** 2 / 4.0
            image[i, j] = 100.0 * exp(-first) + 60.0 * exp(-second)
    segm = detect_sources(image, 1.0, 5)
    if segm is None:
        return
    catalog = SourceCatalog(image, segm)
    x = catalog.x_centroid
    y = catalog.y_centroid
    a = catalog.semimajor_axis
    flux = catalog.kron_flux
    windowed = catalog.centroid_win
    half = catalog.flux_radius(0.5)
    for k in range(catalog.n_labels):
        print(
            f"source {catalog.labels[k]}: centroid ({x[k]:.3f}, {y[k]:.3f}), "
            + f"semimajor {a[k]:.3f}, Kron flux {flux[k]:.2f}"
        )
        print(
            f"  windowed ({windowed[k, 0]:.4f}, {windowed[k, 1]:.4f}), "
            + f"half-light radius {half[k]:.3f}"
        )
    table = catalog.to_table()
    print(f"orientation of source 2: {table.orientation[1]:.2f} degrees")
```

It prints, as Photutils does:

```text
source 1: centroid (41.702, 14.205), semimajor 1.368, Kron flux 750.90
  windowed (41.7000, 14.2000), half-light radius 1.695
source 2: centroid (18.293, 20.600), semimajor 1.951, Kron flux 1533.84
  windowed (18.3000, 20.6000), half-light radius 1.909
orientation of source 2: -0.06 degrees
```

The second source is twice as wide in `x` as in `y`, so its semimajor axis is the longer and its
orientation is near 0 degrees. The windowed centroids land on the sources' true centres, (41.7,
14.2) and (18.3, 20.6), closer than the isophotal centroids, which each neighbour's light pulls
a little.

## Making a catalog

`SourceCatalog(data, segmentation_image, ...)` measures every labelled source of
`segmentation_image` on `data`, which should already have its background subtracted. Its
keywords are Photutils':

| Keyword | Meaning | Default |
| --- | --- | --- |
| `convolved_data` | A smoothed copy of `data`; the centroid, moments and shape come from it | `data` |
| `error` | Each pixel's 1-sigma error, for the `_err` properties | None: they are NaN |
| `mask` | Pixels to leave out of every property | None |
| `background` | The background that was subtracted, for `background_sum`, `background_mean` and `background_centroid` | None: they are NaN |
| `local_bkg_width` | The width, in pixels, of the rectangular annulus about each source's box where a local background is measured; 0 for none | 0 |
| `aperture_mask_method` | How Kron and circular apertures treat other sources' pixels: `"correct"` replaces each with its mirror pixel, `"mask"` leaves it out, `"none"` keeps it | `"correct"` |
| `kron_params` | The Kron scale, the smallest Kron radius, and optionally the radius of the circle used where the Kron radius is undefined | `Array([2.5, 1.4, 0.0])` |
| `adaptive_max_iter`, `adaptive_max_shift`, `adaptive_max_moment` | When a fit of the [adaptive moments](#adaptive-moments) gives up: its most steps, how far its center may move along `x` or `y` in pixels, and its largest second moment in square pixels. By name only | 400, 15.0, 8000.0 |

NaN and infinite data are left out of every property, as if masked, and flagged. A catalog
measures each source once, however often a property is read: [Cost](#cost) says when.

`decode_segmentation_flags(flags)` turns a flag value, or a list or an array of them, into Photutils'
flag names, and `catalog.decode_flags()` decodes the catalog's own flags by label. With
`return_bit_values=True` the function gives the bits as numbers.

## Properties

Every property gives one value per source, in label order, as an array, even for a catalog of
one source. The names are Photutils':

| Group | Properties |
| --- | --- |
| Labels and boxes | `n_labels`, `label`, `labels`, `slices`, `bbox`, `bbox_xmin`, `bbox_xmax`, `bbox_ymin`, `bbox_ymax` |
| Centroids | `centroid`, `x_centroid`, `y_centroid`, `cutout_centroid`, `centroid_err`, `x_centroid_err`, `y_centroid_err`, `centroid_err_covariance`, `centroid_err_covariance_xy` |
| Windowed centroids | `centroid_win`, `x_centroid_win`, `y_centroid_win`, `cutout_centroid_win`, `centroid_win_err`, `x_centroid_win_err`, `y_centroid_win_err`, `centroid_win_err_covariance`, `centroid_win_err_covariance_xy`, `centroid_win_fallback` |
| Quadratic centroids | `centroid_quad`, `x_centroid_quad`, `y_centroid_quad`, `cutout_centroid_quad`, `centroid_quad_err`, `x_centroid_quad_err`, `y_centroid_quad_err`, `centroid_quad_err_covariance`, `centroid_quad_err_covariance_xy`, `centroid_quad_fallback` |
| [Adaptive moments](#adaptive-moments) | `centroid_adaptive`, `x_centroid_adaptive`, `y_centroid_adaptive`, `cutout_centroid_adaptive`, `covariance_adaptive`, `sigma_adaptive`, `semimajor_axis_adaptive`, `semiminor_axis_adaptive`, `orientation_adaptive`, `e1_adaptive`, `e2_adaptive`, `rho4_adaptive`, `flux_adaptive`, `flux_adaptive_err`, `masked_fraction_adaptive`, `centroid_adaptive_err`, `x_centroid_adaptive_err`, `y_centroid_adaptive_err`, `centroid_adaptive_err_covariance`, `centroid_adaptive_err_covariance_xy`, `adaptive_status`, `n_iter_adaptive` |
| Moments | `moments`, `moments_central` (4 x 4 per source; NaN without one good pixel) |
| Values | `min_value`, `max_value`, `min_value_index`, `max_value_index` and their `x`, `y` and `cutout_` forms |
| Fluxes | `segment_flux`, `segment_flux_err`, `segment_flux_area`, `kron_flux`, `kron_flux_err` |
| Background | `background_sum`, `background_mean`, `background_centroid`, `local_background` |
| Size | `segment_area`, `area`, `equivalent_radius`, `perimeter` |
| Shape | `covariance`, `covariance_eigvals`, `covariance_xx`, `covariance_yy`, `covariance_xy`, `semimajor_axis`, `semiminor_axis`, `fwhm`, `orientation`, `eccentricity`, `elongation`, `ellipticity`, `ellipse_cxx`, `ellipse_cxy`, `ellipse_cyy`, `gini` |
| Kron | `kron_radius_measured`, `kron_radius` |
| Quality | `flags` |
| Apertures | `kron_aperture`, `local_background_aperture`: [one per source](#the-sources-apertures) |
| Cutouts | `segment_cutout`, `data_cutout`, `conv_data_cutout`, `error_cutout`, `background_cutout`, `cutout_mask` |
| Sky, with `wcs=` | `sky_centroid`, `sky_centroid_icrs`, `sky_centroid_win`, `sky_centroid_quad`, `sky_centroid_err`, `sky_centroid_lon_err`, `sky_centroid_lat_err`, `sky_centroid_win_err`, `sky_centroid_win_lon_err`, `sky_centroid_win_lat_err`, `sky_centroid_quad_err`, `sky_centroid_quad_lon_err`, `sky_centroid_quad_lat_err`, `sky_centroid_err_covariance`, `sky_centroid_win_err_covariance`, `sky_centroid_quad_err_covariance` and the `_lon_lat` form of each, `sky_centroid_adaptive`, `sky_centroid_adaptive_err`, `sky_centroid_adaptive_lon_err`, `sky_centroid_adaptive_lat_err`, `sky_centroid_adaptive_err_covariance`, `sky_centroid_adaptive_err_covariance_lon_lat`, `sky_orientation_adaptive`, `sky_bbox_ll`, `sky_bbox_ul`, `sky_bbox_lr`, `sky_bbox_ur`, `sky_orientation` |

And these methods:

| Method | Gives |
| --- | --- |
| `kron_photometry(kron_params, *, aperture_mask_method=None)` | Each source's `(flux, flux_err)` in Kron apertures of other parameters |
| `circular_photometry(radius, *, centroid="isophotal", aperture_mask_method=None)` | Each source's `(flux, flux_err)` in a circle of `radius` pixels about its centroid, or [another one](#photometry-about-another-centroid) |
| `flux_radius(fraction)` | The radius of the circle about each centroid that holds `fraction` of its Kron flux |
| `make_kron_apertures(kron_params)`, `make_circular_apertures(radius, *, centroid="isophotal")` | [The apertures](#the-sources-apertures) those photometries measure in |
| `make_adaptive_apertures(*, scale=1.0)`, `plot_adaptive_apertures(*, ax, scale=1.0)` | The ellipse of each [adaptive fit](#adaptive-moments), `scale` standard deviations large, or its drawing |
| `plot_kron_apertures(*, ax, kron_params=None)`, `plot_circular_apertures(radius, ax)` | Draws them on a `byplot` axes |
| `to_table()` | A `DataFrame[CatalogRow]` of Photutils' default columns, one row per source; [other columns](#choosing-the-tables-columns) go in a `DataFrame` of your own |
| `decode_flags()` | Each label's flag names |
| `make_cutouts(shape)` | A `CutoutImage` about each centroid, or None |

How each is measured:

- **Centroid and shape.** The image moments of the convolved data's non-negative values over
  the source's pixels give the centroid, and the second central moments give the covariance,
  floored so that each eigenvalue is at least 1/12 square pixel, the variance of a position
  uniform over one pixel. The ellipse, `fwhm`, orientation and its other shape measures follow
  from the covariance.
- **Kron.** The Kron radius is the first moment of the data's radius within an ellipse six times
  the source's, scaled by `kron_params[0]`; the Kron flux is the sum, with exact pixel overlap,
  in the ellipse of that radius, less the local background.
- **Windowed centroid.** SExtractor's `XWIN_IMAGE`: the centroid weighted by a circular Gaussian
  whose FWHM is the half-light diameter, stepped by twice its offset until the step is below
  1e-4 pixel or 16 steps have passed. Where it wanders more than a pixel outside the source's
  ellipse, or its window has no positive flux, the source falls back to its isophotal centroid
  and `centroid_win_fallback` is true.
- **Quadratic centroid.** The peak of the quadratic least-squares fit to the 3 x 3 pixels about
  the source's brightest pixel. Where the fit has no maximum inside the box, or that
  pixel is on the box's edge, the source falls back to its isophotal centroid and its errors, and
  `centroid_quad_fallback` is true.
- **Local background.** The sigma-clipped (3 sigma, 20 passes) SExtractor background estimate of
  the annulus, left at 0 where fewer than 10 pixels remain.

### Cutouts

Each source's bounding box can be cut from the images the catalog holds: `segment_cutout` from
the segmentation image, `data_cutout`, `conv_data_cutout`, and `error_cutout` and
`background_cutout`, which hold None for each source when that image was not given. Photutils'
masked forms, `data_cutout_masked` and the rest, are each cutout with `cutout_mask`, which is
True outside the source's segment, where `mask` is True and where the data is NaN or infinite.
`make_cutouts(shape)` cuts a `CutoutImage` of `shape` about each source's centroid instead,
from the data or another `array` of its shape: in `"partial"` mode, the default, it keeps the
shape and puts `fill_value` off the image; in `"trim"` mode it is cut to the image. A source
whose centroid is not finite, or whose pixels are all masked, gets None.

```python
from math import nan

from photutils.segmentation import SegmentationImage, SourceCatalog


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((6, 8))
    labels: Array[int, 2] = Array.zeros((6, 8), int)
    for i in range(1, 4):
        for j in range(1, 4):
            image[i, j] = f64(10 - abs(i - 2) - abs(j - 2))
            labels[i, j] = 1
    for j in range(4, 7):
        image[3, j] = 5.0
        labels[3, j] = 2
    image[2, 2] = nan
    catalog = SourceCatalog(image, SegmentationImage(labels))
    print(catalog.segment_cutout[1])
    print(catalog.data_cutout[0])
    print(catalog.cutout_mask[0])
    for cutout in catalog.make_cutouts((3, 3), mode="partial", fill_value=-1.0):
        if cutout is not None:
            print(cutout.data, cutout.xyorigin)
```

It prints, as Photutils does:

```text
[[2 2 2]]
[[ 8.  9.  8.]
 [ 9. nan  9.]
 [ 8.  9.  8.]]
[[False False False]
 [False  True False]
 [False False False]]
[[ 8.  9.  8.]
 [ 9. nan  9.]
 [ 8.  9.  8.]] [1 1]
[[0. 0. 0.]
 [5. 5. 5.]
 [0. 0. 0.]] [4 2]
```

Each cutout is a copy, so changing it leaves the catalog as it was. The `make_cutouts` cutout
`xyorigin` is the image pixel `(x, y)` of its first pixel.

### Measuring at another catalog's sources

`SourceCatalog(data, segm, detection_catalog=detection)` measures `data` at the sources another
catalog of the same segmentation image found, as for photometry in one band at the sources of
another. As in Photutils, the centroids and their errors, the moments, the shape, `area`,
`perimeter` and the Kron radius are the detection catalog's, and so are its
`aperture_mask_method` and `kron_params`, which replace those given; the values, fluxes,
`gini`, backgrounds, local background and every photometry are measured on `data` in the detection
catalog's apertures. A source is wholly masked when this catalog's `mask` covers it. A detection
catalog of another segmentation image raises `ValueError`.

```python
from math import exp

from photutils.segmentation import SourceCatalog, detect_sources


def main() -> Raises[None, ValueError]:
    red: Array[f64, 2] = Array.zeros((30, 40))
    blue: Array[f64, 2] = Array.zeros((30, 40))
    for i in range(30):
        for j in range(40):
            first = ((f64(j) - 12.4) ** 2 + (f64(i) - 14.7) ** 2) / 6.0
            second = ((f64(j) - 28.1) ** 2 + (f64(i) - 11.2) ** 2) / 4.0
            red[i, j] = 80.0 * exp(-first) + 50.0 * exp(-second)
            blue[i, j] = 20.0 * exp(-first) + 45.0 * exp(-second) + 0.03 * f64(j % 3)
    segm = detect_sources(red, 1.0, 5)
    if segm is None:
        return
    detection = SourceCatalog(red, segm)
    catalog = SourceCatalog(blue, segm, detection_catalog=detection)
    for k in range(catalog.n_labels):
        print(
            f"source {catalog.labels[k]}: centroid ({catalog.x_centroid[k]:.3f}, "
            + f"{catalog.y_centroid[k]:.3f}), red {detection.kron_flux[k]:.2f}, "
            + f"blue {catalog.kron_flux[k]:.2f}"
        )
```

It prints, as Photutils does:

```text
source 1: centroid (28.098, 11.195), red 625.55, blue 565.11
source 2: centroid (12.400, 14.700), red 1502.49, blue 378.98
```

### The sources' apertures

A catalog hands out the shapes it measures in, to draw them or to measure another image, such as
the same field through another filter. Each is a list with one aperture per source, `None` for a
source that has none: no finite centroid or shape, or every pixel masked.

| Property or method | Gives |
| --- | --- |
| `kron_aperture` | Each source's Kron ellipse, an [`EllipticalAperture`](photutils-aperture.md#ellipticalaperture-and-ellipticalannulus) |
| `make_kron_apertures(kron_params)` | The same for other Kron parameters; the catalog keeps its own |
| `make_circular_apertures(radius)` | A `CircularAperture` about each centroid, the isophotal one or [the one `centroid=` names](#photometry-about-another-centroid), of one `radius` or, from an array, of one for each source |
| `local_background_aperture` | The `RectangularAnnulus` each local background is measured in; `None` for every source when `local_bkg_width` is 0 |

```python
from photutils.aperture import AperturePhotometry
from photutils.datasets import make_4gaussians_image
from photutils.segmentation import SourceCatalog, detect_sources


def main() -> Raises[None, ValueError]:
    red = make_4gaussians_image(noise=False) - 5.0
    segm = detect_sources(red, 10.0, 5)
    if segm is None:
        return
    blue = 0.5 * red
    apertures = SourceCatalog(red, segm).kron_aperture
    for aperture in apertures:
        if aperture is not None:
            flux = AperturePhotometry(blue, aperture).flux[0]
            print(f"{aperture.a:.2f} by {aperture.b:.2f} pixels: {flux:.1f}")
```

It prints, as Photutils does:

```text
9.39 by 9.39 pixels: 4207.9
16.02 by 7.80 pixels: 2782.0
26.12 by 15.16 pixels: 24975.9
47.57 by 8.11 pixels: 6159.3
```

`catalog.plot_kron_apertures(ax=ax, color="w")` draws every Kron ellipse over an image shown on
`ax`, and `catalog.plot_circular_apertures(5.0, ax)` a circle about every centroid.

**A Kron aperture is always an ellipse.** Where the third of `kron_params`, the smallest circular
radius, is larger than a source's Kron ellipse, Photutils gives that source a `CircularAperture`.
Baryon gives an ellipse with both axes that radius, so every entry has one type: read `a` where
Photutils has `r`. Measuring in either gives the same flux to about 12 digits with the default
`"exact"` method, and the identical one with `"center"` and `"subpixel"`. `kron_flux` does not
change: the catalog measures it in the circle, as Photutils does.

### Photometry about another centroid

The isophotal centroid, the default, is the mean position of a source's own pixels, so where a
neighbor takes some of them, the centroid leans away from it. `circular_photometry` and
`make_circular_apertures` take `centroid="windowed"` for the windowed centroid, which reads the
light under a Gaussian window instead, or `centroid="quadratic"` for the peak of a paraboloid
through the brightest pixels, which suits compact sources alone, or `centroid="adaptive"` for the
center of the [Gaussian that fits the source best](#adaptive-moments). A source without a finite
centroid of that kind, or whose centroid fell back (`centroid_win_fallback`,
`centroid_quad_fallback`), keeps its isophotal one. The Kron aperture and `flux_radius` stay about
the isophotal centroid.

`aperture_mask_method=`, for `circular_photometry` and `kron_photometry`, is how that one
measurement treats the pixels of other sources, whatever the catalog was made with: `"correct"`
replaces them, `"mask"` leaves them out and `"none"` sums them. The apertures and centroids do not
change with it, so the `"none"` flux less `kron_flux` is the light that neighbors add:

```python
from math import exp

from photutils.segmentation import SourceCatalog, deblend_sources, detect_sources


def main() -> Raises[None, ValueError]:
    # A bright star at (30, 25), and one a tenth as bright at (39.3, 28.6), on an empty sky.
    image: Array[f64, 2] = Array.zeros((50, 70))
    for y in range(50):
        for x in range(70):
            bright = (float(x) - 30.0) ** 2 + (float(y) - 25.0) ** 2
            faint = (float(x) - 39.3) ** 2 + (float(y) - 28.6) ** 2
            image[y, x] = 1000.0 * exp(-bright / 12.5) + 100.0 * exp(-faint / 12.5)
    segm = detect_sources(image, 5.0, 5)
    if segm is None:
        return
    segm = deblend_sources(image, segm, 5, contrast=0.001)
    catalog = SourceCatalog(image, segm, error=image * 0.0 + 5.0)
    print(f"isophotal centroid: ({catalog.x_centroid[1]:.2f}, {catalog.y_centroid[1]:.2f})")
    print(f"windowed centroid: ({catalog.x_centroid_win[1]:.2f}, {catalog.y_centroid_win[1]:.2f})")
    for name in ["isophotal", "windowed", "quadratic"]:
        flux, _ = catalog.circular_photometry(3.0, centroid=name)
        print(f"{name}: flux {flux[1]:.1f}")
    everything, _ = catalog.kron_photometry(catalog.kron_params, aperture_mask_method="none")
    for k in range(len(catalog)):
        print(f"star {catalog.label[k]}: {everything[k] - catalog.kron_flux[k]:.1f} of others")
    brightness = catalog.segment_flux / catalog.segment_flux_area
    print(f"mean brightness {brightness[0]:.2f} and {brightness[1]:.2f} per pixel")
```

It prints, as Photutils 3.2.0 does:

```text
isophotal centroid: (39.71, 28.79)
windowed centroid: (39.15, 28.61)
isophotal: flux 2004.4
windowed: flux 2049.6
quadratic: flux 2050.3
star 1: 638.0 of others
star 2: 2898.9 of others
mean brightness 188.39 and 36.65 per pixel
```

The faint star is at (39.3, 28.6): the bright one pushes its isophotal centroid 0.45 pixels away,
and its windowed centroid 0.15 pixels the other way. Its Kron ellipse reaches far into the bright
star. `segment_flux_area` counts the pixels that `segment_flux` sums, for the mean brightness.

### Adaptive moments

The moments of a source's own pixels miss the light below the detection threshold, so they come out
too small. The *adaptive moments* (Bernstein and Jarvis 2002; Hirata and Seljak 2003) do not stop at
the segment: each source gets the elliptical Gaussian that fits its light best, found by weighting
the pixels with a Gaussian and moving, turning and stretching it until it matches what it measures.
The size, shape and flux are then those of the whole source.

```python
from math import cos, exp, sin

from photutils.segmentation import SourceCatalog, detect_sources


def main() -> Raises[None, ValueError]:
    # A galaxy drawn out along 30 degrees, flux 5000, and a round star, flux 3000.
    image: Array[f64, 2] = Array.zeros((60, 90))
    for y in range(60):
        for x in range(90):
            dx = float(x) - 28.3
            dy = float(y) - 30.6
            along = dx * cos(0.5236) + dy * sin(0.5236)
            across = dy * cos(0.5236) - dx * sin(0.5236)
            image[y, x] = 99.47 * exp(-(along ** 2) / 32.0 - across ** 2 / 8.0)
            away = (float(x) - 66.4) ** 2 + (float(y) - 27.2) ** 2
            image[y, x] += 119.37 * exp(-away / 8.0)
    segm = detect_sources(image, 25.0, 5)
    if segm is None:
        return
    catalog = SourceCatalog(image, segm, error=image * 0.0 + 2.0)
    for k in range(len(catalog)):
        long, short = catalog.semimajor_axis_adaptive[k], catalog.semiminor_axis_adaptive[k]
        print(f"source {catalog.label[k]}: status {catalog.adaptive_status[k]}")
        print(f"  axes {long:.2f} and {short:.2f}, segment's {catalog.semimajor_axis[k]:.2f}")
        print(f"  angle {catalog.orientation_adaptive.value[k]:.2f} degrees")
        flux, flux_err = catalog.flux_adaptive[k], catalog.flux_adaptive_err[k]
        print(f"  flux {flux:.1f} +/- {flux_err:.1f}, segment's {catalog.segment_flux[k]:.1f}")
        print(f"  centre's error {catalog.x_centroid_adaptive_err[k]:.4f} pixels along x")
```

It prints, as Photutils 3.2.0 does:

```text
source 1: status 0
  axes 2.00 and 2.00, segment's 1.54
  angle 76.10 degrees
  flux 3000.1 +/- 20.1, segment's 2363.6
  centre's error 0.0134 pixels along x
source 2: status 0
  axes 4.00 and 2.00, segment's 2.93
  angle 30.00 degrees
  flux 4999.9 +/- 28.4, segment's 3734.0
  centre's error 0.0205 pixels along x
```

The galaxy was drawn with axes of 4 and 2 pixels at 30 degrees and a flux of 5000, the star with 2
and 2 and 3000: the fit finds them, and the segment, cut at 25 counts, holds three quarters of the
light. A round source has no angle, so the star's says nothing.

- **Size and shape.** `covariance_adaptive` is the Gaussian's covariance, `sigma_adaptive` the
  fourth root of its determinant, and `e1_adaptive` and `e2_adaptive` the two parts of its
  ellipticity. `rho4_adaptive` is the weighted fourth moment: 2 for a Gaussian, more for a source
  with a sharper peak and wider wings, such as an elliptical galaxy.
- **Flux.** `flux_adaptive` is the light of the fitted Gaussian, with the pixels of other sources
  treated as `aperture_mask_method` says. `masked_fraction_adaptive` is the share of the
  pixels within 3 standard deviations that did not count: off the image, masked, or another
  source's that `"mask"` leaves out.
- **Errors** come from the `error` image through the whole fit, and are NaN without one.

A fit can fail, on faint or crowded sources above all. `adaptive_status` says how each ended, and
from 2 on every property of the fit but `n_iter_adaptive` is NaN:

| Status | Meaning |
| --- | --- |
| 0 | It converged |
| 1 | It converged, but its window, 5.7 standard deviations wide, runs off the image |
| 2 | It had not converged after `adaptive_max_iter` steps |
| 3 | Its center moved further than `adaptive_max_shift` |
| 4 | A second moment passed `adaptive_max_moment` |
| 5 | It found no light to fit |
| 6 | What it fitted is not an ellipse, or is too small |
| 7 | The source has no centroid to start from |
| 8 | `catalog[i]` did not keep the pixels it needs: take the source with `select_label` |

Photutils has 0 to 7. Status 8 is Baryon's: [`catalog[i]`](#choosing-sources) keeps only the image
around the source, and a fit that reaches past it is refused, not made on part of the light. The
methods that need such a fit raise `ValueError`. With a `detection_catalog` the shapes, centers and
statuses are the detection catalog's, and the flux and its error are measured on the new image.

### Sky properties

`SourceCatalog(data, segm, wcs=w)` takes a [world coordinate system](astrobaryon-wcs.md) and
gives each source's place on the sky. The centroids, windowed and quadratic centroids and the
outer corners of the bounding box go through `w` as one
[`SkyCoord`](sky-coordinates.md) of every source, in the system's frame, so
`catalog.sky_centroid.ra` is an array, and the positions go as they are into a
[sky aperture](photutils-sky-apertures.md) or a [match with a catalog](sky-matching.md); `sky_centroid_icrs` is the centroid in
ICRS. The errors and the orientation go through the system's Jacobian, its local stretch and
turn, at each centroid: `sky_centroid_err` is each centroid's 1-sigma error along east and
north, in arcseconds, from its pixel error covariance (NaN without `error`), and
`sky_orientation` is the position angle of the source's major axis, with the unit `deg`, from north
toward east, from -90 to 90. East and north are the longitude and latitude of the system's
frame, so they are right ascension and declination only for an equatorial frame. Without `wcs`
every sky property is None. With a `detection_catalog`, the sky properties are the detection
catalog's, as in Photutils, which takes its `wcs` too.

```python
from math import exp

from astrobaryon.wcs import WCS
from photutils.segmentation import SourceCatalog, detect_sources


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((30, 40))
    for i in range(30):
        for j in range(40):
            first = ((f64(j) - 12.4) ** 2 + (f64(i) - 14.7) ** 2 * 2.0) / 6.0
            second = ((f64(j) - 28.1) ** 2 * 3.0 + (f64(i) - 11.2) ** 2) / 4.0
            image[i, j] = 80.0 * exp(-first) + 50.0 * exp(-second)
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([20.5, 15.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cdelt = Array([-0.0002, 0.0002])
    segm = detect_sources(image, 1.0, 5)
    if segm is None:
        return
    catalog = SourceCatalog(image, segm, wcs=w)
    centroids = catalog.sky_centroid
    angles = catalog.sky_orientation
    if centroids is None or angles is None:
        return
    for k in range(catalog.n_labels):
        print(
            f"source {catalog.labels[k]}: RA {centroids[k].ra.degree:.6f}, "
            + f"Dec {centroids[k].dec.degree:.6f}, orientation {angles[k]:.2f}"
        )
```

It prints, as Photutils does:

```text
source 1: RA 150.114579, Dec 2.204840, orientation -0.51 deg
source 2: RA 150.117721, Dec 2.205541, orientation -89.36 deg
```

The first source is drawn out along the image's `y` axis, which is north here, and the second
along `x`, which is east.

### An aperture of a source's shape

`catalog.orientation` carries its unit, so it goes into an aperture's `theta` as it is. A plain
number there is read as radians.

```python
from math import exp

from astrobaryon import units as u
from photutils.aperture import ApertureStats, CircularAperture, EllipticalAperture
from photutils.aperture import aperture_photometry
from photutils.segmentation import SourceCatalog, detect_sources


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((60, 80))
    for i in range(60):
        for j in range(80):
            along = 0.8 * (f64(j) - 40.0) + 0.6 * (f64(i) - 30.0)
            across = 0.8 * (f64(i) - 30.0) - 0.6 * (f64(j) - 40.0)
            image[i, j] = 100.0 * exp(-(along ** 2) / 128.0 - across ** 2 / 18.0)
    segm = detect_sources(image, 1.0, 5)
    if segm is None:
        return
    source = SourceCatalog(image, segm)
    angle = source.orientation[0]
    place = (source.x_centroid[0], source.y_centroid[0])
    a = 2.0 * source.semimajor_axis[0]
    b = 2.0 * source.semiminor_axis[0]
    ellipse = EllipticalAperture(place, a, b, theta=angle)
    print(f"turned {angle:.3f}, or {angle.to(u.rad):.4f}")
    print(f"flux {aperture_photometry(image, ellipse).aperture_sum[0]:.4f}")

    stats = ApertureStats(image, CircularAperture(place, 25.0))
    ellipse = EllipticalAperture(place, a, b, theta=stats.orientation[0])
    print(f"flux {aperture_photometry(image, ellipse).aperture_sum[0]:.4f}")
```

It prints, as Photutils does:

```text
turned 36.873 deg, or 0.6436 rad
flux 12825.3772
flux 12825.3865
```

The column `orientation` of `to_table()` is a plain number of degrees, so that the table can be
written to a CSV file: write `theta=table.orientation[0] * u.deg`. A program that works with
the numbers takes `catalog.orientation.value`; `sin`, `cos` and `tan` of `catalog.orientation[0]`
need no conversion.

### Choosing sources

`catalog.select_label(3)` is a catalog of the source 3 alone, and `catalog.select_labels([5, 2])`
one of the sources 5 and 2, in that order; an array of labels does as well as a list. Each source
keeps the measurements it has, and the methods, such as `flux_radius`, measure the sources chosen. A
label the catalog lacks raises Photutils' `ValueError`, such as `label [9] is invalid (not in this
catalog)`.

`catalog[0]` is a catalog of the first source, `catalog[-1]` of the last, `catalog[2:5]` of a slice,
`catalog[[4, 0]]` of a list or array of places and `catalog[mask]` of the sources where a mask
is True; `len(catalog)` counts them. A place past the ends panics, as an array's does. To keep the
sources a property picks out, use it as a mask:

```python
from math import exp

from photutils.segmentation import SourceCatalog, detect_sources


def main() -> Raises[None, ValueError]:
    image: Array[f64, 2] = Array.zeros((30, 60))
    for i in range(30):
        for j in range(60):
            for k in range(4):
                away = (f64(j) - 8.0 - 14.0 * f64(k)) ** 2 + (f64(i) - 15.0) ** 2
                image[i, j] += 40.0 * f64(k + 1) * exp(-away / 4.0)
    segm = detect_sources(image, 1.0, 5)
    if segm is None:
        return
    catalog = SourceCatalog(image, segm)
    bright = catalog[catalog.kron_flux > 1200.0]
    print(bright.labels, bright.x_centroid.round(3))
    brightest_first = catalog[(-catalog.kron_flux).argsort()]
    print(brightest_first.labels, len(brightest_first[:2]))
```

It prints, as Photutils does:

```text
[2 3] [36. 50.]
[3 2 1 4] 2
```

`for source in catalog:` goes through the sources one at a time. A source taken by its place, in a
loop or as `catalog[3]`, keeps the part of the images around it: its bounding box and 32 pixels about
it, and twice its Kron aperture about its centroid. That costs 0.018 ms a source, whatever the size
of the image; Photutils takes 0.26 ms. Every property and method gives what the whole catalog gives,
but a method asked to measure past that part, such as `source.circular_photometry(200.0)`, raises
`ValueError`. The [adaptive moments](#adaptive-moments) are fitted again for each choice, when they
are read. `catalog.select_label(label)`, a slice, a list and a mask keep the whole images: one
copy for each such catalog, 22 ms at 2000 x 2000 pixels.

### Choosing the table's columns

`catalog.to_table()` has Photutils' default columns, as plain numbers. For other columns, name them
in a `DataFrame`: any property, or what you work out from them, with a unit where a column has one. This makes a
table of positions, sizes and magnitudes and writes it for AstroPy:

```python
from math import exp, log10

from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.wcs import WCS
from photutils.segmentation import SourceCatalog, detect_sources


def main() -> Raises[None, OSError | ValueError]:
    image: Array[f64, 2] = Array.zeros((30, 60))
    for i in range(30):
        for j in range(60):
            for k in range(4):
                away = (f64(j) - 8.0 - 14.0 * f64(k)) ** 2 + (f64(i) - 15.0) ** 2
                image[i, j] += 40.0 * f64(k + 1) * exp(-away / 4.0)
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([30.5, 15.5])
    w.wcs.crval = Array([150.1163, 2.2055])
    w.wcs.cdelt = Array([-0.0002, 0.0002])
    segm = detect_sources(image, 1.0, 5)
    if segm is None:
        return
    catalog = SourceCatalog(image, segm, wcs=w)
    places = catalog.sky_centroid
    if places is None:
        return
    table = DataFrame({
        "label": catalog.label,
        "ra": places.ra.degree * u.deg,
        "dec": places.dec.degree * u.deg,
        "fwhm": catalog.fwhm * 0.72 * u.arcsec,  # a pixel is 0.72 arcseconds wide
        "flux": catalog.kron_flux * u.electron,
        "magnitude": (25.0 - 2.5 * log10(catalog.kron_flux)) * u.mag,
    })
    print(table)
    print(table[table.fwhm < 0.05 * u.arcmin].flux.sum())
    Table.write(table, "sources.ecsv", overwrite=True)
```

It prints:

```text
   label          ra     dec      fwhm         flux  magnitude
                 deg     deg    arcsec     electron        mag
0      1  150.117801  2.2056  2.335717  1001.731021  17.498122
1      2  150.114999  2.2056  2.351244  1502.949472  17.057639
2      3  150.112197  2.2056  2.372405  2004.520424  16.744974
3      4  150.120603  2.2056  2.274538   500.306928  18.251909
5009.50784593984 electron
```

- **A misspelled property or column is a compile error,** where Photutils raises `ValueError` when the
  program runs.
- **A column with a unit keeps it** through filters, sorts and sums, and in the file, where AstroPy's
  `QTable.read` finds it. [Tables with units](astrobaryon-table.md) has the rules.
- **Some of the default columns** need no more than `catalog.to_table()[["label", "kron_flux"]]`.
- **A column cannot hold a `SkyCoord` yet,** so the right ascension and the declination are two
  columns.
- The same goes for every class with one value per source: `ApertureStats`, `AperturePhotometry` and
  `IsophoteList`.

### Cost

Making a catalog measures the fluxes, centroids, shapes and extreme values, the sources shared
between the cores. The Kron apertures, the flags, the windowed and quadratic centroids, the Gini
coefficients, the perimeters and the places of the extremes take longer, and each is measured when
a property first needs it, as in Photutils, then
[kept](properties.md#properties-that-keep-their-first-value). Reading a property afterwards costs
a copy of it. With `wcs` the centroids and what they need are measured at once, for the sky
positions. On one core the fluxes of 5,560 sources in 4096 × 4096 pixels take 0.19 s, where
measuring all takes 8. `data_properties` gives the centroid of a cutout of 25 × 25 pixels in 18
µs, and of 1001 × 1001 in 32 ms.

The [adaptive moments](#adaptive-moments) are fitted when one of them is first read, or when the
catalog becomes a `detection_catalog`, since the second catalog keeps no copy of the first one's
images. 2,228 stars take 26 ms on four cores and 84 on one, where Photutils takes 114.

`select_labels` copies the catalog's images and the chosen sources' measurements. Only the Gini
coefficients, perimeters and places of extremes are measured anew from the images, when read.

A catalog passes over each source's bounding box about five times; the Kron sums and the local
background cover boxes a few times larger. The windowed centroid needs each half-light radius
first, so it also runs `flux_radius(0.5)`, about ten partial circle sums per source, and
up to 16 passes over a Gaussian window per source.
The window's radius is 3.4 times the half-light radius, so an image whose background was not
subtracted, where the sources look far wider than they are, takes many times as long: 5,560
sources on 4096 by 4096 pixels take 0.2 s on four cores, and 1.2 s with the background left in.

## For Photutils users

| Photutils | Photutils-Baryon | Differences |
| --- | --- | --- |
| `from photutils.segmentation import SourceCatalog` | The same | None |
| `catalog.kron_flux` and every property | The same | Always an array, even for one source; plain numbers, but for the angles below |
| `catalog.orientation` | The same, a `Quantity` in `deg` | `.value` gives the numbers. The column `orientation` of `to_table()` is a plain number of degrees |
| `catalog.min_value_index` | An array of floats | NaN, not a masked value, for a source with every pixel masked |
| `catalog.segment_flux_err` without `error` | NaN | Photutils gives None |
| `SourceCatalog(..., wcs=w)` | The same, with an `astrobaryon.wcs.WCS` | None |
| `catalog.sky_centroid`, `sky_bbox_*` and the other sky positions | One `SkyCoord` of every source, or None without `wcs` | Within 1e-11 degrees |
| `catalog.sky_centroid_err` and the other sky errors | Arrays of arcseconds, or None without `wcs` | Plain numbers, no `Quantity` units; within 1e-8 of themselves |
| `catalog.centroid_err_covariance`, its `_xy` form and the windowed, quadratic and sky ones | One 2 by 2 matrix, or number, per source | Plain numbers: square pixels, and square arcseconds on the sky; None on the sky without `wcs` |
| `catalog.circular_photometry(5, centroid="windowed")` | `circular_photometry(5.0, centroid="windowed")` | None |
| `catalog.flux_adaptive` and the other [adaptive moments](#adaptive-moments) | The same | `orientation_adaptive` and `sky_orientation_adaptive` are a `Quantity` in `deg`, the rest plain numbers; on the sky None without `wcs`; status 8 |
| `catalog.sky_orientation` | The same, a `Quantity` in `deg`, or None without `wcs` | Within 1e-6 degrees |
| `catalog.to_table()` | A `DataFrame[CatalogRow]`, read as `table.kron_flux` | The default columns but `sky_centroid`, which is None without `wcs`; `w.pixel_to_world` of the centroid columns gives one `SkyCoord` of many, which [a frame can hold](astrobaryon-table.md#columns-of-positions); None is NaN |
| `catalog.to_table(columns=["label", "kron_flux"])` | `DataFrame({"label": catalog.label, "kron_flux": catalog.kron_flux})` | [The columns are named with their values](#choosing-the-tables-columns), units and names as you like |
| `catalog.data_cutout_masked` and the other masked cutouts | `data_cutout` with `cutout_mask` | Baryon has no masked arrays; the mask is the same |
| `catalog.data_cutout` and the other cutouts | The same | Always a list, even for one source; copies, not views |
| `catalog.make_cutouts(shape)` | The same | Always a list |
| `catalog.kron_aperture`, `make_kron_apertures(kron_params)` | The same | Always a list; [always ellipses](#the-sources-apertures), where Photutils gives a circle for a source below the smallest circular radius |
| `catalog.make_circular_apertures(radius)`, `local_background_aperture` | The same | Always a list |
| `catalog.plot_kron_apertures(ax=ax, color="w")`, `plot_circular_apertures(5, ax=ax)` | `plot_kron_apertures(ax=ax, color="w")`, `plot_circular_apertures(5.0, ax)` | As for [an aperture's `plot`](photutils-aperture.md#drawing-apertures) |
| `catalog.copy()` | The same | None |
| `catalog.properties` | The same, a list of names | Without the masked cutouts, which are not built |
| `catalog.select_label(3)`, `catalog.select_labels([5, 2])` | The same | `select_label` gives a catalog of one source, whose properties are arrays |
| `catalog[0]`, `catalog[2:5]`, `catalog[[4, 0]]`, `catalog[mask]`, `len(catalog)`, `for source in catalog` | The same | A catalog of one source keeps its arrays and can be indexed, where Photutils raises `TypeError`; `catalog[0]` and a loop keep the image around the source alone, and measuring past it raises `ValueError`; a place past the ends panics |
| `SourceCatalog(data, segm, detection_catalog=detection)` | The same | A `detection` of some of the sources raises `ValueError`. `gini`, and the apertures and cutouts of a source masked in this image alone, are [as in Photutils 3.2.0](photutils-coverage.md#faults-fixed-in-photutils-320) |
| Quadratic centroids with a masked pixel in the 3 x 3 box | Within 1e-13 | The pseudo-inverse comes from Baryon's singular value decomposition, not LAPACK's |
| `decode_segmentation_flags(flags, return_bit_values=True)` | The same | None |
| `catalog.decode_flags(return_bit_values=True)` | `decode_segmentation_flags(catalog.flags, return_bit_values=True)` | A list for each source, in the order of `catalog.labels`, not a `dict` |
| Photutils' warnings | The same | `AstropyUserWarning`, with Photutils' text |

## Validation

`crates/driver/tests/build/source_catalog.rs` checks `SourceCatalog` against 60 catalogs that
`tests/fixtures/catalog/record.py` recorded with Photutils 3.1.1, and 3.2.0 for the values it
corrects: images of blended Gaussian
sources on noise, detected with 2 to 5 pixels and deblended in half the cases, with masks, NaN
and infinite pixels, error and background images, convolved data, local backgrounds of several
widths, every aperture mask method and random Kron parameters, and in 35 of them a second image
measured with the first catalog as its detection catalog. Every property of every source has
Photutils' bits, as do `kron_photometry`, `circular_photometry`, `flux_radius`, every cutout and
`make_cutouts` in both modes, and the flags, the deblending flags included: the test deblends
the same images itself. They do because Baryon sums in Photutils' order: per-source sums as
NumPy's `add.reduceat`, the perimeter's dot product as NumPy's two-lane `einsum`, and the
quadratic fit with the very pseudo-inverse NumPy gives. Quadratic
centroids whose box has a masked pixel agree within 1e-13 (3.9e-14 seen), the bound the
chief designer approved (2026-12-20). Photutils' own error messages are
checked too, and the page's examples run and print what the page shows.

The sources' apertures are checked in 24 more catalogs, with masks, detection catalogs and random
Kron parameters: every position, size and angle has Photutils' bits, and so do the flux, error and
area of each Kron aperture with every method, 52 of the 181 measured in Photutils as the ellipse of
equal axes that stands for its circle.

The same 24 catalogs, with errors, check `segment_flux_area`, the covariances of the centroids'
errors and 2,704 circular and Kron fluxes about each kind of centroid with each mask method, as
`choices.py` recorded them with Photutils 3.2.0: all have its bits, but for what comes from a
quadratic centroid, within 1e-13. The covariances on the sky are checked through 20 coordinate
systems, within 1e-8 of the product of the two errors.

They check the adaptive moments too, as `adaptive.py` recorded them with Photutils 3.2.0: the 181
fits, their fluxes, ellipses and circles have its bits, the errors agree within 1e-12 of themselves,
because they come from the inverse of a 5 by 5 matrix, which Baryon and LAPACK round differently,
and places, errors and angles on the sky within 1e-8. Each source taken with `catalog[i]` gives the
whole catalog's fit.

`crates/driver/tests/build/photutils_indexing.rs` indexes a catalog, and the other lists of sources,
at a place, a slice, a list, an array and a mask: every number has the ten digits that
`tests/fixtures/source_indexing/record.py` recorded with Photutils 3.1.1.

`crates/driver/tests/build/sky_apertures.rs` checks the sky properties against 20 catalogs that
`tests/fixtures/sky_apertures/catalog.py` recorded with Photutils 3.1.1 through tangent-plane
systems with shear, `SIN` in FK5, Galactic `TAN`, `ZEA` with a `PC` matrix and `TAN` with SIP
distortion: every sky centroid and corner within 1e-11 degrees (6e-14 seen), every error within 1e-8
of itself (1e-9 seen) and every orientation within 1e-6 degrees (6e-7 seen), bounds the chief
designer approved (2026-12-20). The errors and the orientation take Photutils' Jacobian, central
differences half a pixel wide, which magnify the systems' last-bit differences; the page's sky
example prints what Photutils prints.

## Not provided

`to_table(columns=...)`: a [`DataFrame` that names its columns](#choosing-the-tables-columns) does
the same, with units and with columns of your own.

Photutils 3.1.1's catalog has no Petrosian radius, so neither does Baryon's.
