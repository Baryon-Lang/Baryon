"""The page's `collatz` with Numba: a parallel loop in place of `multiprocessing`."""

import numpy as np
from numba import njit, prange


@njit(cache=True)
def steps(start):
    """How many steps lead from `start` to 1: half an even number, 3 n + 1 of an odd one."""
    n = start
    count = 0
    while n != 1:
        n = n // 2 if n % 2 == 0 else 3 * n + 1
        count += 1
    return count


@njit(cache=True, parallel=True)
def every(limit):
    """The steps from each number below `limit`, and 0 for 0."""
    counts = np.zeros(limit, np.int64)
    for start in prange(1, limit):
        counts[start] = steps(start)
    return counts


def main():
    """Prints what the page's program prints."""
    limit = 1_000_000
    counts = every(limit)
    longest = counts.argmax()
    print(f"{longest} takes {counts[longest]} steps, the average {counts.sum() / (limit - 1):.3f}")


main()
