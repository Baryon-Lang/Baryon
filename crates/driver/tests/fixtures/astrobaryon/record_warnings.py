"""Writes `warnings_astrobaryon.byn` and `warnings_astrobaryon.txt`: calls that make `AstroPy`
warn, as a program of ours, and the warnings `AstroPy` 8.0.3 gives for the same calls (roadmap
1.7.26). Run it here with `python3 record_warnings.py`; `warning_cases.py` says how it works."""

import sys
from pathlib import Path

from astropy import cosmology, units
from astropy.utils import iers

sys.path.insert(0, str(Path(__file__).parents[1]))

from warning_cases import write

IMPORTS = """
from astrobaryon import units as u
from astrobaryon.convolution import CustomKernel, Gaussian1DKernel, convolve, convolve_fft
from astrobaryon.coordinates import Angle
from astrobaryon.modeling.fitting import LevMarLSQFitter, LinearLSQFitter, TRFLSQFitter
from astrobaryon.modeling.models import BlackBody, Gaussian1D, Polynomial1D
from astrobaryon.stats import SigmaClip, bayesian_blocks, sigma_clip, sigma_clipped_stats
from astrobaryon.time import Time
"""

OURS_IMPORTS = """
from astrobaryon.convolution import KernelSizeError
from astrobaryon.cosmology import CosmologyError, Planck18
from astrobaryon.utils.iers import IERS_A, IERSRangeError
from linalg import LinAlgError
"""

SHARED = '''
def line(count: int) -> Array[f64, 1]:
    """The numbers from 0, `count` of them."""
    values: Array[f64, 1] = Array.zeros(count)
    for k in range(count):
        values[k] = f64(k)
    return values


def bump(x: Array[f64, 1]) -> Array[f64, 1]:
    """A Gaussian of height 3 about 5 at each of `x`."""
    values: Array[f64, 1] = Array.zeros(len(x))
    for k in range(len(x)):
        values[k] = 3.0 * exp(-((x[k] - 5.0) ** 2) / 4.0)
    return values
'''

OURS = '''

def degraded_table() -> Raises[IERS_A, OSError | ValueError]:
    """The release's Earth orientation table, which warns of a time it does not cover."""
    table = IERS_A.open()
    table.iers_degraded_accuracy = "warn"
    return table


def solve_distance(value: f64) -> Raises[None, ValueError | CosmologyError]:
    """The redshift of an angular diameter distance of `value` megaparsecs."""
    Planck18().z_at_value("angular_diameter_distance", value * u.Mpc)


def solve_age(value: f64) -> Raises[None, ValueError]:
    """The redshift of an age of `value` gigayears, if there is one."""
    try:
        Planck18().z_at_value("age", value * u.Gyr)
    except CosmologyError:
        return
'''


def degraded_table():
    """The table `AstroPy` carries, which warns of a time it does not cover."""
    import astropy_iers_data

    iers.conf.iers_degraded_accuracy = "warn"
    return iers.IERS_A.open(astropy_iers_data.IERS_A_FILE)


def solve_distance(value):
    """The redshift of an angular diameter distance of `value` megaparsecs."""
    planck = cosmology.Planck18
    cosmology.z_at_value(planck.angular_diameter_distance, value * units.Mpc)


def solve_age(value):
    """The redshift of an age of `value` gigayears, if there is one."""
    try:
        cosmology.z_at_value(cosmology.Planck18.age, value * units.Gyr)
    except cosmology.CosmologyError:
        return


