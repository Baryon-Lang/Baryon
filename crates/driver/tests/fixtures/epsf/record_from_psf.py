"""Records what Photutils 3.1.1's `make_epsf_from_psf` gives, for `from_psf.byn` to be checked
against: `python record_from_psf.py > from_psf.txt`. Each case is a line with its name and shape,
then its rows."""

import numpy as np
from photutils.psf import make_epsf_from_psf


def grid(rows, columns):
    """An uneven image whose every pixel is different."""
    i, j = np.mgrid[:rows, :columns]
    return ((7 * i * i + 3 * j + i * j) % 23) / 8.0 + i / 4.0


def show(name, values):
    """Prints the name, the shape and every value."""
    print(name, *values.shape)
    for row in values:
        print(" ".join(f"{value:.12g}" for value in row))


def main():
    """Prints every case."""
    show("one", make_epsf_from_psf(grid(5, 7), oversampling=1))
    show("even", make_epsf_from_psf(grid(9, 11), oversampling=4))
    show("odd", make_epsf_from_psf(grid(9, 8), oversampling=3))
    show("axes", make_epsf_from_psf(grid(9, 10), oversampling=(2, 3)))
    show("between", make_epsf_from_psf(grid(10, 10), oversampling=4, midpoints=True))
    cube = make_epsf_from_psf(np.array([grid(9, 9), 2 * grid(9, 9)]), oversampling=2)
    show("first", cube[0])
    show("second", cube[1])


if __name__ == "__main__":
    main()
