"""Writes `warnings_<area>.byn` and `warnings_<area>.txt`: calls that make Photutils warn, as
programs of ours, and the warnings Photutils 3.1.1 gives for the same calls (roadmap 1.7.26).

Each case is a few lines that both languages read alike. Run it here with Photutils 3.1.1 on the
path: `python3 record_warnings.py`. An area's name as an argument writes that area only. The two
isophote cases follow Photutils 3.2.0 instead (roadmap 4.7.65), with Baryon's names for the settings
the messages speak of: put their lines of `warnings_profiles.txt` back after recording it."""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parents[1]))

from warning_cases import write

# The image every area starts from: round stars on a level of 0, as both languages make it.
STARS = '''
def stars(places: list[tuple[f64, f64]], shape: tuple[int, int]) -> Array[f64, 2]:
    """An image of `shape` with a round star of height 100 at each of `places`, `(x, y)`."""
    image: Array[f64, 2] = Array.zeros((shape[0], shape[1]))
    for i in range(shape[0]):
        for j in range(shape[1]):
            for x, y in places:
                far = (f64(j) - x) ** 2 + (f64(i) - y) ** 2
                image[i, j] += 100.0 * exp(-far / 4.5)
    return image


def numbered(shape: tuple[int, int]) -> Array[f64, 2]:
    """An image of `shape` whose pixels are all different, and small."""
    image: Array[f64, 2] = Array.zeros((shape[0], shape[1]))
    for i in range(shape[0]):
        for j in range(shape[1]):
            image[i, j] = sin(f64(7 * i + 13 * j)) + 2.0
    return image
'''

