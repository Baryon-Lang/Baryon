# Photutils-Baryon: the plan

Photutils is AstroPy's package for finding sources in astronomical images and measuring them:
background estimation, star finding, segmentation, aperture photometry, centroids, PSF
photometry and isophotes. The chief designer asked on 2026-12-09 for "the functionality and
usability" of Photutils in Baryon, by porting its code or recreating it natively, whichever it
takes. The library is named Photutils-Baryon (the chief designer, 2026-12-09); its modules
keep Photutils' names. This file is the plan that row 4.7.1's study ends with: what the library
covers, what Baryon must build first, the rows in build order, how the port is checked against
Photutils, and how a Photutils user's program reads in Baryon.

The rows themselves, with status, owners and pull requests, are in
[`ROADMAP.md`](../../ROADMAP.md) under 4.7 and in the base-library rows this file names; it
cites rows by ID and never copies their status
([decision 0002](../decisions/0002-roadmap-source-of-truth.md)). The order of the work is the
chief designer's (2026-12-09): the Photutils, GIMP and PixInsight studies first, then the
AstroBaryon build (4.2), then the three tools.

The study's measurements, inventory and licence checks are in the project files under
`photutils-study/`, with the script that measured them. Every size here is an **estimate** in
the roadmap's expert weeks, about 45 to a person-year.

## Summary

- **Port, keep the names.** Photutils is BSD-3-Clause, so its Python and Cython are read and
  ported, each ported file keeping Photutils' notice, and its algorithms come across as they
  are: the exact pixel-overlap geometry, DAOFIND, IRAF's `starfind`, multi-threshold
  deblending, the Jedrzejewski isophote fitter and the Anderson and King ePSF builder. Users
  will judge the port by whether it gives Photutils' numbers, and a port is the short way there.
- **Size: about 170 weeks in all** (estimate; 120 to 250): 123 for the Photutils rows 4.7.2 to
  4.7.15, and 47 for eight slices of base and AstroBaryon rows that AstroBaryon needs too.
- **Target: Photutils 3.1.1** (2026-10-16): 23,491 lines of Python logic, 5,544 of Cython and
  197 public names, measured by the study. Later releases are followed in rows of their own.
- **A usable prototype first.** Background maps, star finding and aperture photometry with a
  local background, the pipeline most users run first, need 34 weeks of Photutils rows and 12
  of prerequisites, and no WCS, units or model fitting. It is part of release 1.0.0 (the chief
  designer, 2026-12-13), and its first slice, the skeleton (4.7.2) and aperture photometry
  (4.7.4), ships in 0.5.0; the rest of the library follows 1.0.0.
- **No language change is needed.** Every Photutils class maps onto structs, traits, generics or
  a closed union of structs; nothing needs inheritance or `Dyn` (3.5).

## What the library covers

Each Photutils subpackage, the rows that build it, and what changes on the way.

| Photutils | Rows | Notes |
| --- | --- | --- |
| `photutils.datasets` | 4.7.2 | Image and source-table generators, ported first since every test and example uses them; the remote example loaders are left out |
| `photutils.background` | 4.7.3 | `Background2D` with its cubic-spline resampling, `LocalBackground`, the six estimators, the three RMS estimators; not the two interpolator classes, deprecated in Photutils 3.0 |
| `photutils.aperture` | 4.7.4, 4.7.5, 4.7.6 | Exact pixel overlap, every aperture shape, `aperture_photometry`, `ApertureStats`; sky apertures once WCS exists |
| `photutils.centroids` | 4.7.7 | All six centroid functions; `centroid_com` and `centroid_quadratic` need no fitting and land first |
| `photutils.detection` | 4.7.8 | `find_peaks`, `DAOStarFinder`, `IRAFStarFinder`, `StarFinder` |
| `photutils.segmentation` | 4.7.9, 4.7.10 | Thresholds, detection, deblending, `SegmentationImage`, then `SourceCatalog` and its properties |
| `photutils.psf` | 4.7.11, 4.7.12 | PSF models, gridded PSFs and their file readers, grouping, `PSFPhotometry`, `IterativePSFPhotometry`, then ePSF building |
| `photutils.isophote` | 4.7.13 | Ellipse fitting as IRAF's `ellipse` does it, isophote lists and model images |
| `photutils.profiles`, `morphology`, `psf_matching`, `utils` | 4.7.14 | Radial profiles and curves of growth, `gini`, matching kernels, error maps, image depth, cutouts |

