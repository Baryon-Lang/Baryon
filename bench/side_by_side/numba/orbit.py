"""The page's `orbit` with Numba: the same loops on NumPy arrays, in functions Numba compiles."""

from math import sqrt

import numpy as np
from numba import njit


@njit(cache=True)
def pull(x, gm, a):
    """Sets `a` to the acceleration of each body by the pull of the others."""
    a[:] = 0.0
    for i in range(3):
        for j in range(3):
            if i != j:
                dx = x[j, 0] - x[i, 0]
                dy = x[j, 1] - x[i, 1]
                distance = sqrt(dx * dx + dy * dy)
                a[i, 0] += gm[j] * dx / distance**3
                a[i, 1] += gm[j] * dy / distance**3


@njit(cache=True)
def follow(gm, x, v):
    """The nearest and farthest Earth gets to the sun in a million steps."""
    a = np.zeros((3, 2))
    step = 0.001
    nearest, farthest = 1.0, 1.0
    pull(x, gm, a)
    for _ in range(1_000_000):
        for i in range(3):
            for k in range(2):
                v[i, k] += 0.5 * step * a[i, k]
                x[i, k] += step * v[i, k]
        pull(x, gm, a)
        for i in range(3):
            for k in range(2):
                v[i, k] += 0.5 * step * a[i, k]
        distance = sqrt((x[1, 0] - x[0, 0]) ** 2 + (x[1, 1] - x[0, 1]) ** 2)
        nearest = min(nearest, distance)
        farthest = max(farthest, distance)
    return nearest, farthest


def main():
    """Prints what the page's program prints."""
    gm = np.array([39.476926, 1.1857e-4, 0.0376962])  # the sun, Earth, Jupiter: au**3 / year**2
    x = np.array([[0.0, 0.0], [1.0, 0.0], [5.2, 0.0]])
    v = np.array([[0.0, -0.0026311], [0.0, 6.2831853], [0.0, 2.7552]])
    nearest, farthest = follow(gm, x, v)
    print(f"Earth stays {nearest:.6f} to {farthest:.6f} au from the sun")


main()
