"""Record Python's text of floats for the tests of `print` and f-strings (roadmap 1.13.23).

Usage: python3 -I record.py [count]

Run it with NumPy 2.5.5 installed. It writes `f64.txt` and `f32.txt` beside itself, one float per
line. `f64.txt` holds Python's `repr` of random bit patterns, subnormals, every seventh power of
two with the values next to it, the smallest and largest values, those where `repr` changes to an
exponent, and random values with few binary digits, among which exact ties between two shortest
strings live. `f32.txt` holds the like for `f32`, as NumPy's `str` writes a `float32`. `count` is
the values of each random kind, 300 unless given; the files hold a run of 300, and a run of
200,000, 1.8 million values, passed on 2026-12-22.
"""

import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).parent


def beside(powers):
    """`powers`, their negatives, and the values just below and above each."""
    top = powers.dtype.type(np.inf)
    return [powers, -powers, np.nextafter(powers, powers.dtype.type(0)),
            np.nextafter(powers, top)]


def wide(rng, count):
    """The `f64` values, a list of arrays."""
    bits = rng.integers(0, 2**64, count, dtype=np.uint64, endpoint=False)
    small = bits & np.uint64(0x800F_FFFF_FFFF_FFFF)
    largest = np.finfo(np.float64).max
    edges = [largest, -largest, 5e-324, 0.0, -0.0, 1e23, 1e22, 1e16, 9999999999999998.0, 1e-4,
             1e-5, 0.1, 0.3]
    few = rng.integers(1, 5000, count).astype(np.float64)
    many = rng.integers(1, 2**53, count).astype(np.float64)
    return [bits.view(np.float64), small.view(np.float64), np.array(edges),
            *beside(np.ldexp(1.0, np.arange(-1074, 1024, 7))), rng.uniform(-1000, 1000, count),
            np.ldexp(few, rng.integers(-60, 60, count)),
            np.ldexp(many, rng.integers(-60, 20, count))]


def narrow(rng, count):
    """The `f32` values, a list of arrays."""
    bits = rng.integers(0, 2**32, count, dtype=np.uint32, endpoint=False)
    small = bits & np.uint32(0x807F_FFFF)
    largest = np.finfo(np.float32).max
    edges = np.array([largest, -largest, 1e-45, 0.0, -0.0, 16777216.0], np.float32)
    many = rng.integers(1, 2**24, count).astype(np.float32)
    powers = np.ldexp(np.float32(1), np.arange(-149, 128, 7)).astype(np.float32)
    return [bits.view(np.float32), small.view(np.float32), edges, *beside(powers),
            rng.uniform(-1000, 1000, count).astype(np.float32),
            np.ldexp(many, rng.integers(-20, 20, count)).astype(np.float32)]


def main():
    """Write the two files."""
    count = int(sys.argv[1]) if len(sys.argv) > 1 else 300
    rng = np.random.default_rng(11323)
    for name, arrays, text in (
        ("f64.txt", wide(rng, count), lambda value: repr(float(value))),
        ("f32.txt", narrow(rng, count), str),
    ):
        lines = [text(value) for array in arrays for value in array if np.isfinite(value)]
        (HERE / name).write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
