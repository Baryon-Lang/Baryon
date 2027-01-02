"""The page's `magnet` with Numba: the same loops on a NumPy array, in a function Numba compiles."""

from math import exp

import numpy as np
from numba import njit
from numpy.random import default_rng


@njit(cache=True)
def magnetism(rng, temperature, size, sweeps):
    """The average share of aligned spins of a flat magnet, by Metropolis's rule."""
    spins = np.ones((size, size), np.int64)
    chance = [1.0, 1.0, 1.0, exp(-4.0 / temperature), exp(-8.0 / temperature)]
    total = 0.0
    for sweep in range(sweeps):
        draws = rng.random((size, size))
        for i in range(size):
            for j in range(size):
                up, down = spins[(i - 1) % size, j], spins[(i + 1) % size, j]
                left, right = spins[i, (j - 1) % size], spins[i, (j + 1) % size]
                cost = spins[i, j] * (up + down + left + right)
                if draws[i, j] < chance[cost // 2 + 2]:
                    spins[i, j] = -spins[i, j]
        if sweep >= sweeps // 2:
            total += abs(spins.sum()) / size**2
    return total / (sweeps - sweeps // 2)


def main():
    """Prints what the page's program prints."""
    for temperature in [1.8, 2.2, 2.6]:
        found = magnetism(default_rng(7), temperature, 64, 2000)
        print(f"at {temperature}: {found:.4f} of the spins agree")


main()
