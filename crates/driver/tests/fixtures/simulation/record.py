"""Records `draws.txt`, `images.txt` and `errors.txt`, what Photutils 3.2.0 gives for the calls of
`draws.byn`, `images.byn` and `errors.byn`.

Run with the library of `../rounded/README.md` preloaded and `NPY_DISABLE_CPU_FEATURES` as it says,
so that every logarithm and exponential is correctly rounded, as Baryon's are."""

import itertools
from pathlib import Path

import astropy.units as u
import numpy as np
from astropy.coordinates import SkyCoord
from astropy.modeling.models import Gaussian2D, Moffat2D
from astropy.nddata import NDData
from astropy.table import QTable
from photutils.psf import (
    AiryDiskPRF, CircularGaussianPRF, CircularGaussianSigmaPRF, GaussianPRF, GriddedPSFModel,
    ImagePSF, MoffatPRF,
)
from photutils.simulation import (
    LogNormal, LogUniform, Normal, PowerLaw, SersicSource, Uniform, apply_poisson_noise,
    make_galaxy_image, make_galaxy_sources, make_gaussian_noise, make_image, make_random_image,
    make_source_models, make_sources, make_wcs,
)

HERE = Path(__file__).parent


def written(values):
    """`values` on a line."""
    return " ".join(repr(float(value)) for value in np.atleast_1d(values))


def draws():
    """Values of each distribution, and one of them drawn alone."""
    big = [
        Uniform(0, 180), LogUniform(10, 1e5), PowerLaw(100, 1e5, index=-2.5),
        PowerLaw(100, 1e5, index=-1), PowerLaw(100, 1e5, index=1.5),
        PowerLaw(1, 1e300, index=40), PowerLaw(1, 1e300, index=-40), Normal(3, 0.5),
        Normal(3, 0.5, lower=2), Normal(3, 0.5, upper=1), Normal(3, 0.5, lower=3.5, upper=4),
        LogNormal(1.2, 0.3),
    ]
    lines = [written(distribution.sample(shape=50, rng=7)) for distribution in big]
    lines.insert(1, written(Uniform(2, 2).sample(shape=2, rng=7)))
    lines.insert(9, written(Normal(3, 0, lower=1).sample(shape=2, rng=7)))
    lines.append(written(LogNormal(1.2, 0.3).sample(rng=7)))
    shared = np.random.default_rng(11)
    lines += [written(Uniform(0, 1).sample(shape=3, rng=shared)) for _ in range(2)]
    return lines


def texts():
    """How the distributions print."""
    return [
        str([Uniform(0.5, 2)]) + " " + str([LogUniform(0.5, 2)]) + " "
        + str([PowerLaw(1, 10, index=-2)]),
        str([Normal(1, 2, lower=0)]) + " " + str([LogNormal(1.2, 0.3)]),
        str(Normal(1, 2, lower=0)), str(PowerLaw(1, 10, index=-2)),
    ]


def noise():
    """Noise of one spread and of one for each pixel, and Poisson counts."""
    spreads = np.outer(np.arange(3.0), np.arange(4.0))
    even = make_gaussian_noise((3, 4), sigma=2, mean=5, rng=1)
    uneven = make_gaussian_noise((3, 4), sigma=spreads, mean=5, rng=1)
    counts = apply_poisson_noise(10 * spreads, rng=1)
    return [written(image[i]) for i in range(3) for image in (even, uneven, counts)]


def shared():
    """Every call that takes a generator, one after another from the same one."""
    shape = (60, 80)
    rng = np.random.default_rng(5)
    galaxies = make_galaxy_sources(12, shape=shape, border=(5, 6), rng=rng)
    even = make_gaussian_noise(shape, sigma=2, mean=50, rng=rng)
    uneven = make_gaussian_noise(shape, sigma=0.1 * even, rng=rng)
    poisson = apply_poisson_noise(even, rng=rng)
    names = ("x", "y", "flux", "r_eff", "n", "ellip", "theta")
    lines = [written(np.asarray(galaxies[name])) for name in names]
    lines += [written(image[59, 70:]) for image in (even, uneven, poisson)]
    return [*lines, str(rng.random())]


def galaxies():
    """A galaxy's brightness for each of four indices."""
    lines = []
    for n in (0.5, 1, 2.5, 4):
        galaxy = SersicSource(flux=100, x_0=5.2, y_0=4.7, r_eff=2.5, n=n, ellip=0.4, theta=30)
        x = np.array([5.2, 5.0, 6.0, 1.0, 12.0])
        y = np.array([4.7, 5.0, 4.0, 9.0, 4.0])
        lines.append(written(galaxy(x, y)))
    galaxy = SersicSource(r_eff=2, x_0=1, theta=np.rad2deg(0.5))
    sides = [tuple(float(end) for end in side) for side in galaxy.bounding_box.bounding_box()]
    lines.append(f"{sides[0]} {sides[1]} {list(galaxy.param_names)}")
    return lines + [repr(galaxy), str(galaxy)]


