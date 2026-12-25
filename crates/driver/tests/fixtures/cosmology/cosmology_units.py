"""Prints with AstroPy 8.0.3 what `cosmology_units.byn` prints with Baryon (roadmap 4.2.18.68).

    python cosmology_units.py > cosmology_units.expected
"""

import numpy as np
from astropy import units as u
from astropy.cosmology import WMAP9, FlatLambdaCDM
from astropy.cosmology import units as cu


def main():
    """Converts lengths, masses, densities and spectra with little h, and redshifts."""
    h70 = cu.with_H0(70.0 * u.km / u.s / u.Mpc)
    print(100.0 * cu.littleh)
    size = 100.0 * (u.Mpc / cu.littleh)
    print(size)
    print(size.to(u.Mpc, equivalencies=h70))
    print(size.to(u.kpc, h70))
    print(size.to(u.Mpc, equivalencies=cu.with_H0()))
    print(size.to(u.Mpc, equivalencies=cu.with_H0(WMAP9.H0)))
    print((142.0 * u.Mpc).to(u.Mpc / cu.littleh, equivalencies=h70))
    mass = 1e14 * (u.solMass / cu.littleh)
    print(mass.to(u.solMass, equivalencies=h70))
    print(mass.to_value(u.kg, equivalencies=h70))
    print((3.7 * (u.solMass / cu.littleh ** 2)).to(u.solMass, equivalencies=h70))
    density = 277.5 * (cu.littleh ** 2 * u.solMass / u.kpc ** 3)
    print(density.to(u.solMass / u.kpc ** 3, equivalencies=h70))
    print(density.to(u.g / u.cm ** 3, equivalencies=cu.with_H0()))
    wave = np.array([0.01, 0.1, 1.0]) * (cu.littleh / u.Mpc)
    print(wave.to(u.Mpc ** -1, equivalencies=h70))
    print((2.0 * (u.Mpc / cu.littleh) ** 3).to(u.Mpc ** 3, equivalencies=h70))
    print((0.7 * cu.littleh).to(u.dimensionless_unscaled, equivalencies=h70))
    print((2.0 * cu.littleh ** 0.5).to(u.dimensionless_unscaled, equivalencies=h70))
    z = 1100.0 * cu.redshift
    print(z)
    print(z.to(u.K, equivalencies=cu.redshift_temperature(WMAP9)))
    print(z.to(u.K, equivalencies=cu.redshift_temperature()))
    print(z.to(u.mK, cu.redshift_temperature(FlatLambdaCDM(H0=70, Om0=0.3, Tcmb0=2.7 * u.K))))
    print((np.array([0.0, 0.5, 2.0]) * cu.redshift).to(u.K, equivalencies=cu.redshift_temperature()))
    back = (30.0 * u.K).to(cu.redshift, equivalencies=cu.redshift_temperature())
    print(f"{back.value:.6f} {back.unit}")
    print(z.to(u.dimensionless_unscaled, equivalencies=cu.dimensionless_redshift()))
    print((3.0 * (u.km / cu.redshift ** 2)).to(u.m, equivalencies=cu.dimensionless_redshift()))
    print((0.3 * u.rad).to(u.dimensionless_unscaled, equivalencies=u.dimensionless_angles()))
    print((3.0 * u.deg / u.s).to(u.min ** -1, equivalencies=h70 + u.dimensionless_angles()))
    print((5.0 * cu.littleh).unit.to_string("latex"), (5.0 * cu.redshift).unit.to_string("latex"))
    for equivalency in [cu.dimensionless_redshift(), cu.redshift_temperature()]:
        try:
            print(size.to(u.Mpc, equivalencies=equivalency))
        except u.UnitConversionError as error:
            print(error)


main()