[Not planned](#not-planned) lists the parts left out and why.

## What Baryon has and what it must build first

Built on `main` today and used as they are: arrays with broadcasting and axis reductions (3.9),
`stats.median` and `percentile` with NumPy's bits (3.16), FFT (3.10), `special.erf` and `j1`
(3.18), `trapezoid` (3.19), Levenberg-Marquardt least squares (3.20.2), Nelder-Mead (3.20.3),
`LSQUnivariateSpline` and `PchipInterpolator` (3.21), FITS images and headers (3.14.3),
DataFrames (3.13), `prange`, and byplot's `imshow` (3.15).

Missing, each a slice of a row that AstroBaryon or a base library already plans, so the work is
shared and not Photutils' alone:

| Row | Slice | Weeks | Photutils needs it for |
| --- | --- | --- | --- |
| 3.22.1 | The `scipy.ndimage` subset: labelling, `find_objects`, filters, `convolve`, dilation, `map_coordinates`, `zoom`, `affine_transform` | 6 | Background, detection, segmentation, centroids, ePSF |
| 3.22.2 | A k-d tree: `query`, `query_ball_point`, `query_pairs` | 2 | Peak separation, source grouping, IDW interpolation |
| 4.2.9.1 | Sigma clipping, `mad_std`, the biweight statistics, `convolve` with NaN handling | 4 | Background, segmentation, `ApertureStats` |
| 4.2.7.1 | The 2-D fittable model frame with `Gaussian2D`, `Moffat2D`, `Const2D` and the fitters | 8 | Centroids, PSF photometry, profiles |
| 3.20.6 | `least_squares(method="trf")` with bounds | 4 | `TRFLSQFitter`, Photutils' default fitter |
| 3.20.7 | `minimize` with L-BFGS-B, and bounds on Nelder-Mead | 5 | `centroid_symmetry` |
| 3.21.7 | `RectBivariateSpline`, interpolating | 3 | `ImagePSF`, `GriddedPSFModel`, `centroid_symmetry` |
| 3.32.1 | Celestial WCS from FITS headers, the projections in common use, SIP distortion | 15 | Sky apertures, the sky columns of catalogs, pixel-area maps |

Sky apertures and sky catalog columns also need `SkyCoord` (4.2.4.2) and, for values with
units, compile-time units (3.35), both in the AstroBaryon prototype.

## How Photutils' Python maps onto Baryon

Photutils is written with Python's classes, duck typing, warnings and AstroPy's tables. Each
has a Baryon form that rules already settle, so the port needs no new language rule.

- **Class trees become traits and structs.** Baryon has no inheritance
  ([decision 0015](../decisions/0015-no-class-inheritance.md)). Photutils' base classes
  (`BackgroundBase`, `StarFinderBase`, `PixelAperture`) become traits
  ([decision 0031](../decisions/0031-traits-are-protocols.md)) that each concrete struct
  satisfies, and shared code becomes functions over the trait or `Embed[T]` fields.
- **Plug-ins are generics.** A user's own PSF model is a struct satisfying the model trait of
  4.2.7.1, compiled once per model, so the call costs nothing at run time. The background
  estimators went the other way when 4.7.3 was built: `Background2D(...,
  bkg_estimator=MedianBackground())` takes a union of Photutils' six background estimators,
  and `bkg_rms_estimator` a union of its three RMS estimators, because Photutils' fast path
  only ever runs those. An estimator of a user's own is a function, passed in the same
  parameter (roadmap 4.7.34), as a PSF-matching window is; neither needs a trait.
- **"Any aperture" is a trait, and a closed union in a list.** A function takes any aperture
  through `PixelAperture` or `SkyAperture`, compiled once per shape. `AperturePhotometry` also
  takes a list of apertures of mixed shapes; Photutils' shapes are a fixed set, so the unions
  `AnyPixelAperture` and `AnySkyAperture` carry them. `Dyn` (3.5) is not needed.
- **Lazy properties are read from one pass.** `SourceCatalog` and `ApertureStats` compute about
  300 properties on first access and cache them. In Baryon one pass over each source, when the
  object is made, computes the image moments and statistics every property starts from, as
  Photutils' own batch Cython does, and each property reads that result, so the cost is paid
  once and no hidden mutable cache is needed. The properties keep Photutils' spelling,
  `stats.mean`, as `AperturePhotometry`'s `flux` does.
- **Warnings stay warnings.** Photutils-Baryon warns where Photutils does, through Baryon's
  [`warnings`](../reference/warnings.md) module. Beside the warning, a finder that finds nothing
  returns `None` (`T | None`), as Photutils does; a fit that does not converge sets the `flags`
  column Photutils has; input that makes no sense panics, as wrong shapes do elsewhere. Every
  case is listed in the transition guide.
- **Tables are DataFrames.** Photutils returns AstroPy `QTable`s. In Baryon each result is a
  `DataFrame` whose schema is a struct, with Photutils' column names. A table of other
  columns is a `DataFrame` that names them with their values, with units where the program gives
  them (4.7.44), so the compiler checks every column a program reads.
- **Inputs are arrays.** Photutils accepts NumPy arrays, `Quantity` arrays and `NDData`.
  Baryon takes `Array[f64, 2]` with `error=` and `mask=` keywords, as Photutils does for plain
  arrays; `NDData` inputs follow 4.2.15, and units on images follow 3.35 and 4.2.3.
- **Threads become `prange`.** `PSFPhotometry` fits groups of stars in a thread pool; Baryon
  fits them in a parallel loop.
- **Plotting goes through byplot.** `aperture.plot(ax)` and the segmentation colour maps draw
  through byplot (3.15), which gains `Circle`, `Ellipse`, `Rectangle` and `Polygon` patches
  in row 4.7.4.

## The rows, in build order

| Step | Row | Weeks | Depends on |
| --- | --- | --- | --- |
| 1 | 3.22.1 `ndimage` subset | 6 | 3.9 (built) |
| 1 | 3.22.2 k-d tree | 2 | 3.9 (built) |
| 1 | 4.2.9.1 Sigma clipping, robust statistics, `convolve` | 4 | 3.16 (built) |
| 1 | 4.7.2 Package skeleton, `datasets` generators, reference data | 8 | 4.7.1 |
| 2 | 4.7.3 Background | 8 | 3.22.1, 3.22.2, 4.2.9.1, 4.7.2 |
| 2 | 4.7.4 Apertures and exact pixel overlap | 12 | 4.7.2 |
| 2 | 4.7.8 Star finders | 6 | 3.22.1, 3.22.2, 4.7.2 |
| 3 | 3.20.6 Trust-region reflective least squares | 4 | 3.20.2 (built) |
| 3 | 3.20.7 L-BFGS-B, bounded Nelder-Mead | 5 | 3.20.3 (built) |
| 3 | 3.21.7 `RectBivariateSpline` | 3 | 3.21.4 (built) |
| 3 | 4.7.5 `ApertureStats` | 6 | 4.7.4, 4.2.9.1 |
| 3 | 4.7.9 Segmentation and deblending | 12 | 3.22.1, 4.2.9.1, 4.7.2 |
| 4 | 4.2.7.1 2-D model frame and fitters | 8 | 3.20.6 |
| 4 | 4.7.10 `SourceCatalog` | 12 | 4.7.5, 4.7.9 |
| 4 | 4.7.13 Isophotes | 10 | 4.7.4 |
| 5 | 4.7.7 Centroids | 3 | 3.20.7, 3.21.7, 3.22.1, 4.2.7.1, 4.7.2 |
| 5 | 4.7.11 PSF models and PSF photometry | 20 | 3.21.7, 3.22.2, 4.2.7.1, 4.7.4, 4.7.8 |
| 6 | 4.7.12 ePSF building | 10 | 4.7.11 |
| 6 | 4.7.14 Profiles, morphology, PSF matching, utilities | 8 | 4.2.7.1, 4.7.10 |
| 7 | 3.32.1 Celestial WCS | 15 | 3.14.3 (built) |
| 7 | 4.7.6 Sky apertures and sky catalog columns | 3 | 3.32.1, 4.2.4.2, 4.7.4, 4.7.10 |
| 8 | 4.7.15 Tutorials, benchmarks, transition guide complete | 5 | every row above |

Steps run in parallel where their dependencies allow, within the thread cap. 3.32.1 can start
at any step; it sits late because only 4.7.6 waits for it, and AstroBaryon may build it first.

### Milestones

1. **Prototype: aperture photometry of point sources** (steps 1 and 2): a user reads a FITS
   image, makes a background and noise map, finds stars, and measures them in circular
   apertures with a local annulus background, getting a DataFrame of fluxes and errors.
2. **Extended sources** (step 3 and `SourceCatalog`): segmentation maps, deblending, catalogs
   of shapes and fluxes, statistics in any aperture.
3. **PSF photometry** (steps 4 to 6): fitted fluxes and positions in crowded fields, gridded
   PSFs from instrument files, ePSFs built from the image's own stars.
4. **Galaxies and the rest**: isophotes, radial profiles, curves of growth, PSF matching.
5. **On the sky**: sky apertures and catalog positions through a WCS.

## Validation against Photutils

No row is `Done` until its results are checked against Photutils 3.1.1's.

- **Reference data (4.7.2).** A recorder written in Python runs Photutils 3.1.1 on each case
  and writes its inputs and outputs as data files the Baryon tests read. The cases come from
  Photutils' own tests (77,332 lines of pytest, whose inputs and expected values are recorded
  rather than translated) and from generated images: the 4- and 100-Gaussian images, star
  fields from `make_model_image` with Gaussian, Moffat and Airy PSFs, and noise from
  `make_noise_image`. The recorder stores the generated images too. `make_noise_image` first drew from a
  generator of Baryon's own; since row 4.7.57 it gives Photutils' numbers for a seed.
