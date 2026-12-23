"""Records `values.txt`, the AstroPy 8.0.3 values the cosmology build test checks against.

Run with AstroPy 8.0.3 and SciPy 1.18 installed: `python3 record.py > values.txt`. Each line is
a model's name, a quantity's name, the redshift or redshifts it was asked at and AstroPy's value,
written as Python's `repr` writes a float, in the order `main.byn` prints them.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import astropy
from astropy.cosmology import (
    LambdaCDM, FlatLambdaCDM, wCDM, FlatwCDM, w0waCDM, Flatw0waCDM, wpwaCDM, FlatwpwaCDM,
    w0wzCDM, Flatw0wzCDM, realizations,
)

assert astropy.__version__ == "8.0.3", astropy.__version__

T = 2.725
MODELS = [(name, getattr(realizations, name)) for name in (
    "WMAP1", "WMAP3", "WMAP5", "WMAP7", "WMAP9", "Planck13", "Planck15", "Planck18")]
MODELS += [
    ("lcdm_curved", LambdaCDM(H0=70, Om0=0.3, Ode0=0.6, Tcmb0=T, Neff=3.04, m_nu=0.0, Ob0=0.05)),
    ("lcdm_open", LambdaCDM(H0=70, Om0=0.3, Ode0=0.5, Tcmb0=T, Neff=3.04, m_nu=[0.0, 0.0, 0.2])),
    ("lcdm_closed_cold", LambdaCDM(H0=70, Om0=0.3, Ode0=0.8, Tcmb0=0.0)),
    ("flat_lcdm_cold", FlatLambdaCDM(H0=70, Om0=0.3, Tcmb0=0.0)),
    ("lcdm_no_neutrinos", LambdaCDM(H0=70, Om0=0.3, Ode0=0.7, Tcmb0=T, Neff=0.0)),
    ("wcdm", wCDM(H0=70, Om0=0.3, Ode0=0.7, w0=-0.9, Tcmb0=T, m_nu=[0.0, 0.05, 0.1])),
    ("flat_wcdm", FlatwCDM(H0=68, Om0=0.31, w0=-1.1, Tcmb0=T)),
    ("w0wacdm", w0waCDM(H0=70, Om0=0.3, Ode0=0.6, w0=-0.9, wa=0.2, Tcmb0=T, m_nu=0.1)),
    ("flat_w0wacdm_cold", Flatw0waCDM(H0=70, Om0=0.3, w0=-0.95, wa=-0.3, Tcmb0=0.0)),
    ("wpwacdm", wpwaCDM(H0=70, Om0=0.3, Ode0=0.7, wp=-0.9, wa=0.3, zp=0.5, Tcmb0=T)),
    ("flat_wpwacdm", FlatwpwaCDM(H0=70, Om0=0.3, wp=-1.05, wa=0.1, zp=0.4, Tcmb0=T,
                                 m_nu=0.06)),
    ("w0wzcdm", w0wzCDM(H0=70, Om0=0.3, Ode0=0.7, w0=-0.95, wz=-0.02, Tcmb0=T)),
    ("flat_w0wzcdm_cold", Flatw0wzCDM(H0=70, Om0=0.3, w0=-1.0, wz=-0.05, Tcmb0=0.0)),
]
REDSHIFTS = [0.0, 0.1, 0.5, 1.0, 3.0, 10.0, 1100.0]
# Functions of z alone, then those that need z > 0, in the order `main.byn` prints them.
OF_Z = ["efunc", "inv_efunc", "Om", "Ob", "Odm", "Ok", "Ode", "Ogamma", "Onu", "Otot",
        "nu_relative_density", "de_density_scale", "w", "H", "critical_density", "Tcmb", "Tnu",
        "comoving_distance", "comoving_transverse_distance", "angular_diameter_distance",
        "luminosity_distance", "lookback_time", "lookback_distance", "age",
        "absorption_distance", "comoving_volume", "differential_comoving_volume"]
POSITIVE_Z = ["distmod", "kpc_comoving_per_arcmin", "kpc_proper_per_arcmin",
              "arcsec_per_kpc_comoving", "arcsec_per_kpc_proper"]


def value(x):
    """A float from a number or a quantity."""
    return float(getattr(x, "value", x))


for name, model in MODELS:
    for attribute in ("Ogamma0", "Onu0", "Ode0", "Ok0", "Odm0", "Otot0", "critical_density0",
                      "hubble_time", "hubble_distance", "Tnu0", "is_flat"):
        print(name, attribute, "-", repr(value(getattr(model, attribute))))
    for z in REDSHIFTS:
        for function in OF_Z + (POSITIVE_Z if z > 0 else []):
            print(name, function, repr(z), repr(value(getattr(model, function)(z))))
    for z1, z2 in [(0.5, 2.0), (1.0, 1.0), (3.0, 1.0)]:
        print(name, "comoving_distance", f"{z1!r}:{z2!r}",
              repr(value(model.comoving_distance(z1, z2))))
        print(name, "angular_diameter_distance", f"{z1!r}:{z2!r}",
              repr(value(model.angular_diameter_distance(z1, z2))))
