"""The lines of `main.byn` in Python, with AstroPy 8.0.3 and NumPy: writes `expected.txt`."""

import numpy as np
from astropy import units as u

along = np.linspace(0.0, 1.0, 3) * u.pc
speed = np.array([10.0, 20.0]) * u.km / u.s
x, v = np.meshgrid(along, speed)
print(x)
print(v)
print((x / v).to(u.Myr)[1, 2])
a, b = np.meshgrid(along, speed, indexing="ij")
print(a.shape, b[2, 1])
c, d = np.meshgrid(np.array([1.0, 2.0]), along.to(u.km))
print(c.sum(), d[1, 0])
near = np.meshgrid(along, along)
print(near[1][2, 0])
e, f = np.meshgrid(np.array([1, 2]), np.array([3, 4]))
print(e, f)