- **Tolerances**, targets stated in each row's documentation: exact-overlap aperture sums and
  areas to 1e-12 relative; background maps, sigma-clipped statistics and catalog moments to 1e-10
  relative; fitted fluxes and positions to 1e-6 relative, since a fit's last digits depend on
  the optimizer's path. Where a slice ports SciPy's own algorithm (3.20.6, 3.21.7, 3.22.1),
  that row aims for SciPy's bits, as 3.20.2 and 3.21.4 did.
- **Isophotes** are also checked against the IRAF `ellipse` tables Photutils carries in
  `isophote/tests/data`, outputs of the task it reproduces.
- **PSF file readers** are tested on the mock STDPSF and WebbPSF files Photutils carries.
- **Licences of carried data.** The tables and FITS files above are in Photutils'
  BSD-3-Clause repository and may be carried with its notice in
  [`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md), in the pull request that adds
  them. The remote example images (`photutils-datasets`, which states no licence, and the
  Digitized Sky Survey image, under STScI's terms) are not copied.

## How a Photutils user's code reads in Baryon

The first program in Photutils' documentation, measuring the stars in an image. In Python:

```python
import numpy as np
from astropy.io import fits
from photutils.aperture import CircularAperture, aperture_photometry
from photutils.background import Background2D, LocalBackground, MedianBackground
from photutils.detection import DAOStarFinder

data = fits.getdata("field.fits").astype(float)
bkg = Background2D(data, (64, 64), filter_size=(3, 3), bkg_estimator=MedianBackground())
image = data - bkg.background
finder = DAOStarFinder(fwhm=3.0, threshold=5.0 * bkg.background_rms_median)
sources = finder(image)
if sources is None:
    raise SystemExit("no stars found")
positions = np.transpose((sources["xcentroid"], sources["ycentroid"]))
apertures = CircularAperture(positions, r=4.0)
local = LocalBackground(8.0, 12.0)(image, sources["xcentroid"], sources["ycentroid"])
phot = aperture_photometry(image, apertures, error=bkg.background_rms)
phot["flux"] = phot["aperture_sum"] - local * apertures.area
phot.write("photometry.csv", overwrite=True)
```

In Baryon, as the prototype will run it:

```python
import fits
from photutils.aperture import CircularAperture, aperture_photometry
from photutils.background import Background2D, LocalBackground, MedianBackground
from photutils.detection import DAOStarFinder


def main() -> Raises[None, OSError]:
    data: Array[f64, 2] = fits.getdata("field.fits")
    bkg = Background2D(data, (64, 64), filter_size=(3, 3), bkg_estimator=MedianBackground())
    image = data - bkg.background
    finder = DAOStarFinder(fwhm=3.0, threshold=5.0 * bkg.background_rms_median)
    sources = finder(image)
    if sources is None:
        print("no stars found")
        return
    positions = Array.stack([sources.xcentroid, sources.ycentroid], axis=1)
    apertures = CircularAperture(positions, r=4.0)
    local = LocalBackground(8.0, 12.0)(image, sources.xcentroid, sources.ycentroid)
    phot = aperture_photometry(image, apertures, error=bkg.background_rms)
    phot = phot.assign(flux=phot.aperture_sum - local * apertures.area)
    phot.to_csv("photometry.csv")
```

Every Photutils name and argument is the same. What differs comes from Baryon itself: the image
type is written once, `None` from the finder is checked where Python would raise on the next
line, columns are read as attributes as in pandas, and the table is written as a DataFrame.

A segmentation catalog, Photutils' second most common task, continuing from `image` and `bkg`
above. In Python:

```python
from astropy.convolution import convolve
from photutils.segmentation import SourceCatalog, SourceFinder, make_2dgaussian_kernel

kernel = make_2dgaussian_kernel(3.0, size=5)
convolved = convolve(image, kernel)
segments = SourceFinder(npixels=10)(convolved, 1.5 * bkg.background_rms)
catalog = SourceCatalog(image, segments, convolved_data=convolved)
table = catalog.to_table(columns=["label", "xcentroid", "ycentroid", "area", "kron_flux"])
```

In Baryon the lines are the same but for the import of `convolve`, whose module AstroBaryon's
convolution (4.2.9.1) names, and the last line, which names the table's schema:

```python
table: DataFrame[Shapes] = catalog.to_table(columns=["label", "xcentroid", "ycentroid",
                                                       "area", "kron_flux"])
```

`Shapes` is a struct the program declares with those five fields, so the compiler checks each
name and type. `catalog.to_table()` with no columns gives Photutils' default set, in a schema
the library defines.

As built (roadmap 4.7.44), a table of other columns names them with their values, which needs no
struct and takes units: `DataFrame({"label": catalog.label, "area": catalog.area * u.pix**2})`.
The chief designer settled on that form alone: `to_table(columns=...)` is not provided.

## The second comparison

Rows 4.7.2 to 4.7.23 were planned from Photutils' 197 public names. On 2026-12-23, with every name
mapped or ruled out, a second comparison went deeper: every argument, method and property of
those names in 3.1.1, and every chapter of its user guide. What it found is rows 4.7.24 to
4.7.34, in order of use to an astronomer:

| Row | What | Why there |
| --- | --- | --- |
| 4.7.24 | Lists of positions and of apertures, `to_table`, every core | The first program in Photutils' guide |
| 4.7.25 | The rest of `ApertureStats` | Its masking of neighbours, for crowded fields |
| 4.7.26 | `find_peaks` with a centroid | One call for what takes two |
| 4.7.27 | The rest of the backgrounds | Sky subtraction comes before every measurement |
| 4.7.28 | Model images with a box per source | Images of stars of very different brightness |
| 4.7.29 | The rest of the polygons | `from_vertices` is how a region is drawn |
| 4.7.30 | The rest of PSF photometry | Fitters and finders of one's own |
| 4.7.31 | `NDData` inputs, angles with units | Saves unpacking an image by hand |
| 4.7.32 | Images with units | Built: the results carry the unit's name and the numbers stay plain, because an image's unit is known only when the program runs |
| 4.7.33 | The missing guide chapters | Each uses what is built today |
| 4.7.34 | Estimators, windows and penalties of one's own | Few programs write one |

Photutils' `@classmethod` constructors need nothing new: a method written without `self` is
called through its class, as `SkyCoord.from_name` is.

## Documentation is a deliverable

Each row meets the [five documentation rules](astrobaryon-roadmap.md#documentation-is-a-deliverable)
AstroBaryon's rows meet, with Photutils in AstroPy's place: reference documentation for every
public item, transition-guide entries for every Photutils name it covers, every behaviour
difference flagged, a worked example beside its Photutils version run in CI, and validation
against the reference data above with the tolerance stated. Row 4.7.2 builds the guide's frame
and a coverage list of Photutils 3.1.1's 197 public names, checked in CI, each marked mapped,
not provided or not yet built.

## Not planned

| Part | Why |
| --- | --- |
| The ASDF converters (`photutils.converters`) | Baryon has no ASDF reader or writer; they return if an ASDF row is added |
| `region_to_aperture`, `aperture_to_region`, `to_polygons` | The first two turn an object of the `regions` package into an aperture and back: in Baryon a [region](../reference/regions.md) holds the aperture itself (roadmap 4.7.35). The third hands shapes to `shapely` and `rasterio`, which have no Baryon counterpart |
| The remote example loaders (`load_spitzer_image`, `load_star_image` and the rest) | No networking before 3.30, and the files' licences do not allow copying; examples use generated images |
| `make_gwcs` | It waits for a GWCS library: GWCS is a different standard from FITS WCS |
| `use_dblquad=True` in PSF normalisation | Needs a 2-D adaptive quadrature; the default path is ported |
| Deprecated names | A new library starts without them |

## Names and place

The library is named **Photutils-Baryon** (the chief designer, 2026-12-09). That is its name in
the roadmap, this plan, its reference pages, the transition guide and the changelog.

Everything a program writes keeps Photutils' names (the chief designer, 2026-12-09, card 126):
the modules are `photutils`, `photutils.aperture` and the rest, a hyphen being no part of an
import name, with Photutils' class, function and argument names, so a Photutils program's
imports and calls stay as they are. It ships with Baryon's standard distribution beside
AstroBaryon, as decisions [0039](../decisions/0039-astrobaryon-keeps-astropy-names.md) and
[0061](../decisions/0061-astrobaryon-ships-with-baryon.md) settle for AstroPy. Neither name has
"py" in it. Row 4.7.2 records both in the transition guide's frame.
