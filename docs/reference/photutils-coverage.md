# Photutils-Baryon coverage

Every public name of Photutils 3.1.1, the release Photutils-Baryon follows (roadmap 4.7), and
what Baryon has for it. This is the coverage list of the transition guide from Photutils: the
test `every_photutils_name_is_in_the_coverage_list` in `crates/driver/tests/build/photutils.rs`
fails when a name of `tests/fixtures/photutils/public_names.txt`, which the recorder writes from
Photutils' source, is missing here, so a Photutils release that adds a name shows up as an entry
to write. The names are those in a literal `__all__` of Photutils' source outside its tests,
197 of them.

Each name is one of:

- **Mapped**: built, with Photutils' name; the link goes to its reference page.
- **Coming**: planned, in the roadmap row named.
- **Not provided**: left out, with the reason and what to use instead.

Photutils-Baryon keeps Photutils' module, class, function and argument names (the chief
designer, 2026-12-09); [the plan](../design/photutils-roadmap.md) says how each part maps onto
Baryon and in what order the rows are built. [Photutils' user
guide, in Baryon](photutils-user-guide.md) goes through its examples page by page. What `print`
writes for each class is Photutils' text too ([how the classes print](photutils-printing.md)).

## Faults fixed in Photutils 3.2.0

Photutils-Baryon gives the numbers of Photutils 3.1.1, but not where 3.2.0, of December 2026, says
that those were wrong. In these calls it gives what 3.2.0 gives, so 3.1.1 prints something else:

