"""Print what `lists.byn` prints before its errors, from Photutils 3.2.0 (roadmap 4.7.66).

Usage: python3 -I record_lists.py > lists.txt, with the variables of `../rounded/README.md`.
"""

import warnings

import numpy as np
from astropy import units as u
from astropy.stats import SigmaClip
from photutils.isophote import (
    Ellipse,
    EllipseGeometry,
    EllipseSample,
    IsophoteList,
    build_ellipse_model,
)


def galaxy(x_center, brightness):
    """`lists.byn`'s `galaxy`."""
    y, x = np.mgrid[:41, :41].astype(float)
    return brightness * np.exp(-np.hypot(x - x_center, 2 * (y - 20.0)) / 6.0)


def main():
    """Prints each result."""
    warnings.simplefilter("ignore")
    image = galaxy(20.0, 1000.0)
    geometry = EllipseGeometry(20.0, 20.5, 10.0, 0.4, 30.0 * u.deg)
    print(repr(geometry))
    print(geometry)
    aperture = geometry.to_aperture()
    print(aperture.a, aperture.b, np.atleast_2d(aperture.positions))
    sample = EllipseSample(image, 8.0)
    print(repr(sample))
    print(sample)
    clipped = EllipseSample(image, 8.0, sigma_clip=SigmaClip(2.5, maxiters=3))
    print(clipped.sclip, clipped.n_clip, sample.sclip, sample.n_clip)
    older = EllipseSample(image, 8.0, sclip=2.0, n_clip=4)
    print(older.sclip, older.n_clip)

    ellipse = Ellipse(image, geometry)
    isolist = ellipse.fit_image(max_sma=12.0)
    print(repr(isolist), repr(isolist[5]), repr(isolist[0]))
    print(repr(IsophoteList([])))
    ring = isolist[20].to_aperture()
    print(f"{ring.a:.6f} {ring.b:.6f}")
    print(isolist.properties)
    print(isolist.default_columns)

    model = isolist.make_model_image((41, 41), fill_value=1.0)
    print(f"model {model.sum():.6f} {np.all(model == build_ellipse_model((41, 41), isolist, 1.0))}")
    again = IsophoteList.from_table(isolist.to_table())
    print(len(again), again.valid.all(), again.rms[4], again.a3[4], again.n_iter[4], again[4].step)
    print(f"again {again.make_model_image((41, 41), fill_value=1.0).sum():.6f}")

    second = Ellipse(galaxy(21.0, 300.0))
    found = second.measure_isophotes(again)
    direct = second.measure_isophotes(isolist)
    apart = np.abs(found.intensity / direct.intensity - 1.0).max()
    print(apart < 1e-12, len(found), found.stop_code[:3])
    print(f"{found.intensity[0]:.6f} {found.intensity[20]:.6f} {found.gradient_err[20]:.6f}")
    print(f"{found.x_center_err[20]} {found.n_iter[20]}")
    wide = second.measure_isophotes(isolist, step=4.0, linear_growth=True, integration_mode="mean")
    print(f"linear {wide.intensity[33]:.6f}")

    held = ellipse.fit_isophote(8.0, fix_center=True, fix_orientation=True)
    print(f"held {held.x_center} {held.y_center} {held.orientation.value:.6f} "
          f"{held.ellipticity:.6f}")
    near = ellipse.fit_isophote(8.0, max_center_shift=0.25)
    print(f"near {near.x_center:.6f} {near.y_center:.6f} {near.stop_code}")


if __name__ == "__main__":
    main()