# Each area: the lines that import what its cases use, and the cases, a name and its lines.
AREAS = {
    "segmentation": (
        """
        from photutils.background import MeanBackground, Background2D
        from photutils.segmentation import SegmentationImage, SourceFinder
        from photutils.segmentation import deblend_sources, detect_sources, detect_threshold
        """,
        [
            ("nothing_found", "detect_sources(stars([(10.0, 10.0)], (21, 21)), 500.0, 5)"),
            ("too_few_pixels", "detect_sources(stars([(10.0, 10.0)], (21, 21)), 99.0, 5)"),
            ("found", "detect_sources(stars([(10.0, 10.0)], (21, 21)), 10.0, 5)"),
            ("below_zero", "detect_sources(stars([(10.0, 10.0)], (21, 21)) - 5.0, -1.0, 5)"),
            ("zero", "detect_sources(stars([(10.0, 10.0)], (21, 21)), 0.0, 5)"),
            ("array_below_zero", """
                image = stars([(10.0, 10.0)], (21, 21)) - 5.0
                detect_sources(image, Array.ones((21, 21)) * -1.0, 5)
            """),
            ("not_finite", """
                image = numbered((21, 21))
                image[3, 4] = nan
                detect_threshold(image, 2.0)
            """),
            ("finite", "detect_threshold(numbered((21, 21)), 2.0)"),
            ("finder_found_none", """
                finder = SourceFinder(n_pixels=5)
                finder(stars([(10.0, 10.0)], (21, 21)), 500.0)
            """),
            ("finder", """
                finder = SourceFinder(n_pixels=5)
                finder(stars([(10.0, 10.0), (15.0, 10.0)], (21, 31)), 10.0)
            """),
            ("finder_below_zero", """
                finder = SourceFinder(n_pixels=5)
                finder(stars([(10.0, 10.0), (15.0, 10.0)], (21, 31)) - 5.0, -1.0)
            """),
            ("deblend_below_zero", """
                image = stars([(10.0, 10.0), (15.0, 10.0)], (21, 31)) - 5.0
                segments = detect_sources(image, -4.0, 5)
                if segments is not None:
                    deblend_sources(image, segments, 5)
            """),
            ("deblend_linear", """
                image = stars([(10.0, 10.0), (15.0, 10.0)], (21, 31)) - 5.0
                segments = detect_sources(image, -4.0, 5)
                if segments is not None:
                    deblend_sources(image, segments, 5, mode="linear")
            """),
            ("no_labels", """
                segments = SegmentationImage(Array.zeros((5, 5), int))
                segments.relabel_consecutive()
            """),
            ("background_not_finite", """
                image = numbered((40, 40))
                image[3, 4] = inf
                Background2D(image, (10, 10))
            """),
            ("background_masked", """
                image = numbered((40, 40))
                mask = Array.zeros((40, 40), bool)
                image[3, 4] = inf
                mask[3, 4] = True
                Background2D(image, (10, 10), mask=mask)
            """),
        ],
    ),
    "detection": (
        """
        from photutils.detection import DAOStarFinder, IRAFStarFinder, StarFinder, find_peaks
        """,
        [
            ("daofind_none", """
                finder = DAOStarFinder(threshold=500.0, fwhm=3.5)
                finder(stars([(10.0, 10.0)], (21, 21)))
            """),
            ("daofind_all_refused", """
                finder = DAOStarFinder(threshold=5.0, fwhm=3.5, sharpness_range=(5.0, 6.0))
                finder(stars([(10.0, 10.0)], (21, 21)))
            """),
            ("daofind", """
                finder = DAOStarFinder(threshold=5.0, fwhm=3.5)
                finder(stars([(10.0, 10.0)], (21, 21)))
            """),
            ("daofind_flat", """
                finder = DAOStarFinder(threshold=5.0, fwhm=3.5)
                finder(Array.ones((21, 21)))
            """),
            ("iraffind_none", """
                finder = IRAFStarFinder(threshold=500.0, fwhm=3.5)
                finder(stars([(10.0, 10.0)], (21, 21)))
            """),
            ("iraffind_all_refused", """
                finder = IRAFStarFinder(threshold=5.0, fwhm=3.5, sharpness_range=(5.0, 6.0))
                finder(stars([(10.0, 10.0)], (21, 21)))
            """),
            ("starfinder_none", """
                finder = StarFinder(500.0, stars([(5.0, 5.0)], (11, 11)))
                finder(stars([(10.0, 10.0)], (21, 21)))
            """),
            ("starfinder_all_refused", """
                finder = StarFinder(5.0, stars([(5.0, 5.0)], (11, 11)), peak_max=1.0)
                finder(stars([(10.0, 10.0)], (21, 21)))
            """),
            ("peaks_none", "find_peaks(stars([(10.0, 10.0)], (21, 21)), 500.0)"),
            ("peaks_flat", "find_peaks(Array.ones((21, 21)), 0.5)"),
            ("peaks", "find_peaks(stars([(10.0, 10.0)], (21, 21)), 50.0)"),
        ],
    ),
    "centroids": (
        """
        from photutils.centroids import centroid_1dg, centroid_2dg, centroid_com
        from photutils.centroids import centroid_quadratic, centroid_sources, centroid_symmetry
        """,
        [
            ("com_not_finite", """
                image = stars([(5.0, 5.0)], (11, 11))
                image[1, 1] = nan
                centroid_com(image)
            """),
            ("com_masked", """
                image = stars([(5.0, 5.0)], (11, 11))
                mask = Array.zeros((11, 11), bool)
                image[1, 1] = nan
                mask[1, 1] = True
                centroid_com(image, mask=mask)
            """),
            ("com_zero", "centroid_com(Array.zeros((11, 11)))"),
            ("quadratic", "centroid_quadratic(stars([(5.0, 5.0)], (11, 11)))"),
            ("quadratic_not_finite", """
                image = stars([(5.0, 5.0)], (11, 11))
                image[1, 1] = nan
                centroid_quadratic(image)
            """),
            ("quadratic_edge", "centroid_quadratic(stars([(0.0, 5.0)], (11, 11)))"),
            ("quadratic_flat", "centroid_quadratic(Array.ones((11, 11)))"),
            ("quadratic_zero", "centroid_quadratic(Array.zeros((11, 11)))"),
            ("quadratic_few_pixels", """
                image = stars([(5.0, 5.0)], (11, 11))
                mask = Array.ones((11, 11), bool)
                mask[5, 4] = False
                mask[5, 5] = False
                mask[5, 6] = False
                centroid_quadratic(image, mask=mask)
            """),
            ("quadratic_large_box", """
                centroid_quadratic(stars([(5.0, 5.0)], (11, 11)), fit_boxsize=15)
            """),
            ("quadratic_no_maximum", """
                image = 200.0 - stars([(5.0, 5.0)], (11, 11))
                image[5, 5] = 201.0
                centroid_quadratic(image)
            """),
            ("symmetry_not_finite", """
                image = stars([(5.0, 5.0)], (11, 11))
                image[1, 1] = nan
                centroid_symmetry(image)
            """),
            ("1dg_not_finite", """
                image = stars([(5.0, 5.0)], (11, 11))
                image[1, 1] = nan
                centroid_1dg(image)
            """),
            ("2dg_not_finite", """
                image = stars([(5.0, 5.0)], (11, 11))
                image[1, 1] = nan
                centroid_2dg(image)
            """),
            ("2dg", "centroid_2dg(stars([(5.0, 5.0)], (11, 11)))"),
            ("sources", """
                image = stars([(10.0, 10.0), (20.0, 12.0)], (31, 31))
                centroid_sources(image, Array([10.0, 20.0]), Array([10.0, 12.0]), box_size=7)
            """),
            ("sources_not_finite", """
                image = stars([(10.0, 10.0), (20.0, 12.0)], (31, 31))
                image[8, 8] = nan
                centroid_sources(image, Array([10.0, 20.0]), Array([10.0, 12.0]), box_size=7)
            """),
            ("sources_masked", """
                image = stars([(10.0, 10.0), (20.0, 12.0)], (31, 31))
                mask = Array.zeros((31, 31), bool)
                for i in range(7, 14):
                    for j in range(7, 14):
                        mask[i, j] = not (i == 10 and j > 8 and j < 12)
                centroid_sources(
                    image, Array([10.0, 20.0]), Array([10.0, 12.0]), box_size=7, mask=mask
                )
            """),
        ],
    ),
    "profiles": (
        """
        from photutils.isophote import Ellipse, EllipseGeometry
        from photutils.profiles import CurveOfGrowth, RadialProfile
        from photutils.psf_matching import SplitCosineBellWindow
        """,
        [
            ("growth_zero", """
                curve = CurveOfGrowth(Array.zeros((21, 21)), (10.0, 10.0), Array([1.0, 3.0, 5.0]))
                curve.normalize()
            """),
            ("growth", """
                image = stars([(10.0, 10.0)], (21, 21))
                curve = CurveOfGrowth(image, (10.0, 10.0), Array([1.0, 3.0, 5.0]))
                curve.normalize()
            """),
            ("growth_not_finite", """
                image = stars([(10.0, 10.0)], (21, 21))
                image[9, 9] = nan
                CurveOfGrowth(image, (10.0, 10.0), Array([1.0, 3.0, 5.0])).normalize()
            """),
            ("radial_zero", """
                edges = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
                profile = RadialProfile(Array.zeros((21, 21)), (10.0, 10.0), edges)
                profile.normalize(method="sum")
                gaussian = profile.gaussian_fit
                moffat = profile.moffat_fit
            """),
            ("radial", """
                edges = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
                image = stars([(10.0, 10.0)], (21, 21))
                profile = RadialProfile(image, (10.0, 10.0), edges)
                profile.normalize()
                gaussian = profile.gaussian_fit
                moffat = profile.moffat_fit
            """),
            ("radial_masked", """
                edges = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.0])
                image = stars([(10.0, 10.0)], (21, 21))
                mask = Array.ones((21, 21), bool)
                profile = RadialProfile(image, (10.0, 10.0), edges, mask=mask)
                gaussian = profile.gaussian_fit
                moffat = profile.moffat_fit
            """),
            ("radial_far_out", """
                edges = Array([3.0, 4.0, 5.0, 6.0])
                image = stars([(10.0, 10.0)], (21, 21))
                gaussian = RadialProfile(image, (10.0, 10.0), edges).gaussian_fit
            """),
            ("isophote_fixed", """
                geometry = EllipseGeometry(20.0, 20.0, 5.0, 0.2, 0.5)
                ellipse = Ellipse(stars([(20.0, 20.0)], (41, 41)), geometry=geometry)
                ellipse.fit_image(fix_center=True, fix_pa=True, fix_eps=True)
            """),
            ("isophote_far_off", """
                geometry = EllipseGeometry(30.0, 30.0, 4.0, 0.2, 0.5)
                Ellipse(numbered((61, 61)), geometry=geometry).fit_image()
            """),
            ("window", "SplitCosineBellWindow(alpha=0.6, beta=0.6)"),
            ("window_whole", "SplitCosineBellWindow(alpha=0.4, beta=0.5)"),
        ],
    ),
    "psf": (
        """
        from photutils.detection import DAOStarFinder
        from photutils.psf import CircularGaussianPRF, IterativePSFPhotometry, PSFPhotometry
        from photutils.psf import SourceGrouper, fit_2dgaussian, fit_fwhm, make_psf_model_image
        """,
        [
            ("photometry", """
                start = init_params([20.0], [20.0], [900.0])
                photometry = PSFPhotometry(
                    CircularGaussianPRF(fwhm=3.5), (7, 7), aperture_radius=4.0
                )
                photometry(stars([(20.0, 20.0)], (41, 41)), init_params=start)
            """),
            ("photometry_not_finite", """
                start = init_params([20.0], [20.0], [900.0])
                image = stars([(20.0, 20.0)], (41, 41))
                image[19, 19] = nan
                photometry = PSFPhotometry(
                    CircularGaussianPRF(fwhm=3.5), (7, 7), aperture_radius=4.0
                )
                photometry(image, init_params=start)
            """),
            ("photometry_masked", """
                start = init_params([20.0], [20.0], [900.0])
                image = stars([(20.0, 20.0)], (41, 41))
                mask = Array.zeros((41, 41), bool)
                image[19, 19] = nan
                mask[19, 19] = True
                photometry = PSFPhotometry(
                    CircularGaussianPRF(fwhm=3.5), (7, 7), aperture_radius=4.0
                )
                photometry(image, mask=mask, init_params=start)
            """),
            ("photometry_large_group", """
                start = init_params([18.0, 22.0, 26.0], [20.0, 20.0, 20.0], [900.0, 900.0, 900.0])
                image = stars([(18.0, 20.0), (22.0, 20.0), (26.0, 20.0)], (41, 41))
                photometry = PSFPhotometry(
                    CircularGaussianPRF(fwhm=3.5), (7, 7), aperture_radius=4.0,
                    grouper=SourceGrouper(6.0), group_warning_threshold=2,
                )
                photometry(image, init_params=start)
            """),
            ("photometry_no_convergence", """
                start = init_params([19.0], [21.0], [100.0])
                photometry = PSFPhotometry(
                    CircularGaussianPRF(fwhm=3.5), (7, 7), aperture_radius=4.0, fitter_maxiters=1
                )
                photometry(stars([(20.0, 20.0)], (41, 41)), init_params=start)
            """),
            ("photometry_finds_none", """
                photometry = PSFPhotometry(
                    CircularGaussianPRF(fwhm=3.5), (7, 7), aperture_radius=4.0,
                    finder=DAOStarFinder(threshold=500.0, fwhm=3.5),
                )
                photometry(stars([(20.0, 20.0)], (41, 41)))
            """),
            ("iterative", """
                photometry = IterativePSFPhotometry(
                    CircularGaussianPRF(fwhm=3.5), (7, 7),
                    finder=DAOStarFinder(threshold=5.0, fwhm=3.5), aperture_radius=4.0,
                )
                photometry(stars([(20.0, 20.0)], (41, 41)))
            """),
            ("iterative_finds_none", """
                photometry = IterativePSFPhotometry(
                    CircularGaussianPRF(fwhm=3.5), (7, 7),
                    finder=DAOStarFinder(threshold=500.0, fwhm=3.5), aperture_radius=4.0,
                )
                photometry(stars([(20.0, 20.0)], (41, 41)))
            """),
            ("iterative_not_finite", """
                image = stars([(20.0, 20.0), (24.0, 20.0)], (41, 41))
                image[3, 3] = nan
                photometry = IterativePSFPhotometry(
                    CircularGaussianPRF(fwhm=3.5), (7, 7),
                    finder=DAOStarFinder(threshold=5.0, fwhm=3.5), aperture_radius=4.0,
                )
                photometry(image)
            """),
            ("gaussian_without_shape", "fit_2dgaussian(stars([(10.0, 10.0)], (21, 21)))"),
            ("gaussian_not_finite", """
                image = stars([(10.0, 10.0)], (21, 21))
                image[2, 2] = nan
                fit_2dgaussian(image, fit_shape=(7, 7))
            """),
            ("fwhm_without_shape", "fit_fwhm(stars([(10.0, 10.0)], (21, 21)))"),
            ("fwhm_flat", """
                fit_fwhm(numbered((41, 41)), xypos=Array([[20.0, 20.0]]), fit_shape=(5, 5))
            """),
            ("model_image", """
                make_psf_model_image(
                    (41, 41), CircularGaussianPRF(fwhm=3.5), 2, model_shape=(7, 7),
                    min_separation=100.0,
                )
            """),
        ],
    ),
    "utils": (
        """
        import byplot as plt
        from astrobaryon.wcs import WCS
        from photutils.background import LocalBackground, MeanBackground, StdBackgroundRMS
        from photutils.profiles import CurveOfGrowth
        from photutils.segmentation import SegmentationImage
        from photutils.utils import ImageDepth, compute_pixel_area_map
        """,
        [
            ("area_step", """
                wcs = WCS(naxis=2)
                wcs.wcs.ctype = ["RA---TAN", "DEC--TAN"]
                wcs.wcs.cdelt = Array([-0.01, 0.01])
                compute_pixel_area_map(wcs, (40, 40), step=16)
                compute_pixel_area_map(wcs, (12, 12), step=4)
                compute_pixel_area_map(wcs, (40, 40), step=5)
            """),
            ("depth_crowded", """
                depth = ImageDepth(5.0, n_apertures=50, n_iters=2, overlap=False, seed=1)
                depth(numbered((41, 41)), Array.zeros((41, 41), bool))
            """),
            ("depth_flat", """
                depth = ImageDepth(3.0, n_apertures=20, n_iters=2, seed=1)
                depth(Array.zeros((61, 61)), Array.zeros((61, 61), bool))
            """),
            ("depth", """
                depth = ImageDepth(3.0, n_apertures=20, n_iters=2, seed=1)
                depth(numbered((61, 61)), Array.zeros((61, 61), bool))
            """),
            ("too_many_labels", """
                labels: Array[int, 2] = Array.zeros((6, 6), int)
                for k in range(6):
                    labels[k, k] = k + 1
                ax = plt.axes()
                SegmentationImage(labels).imshow_map(ax, max_labels=5)
                SegmentationImage(labels).imshow_map(ax, max_labels=6)
            """),
            ("no_errors", """
                image = stars([(10.0, 10.0)], (21, 21))
                curve = CurveOfGrowth(image, (10.0, 10.0), Array([1.0, 3.0, 5.0]))
                ax = plt.axes()
                curve.plot_error(ax)
            """),
            ("estimators_not_finite", """
                image = numbered((21, 21))
                image[3, 4] = nan
                MeanBackground()(image)
                StdBackgroundRMS()(image)
            """),
            ("local_background_not_finite", """
                image = numbered((21, 21))
                image[3, 4] = nan
                LocalBackground(3.0, 8.0)(image, 10.0, 10.0)
            """),
        ],
    ),
    "epsf": (
        """
        from photutils.psf import EPSFBuilder, EPSFStar, extract_stars
        """,
        [
            ("star", "EPSFStar(stars([(5.0, 5.0)], (11, 11)))"),
            ("star_bad_weights", """
                weights: Array[f64, 2] = Array.ones((11, 11))
                weights[1, 1] = nan
                EPSFStar(stars([(5.0, 5.0)], (11, 11)), weights=weights)
            """),
            ("star_bad_pixel", """
                image = stars([(5.0, 5.0)], (11, 11))
                image[1, 1] = inf
                EPSFStar(image)
            """),
            ("star_zero", "EPSFStar(Array.zeros((11, 11)))"),
            ("star_zero_with_flux", "EPSFStar(Array.zeros((11, 11)), flux=5.0)"),
            ("star_outside", """
                EPSFStar(stars([(5.0, 5.0)], (11, 13)), cutout_center=(-0.5, 11.25))
            """),
            ("extract", """
                image = stars([(20.0, 20.0)], (41, 41))
                extract_stars(image_data(image), catalog([20.0], [20.0]), size=(11, 11))
            """),
            ("extract_left_out", """
                image = stars([(20.0, 20.0)], (61, 61))
                for i in range(11):
                    for j in range(11):
                        image[45 + i, 45 + j] = 0.0
                x = [20.0, nan, 1.0, 60.0, 50.0]
                y = [20.0, 5.0, 30.0, 30.0, 50.0]
                extract_stars(image_data(image), catalog(x, y), size=(11, 11))
            """),
            ("extract_bad_pixels", """
                image = stars([(20.0, 20.0), (40.0, 40.0)], (61, 61))
                image[18, 18] = nan
                for i in range(11):
                    for j in range(11):
                        image[35 + i, 35 + j] = nan
                places = catalog([20.0, 40.0], [20.0, 40.0])
                extract_stars(image_data(image), places, size=(11, 11))
            """),
            ("builder", "EPSFBuilder(oversampling=4)"),
            ("builder_settings", """
                EPSFBuilder(oversampling=4, shape=(50, 61), center_accuracy=1.5, maxiters=101)
            """),
            ("builder_small_box", """
                EPSFBuilder(oversampling=1, recentering_boxsize=(3, 3), maxiters=1)
            """),
            ("build", """
                EPSFBuilder(oversampling=1, maxiters=6)(sample())
            """),
            ("build_excluded", """
                found = sample()
                found.all_stars[3].cutout_center = (1.5, 12.0)
                EPSFBuilder(oversampling=1, maxiters=6)(found)
            """),
            ("build_unmeasured", """
                builder = EPSFBuilder(oversampling=1, maxiters=2)
                flat = image_data(Array.ones((101, 101)))
                builder(extract_stars(flat, catalog([30.0, 60.0], [30.0, 60.0]), size=(11, 11)))
            """),
            ("build_same_phase", """
                places: list[tuple[f64, f64]] = []
                x: list[f64] = []
                y: list[f64] = []
                for k in range(36):
                    x.append(20.0 * f64(k % 6) + 20.0)
                    y.append(20.0 * f64(k // 6) + 20.0)
                    places.append((x[k], y[k]))
                found = extract_stars(
                    image_data(stars(places, (141, 141))), catalog(x, y), size=(15, 15)
                )
                EPSFBuilder(oversampling=1, maxiters=2)(found)
            """),
        ],
    ),
}

