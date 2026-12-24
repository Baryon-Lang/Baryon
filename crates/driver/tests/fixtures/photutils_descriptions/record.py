"""Writes `calls.txt`: what Photutils 3.1.1 gives for the calls of `calls.byn`, which are written
as the examples in Photutils' own descriptions write them. Run it with
`python record.py > calls.txt`."""

import numpy as np
from photutils.aperture import decode_aperture_flags
from photutils.centroids import CentroidQuadratic, centroid_sources
from photutils.datasets import make_4gaussians_image, make_model_params
from photutils.psf import CircularGaussianPRF, decode_psf_flags, fit_2dgaussian, fit_fwhm
from photutils.segmentation import decode_segmentation_flags
from photutils.utils import ShepardIDWInterpolator


def main():
    """Prints what each function of `calls.byn` prints."""
    for decoded in (decode_aperture_flags([0, 8, 264]), decode_psf_flags([0, 8, 136]),
                    decode_segmentation_flags([0, 1, 33])):
        for names in decoded:
            print(names)

    params = make_model_params((100, 80), 5, flux=(100, 500), min_separation=3, border_size=10,
                               seed=0)
    for name in ("x_0", "y_0", "flux"):
        print(name, np.array(params[name]))

    data = make_4gaussians_image()
    x, y = centroid_sources(data, (25, 91, 151, 160), (40, 61, 24, 71), box_size=25,
                            centroid_func=CentroidQuadratic(fit_boxsize=3))
    print(x)
    print(y)

    yy, xx = np.mgrid[:41, :61]
    image = (CircularGaussianPRF(flux=9.7, x_0=22.2, y_0=18.9, fwhm=3.1)(xx, yy)
             + CircularGaussianPRF(flux=5.0, x_0=43.6, y_0=20.3, fwhm=2.4)(xx, yy))
    places = [(22.0, 19.0), (44.0, 20.0)]
    print(fit_fwhm(image, xypos=places, fit_shape=7))
    fit = fit_2dgaussian(image, xypos=places, fix_fwhm=False, fit_shape=7)
    print(np.array(fit.results["flux_fit"]))
    star = image[:, :36]
    print(fit_fwhm(star, fit_shape=7))
    fit = fit_2dgaussian(star, fix_fwhm=False, fit_shape=7)
    print(np.array(fit.results["flux_fit"]))

    rng = np.random.default_rng(0)
    x = rng.random(100)
    idw = ShepardIDWInterpolator(x, np.sin(x), weights=1.0 + x)
    print(float(idw(0.4)))
    print(idw(rng.random(4)))
    print(idw.n_coords, idw.coords_ndim)
    for wrong in (x[:5], x[:0]):
        try:
            ShepardIDWInterpolator(wrong, np.sin(x))
        except ValueError as error:
            print(error)


main()
