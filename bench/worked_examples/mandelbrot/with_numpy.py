"""The area of the Mandelbrot set, by counting the points of a grid, with NumPy's arrays."""

import sys

import numpy as np

LIMIT = 1000
"""How many steps a point must stay before it counts as inside."""


def main():
    """Reads the command line, works and prints."""
    n = int(sys.argv[1])
    width = 2.5 / n
    across = (np.arange(n) + 0.5) * width - 2.0
    up = (np.arange(n // 2) + 0.5) * width
    inside = 0
    for y in up:
        c = across + 1j * y
        z = np.zeros_like(c)
        for _ in range(LIMIT):
            z = z * z + c
            near = z.real * z.real + z.imag * z.imag <= 4.0
            if not near.all():
                z = z[near]
                c = c[near]
        inside += len(z)
    print(f"{inside} points inside, area {2.0 * inside * width * width:.5f}")


main()
