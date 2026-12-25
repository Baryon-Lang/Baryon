"""What `main.byn` prints, from AstroPy 8.0.3 and NumPy 2.5.5: `python astropy_lines.py >
expected.txt`. Each line here is the line of the same place in `main.byn`.
"""

import numpy as np
from astropy import units as u
from numpy import trapezoid

nu = np.array([1.0, 2.0, 4.0]) * u.THz
flux = np.array([3.0, 5.0, 4.0]) * u.erg / u.s / u.cm**2 / u.Hz
total = trapezoid(flux, nu)
print(total)
print(total.to(u.erg / u.s / u.cm**2))
print(trapezoid(x=nu.to(u.GHz), y=flux))
speed = np.array([0.0, 2.0, 5.0, 9.0]) * u.m / u.s
print(trapezoid(speed, dx=0.5 * u.s))
print(trapezoid(speed), trapezoid(speed.value, dx=2.0 * u.s))
print(trapezoid(speed[1:3], np.array([1.0, 1.5])))
print(trapezoid(speed, dx=0.5 * u.s).to(u.km), trapezoid(speed.value))
print((2.0 * trapezoid(speed * 2.0, dx=1.0 * u.min)).to(u.m), speed)
image = np.array([[1.0, 2.0, 4.0], [3.0, 5.0, 9.0]]) * u.Jy
print(trapezoid(image, dx=2.0 * u.s))
print(trapezoid(image, np.array([1.0, 3.0]) * u.s, axis=0))