def systems():
    """The sky under three pixels of four systems."""
    center = SkyCoord(150 * u.deg, 2 * u.deg)
    made = [
        make_wcs((101, 200)),
        make_wcs((101, 200), sky_center=center, pixel_scale=0.2 * u.arcsec),
        make_wcs((101, 200), sky_center=center.fk5, position_angle=30 * u.deg),
        make_wcs((101, 200), sky_center=center.galactic, position_angle=0.5 * u.rad),
    ]
    lines = []
    for wcs in made:
        for x, y in ((99.5, 50), (0, 0), (150, 20)):
            sky = wcs.pixel_to_world(x, y)
            longitude, latitude = sky.data.lon.deg, sky.data.lat.deg
            lines.append(f"{sky.name} {round(longitude, 11):.11f} {round(latitude, 11):.11f}")
    return lines


def table(name, sources):
    """A line for each column but the number of the source."""
    return [
        f"{name}.{column} {written(sources[column])}".strip()
        for column in sources.colnames if column != "id"
    ]


def tables():
    """Tables of sources."""
    slope = np.outer(np.arange(40.0), np.arange(60.0))
    slope[:, 5] = 0
    params = {
        "flux": PowerLaw(100, 1e5, index=-2), "width": LogNormal(3, 0.1), "level": Normal(5, 1),
    }
    made = {
        "none": make_sources(0, shape=(20, 30), params={"flux": Uniform(0, 1)}),
        "alone": make_sources(5, params={"flux": Uniform(0, 1)}, rng=3),
        "even": make_sources(40, shape=(200, 300), rng=3, params=params),
        "edges": make_sources(40, shape=(200, 300), rng=3, border=(20, 50)),
        "one_edge": make_sources(40, shape=(200, 300), rng=3, border=(20, 20)),
        "apart": make_sources(150, shape=(200, 300), rng=3, min_separation=12),
        "tight": make_sources(230, shape=(200, 200), rng=3, min_separation=10),
        "dense": make_sources(60, shape=(40, 60), rng=3, density=slope),
        "both": make_sources(
            60, shape=(40, 60), rng=3, density=slope, border=(3, 4), min_separation=2),
        "galaxies": make_galaxy_sources(31, shape=(200, 300), rng=3),
        "few": make_galaxy_sources(4, flux=Uniform(1, 2), rng=3),
    }
    return [line for name, sources in made.items() for line in table(name, sources)]


def images():
    """Images of stars and galaxies, near and across the edges."""
    stars = QTable(rows=[
        (10.2, 8.9, 50.0), (-1.0, 3.0, 20.0), (29.4, 24.5, 80.0), (60.0, 5.0, 10.0),
    ], names=["x", "y", "flux"])
    humps = QTable(rows=[(10.2, 8.9, 50.0), (20.0, 15.0, 9.0)], names=["x", "y", "amplitude"])
    galaxies = QTable(rows=[
        (10.2, 8.9, 50.0, 1.2, 1.0, 0.3, 20.0), (19.5, 15.0, 90.0, 2.0, 4.0, 0.6, 130.0),
        (-3.0, 20.0, 30.0, 1.0, 4.0, 0.0, 0.0), (29.51, 1.0, 30.0, 0.7, 1.0, 0.1, 90.0),
        (90.0, 90.0, 30.0, 0.7, 1.0, 0.1, 90.0),
    ], names=["x", "y", "flux", "r_eff", "n", "ellip", "theta"])
    size = (25, 30)
    star = CircularGaussianPRF(fwhm=2.5)
    hump = Gaussian2D(x_stddev=1.5, y_stddev=3)
    halo = Moffat2D(gamma=2, alpha=2.5)
    galaxy = SersicSource()
    blur = GaussianPRF(x_fwhm=2, y_fwhm=3, theta=25, flux=7, x_0=3)
    away = np.abs(np.arange(9) - 4)
    pyramid = ImagePSF((9 - away - away[:, None]) / 100)
    return {
        "stars": make_image(size, star, stars),
        "boxed": make_image(size, star, stars, model_shape=(5, 8)),
        "humps": make_image(size, hump, humps),
        "finer": make_image(size, hump, humps, oversample=3),
        "halos": make_image(size, halo, humps, model_shape=(11, 11), oversample=4),
        "galaxy": make_image(size, galaxy, galaxies),
        "coarse": make_image(size, galaxy, galaxies, oversample=1),
        "blurred": make_image(size, galaxy, galaxies, psf_model=blur),
        "blurred_less": make_image(
            size, galaxy, galaxies, psf_model=blur, model_shape=(9, 12), oversample=2),
        "wide": make_image(size, galaxy, galaxies, psf_model=CircularGaussianPRF(fwhm=14)),
        "by_an_image": make_image(size, galaxy, galaxies, psf_model=pyramid),
    }


