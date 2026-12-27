"""Writes `models.txt`: the rows of `models.byn` from AstroPy 8.0.3 (roadmap 4.2.7.9).

Run it in this folder: `python3 record.py`."""

import warnings
from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.cosmology import FlatLambdaCDM
from astropy.modeling.fitting import (
    SLSQPLSQFitter, SplineExactKnotsFitter, SplineInterpolateFitter, SplineSmoothingFitter,
    SplineSplrepFitter,
)
from astropy.modeling.models import NFW, Gaussian1D, Gaussian2D, Spline1D
from astropy.modeling.utils import ellipse_extent, poly_map_domain

lines = []


def row(name, values):
    """Keeps a check's numbers."""
    values = np.atleast_1d(np.asarray(values, float))
    lines.append(" ".join([name, *(repr(float(value)) for value in values)]))


def spline(name, found, at):
    """Keeps a spline's knots, coefficients and values, and those of its slope."""
    row(f"{name}_t", found.t)
    row(f"{name}_c", found.c)
    row(f"{name}_inner", found.t_interior)
    row(f"{name}_values", found(at))
    row(f"{name}_slope", found.evaluate(at, nu=1))
    row(f"{name}_derivative", found.derivative()(at))


def splines():
    """The four fitters, with and without knots, weights and ends."""
    x = np.linspace(0.0, 6.0, 30)
    y = np.sin(x) + 0.05 * np.sin(37.0 * x)
    weights = 20.0 + np.arange(30) % 3
    at = np.linspace(-0.5, 6.5, 12)
    through = SplineInterpolateFitter()
    spline("through", through(Spline1D(), x, y), at)
    spline("quintic", through(Spline1D(degree=5), x, y, bbox=[-1.0, 7.0]), at)
    smooth = SplineSmoothingFitter()
    found = smooth(Spline1D(), x, y, s=0.05)
    spline("smooth", found, at)
    spline("integral", found.antiderivative(), at)
    row("smooth_resid", smooth.fit_info["resid"])
    spline("weighted", smooth(Spline1D(degree=2), x, y, weights=weights), at)
    exact = SplineExactKnotsFitter()
    spline("exact", exact(Spline1D(), x, y, t=[1.0, 2.0, 3.0, 4.0, 5.0]), at)
    knotted = Spline1D(knots=[1.5, 3.0, 4.5], bounds=(0.0, 6.0))
    spline("knotted", exact(knotted, x, y, weights=weights), at)
    row("exact_resid", exact.fit_info["resid"])
    general = SplineSplrepFitter()
    spline("splrep", general(Spline1D(), x, y, s=0.05), at)
    row("splrep_fp", [general.fit_info["fp"], general.fit_info["ier"]])
    lines.append("splrep_msg " + general.fit_info["msg"])
    spline("splrep_knots", general(Spline1D(), x, y, t=[2.0, 4.0]), at)
    spline("splrep_weighted", general(Spline1D(degree=4), x, y, weights=weights), at)


def halo(name, found):
    """Keeps a halo's radii, speeds and densities."""
    r = np.array([1.0, 8.0, 30.0, 200.0]) * u.kpc
    row(f"{name}_scales", [
        found.rho_scale.to_value(u.M_sun / u.kpc**3), found.r_s.to_value(u.kpc),
        found.r_virial.to_value(u.kpc), found.r_max.to_value(u.kpc),
        found.v_max.to_value(u.km / u.s),
    ])
    row(f"{name}_density", found(r).to_value(u.M_sun / u.kpc**3))
    row(f"{name}_speed", found.circular_velocity(r).to_value(u.km / u.s))


def halos():
    """`NFW` with each form of `massfactor`, two redshifts and two cosmologies."""
    mass = 1.0e12 * u.M_sun
    cosmo = FlatLambdaCDM(H0=70.0, Om0=0.3)
    halo("default", NFW(mass=mass, concentration=10.0))
    halo("mean", NFW(mass=mass, concentration=8.5, redshift=0.63, massfactor=("mean", 200)))
    halo("short", NFW(mass=mass, concentration=5.0, redshift=1.0, massfactor="500c", cosmo=cosmo))
    halo("short_mean", NFW(mass=mass, concentration=5.0, massfactor="180m", cosmo=cosmo))
    halo("virial", NFW(mass=mass, concentration=7.0, redshift=0.5, massfactor="virial"))


def fits():
    """`SLSQPLSQFitter` on a line, with a bound, a fixed parameter and weights, and on a grid."""
    x = np.linspace(-3.0, 3.0, 25)
    y = Gaussian1D(3.0, 0.4, 0.7)(x) + 0.05 * np.sin(11.0 * x)
    weights = 1.0 + np.arange(25) % 2
    fitter = SLSQPLSQFitter()
    row("slsqp", fitter(Gaussian1D(2.0, 0.2, 0.9), x, y).parameters)
    info = fitter.fit_info
    row("slsqp_info", [info["final_func_val"], info["exit_mode"]])
    lines.append("slsqp_message " + info["message"])
    start = Gaussian1D(2.0, 0.2, 0.9)
    start.amplitude.bounds = (0.0, 2.5)
    start.mean.fixed = True
    row("slsqp_held", fitter(start, x, y, weights=weights, acc=1.0e-10).parameters)
    rows, columns = np.indices((12, 14), dtype=float)
    image = Gaussian2D(5.0, 6.2, 5.1, 1.5, 2.0)(columns, rows)
    first = Gaussian2D(4.0, 6.0, 5.0, 1.8, 1.8)
    first.theta.fixed = True
    row("slsqp_image", fitter(first, columns, rows, image, acc=1.0e-12).parameters)


if __name__ == "__main__":
    warnings.simplefilter("ignore")
    splines()
    halos()
    fits()
    row("extent", ellipse_extent(30.0, 10.0, np.pi / 5.0))
    row("extent_flat", ellipse_extent(30.0, 10.0, 0.0))
    row("extent_angle", ellipse_extent(3.0, 10.0, 110.0 * u.deg))
    row("domain", poly_map_domain(np.array([0.0, 2.5, 10.0]), (0.0, 10.0), (-1.0, 1.0)))
    Path("models.txt").write_text("\n".join(lines) + "\n")
