"""Draws the pairs of frames that `run.py` gives to Baryon and to scikit-image."""

import numpy as np

HEIGHT, WIDTH = 200, 240
Y, X = np.mgrid[:HEIGHT, :WIDTH].astype(float)

# name: what is drawn, noise as a share of the brightest, the farthest shift in pixels
KINDS = {
    "planet, noise 2%": ("planet", 0.02, 40),
    "planet, noise 10%": ("planet", 0.1, 40),
    "planet, noise 30%": ("planet", 0.3, 40),
    "ground, noise 2%": ("ground", 0.02, 40),
    "ground, noise 10%": ("ground", 0.1, 40),
    "ground, noise 30%": ("ground", 0.3, 40),
    "ground, shifts to 80": ("ground", 0.02, 80),
    "unrelated ground": ("ground", 0.02, None),
    "noise alone": ("ground", 1000.0, 40),
}


def planet(x, y, seed):
    """A disc 120 pixels wide, darker at its limb, with belts and spots."""
    random = np.random.default_rng(seed)
    away = np.hypot(x - 120, (y - 100) / 0.94)
    marks = np.zeros_like(x)
    for _ in range(6):
        marks += random.uniform(-0.15, 0.15) * np.exp(
            -(((y - 100 - random.uniform(-45, 45)) / random.uniform(3, 8)) ** 2))
    for _ in range(6):
        marks += random.uniform(-0.2, 0.2) * np.exp(
            -(((x - 120 - random.uniform(-40, 40)) / random.uniform(3, 8)) ** 2)
            - ((y - 100 - random.uniform(-40, 40)) / random.uniform(3, 6)) ** 2)
    limb = 0.3 + 0.7 * np.sqrt(np.clip(1 - (away / 60) ** 2, 0, 1))
    return limb * (1 + marks) / (1 + np.exp(away - 60))


def ground(x, y, seed):
    """Ground like the Moon's that fills the frame: 120 waves, the longer ones the higher."""
    random = np.random.default_rng(seed)
    out = np.zeros_like(x)
    for _ in range(120):
        frequency = 0.003 + 0.15 * random.uniform() ** 2
        turn, start = random.uniform(0, 2 * np.pi, 2)
        out += frequency**-0.8 * np.cos(
            2 * np.pi * frequency * (np.cos(turn) * x + np.sin(turn) * y) + start)
    return 0.5 + out / 200


def pairs(kind, count):
    """`count` pairs of a kind: the first frames, the second ones, 1.3 times as bright, and the
    shifts, which are NaN when the two show different things."""
    what, noise, farthest = KINDS[kind]
    draw = {"planet": planet, "ground": ground}[what]
    random = np.random.default_rng(list(KINDS).index(kind))
    first, second, shifts = [], [], []
    for seed in range(count):
        shift = random.uniform(-1, 1, 2) * (farthest or 40)
        first.append(draw(X, Y, seed) + noise * random.normal(size=X.shape))
        other = seed if farthest else seed + 10_000
        second.append(1.3 * draw(X - shift[0], Y - shift[1], other)
                      + noise * random.normal(size=X.shape))
        shifts.append(shift if farthest and noise < 1 else [np.nan, np.nan])
    return np.array(first), np.array(second), np.array(shifts)
