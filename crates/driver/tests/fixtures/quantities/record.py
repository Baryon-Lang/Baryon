"""Records what AstroPy prints for `scalars.byn`, `arrays.byn`, `constants.byn` and `lists.byn`.

Run with AstroPy 8.0.3: `python record.py scalars > scalars.expected`,
`python record.py arrays > arrays.expected`, `python record.py constants >
constants.expected`, `python record.py dimensionless > dimensionless.expected` and
`python record.py lists > lists.expected`. Baryon converts a quantity to the unit an
annotation names (decision 0078, point 4); AstroPy does not, so each such place is written
out here with `.to(...)`.
"""

import sys

import astropy.units as u
import numpy as np


def travel_time(distance, speed):
    return (distance.to(u.pc) / speed.to(u.km / u.s)).to(u.Myr)


def kinetic(mass, speed):
    return (0.5 * mass.to(u.kg) * speed.to(u.m / u.s) ** 2).to(u.J)


def scalars():
    d = 8.2 * u.kpc
    v = 220.0 * u.km / u.s
    print(travel_time(d, v))
    print(d.value, d.to(u.pc), d.to_value(u.km))
    total = 1.0 * u.km + 1.0 * u.m
    print(total, total - 500.0 * u.cm, total > 1000.5 * u.m, total == 1001.0 * u.m)
    print((2.0 * u.m) ** 2, (4.0 * u.m ** 2) ** 0.5, 1.0 / (2.0 * u.s))
    print(u.km / u.s, d.unit, f"{v:.1f} and {d} in {d.unit}")
    distance, speed = (8.2 * u.kpc).to(u.pc), 220.0 * u.km / u.s
    print(distance, (distance / speed).to(u.Myr))
    span = (3.0 * u.km).to(u.m)
    span += 5.0 * u.cm
    span -= 1.0 * u.m
    print(span)
    ratio = (1.0 * u.km) / (1.0 * u.m)
    print(ratio, ratio.to_value(u.m / u.m))
    n = 5 * u.km
    print(n, -n, n * 2, 2 * n, n / 4.0, (n * n).to(u.m ** 2), abs(-n))
    print(kinetic(1200.0 * u.kg, 90.0 * u.km / u.h))
    print((90.0 * u.deg).to(u.rad), 1.0 * u.m < 2.0 * u.km < 1.0e9 * u.cm)
    for step in range(3):
        span = span + 1.0 * u.km
    print(span)


def in_centimetres(x):
    return x.to(u.m).to(u.cm)


def arrays():
    xs = np.array([1.0, 2.0, 3.0]) * u.km
    ys = np.array([10.0, 20.0, 30.0]) * u.m
    zs = xs + ys
    print(zs, zs.to(u.m), xs.value.sum())
    print(zs > 2.0 * u.km, zs - ys, ys / (2.0 * u.s))
    print(in_centimetres(ys), in_centimetres(xs))
    print(xs.sum(), xs[0], len(xs), xs.shape, xs.mean(), xs[0:2], xs.max(), xs.std())
    print(xs * xs, xs[0] + ys[2], xs.copy(), xs.argmax())
    for x in ys:
        print(x + xs[0])
    xs[0] = 500.0 * u.m
    xs += ys
    print(xs, -xs)


def dimensionless():
    q = 5.0 * u.km / u.m
    print(q + 3, 3 + q, q - 3, 3 - q, q > 3, 3 < q)
    print(q + 3.7, 0.1 + 1.0 * u.cm / u.m, 1.0 * u.cm / u.m + 0.1, (1.0 * u.km) / (1.0 * u.km) + 1)
    r = (7.0 * u.km) / (3.0 * u.m)
    print(r > 2333.3, r == 7000.0 / 3.0, r - 1.0 < 2333.0)
    xs = np.array([1.0, 2.0]) * u.km / u.m
    print(xs + 1, 1.0 - xs, xs > 1500.0)
    total = 2.0 + q
    total = total + 1.0
    print(total, total.value)


def total_of(q):
    return q.to(u.m).sum()


def made(n):
    if n > 1:
        raise ValueError("too many")
    return ([0.5, 0.5, 3] * u.km).to(u.km)


def lists():
    print(([180, 90] * u.deg).to(u.rad), total_of([1, 2] * u.km), total_of([1.5] * u.cm * 2.0))
    print(made(1))
    try:
        print(made(2))
    except ValueError as e:
        print(e)
    print([[0, 0, 0], [0, 1, 2]] * u.s, [1, np.nan] * u.m)
    print([np.float32(0.5), np.float32(0.5)] * u.m)
    print([i for i in range(5)] * u.m, [[1, 2]] * u.m)
    for p in [[1, 2] * u.m, [3, 4] * u.m]:
        print(p[1], p.shape)
    small = [1, 2]
    print(small * u.m, small, ([1, 2] * u.m)[0], ([1, 2] * u.m > 1.5 * u.m))
    print([1, 2] * u.m)


G = 6.6743e-11 * u.m ** 3 / (u.kg * u.s ** 2)
c = 299792.458 * u.km / u.s
M_sun = 1.988409870698051e30 * u.kg
GM_sun = G * M_sun
c_si = (299792.458 * u.km / u.s).to(u.m / u.s)
area = -(2.0 * u.km) ** 2
crossing = 1.0 * u.kpc / c


def light_time(d):
    return (d.to(u.pc) / c).to(u.Myr)


def constants():
    print(G, c, M_sun)
    print(GM_sun, c_si, area)
    print(crossing, crossing.to(u.Myr), light_time(8.2 * u.kpc))
    print(c.to(u.m / u.s), c.value, c.unit, f"{c:.1f}")
    print(3.0 * c, G * M_sun / (1.0 * u.m) ** 2, c > 1.0 * u.km / u.s)


if __name__ == "__main__":
    {
        "scalars": scalars,
        "arrays": arrays,
        "constants": constants,
        "dimensionless": dimensionless,
        "lists": lists,
    }[sys.argv[1]]()