# What an area's cases use beyond Photutils, as ours writes it, and its imports.
OURS = {
    "psf": '''
def init_params(x: list[f64], y: list[f64], flux: list[f64]) -> Raises[PSFInitParams, ValueError]:
    """Where stars are, and their fluxes."""
    return PSFInitParams(Array(x), Array(y), flux=Array(flux))
''',
    "epsf": '''
def image_data(image: Array[f64, 2]) -> Array[f64, 2]:
    """`image`, which Photutils takes as an `NDData`."""
    return image.copy()


def catalog(x: list[f64], y: list[f64]) -> Raises[PSFInitParams, ValueError]:
    """Where stars are."""
    places: Array[f64, 1] = Array.zeros(len(x))
    others: Array[f64, 1] = Array.zeros(len(x))
    for k in range(len(x)):
        places[k] = x[k]
        others[k] = y[k]
    return PSFInitParams(places, others)


def sample() -> Raises[EPSFStars, ValueError]:
    """Cutouts of nine stars, each at another place in its pixel."""
    places: list[tuple[f64, f64]] = []
    x: list[f64] = []
    y: list[f64] = []
    for i in range(3):
        for j in range(3):
            x.append(30.0 * f64(j) + 20.0 + 0.3 * f64(j) + 0.1 * f64(i))
            y.append(30.0 * f64(i) + 20.0 + 0.3 * f64(i) + 0.05 * f64(j))
            places.append((x[len(x) - 1], y[len(y) - 1]))
    return extract_stars(stars(places, (101, 101)), catalog(x, y), size=(25, 25))
''',
}
OURS_IMPORTS = {
    "psf": "from photutils.psf import PSFInitParams\n",
    "epsf": "from photutils.psf import EPSFStars, PSFInitParams\n",
}


def init_params(x, y, flux):
    """Where stars are, and their fluxes, as Photutils takes them."""
    from astropy.table import Table

    return Table({"x": x, "y": y, "flux": flux})


def catalog(x, y):
    """Where stars are, as Photutils takes them."""
    from astropy.table import Table

    return Table({"x": np.array(x, float), "y": np.array(y, float)})


def image_data(image):
    """`image` as Photutils' `extract_stars` takes it."""
    from astropy.nddata import NDData

    return NDData(image)


SHIMS = {"catalog": catalog, "image_data": image_data, "init_params": init_params}

if __name__ == "__main__":
    for area in sys.argv[1:] or AREAS:
        imports, cases = AREAS[area]
        ours = OURS.get(area, "")
        shared = STARS
        if area == "epsf":
            image = "stars(places, (101, 101))"
            shared += ours[ours.index("def sample") :].replace(image, f"image_data({image})")
        write(
            Path(__file__).parent, area, imports, cases, ours=STARS + ours,
            ours_imports=OURS_IMPORTS.get(area, ""), shared=shared, shims=SHIMS,
        )
