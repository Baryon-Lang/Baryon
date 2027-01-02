"""The lines of `main.byn` in Python, with NumPy 2.5.5: writes `expected.txt`."""

import warnings

import numpy as np

warnings.simplefilter("ignore")
RULES = ["auto", "doane", "fd", "rice", "scott", "sqrt", "stone", "sturges"]


def row(a):
    """Prints how many bins each rule gives `a`, and the first two edges of `"auto"`."""
    edges = np.histogram(a, bins="auto")[1]
    print([len(np.histogram(a, rule)[0]) for rule in RULES], edges[0], edges[1])


for n in [1, 2, 3, 10, 57, 1000, 20000]:
    at = np.arange(0, n).astype(float)
    row((at * 7919.0 % 101.0) * 0.1)
    row(at ** 3 / 1000.0)
    row(np.sin(at * 1.7) ** 5)
row(np.array([2.0, 2.0, 2.0]))
row(np.array([1.0, 1.0, 1.0, 1.0, 1.0, 9.0]))
values = np.arange(0, 500).astype(float) ** 2 / 1000.0
counts, edges = np.histogram(values, "auto", (10.0, 90.0))
print(len(counts), counts.sum(), edges[1])
shares, edges = np.histogram(values, "fd", density=True)
print(shares[0], edges[1])
values[3] = np.nan
print(len(np.histogram(values, "scott", (0.0, 200.0))[0]))
print(len(np.histogram(np.zeros(0), "auto")[0]))
