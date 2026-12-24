# Photutils' user guide, in Baryon

Every code example of the user guide of Photutils 3.1.1 was run in Python and in Baryon, page by
page, and what the two printed was compared (roadmap 4.7.57, December 2026, on Linux). This page
says how close the numbers are, how to write the lines that read differently in Baryon, and which
examples were left out and why. For one name, look in the [coverage list](photutils-coverage.md).

## Every page that computes something

Python ran Photutils 3.1.1, AstroPy 8.0.3 and NumPy 2.5.5. "The same" means that every number
printed is the same.

| Page | The numbers | Reference |
| --- | --- | --- |
| Aperture photometry | The same; the sizes of an aperture carried to the sky or back agree to 2e-12 | [Apertures](photutils-aperture.md), [statistics](photutils-aperture-stats.md) |
| Background estimation | The same for the statistics and the first map. In the map of the turned image, 27 of 680 boxes are filled from another box at the same distance, and the map differs around them by 3e-4 to 3e-2 | [Background](photutils-background.md) |
| Centroids | The same | [Centroids](photutils-centroids.md) |
| Curves of growth | The same, but for one inverse in its 15th digit | [Profiles](photutils-profiles.md) |
| Datasets and simulation | The same, seeded noise and random stars included | [Datasets](photutils-datasets.md) |
| Star detection | The same, on a made field | [Detection](photutils-detection.md) |
| Building an ePSF | To 1e-11 on a made field, and to 1e-9 where the guide picks another fitter | [ePSF](photutils-epsf.md) |
| Source grouping | The same | [PSF photometry](photutils-psf-photometry.md#stars-that-overlap) |
| Elliptical isophotes | As Photutils 3.2.0, which corrected 3.1.1: 47 of the example's 55 to 1e-6 and 5 to 1e-5. The 3 outermost, fainter than the noise, differ freely, as they do in Photutils when a pixel changes in its last digit | [Isophotes](photutils-isophote.md) |
| Morphology | The same | [Catalog](photutils-catalog.md) |
| PSF photometry | The same to about 9 digits, where a fit ends | [PSF photometry](photutils-psf-photometry.md), [models](photutils-psf.md) |
| PSF matching | To 2e-13 | [PSF matching](photutils-psf-matching.md) |
| Radial profiles | The same | [Profiles](photutils-profiles.md) |
| Segmentation | The same | [Segmentation](photutils-segmentation.md), [catalog](photutils-catalog.md) |

Two pages read a Hubble image and Spitzer star images that Photutils downloads. Those examples
ran on made images in both languages instead, with the same calls.

## Lines that read differently

A table prints as a [DataFrame](dataframes.md), with other spacing than an AstroPy table, and its
columns are fixed when the program compiles.

| In the guide | In Baryon |
| --- | --- |
| `theta=Angle(45, 'deg')` for an aperture | `theta=45.0 * u.deg`, which Photutils takes too |
| `AperturePhotometry(data, [small, large]).to_table()`, with columns `flux_0`, `flux_1` | Read `phot.flux[:, 0]` and `phot.flux[:, 1]`; a table is for one aperture |
| `cat.to_table(columns=columns)` | Read the catalog's properties, such as `cat.segment_flux` |
| `table['x'].info.format = '.2f'` | Format where you print, `f"{x:.2f}"` |
| `phot_table['total_bkg'] = values` | `phot_table.assign(total_bkg=values)`, a new table |
| `segment_map = detect_sources(...)`, a star finder's table, `psfphot(data)` | The same call, then `if segment_map is None: return`: a result that may be `None` is checked before use |
| `make_psf_model_image(..., flux=(500, 700))`, `make_model_params(..., flux=(100, 500))` | The ranges in a dict: `{"flux": (500, 700)}` |
| `init_params['x'] = 63`, a table | `PSFInitParams(x, y)` |
| `psf_model.flux.bounds = (low, high)` | `psf_model.flux.min = low` and `psf_model.flux.max = high` |
| `PSFPhotometry(model, shape, finder=finder)` twice | `finder=finder.copy()` the first time: the finder moves into the photometry |
| `psfphot.finder_results` | Call the finder yourself, `finder(data)` |
| `class DoubleGaussianPSF(Fittable2DModel)` | A struct with the trait `PSFModel`: [a star of your own](photutils-psf.md#a-star-of-your-own) |
| `EPSFBuilder(alias_passband=0.85, fit_shape=7)` | `EPSFBuilder(passband=0.85, fit_box=(7, 7))` |
| `extract_stars(nddata, table, size=25)` | `extract_stars(nddata, PSFInitParams(x, y), size=25)` |
| `labels=1` for one aperture | `labels=[1]` |

## Examples left out

| Example | Why |
| --- | --- |
| Every plot: `imshow`, `simple_norm`, `plot`, `plot_meshes`, `plot_patches` and the window functions' pictures | They compute nothing new, and the drawing is [`byplot`](plotting.md)'s, not Matplotlib's. The plot methods themselves are built and tested on their own pages |
| Saving apertures and models as ASDF | Baryon has no ASDF reader or writer |
| `make_gwcs` | Baryon has no `gwcs` package; `make_wcs` gives the same sky |
| `ThreadPoolExecutor`, `n_threads=`, Bottleneck | Baryon uses every core without being asked |
| `cat.release_cache()` | A catalog keeps no computed columns to release |
| Swapping an array's bytes | [Reading a FITS file](astrobaryon-table-fits.md) already gives numbers in the machine's order |
| `progress_bar=` | Not taken |
| ePSF stars linked between dithered images | The guide shows it with `[...]` for the data, so there is nothing to run. It is built, and [tested](photutils-epsf.md#validation) against Photutils |
| The pages on geometry, utilities and the isophote questions | They hold no example |

## The examples in the descriptions

Photutils' functions and classes carry examples of their own, in the text that `help()` shows. All
that print a number were run the same way (roadmap 4.7.61), and every number is the same, seeded
random numbers included, but for the last few digits where a fit ends. Beside the lines above,
these read differently:

| In the example | In Baryon |
| --- | --- |
| `centroid_sources(data, (25, 91), (40, 61))` | `Array([25.0, 91.0])` and `Array([40.0, 61.0])` |
| `CircularAperture((pos1, pos2, pos3), 3.0)` | A list, `[pos1, pos2, pos3]` |
| `SkyCoord(ra=[10, 20], dec=[30, 40], unit='deg')` | `SkyCoord(ra=Array([10.0, 20.0]) * u.deg, dec=Array([30.0, 40.0]) * u.deg)` |
| `sigma_clip` given to several estimators | `sigma_clip.copy()`: it moves into the one that takes it |
| `model.x_0 = 0.25` | `model.x_0.value = 0.25` |
| `fit.results['fwhm_fit']` | `fit.param_fit("fwhm")` |
| `idw([0.5, 0.6])`, one position in a plane | `idw(Array([[0.5, 0.6]]))`, an array of one value |
| `decode_aperture_flags(10, return_bit_values=True)` | Test the bits with `&` |

A [region](regions.md) holds its aperture, so `Region(aperture)` and `region.aperture` do the work of
`aperture_to_region` and `region_to_aperture`.

## Validation

`crates/driver/tests/build/photutils_user_guide.rs` runs the calls this pass added, and a star model
of the program's own, against what `tests/fixtures/photutils_user_guide/record.py` recorded with
Photutils 3.1.1, and the calls of the descriptions against `tests/fixtures/photutils_descriptions/`.
The numbers the other examples use are checked by the tests of each page above.