| Call | 3.1.1 | Photutils-Baryon and 3.2.0 |
| --- | --- | --- |
| An image with infinite pixels in `find_peaks` | An infinite pixel is a peak | It is left out, as NaN is |
| An image constant but for masked or NaN pixels in `find_peaks` | Every pixel is a peak | None is |
| Stars fitted together by `PSFPhotometry` whose boxes share pixels | A shared pixel counts once for each box, so the errors are too small and the fit leans to those pixels | It counts once. A group with fewer pixels than free parameters is not fitted, flag 256 |
| A sky under each star in `make_model_image` | Where boxes overlap the skies add up | The mean of those skies |
| An `ImagePSF` whose `origin` is not its middle, in `make_model_image` of a `PSFPhotometry` and of `photutils.datasets` | One side of the star is cut off | The whole star; 3.2.0 has the second as `photutils.simulation.make_image` |
| The `gini` of a `SourceCatalog` with a `detection_catalog` | The detection image's | That of the catalog's own image |
| A source wholly masked in this image alone, in `make_kron_apertures(kron_params)`, `make_circular_apertures` and `make_cutouts` with a `detection_catalog` | `None` | The detection catalog's aperture, and the cutout |
| Isophotes, in every call of `photutils.isophote` | Errors too small, centres half a pixel off with `"nearest_neighbor"`, fits that end early, and more | [What changed, row by row](photutils-isophote.md#what-changed-from-photutils-311) |
| The `moments` and `moments_central` of a source or an aperture without one good pixel, all of them masked, NaN, infinite or off the image | 0 | NaN. The centroid and shape of a source are NaN too, also where `convolved_data` is finite |
| Errors of 0 or NaN under stars that `PSFPhotometry` does not fit, as a group with too few pixels | `ValueError` | The stars have flag 256 and the others are fitted |
| A box of `Background2D` with exactly `exclude_percentile` percent of its pixels masked | Left out for some percentages, such as 41 | Always used |
| The `centroid_quad` of a source whose brightest pixel is at the edge of its box, and Baryon 0.5.0's | That pixel, with errors of NaN | The ordinary centroid and its errors. `centroid_quad_fallback` is true in both (roadmap 4.7.74) |
| Boxes of `Background2D` that are left out, and `ShepardIDWInterpolator` with more than one neighbour, where known values tie for the last place, and Baryon 0.5.0's | One of those that tie | All of them, so that neither the order of the points nor the machine changes the result (roadmap 4.7.74) |

Of what 3.2.0 adds, beside its renamed arguments, Baryon has:

- isophotes with `sigma_clip`, `max_center_shift`, `measure_isophotes`, `make_model_image`,
  `from_table` and `to_aperture` ([isophotes](photutils-isophote.md));
- the source catalog's `centroid=`, `aperture_mask_method=`, `segment_flux_area` and covariances of
  the centroids' errors ([the source catalog](photutils-catalog.md));
- PSF photometry's [places on the sky](photutils-psf-photometry.md#stars-on-the-sky) and
  `position_err_covariance_xy`, and `GriddedPSFModel`'s
  [`make_cutout_model`](photutils-psf.md#a-grid-of-models-and-a-cutout);
- `photutils.utils`' [`pixel_to_sky_covariance`](photutils-utils.md#errors-of-positions-on-the-sky);
- `photutils.background`'s `make_morans_i_map` and `make_morans_i_mask`,
  [a mask of the sources](photutils-background.md#a-mask-of-the-sources-before-the-sky-is-known);
- `photutils.aperture`'s `PillAperture`, `PillAnnulus`, `SkyPillAperture` and `SkyPillAnnulus`,
  [apertures for trails](photutils-pill-apertures.md);
- `photutils.simulation`, [random sources, noise and images](photutils-simulation.md), but for
  `make_gwcs`.

The rest comes with roadmap 4.7.66.

## Very faint and very bright images

An image in erg/s/cm² has values near 1e-17. Photutils 3.1.1 gives wrong answers there without a
warning, and Photutils-Baryon the same answers as for the image in another unit:

| Call | Photutils 3.1.1 near 1e-17 | Photutils-Baryon |
| --- | --- | --- |
| Fits: `PSFPhotometry` without `error=`, `fit_2dgaussian`, `fit_fwhm`, `centroid_1dg` and `centroid_2dg` | The starting values, reported as a success | The fit ([PSF photometry](photutils-psf-photometry.md)) |
| The errors of a place from `PSFPhotometry` | 0 | The errors |
| Places from `DAOStarFinder` | Up to 1.4 pixels off, since the rounding of a sum over its kernel is as large as the image | The places. A sum over the kernel that is rounding alone counts as 0, which can change the last digits for an ordinary image too ([Finding stars](photutils-detection.md)) |

## `photutils`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `PHOTUTILS_APERTURE_CONVERTERS` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `PHOTUTILS_CONVERTERS` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `PHOTUTILS_MANIFEST_URIS` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `PHOTUTILS_PSF_CONVERTERS` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `get_extensions` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `get_resource_mappings` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |

## `photutils.aperture`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `APERTURE_FLAGS` | Not provided | Photutils' registry object of flag definitions: [`decode_aperture_flags`](photutils-aperture.md) names the bits, and the flag table on that page lists them |
| `Aperture` | Not provided | An abstract base class: Baryon has no class inheritance, so each aperture is its own struct with the same properties and methods |
| `ApertureAttribute` | Not provided | A descriptor that checks an attribute when it is set: each aperture checks its arguments in `__init__`, with Photutils' messages |
| `ApertureMask` | Mapped | [`ApertureMask`](photutils-aperture.md#masks-and-bounding-boxes) |
| `AperturePhotometry` | Mapped | [`AperturePhotometry`](photutils-aperture.md); a list of apertures in one call; `to_table` for one aperture |
| `ApertureStats` | Mapped | [`ApertureStats`](photutils-aperture-stats.md), with segmentation masking, `stats[...]`, `select_ids`, `to_table` and cutouts |
| `BoundingBox` | Mapped | [`BoundingBox`](photutils-aperture.md#masks-and-bounding-boxes) |
| `CircularAnnulus` | Mapped | [`CircularAnnulus`](photutils-aperture.md) |
| `CircularAperture` | Mapped | [`CircularAperture`](photutils-aperture.md) |
| `CircularMaskMixin` | Not provided | A mixin giving `to_mask`: each circular aperture has its own `to_mask` |
| `EllipticalAnnulus` | Mapped | [`EllipticalAnnulus`](photutils-aperture.md) |
| `EllipticalAperture` | Mapped | [`EllipticalAperture`](photutils-aperture.md) |
| `EllipticalMaskMixin` | Not provided | A mixin giving `to_mask`: each elliptical aperture has its own `to_mask` |
| `PixelAperture` | Mapped | A trait the nine pixel apertures have, for [functions that take any](photutils-aperture.md#several-apertures-at-once) |
| `PixelPositions` | Not provided | A descriptor that checks positions: each aperture checks them in `__init__`, with Photutils' messages |
| `PolygonAperture` | Mapped | [`PolygonAperture`](photutils-polygon-apertures.md) |
| `PositiveScalar` | Not provided | A descriptor that checks a size: each aperture checks its sizes in `__init__`, with Photutils' messages |
| `PositiveScalarAngle` | Not provided | A descriptor that checks an angular size: each sky aperture checks its sizes in `__init__`, with Photutils' messages |
| `RectangularAnnulus` | Mapped | [`RectangularAnnulus`](photutils-aperture.md) |
| `RectangularAperture` | Mapped | [`RectangularAperture`](photutils-aperture.md) |
| `RectangularMaskMixin` | Not provided | A mixin giving `to_mask`: each rectangular aperture has its own `to_mask` |
| `ScalarAngle` | Not provided | A descriptor that checks `theta`: an angle is a number of radians, taken as given |
| `ScalarAngleOrValue` | Not provided | A descriptor that checks `theta`, as for `ScalarAngle` |
| `SkyAperture` | Mapped | A trait the nine sky apertures have, as `PixelAperture` |
| `SkyCircularAnnulus` | Mapped | [`SkyCircularAnnulus`](photutils-sky-apertures.md) |
| `SkyCircularAperture` | Mapped | [`SkyCircularAperture`](photutils-sky-apertures.md) |
| `SkyCoordPositions` | Not provided | A descriptor that checks positions: a sky aperture takes one `SkyCoord`, of one position or many, or a list of them |
| `SkyEllipticalAnnulus` | Mapped | [`SkyEllipticalAnnulus`](photutils-sky-apertures.md) |
| `SkyEllipticalAperture` | Mapped | [`SkyEllipticalAperture`](photutils-sky-apertures.md) |
| `SkyPolygonAperture` | Mapped | [Sky apertures](photutils-sky-apertures.md); offsets in arcseconds |
| `SkyRectangularAnnulus` | Mapped | [`SkyRectangularAnnulus`](photutils-sky-apertures.md) |
| `SkyRectangularAperture` | Mapped | [`SkyRectangularAperture`](photutils-sky-apertures.md) |
| `aperture_photometry` | Mapped | [`aperture_photometry`](photutils-aperture.md); one aperture a call, [`AperturePhotometry`](photutils-aperture.md#several-apertures-at-once) for several |
| `aperture_to_region` | Not provided | A region holds its aperture: `Region(aperture)` of [`regions`](regions.md) |
| `decode_aperture_flags` | Mapped | [`decode_aperture_flags`](photutils-aperture.md) |
| `region_to_aperture` | Not provided | A region holds its aperture: `region.aperture` of [`regions`](regions.md) |

## `photutils.background`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `Background2D` | Mapped | [`Background2D`](photutils-background.md#background2d) |
| `BackgroundBase` | Not provided | Its subclasses are joined in the union [`BackgroundEstimator`](photutils-background.md#estimators); [a function](photutils-background.md#an-estimator-of-your-own) is an estimator of your own |
| `BackgroundRMSBase` | Not provided | Its subclasses are joined in the union [`RMSEstimator`](photutils-background.md#estimators); a function, as for `BackgroundBase` |
| `BiweightLocationBackground` | Mapped | [`BiweightLocationBackground`](photutils-background.md#estimators), as a setting for `Background2D` and `LocalBackground` and called on its own, of the whole or along an axis |
| `BiweightScaleBackgroundRMS` | Mapped | [`BiweightScaleBackgroundRMS`](photutils-background.md#estimators), as a setting for `Background2D` and `LocalBackground` and called on its own, of the whole or along an axis |
| `BkgIDWInterpolator` | Not provided | Deprecated in Photutils 3.0; `Background2D` always resamples by its cubic spline |
| `BkgZoomInterpolator` | Not provided | Deprecated in Photutils 3.0; `Background2D` always resamples by its cubic spline |
| `LocalBackground` | Mapped | [`LocalBackground`](photutils-background.md#localbackground) |
| `MADStdBackgroundRMS` | Mapped | [`MADStdBackgroundRMS`](photutils-background.md#estimators), as a setting for `Background2D` and `LocalBackground` and called on its own, of the whole or along an axis |
| `MMMBackground` | Mapped | [`MMMBackground`](photutils-background.md#estimators), as a setting for `Background2D` and `LocalBackground` and called on its own, of the whole or along an axis |
| `MeanBackground` | Mapped | [`MeanBackground`](photutils-background.md#estimators), as a setting for `Background2D` and `LocalBackground` and called on its own, of the whole or along an axis |
| `MedianBackground` | Mapped | [`MedianBackground`](photutils-background.md#estimators), as a setting for `Background2D` and `LocalBackground` and called on its own, of the whole or along an axis |
| `ModeEstimatorBackground` | Mapped | [`ModeEstimatorBackground`](photutils-background.md#estimators), as a setting for `Background2D` and `LocalBackground` and called on its own, of the whole or along an axis |
| `SExtractorBackground` | Mapped | [`SExtractorBackground`](photutils-background.md#estimators), as a setting for `Background2D` and `LocalBackground` and called on its own, of the whole or along an axis |
| `StdBackgroundRMS` | Mapped | [`StdBackgroundRMS`](photutils-background.md#estimators), as a setting for `Background2D` and `LocalBackground` and called on its own, of the whole or along an axis |

## `photutils.centroids`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `CentroidQuadratic` | Mapped | [`CentroidQuadratic`](photutils-centroids.md#the-centroids) |
| `centroid_1dg` | Mapped | [`centroid_1dg`](photutils-centroids.md#the-centroids); within 1e-12 pixels |
| `centroid_2dg` | Mapped | [`centroid_2dg`](photutils-centroids.md#the-centroids); within 1e-12 pixels |
| `centroid_com` | Mapped | [`centroid_com`](photutils-centroids.md#the-centroids); images only |
| `centroid_quadratic` | Mapped | [`centroid_quadratic`](photutils-centroids.md#the-centroids); one side for both axes, within 1e-13 pixels |
| `centroid_sources` | Mapped | [`centroid_sources`](photutils-centroids.md#the-centroids); `centroid_func` is a function of the image and the mask, or of the image, its errors and the mask, or a `CentroidQuadratic` |
| `centroid_symmetry` | Mapped | [`centroid_symmetry`](photutils-centroids.md#the-centroids) |

## `photutils.converters`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AiryDiskPRFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `AiryDiskPSFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `CircularAnnulusConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `CircularApertureConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `CircularGaussianPRFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `CircularGaussianPSFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `CircularGaussianSigmaPRFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `EllipticalAnnulusConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `EllipticalApertureConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `GaussianPRFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `GaussianPSFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `GriddedPSFModelConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `ImagePSFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `MoffatPRFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `MoffatPSFConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `PolygonApertureConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `RectangularAnnulusConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `RectangularApertureConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |
| `STDPSFGridConverter` | Not provided | ASDF serialization: Baryon has no ASDF reader or writer |

## `photutils.datasets`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `apply_poisson_noise` | Mapped | [`apply_poisson_noise`](photutils-datasets.md) |
| `get_path` | Not provided | Downloads remote example files, whose licences do not allow copying; use the generated images |
| `load_irac_psf` | Not provided | Downloads remote example files, whose licences do not allow copying; use the generated images |
| `load_simulated_hst_star_image` | Not provided | Downloads remote example files, whose licences do not allow copying; use the generated images |
| `load_spitzer_catalog` | Not provided | Downloads remote example files, whose licences do not allow copying; use the generated images |
| `load_spitzer_image` | Not provided | Downloads remote example files, whose licences do not allow copying; use the generated images |
| `load_star_image` | Not provided | Downloads remote example files, whose licences do not allow copying; use the generated images |
| `make_100gaussians_image` | Mapped | [`make_100gaussians_image`](photutils-datasets.md) |
| `make_4gaussians_image` | Mapped | [`make_4gaussians_image`](photutils-datasets.md) |
| `make_gwcs` | Not provided | It waits for a GWCS library: GWCS is a different standard from FITS WCS (roadmap 4.7.66) |
| `make_model_image` | Mapped | [`make_model_image`](photutils-datasets.md#simulated-images); a box for each source as `model_shapes=` |
| `make_model_params` | Mapped | [`make_model_params`](photutils-datasets.md#simulated-images); ranges in a `dict` |
| `make_noise_image` | Mapped | [`make_noise_image`](photutils-datasets.md) |
| `make_random_models_table` | Mapped | [`make_random_models_table`](photutils-datasets.md#simulated-images) |
| `make_wcs` | Mapped | [`make_wcs`](photutils-datasets.md#a-world-coordinate-system) |
| `params_table_to_models` | Mapped | [`params_table_to_models`](photutils-datasets.md#simulated-images) |

## `photutils.detection`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `DAOStarFinder` | Mapped | [`DAOStarFinder`](photutils-detection.md#daostarfinder) |
| `IRAFStarFinder` | Mapped | [`IRAFStarFinder`](photutils-detection.md#irafstarfinder) |
| `StarFinder` | Mapped | [`StarFinder`](photutils-detection.md#starfinder) |
| `StarFinderBase` | Not provided | Each finder is its own struct with `find_stars` and `__call__`; a finder of your own for PSF photometry has the trait [`PSFFinder`](photutils-psf-photometry.md#a-fitter-or-a-finder-of-your-own-choice) |
| `StarFinderCatalogBase` | Not provided | Each finder returns its table; the catalog object is not exposed |
| `find_peaks` | Mapped | [`find_peaks`](photutils-detection.md#find_peaks); with `centroid_func`, `error` and `wcs` |

## `photutils.isophote`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `BILINEAR` | Mapped | [`BILINEAR`](photutils-isophote.md#ellipsesample), an integrator's name |
| `Ellipse` | Mapped | [`Ellipse` and `fit_image`](photutils-isophote.md#ellipse-and-fit_image); a mask is its own argument; the geometry is copied |
| `EllipseFitter` | Mapped | Inside [`fit_image`](photutils-isophote.md#ellipse-and-fit_image) and `fit_isophote`; not public |
| `EllipseGeometry` | Mapped | [`EllipseGeometry`](photutils-isophote.md#ellipsegeometry); `fix` is a list |
| `EllipseSample` | Mapped | [`EllipseSample`](photutils-isophote.md#ellipsesample); a mask is its own argument |
| `INTEGRATORS` | Not provided | A dictionary from the integrators' names to Photutils' internal classes: [`integration_mode`](photutils-isophote.md#ellipsesample) takes the names |
| `Isophote` | Mapped | [`Isophote`](photutils-isophote.md#isophote-and-isophotelist); made by the fit only; no `sample`; `to_table` gives the main columns as a `DataFrame` |
| `IsophoteList` | Mapped | [`IsophoteList`](photutils-isophote.md#isophote-and-isophotelist), used as a list; `to_table` gives the main columns as a `DataFrame` |
| `MEAN` | Mapped | [`MEAN`](photutils-isophote.md#ellipsesample), an integrator's name |
| `MEDIAN` | Mapped | [`MEDIAN`](photutils-isophote.md#ellipsesample), an integrator's name |
| `NEAREST_NEIGHBOR` | Mapped | [`NEAREST_NEIGHBOR`](photutils-isophote.md#ellipsesample), an integrator's name |
| `build_ellipse_model` | Mapped | [`build_ellipse_model`](photutils-isophote.md#make_model_image-and-build_ellipse_model) |
| `first_and_second_harmonic_function` | Mapped | [Harmonic fits](photutils-isophote.md#harmonic-fits) |
| `fit_first_and_second_harmonics` | Mapped | [Harmonic fits](photutils-isophote.md#harmonic-fits); gives a `HarmonicFit`, not a pair |
| `fit_upper_harmonic` | Mapped | [Harmonic fits](photutils-isophote.md#harmonic-fits); gives a `HarmonicFit`, not a pair |

## `photutils.morphology`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `data_properties` | Mapped | [`data_properties`](photutils-utils.md#gini-and-data_properties); a one-source `SourceCatalog` whose properties are arrays of one value; `wcs` gives the sky properties |
| `gini` | Mapped | [`gini`](photutils-utils.md#gini-and-data_properties); a mask is its own argument |

## `photutils.profiles`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `CurveOfGrowth` | Mapped | [`CurveOfGrowth`](photutils-profiles.md#the-curves-of-growth); sizes and values read as arrays; sizes from an enclosed flux to 1e-12 relative; no `apertures` |
| `EllipticalCurveOfGrowth` | Mapped | [`EllipticalCurveOfGrowth`](photutils-profiles.md#the-curves-of-growth); `theta` in radians; as `CurveOfGrowth` |
| `EnsquaredCurveOfGrowth` | Mapped | [`EnsquaredCurveOfGrowth`](photutils-profiles.md#the-curves-of-growth); as `CurveOfGrowth` |
| `ProfileBase` | Not provided | Each profile class holds its own fields and methods; Baryon has no abstract base classes |
| `RadialProfile` | Mapped | [`RadialProfile`](photutils-profiles.md#radialprofile) |

## `photutils.psf`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `AiryDiskPRF` | Mapped | [`AiryDiskPRF`](photutils-psf.md#the-functional-models); numbers without units |
| `AiryDiskPSF` | Mapped | [`AiryDiskPSF`](photutils-psf.md#the-functional-models); numbers without units |
| `CircularGaussianPRF` | Mapped | [`CircularGaussianPRF`](photutils-psf.md#the-functional-models); numbers without units |
| `CircularGaussianPSF` | Mapped | [`CircularGaussianPSF`](photutils-psf.md#the-functional-models); numbers without units |
| `CircularGaussianSigmaPRF` | Mapped | [`CircularGaussianSigmaPRF`](photutils-psf.md#the-functional-models); numbers without units |
| `EPSFBuildResults` | Mapped | [`EPSFBuildResults`](photutils-epsf.md#building-the-model) |
| `EPSFBuilder` | Mapped | [`EPSFBuilder`](photutils-epsf.md#building-the-model); no `fitter`, and `recentering_func` by name |
| `EPSFFitter` | Not provided | Deprecated in Photutils 3.0 and removed in 4.0; `EPSFBuilder` fits |
| `EPSFStar` | Mapped | [`EPSFStar`](photutils-epsf.md#choosing-the-stars) |
| `EPSFStars` | Mapped | [`EPSFStars`](photutils-epsf.md#choosing-the-stars) |
| `GaussianPRF` | Mapped | [`GaussianPRF`](photutils-psf.md#the-functional-models); numbers without units |
| `GaussianPSF` | Mapped | [`GaussianPSF`](photutils-psf.md#the-functional-models); numbers without units |
| `GriddedPSFModel` | Mapped | [`GriddedPSFModel`](photutils-psf.md#models-from-images); images and places as arguments, not an `NDData`; no `read` |
| `GriddedPSFModelRead` | Not provided | The class behind `GriddedPSFModel.read`; call `stdpsf_reader` or `webbpsf_reader` |
| `ImagePSF` | Mapped | [`ImagePSF`](photutils-psf.md#models-from-images); no `interpolator` |
| `IterativePSFPhotometry` | Mapped | [`IterativePSFPhotometry`](photutils-psf-photometry.md#stars-that-overlap); no `fit_results`; `unit` holds the image's |
| `LinkedEPSFStar` | Not provided | [`EPSFStars.linked`](photutils-epsf.md#choosing-the-stars) says which images are of one star |
| `MoffatPRF` | Mapped | [`MoffatPRF`](photutils-psf.md#the-functional-models); numbers without units |
| `MoffatPSF` | Mapped | [`MoffatPSF`](photutils-psf.md#the-functional-models); numbers without units |
| `ONE_PLANE` | Not provided | A constant inside `GriddedPSFModel` |
| `PSFDataProcessor` | Not provided | A part of `PSFPhotometry` that Photutils lets show; Baryon has its own |
| `PSFFitter` | Not provided | A part of `PSFPhotometry` that Photutils lets show; Baryon has its own |
| `PSFPhotometry` | Mapped | [`PSFPhotometry`](photutils-psf-photometry.md#fitting-the-stars-of-an-image); starts from a `PSFInitParams`; `unit` holds the image's |
| `PSFResultsAssembler` | Not provided | A part of `PSFPhotometry` that Photutils lets show; Baryon has its own |
| `PSF_FLAGS` | Mapped | [The bits](photutils-psf-photometry.md#the-table) and `decode_psf_flags`; no object of constants |
| `STDPSFGrid` | Mapped | [`STDPSFGrid`](photutils-psf.md#looking-at-a-grid-of-models) |
| `SourceGrouper` | Mapped | [`SourceGrouper`](photutils-psf-photometry.md#stars-that-overlap) |
| `SourceGroups` | Mapped | [`SourceGroups`](photutils-psf-photometry.md#stars-that-overlap) |
| `UNIT_WEIGHT` | Not provided | A constant inside `GriddedPSFModel` |
| `ZERO_WEIGHT` | Not provided | A constant inside `GriddedPSFModel` |
| `decode_psf_flags` | Mapped | [`decode_psf_flags`](photutils-psf-photometry.md#the-table); `return_bit_values` is written out as `True` or `False` |
| `extract_stars` | Mapped | [`extract_stars`](photutils-epsf.md#choosing-the-stars); places in a `PSFInitParams` or a `SkyCoord` |
| `fit_2dgaussian` | Mapped | [`fit_2dgaussian`](photutils-psf-photometry.md#one-star-or-its-width) |
| `fit_fwhm` | Mapped | [`fit_fwhm`](photutils-psf-photometry.md#one-star-or-its-width) |
| `grid_from_epsfs` | Not provided | Deprecated in Photutils 3.0 and removed in 4.0; use `GriddedPSFModel` |
| `make_epsf_from_psf` | Mapped | [`make_epsf_from_psf`](photutils-epsf.md#from-a-finely-drawn-psf) |
| `make_psf_model` | Not provided | Deprecated in Photutils 3.1 and removed in 4.0 |
| `make_psf_model_image` | Mapped | [`make_psf_model_image`](photutils-datasets.md#simulated-images); ranges in a `dict` |
| `stdpsf_reader` | Mapped | [`stdpsf_reader`](photutils-psf.md#reading-hubble-and-webb-models) |
| `webbpsf_reader` | Mapped | [`webbpsf_reader`](photutils-psf.md#reading-hubble-and-webb-models); `meta` holds three cards |

## `photutils.psf_matching`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `CosineBellWindow` | Mapped | [`CosineBellWindow`](photutils-psf-matching.md#the-windows) |
| `HanningWindow` | Mapped | [`HanningWindow`](photutils-psf-matching.md#the-windows) |
| `SplitCosineBellWindow` | Mapped | [`SplitCosineBellWindow`](photutils-psf-matching.md#the-windows); the same warning for `alpha + beta` above 1 |
| `TopHatWindow` | Mapped | [`TopHatWindow`](photutils-psf-matching.md#the-windows) |
| `TukeyWindow` | Mapped | [`TukeyWindow`](photutils-psf-matching.md#the-windows) |
| `create_matching_kernel` | Mapped | [`create_matching_kernel`](photutils-psf-matching.md#make_kernel-and-make_wiener_kernel); no deprecation warning |
| `make_kernel` | Mapped | [`make_kernel`](photutils-psf-matching.md#make_kernel-and-make_wiener_kernel); one of the five windows or a function; to about 1e-12, Baryon's own Fourier transforms |
| `make_wiener_kernel` | Mapped | [`make_wiener_kernel`](photutils-psf-matching.md#make_kernel-and-make_wiener_kernel); as `make_kernel` |
| `resize_psf` | Mapped | [`resize_psf`](photutils-psf-matching.md#resize_psf) |

## `photutils.segmentation`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `SEGMENTATION_FLAGS` | Not provided | Photutils' registry object of flag definitions: [`decode_segmentation_flags`](photutils-catalog.md#making-a-catalog) names the bits |
| `Segment` | Mapped | [`Segment`](photutils-segmentation.md#segments-and-outlines); `mask` in place of the masked arrays; its `polygon` is an `Outline` |
| `SegmentationImage` | Mapped | [`SegmentationImage`](photutils-segmentation.md#segmentationimage); labels are given as lists; `polygons` are `Outline`s with GDAL's rings; patches and `plot_patches` drawn as Photutils draws them; `imshow` and `imshow_map` draw on an axes with matplotlib's pixels; `cmap` is a table of RGBA colours; `segm[10:50, 20:80]`; `to_regions` gives [`Regions`](regions.md) |
| `SourceCatalog` | Mapped | [`SourceCatalog`](photutils-catalog.md); arrays always, no units; cutouts as lists, `cutout_mask` for the masked forms; sky properties with `wcs=`; 3.2.0's `centroid=`, `aperture_mask_method=`, `segment_flux_area` and error covariances, not its adaptive moments; `catalog[...]`, `select_label` and `select_labels`; per-source apertures as lists, a Kron one always an ellipse; other columns than `to_table()`'s go in [a `DataFrame` that names them](photutils-catalog.md#choosing-the-tables-columns); `detection_catalog` as Photutils |
| `SourceFinder` | Mapped | [`SourceFinder`](photutils-segmentation.md#detecting-and-deblending-in-one-call); one thread |
| `deblend_sources` | Mapped | [`deblend_sources`](photutils-segmentation.md#deblending); one thread; the result carries Photutils' [deblending record](photutils-segmentation.md#the-deblending-record) |
| `decode_segmentation_flags` | Mapped | [`SourceCatalog`](photutils-catalog.md#making-a-catalog) |
| `detect_sources` | Mapped | [`detect_sources`](photutils-segmentation.md#detecting-sources); images only |
| `detect_threshold` | Mapped | [`detect_threshold`](photutils-segmentation.md#detecting-sources); background and error both numbers or both images |
| `make_2dgaussian_kernel` | Mapped | [`make_2dgaussian_kernel`](photutils-segmentation.md#detecting-and-deblending-in-one-call) |

## `photutils.utils`

| Name | Status | Baryon, or the row, or why not |
| --- | --- | --- |
| `CutoutImage` | Mapped | [`CutoutImage`](photutils-utils.md#cutoutimage); always a copy |
| `DeblendWarning` | Mapped | [`DeblendWarning`](photutils-segmentation.md#deblending) |
| `ImageDepth` | Mapped | [`ImageDepth`](photutils-utils.md#imagedepth); the clipper as the second argument; no progress bar |
| `NoDetectionsWarning` | Mapped | [`NoDetectionsWarning`](photutils-detection.md#for-photutils-users) |
| `PhotutilsDeprecationWarning` | Not provided | Photutils' deprecated names and arguments are not here to warn of: the error for `xcentroid` or `npixels` says to write `x_centroid` or `n_pixels` |
| `ShepardIDWInterpolator` | Mapped | [`ShepardIDWInterpolator`](photutils-utils.md#shepardidwinterpolator); positions one per row, or an array of numbers along a line; every point as near as the last neighbour is used, as in 3.2.0 |
| `calc_total_error` | Mapped | [`calc_total_error`](photutils-utils.md#calc_total_error); no units |
| `circular_footprint` | Mapped | [`circular_footprint`](photutils-utils.md#circular_footprint); a whole-number radius and image |
| `compute_pixel_area_map` | Mapped | [Pixel areas](photutils-utils.md#pixel-areas); the same warning for a step cut down |
| `compute_pixel_areas` | Mapped | [Pixel areas](photutils-utils.md#pixel-areas); one number or a 1-D or 2-D array |
| `make_random_cmap` | Mapped | [`make_random_cmap`](photutils-utils.md#make_random_cmap); the colour table as an array; other colours for a seed |
