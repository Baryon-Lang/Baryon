"""Draws the pairs of star lists that `run.py` gives to Baryon and to astroalign.

A field has stars at random places, few bright and many faint. The second frame sees it moved.
Each frame misses some stars, holds some detections that are no stars, and measures places and
brightness with errors. Lists are sorted by the measured brightness, brightest first.
"""

import numpy as np

WIDTH, HEIGHT = 2000.0, 1500.0

# name: stars, share missed, share false, error in pixels, degrees, scale, mirrored, shift in x
KINDS = {
    "turned": (120, 0.05, 0.05, 0.1, 33.0, 1.0, False, 0),
    "scaled": (120, 0.05, 0.05, 0.1, 163.0, 1.7, False, 0),
    "mirrored": (120, 0.05, 0.05, 0.1, 75.0, 0.8, True, 0),
    "3 in 10 missing, 3 false": (120, 0.3, 0.3, 0.2, 10.0, 1.0, False, 0),
    "5 in 10 missing, 5 false": (120, 0.5, 0.5, 0.2, 10.0, 1.0, False, 0),
    "half overlap": (120, 0.05, 0.05, 0.1, 2.0, 1.0, False, 1000),
    "quarter overlap": (120, 0.05, 0.05, 0.1, 2.0, 1.0, False, 1500),
    "errors of 0.7 pixels": (120, 0.05, 0.05, 0.7, 45.0, 1.0, False, 0),
    "10 stars": (10, 0.0, 0.0, 0.1, 5.0, 1.0, False, 0),
    "5 stars": (5, 0.0, 0.0, 0.1, 1.0, 1.0, False, 0),
    "3 stars": (3, 0.0, 0.0, 0.1, 0.5, 1.0, False, 0),
    "no overlap": (120, 0.05, 0.05, 0.1, 2.0, 1.0, False, 2500),
    "no overlap, 20 stars": (20, 0.05, 0.05, 0.1, 2.0, 1.0, False, 2500),
    "no overlap, 5 stars": (5, 0.0, 0.0, 0.1, 2.0, 1.0, False, 2500),
    "no overlap, 3 stars": (3, 0.0, 0.0, 0.1, 2.0, 1.0, False, 2500),
}


def move_of(degrees, scale, mirrored, shift):
    """The matrix from the first frame to the second."""
    turn = np.radians(degrees)
    spin = scale * np.array([[np.cos(turn), -np.sin(turn)], [np.sin(turn), np.cos(turn)]])
    if mirrored:
        spin = spin @ np.diag([-1.0, 1.0])
    middle = np.array([WIDTH / 2, HEIGHT / 2])
    return np.column_stack([spin, middle - spin @ (middle + [shift, 0])])


def seen(random, places, flux, missed, false, error):
    """What one frame lists of the stars at `places`."""
    inside = np.all((places > 0) & (places < [WIDTH, HEIGHT]), axis=1)
    kept = inside & (random.uniform(size=len(places)) >= missed)
    extra = random.binomial(inside.sum(), false)
    found = np.vstack([places[kept] + random.normal(0, error, (kept.sum(), 2)),
                       random.uniform(0, [WIDTH, HEIGHT], (extra, 2))])
    bright = np.concatenate([flux[kept], random.pareto(1.0, extra) + 1])
    bright *= random.normal(1.0, 0.05, len(bright))
    return found[np.argsort(-bright)]


def pairs(count, only=""):
    """`count` pairs of every kind whose name holds `only`: the kind, the two lists and the matrix
    between them."""
    for number, (kind, settings) in enumerate(KINDS.items()):
        if only not in kind:
            continue
        stars, missed, false, error, *change = settings
        matrix = move_of(*change)
        random = np.random.default_rng(number)
        for _ in range(count):
            # The sky is wider than the first frame, so the second sees stars where it goes.
            span = 4 if change[3] > 0 or stars > 10 else 1
            places = random.uniform([-WIDTH * (span // 2), -HEIGHT * (span // 2)],
                                    [WIDTH * (span // 2 + 1), HEIGHT * (span // 2 + 1)],
                                    (stars * (2 * (span // 2) + 1) ** 2, 2))
            flux = random.pareto(1.0, len(places)) + 1
            moved = places @ matrix[:, :2].T + matrix[:, 2]
            yield (kind, seen(random, places, flux, missed, false, error),
                   seen(random, moved, flux, missed, false, error), matrix)
