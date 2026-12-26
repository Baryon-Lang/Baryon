"""Prints the redshifts that `redshifts.byn` compares with, by AstroPy 8.0.3 and SciPy 1.18.1:
`venv/bin/python -W ignore record_redshifts.py`."""

from astropy import units as u
from astropy.cosmology import Planck18, z_at_value

print(z_at_value(Planck18.age, [1.0, 2.0, 8.5] * u.Gyr).value.tolist())
far = [1000.0, 1500.0] * u.Mpc
print(z_at_value(Planck18.angular_diameter_distance, far, zmax=1.5).value.tolist())
print(z_at_value(Planck18.distmod, [40.0, 44.0] * u.mag).value.tolist())
print(z_at_value(Planck18.efunc, [1.2, 4.0]).value.tolist())
try:
    z_at_value(Planck18.age, [2.0, 50.0, 60.0] * u.Gyr)
except Exception as error:
    print(error)