def random_images():
    """Images of random sources, with their tables."""
    params = {"flux": PowerLaw(100, 1e4, index=-2), "fwhm": Uniform(2, 3)}
    star = CircularGaussianPRF(fwhm=2.5)
    made = {
        "random": make_random_image(
            (40, 50), CircularGaussianPRF(), 12, params=params, min_separation=3, rng=5),
        "random_boxed": make_random_image((40, 50), star, 12, model_shape=(7, 9), rng=5),
        "random_galaxies": make_galaxy_image((40, 50), star, 12, rng=5),
    }
    lines = []
    for name, (image, sources) in made.items():
        lines += [f"{name} {written(image.ravel())}"] + table(name, sources)
    return lines


def messages():
    """The message of each call that makes no sense."""
    def drawn(shape=(10, 20), **sources):
        return make_image(shape, CircularGaussianPRF(), QTable(sources))

    def placed(count, shape=(10, 20), **options):
        return make_sources(count, shape=shape, rng=1, **options)

    def random(params, fwhm=1):
        return make_random_image((10, 20), CircularGaussianPRF(fwhm=fwhm), 3, params=params, rng=1)

    here = [1.0]
    calls = [
        lambda: Uniform(2.0, 1.0), lambda: Uniform(np.nan, 1.0), lambda: LogUniform(0.0, 1.0),
        lambda: PowerLaw(1.0, 2.0, index=np.nan), lambda: Normal(1.0, -1.0),
        lambda: Normal(1.0, 1.0, lower=2.0, upper=2.0), lambda: Normal(1.0, 0.0, lower=2.0),
        lambda: LogNormal(-1.0, 1.0), lambda: placed(-1),
        lambda: placed(3, params={"x": Uniform(0, 1)}), lambda: placed(3, border=(5, 0)),
        lambda: placed(3, border=(-1, 0)), lambda: placed(3, density=np.zeros((3, 3))),
        lambda: placed(3, density=np.zeros((10, 20))),
        lambda: placed(3, density=np.zeros((10, 20)) - 1),
        lambda: placed(100, min_separation=5.0), lambda: placed(3, min_separation=-1.0),
        lambda: placed(3, shape=(0, 20)), lambda: drawn(x=here),
        lambda: drawn(x=here, y=here, x_0=here), lambda: drawn((0, 3), x=here, y=here),
        lambda: drawn(x=here, y=here, fwhm=[-1.0]).sum(), lambda: random({"x_0": Uniform(0, 1)}),
        lambda: random({"size": Uniform(0, 1)}), lambda: random({"fwhm": Uniform(-2, -1)}),
        lambda: random({}, 5), lambda: make_gaussian_noise((0, 3), sigma=1.0),
        lambda: make_gaussian_noise((3, 3), sigma=-1.0),
        lambda: make_gaussian_noise((3, 3), sigma=np.zeros((3, 4))),
        lambda: apply_poisson_noise(np.zeros((3, 3)) - 1),
        lambda: make_wcs((3, 3), pixel_scale=0.0 * u.arcsec),
        lambda: make_galaxy_sources(3, flux=Uniform(-2, -1), rng=1),
        lambda: make_source_models(SersicSource(), QTable({"other": here})),
    ]
    flat = np.full((5, 5), 0.04)
    grid = NDData(flat[None], meta={"grid_xypos": [(0.0, 0.0)], "oversampling": 1})
    stars = [
        AiryDiskPRF(), GaussianPRF(), CircularGaussianPRF(), CircularGaussianSigmaPRF(),
        MoffatPRF(), ImagePSF(flat), GriddedPSFModel(grid),
    ]
    place = QTable({"x": [5.0], "y": [5.0]})
    for options in itertools.product(stars, [
        {"oversample": 3}, {"model_shape": (3, 3), "oversample": 1},
        {"psf_model": CircularGaussianPRF()},
    ]):
        calls.append(lambda o=options: make_image((10, 20), o[0], place, **o[1]))
    calls.append(lambda: make_image((10, 20), SersicSource(), place, oversample=0))
    lines = []
    for call in calls:
        try:
            lines.append(str(float(call())))
        except (TypeError, ValueError) as error:
            lines.append(str(error))
    return lines


if __name__ == "__main__":
    lines = draws() + texts() + noise() + shared() + galaxies() + systems()
    (HERE / "draws.txt").write_text("\n".join(lines) + "\n")
    lines = tables() + [f"{name} {written(image.ravel())}" for name, image in images().items()]
    (HERE / "images.txt").write_text("\n".join(lines + random_images()) + "\n")
    (HERE / "errors.txt").write_text("\n".join(messages()) + "\n")
