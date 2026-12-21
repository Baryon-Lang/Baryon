"""Records AstroPy 8.0.3's Bayesian blocks, fitted histograms and bin widths for
`blocks.byn` to check AstroBaryon's against, in `blocks.txt`.

Run with AstroPy 8.0.3, NumPy 2.5 and SciPy 1.16 under
`NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR"`, so NumPy's `log` is glibc's.
Each line is one case, its parts split by " ; ": the call, then its inputs, then AstroPy's
result, every float written as Python's shortest text for it.
"""

import numpy as np
from astropy.stats import (
    bayesian_blocks,
    freedman_bin_width,
    histogram,
    knuth_bin_width,
    scott_bin_width,
)


def words(values):
    """The floats `values` as text, or `none`."""
    if values is None:
        return "none"
    return " ".join(repr(float(v)) for v in np.atleast_1d(values))


def prior(rng):
    """One of AstroPy's three ways to set the prior: p0, gamma or ncp_prior."""
    way = rng.integers(0, 4)
    if way == 0:
        return {}, "0.05 none none"
    if way == 1:
        p0 = float(rng.choice([0.01, 0.3, 0.001]))
        return {"p0": p0}, f"{p0!r} none none"
    if way == 2:
        gamma = float(rng.choice([0.1, 0.5, 2.0]))
        return {"gamma": gamma}, f"0.05 {gamma!r} none"
    ncp = float(rng.choice([0.5, 2.0, 5.0]))
    return {"ncp_prior": ncp}, f"0.05 none {ncp!r}"


def times(rng, n):
    """Event times whose rate changes, some rounded so that times repeat."""
    parts = []
    start = rng.uniform(-5, 5)
    left = n
    while left > 0:
        size = int(rng.integers(1, left + 1))
        gaps = rng.exponential(1.0 / rng.choice([0.5, 2.0, 10.0]), size)
        parts.append(start + np.cumsum(gaps))
        start = parts[-1][-1]
        left -= size
    t = np.concatenate(parts)
    rng.shuffle(t)
    if rng.random() < 0.3:
        t = np.round(t, 1)
    return t


def blocks_case(rng, out):
    """One `bayesian_blocks` case of a random fitness."""
    kind = rng.choice(["events", "events", "regular_events", "measures"])
    keywords, settings = prior(rng)
    n = int(rng.integers(1, 61))
    x = None
    sigma = None
    dt_words = "none"
    if kind == "events":
        t = times(rng, n)
        if rng.random() < 0.3:
            t = np.unique(t)
            rng.shuffle(t)
            x = rng.integers(0, 6, len(t)).astype(float)
    elif kind == "regular_events":
        dt = float(rng.choice([0.1, 0.25, 1.0]))
        keywords["dt"] = dt
        dt_words = repr(dt)
        t = rng.uniform(-3, 3) + dt * np.arange(n)
        rate = rng.uniform(0.05, 0.9, 3)
        x = (rng.random(n) < rate[(np.arange(n) * 3) // n]).astype(float)
        order = rng.permutation(n)
        t, x = t[order], x[order]
    else:
        t = rng.permutation(np.unique(rng.uniform(0, 20, n)))
        n = len(t)
        level = rng.normal(0, 5, 4)[np.minimum((np.sort(t) / 5).astype(int), 3)]
        x = level + rng.normal(0, 1, n)
        way = rng.integers(0, 3)
        if way == 1:
            sigma = float(rng.uniform(0.3, 3))
        elif way == 2:
            sigma = rng.uniform(0.3, 3, n)
    try:
        edges = words(bayesian_blocks(t, x, sigma, fitness=kind, **keywords))
    except ValueError as error:
        edges = f"error {error}"
    shape = "none" if sigma is None else ("scalar" if np.ndim(sigma) == 0 else "array")
    out.append(
        f"blocks {kind} {settings} {dt_words} {shape} ; {words(t)} ; {words(x)} ; "
        f"{words(sigma)} ; {edges}"
    )


def data(rng):
    """Data to bin: normal, a mixture, uniform or with ties."""
    n = int(rng.integers(4, 160))
    kind = rng.integers(0, 4)
    if kind == 0:
        return rng.normal(rng.uniform(-10, 10), rng.uniform(0.1, 5), n)
    if kind == 1:
        return np.concatenate([rng.normal(0, 1, n), rng.normal(6, 0.5, n // 3)])
    if kind == 2:
        return rng.uniform(-2, 30, n)
    return np.round(rng.normal(0, 3, n), 0)


def histogram_case(rng, out):
    """One `histogram` case with a fitted rule or equal bins, with or without a range."""
    values = data(rng)
    rule = rng.choice(["blocks", "knuth", "scott", "freedman", "equal"])
    span = None
    if rng.random() < 0.3:
        low, high = np.percentile(values, sorted(rng.uniform(0, 100, 2)))
        span = (float(low), float(high))
    span_words = "none" if span is None else f"{span[0]!r} {span[1]!r}"
    bins = rule
    if rule == "equal":
        bins = int(rng.integers(1, 30))
    try:
        counts, edges = histogram(values, bins=bins, range=span)
        result = f"{' '.join(str(int(c)) for c in counts)} ; {words(edges)}"
    except ValueError as error:
        result = f"error {error}"
    out.append(f"histogram {rule} {bins} {span_words} ; {words(values)} ; {result}")


def width_case(rng, out):
    """One bin-width case, with its bins."""
    values = data(rng)
    rule = rng.choice(["knuth", "scott", "freedman"])
    function = {"knuth": knuth_bin_width, "scott": scott_bin_width,
                "freedman": freedman_bin_width}[rule]
    try:
        dx, bins = function(values, True)
        alone = function(values)
        result = f"{float(dx)!r} {float(alone)!r} ; {words(bins)}"
    except ValueError as error:
        result = f"error {error}"
    out.append(f"width {rule} ; {words(values)} ; {result}")


def main():
    """Writes `blocks.txt`."""
    rng = np.random.default_rng(20261219)
    out = []
    for _ in range(200):
        blocks_case(rng, out)
    for _ in range(150):
        histogram_case(rng, out)
    for _ in range(60):
        width_case(rng, out)
    with open("blocks.txt", "w") as file:
        file.write("\n".join(out) + "\n")


main()