CASES = [
    ("clip_not_finite", """
        values = bump(line(11))
        values[2] = nan
        SigmaClip(sigma=2.0)(values)
        sigma_clip(values, sigma=2.0)
        sigma_clipped_stats(values, sigma=2.0)
    """),
    ("clip_finite", "sigma_clip(bump(line(11)), sigma=2.0)"),
    ("clip_masked", """
        values = bump(line(11))
        mask = Array.zeros(11, bool)
        values[2] = nan
        mask[2] = True
        sigma_clipped_stats(values, mask=mask, sigma=2.0)
    """),
    ("clip_image", """
        image: Array[f64, 2] = Array.ones((5, 5))
        image[1, 2] = inf
        sigma_clip(image, sigma=2.0)
        sigma_clip(image, sigma=2.0, axis=0)
        sigma_clipped_stats(image, sigma=2.0)
    """),
    ("blocks_crowded", """
        times = Array([1.0, 2.0, 2.2, 2.4, 2.6, 4.0])
        bayesian_blocks(times, Array.ones(6), fitness="regular_events", dt=1.0)
    """),
    ("blocks", """
        times = Array([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
        ticks = Array([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
        bayesian_blocks(times, ticks, fitness="regular_events", dt=1.0)
    """),
    ("convolve_wide_gap", """
        values = bump(line(21))
        for k in range(5, 12):
            values[k] = nan
        convolve(values, Array.ones(3))
        convolve(values, Array.ones(3), preserve_nan=True)
        convolve(values, Array.ones(9))
    """),
    ("convolve_image_wide_gap", """
        image: Array[f64, 2] = Array.ones((9, 9))
        for i in range(2, 7):
            for j in range(2, 7):
                image[i, j] = nan
        convolve(image, Array.ones((3, 3)))
        convolve_fft(image, Array.ones((3, 3)))
    """),
    ("fft_boundaries", """
        convolve_fft(bump(line(21)), Array.ones(3), boundary=None)
        convolve_fft(bump(line(21)), Array.ones(3), boundary="fill", psf_pad=False)
        convolve_fft(bump(line(21)), Array.ones(3), boundary="wrap")
        convolve_fft(bump(line(21)), Array.ones(3))
    """),
    ("kernel_of_zeros", """
        kernel = CustomKernel(Array([-1.0, 0.0, 1.0]))
        kernel.normalize()
        Gaussian1DKernel(2.0).normalize()
    """),
    ("distance_with_two_redshifts", "solve_distance(1500.0)"),
    ("age_too_old", "solve_age(20.0)"),
    ("age", "solve_age(5.0)"),
    ("light_of_no_frequency", """
        body = BlackBody(temperature=5000.0 * u.K)
        body(0.0 * u.Hz)
        body(5e14 * u.Hz)
        body(Array([5e14, -1.0, 0.0]) * u.Hz)
        body(-1.0 * u.AA)
    """),
    ("full_angles", """
        Angle("10d60m00s")
        Angle("10:059:060", unit="deg")
        Angle("10h60m60.0s")
        Angle("-24h00m00s")
        Angle("24:00:00.5", unit="hourangle")
        Angle("24d00m00s")
        Angle("24h")
        Angle("23h59m59.999s")
    """),
    ("leap_second", """
        time = Time("2016-12-31 23:59:60.5", scale="utc")
        time.to_datetime(leap_second_strict="warn")
        time.to_datetime(leap_second_strict="silent")
    """),
    ("past_the_table", """
        table = degraded_table()
        table.ut1_utc(2488069.5, 0.0)
        table.pm_xy(2400000.5, 0.0)
        table.ut1_utc(2459000.5, 0.0)
    """),
    ("fit_too_short", """
        x = line(11)
        LevMarLSQFitter()(Gaussian1D(1.0, 2.0, 1.0), x, bump(x), maxiter=2)
        TRFLSQFitter()(Gaussian1D(1.0, 2.0, 1.0), x, bump(x), maxiter=2)
    """),
    ("fit", """
        x = line(11)
        LevMarLSQFitter()(Gaussian1D(2.0, 4.5, 1.0), x, bump(x))
        TRFLSQFitter()(Gaussian1D(2.0, 4.5, 1.0), x, bump(x))
    """),
    ("fit_not_finite", """
        x = line(11)
        y = bump(x)
        y[2] = nan
        LevMarLSQFitter()(Gaussian1D(2.0, 4.5, 1.0), x, y, filter_non_finite=True)
    """),
    ("fit_poorly_conditioned", """
        LinearLSQFitter()(Polynomial1D(3), Array([1.0, 2.0]), Array([1.0, 3.0]))
        x = line(11)
        LinearLSQFitter()(Polynomial1D(2), x, bump(x))
    """),
]

if __name__ == "__main__":
    write(
        Path(__file__).parent, "astrobaryon", IMPORTS, CASES, ours=SHARED + OURS,
        ours_imports=OURS_IMPORTS, shared=SHARED,
        shims={
            "degraded_table": degraded_table, "solve_age": solve_age,
            "solve_distance": solve_distance,
        },
        library="AstroPy", version="8.0.3", once=["blocks_crowded"],
        errors="IERSRangeError | IndexError | LinAlgError | OSError | RuntimeError | ValueError "
        "| CosmologyError | KernelSizeError | NonFiniteValueError",
    )
