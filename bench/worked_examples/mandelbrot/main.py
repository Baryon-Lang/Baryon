"""The area of the Mandelbrot set, by counting the points of a grid, in plain Python."""

import sys

LIMIT = 1000
"""How many steps a point must stay before it counts as inside."""


def stays(c):
    """Whether `z = z * z + c`, from 0, is still within 2 of 0 after `LIMIT` steps."""
    z = 0j
    for _ in range(LIMIT):
        z = z * z + c
        if z.real * z.real + z.imag * z.imag > 4.0:
            return False
    return True


def main():
    """Reads the command line, works and prints."""
    n = int(sys.argv[1])
    width = 2.5 / n
    inside = 0
    for row in range(n // 2):
        for column in range(n):
            if stays(complex((column + 0.5) * width - 2.0, (row + 0.5) * width)):
                inside += 1
    print(f"{inside} points inside, area {2.0 * inside * width * width:.5f}")


main()
