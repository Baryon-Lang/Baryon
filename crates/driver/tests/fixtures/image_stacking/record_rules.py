"""Writes `rules.txt`: what Winsorized, linear-fit and drift clipping leave of the stacks that
`rules.byn` makes, by the published methods in NumPy.

Run with NumPy installed: `python3 record_rules.py`.
"""

from pathlib import Path

import numpy as np

HERE = Path(__file__).parent
PIXELS = 24
MAD_TO_STD = 1.482602218505602


def drawn(k, pixel, drift):
    """The value of frame `k` at a pixel, with outliers and holes, as `rules.byn` draws it."""
    number = k * 7919 + pixel * 104729 + k * k * 31 + k * pixel * 77
    number %= 1009
    if number % 13 == 0:
        return np.nan
    return 100.0 + number / 37.0 + (300.0 if number % 11 == 0 else 0.0) + drift * k


def winsorized(values, sigma):
    """Which values stay: AMC Technical Brief 6, then one cut."""
    if len(values) < 3:
        return np.ones(len(values), bool)
    centre = np.median(values)
    spread = MAD_TO_STD * np.median(abs(values - centre))
    if spread == 0.0:
        centre, spread = values.mean(), values.std(ddof=1)
    for _ in range(50):
        last = spread
        pulled = np.clip(values, centre - 1.5 * spread, centre + 1.5 * spread)
        centre, spread = pulled.mean(), 1.134 * pulled.std(ddof=1)
        if abs(spread - last) <= 0.0001 * spread:
            break
    return abs(values - centre) <= sigma * spread


def least_deviations(values, places):
    """The line of least absolute deviations: of the lines through two of the values, the best."""
    first, second = np.triu_indices(len(values), 1)
    slopes = (values[second] - values[first]) / (places[second] - places[first])
    levels = values[first] - slopes * places[first]
    sums = abs(values - levels[:, None] - slopes[:, None] * places).sum(axis=1)
    order = np.argsort(sums)
    assert sums[order[1]] - sums[order[0]] > 1e-9, "two lines are equally good"
    return slopes[order[0]], levels[order[0]]


def straight(values, below, above):
    """The values that stay: those near a line through the sorted values, fitted again until all
    stay, with the spread by Geary's ratio of the mean deviation to the standard deviation."""
    values = np.sort(values)
    while len(values) > 3:
        places = np.arange(len(values), dtype=float)
        slope, level = least_deviations(values, places)
        far = values - level - slope * places
        spread = np.sqrt(np.pi / 2.0) * abs(far).mean()
        near = (far >= -below * spread) & (far <= above * spread)
        if near.all():
            break
        values = values[near]
    return values


def drift_clipped(values, places, sigma):
    """Which values stay: Rousseeuw and Leroy's reweighted fit from the line above."""
    count = len(values)
    if count < 4:
        return np.ones(count, bool)
    slope, level = least_deviations(values, places)
    sizes = abs(values - level - slope * places)
    near = sizes <= 2.5 * MAD_TO_STD * (1.0 + 5.0 / (count - 2)) * np.median(sizes)
    far = values - np.polyval(np.polyfit(places[near], values[near], 1), places)
    return abs(far) <= sigma * np.sqrt((far[near] ** 2).sum() / (near.sum() - 2))


def main():
    lines = []
    for count in [1, 2, 3, 4, 5, 8, 13, 40]:
        for drift in [0.0, 6.0]:
            for name in ["winsorized", "straight", "drift"]:
                for pixel in range(PIXELS):
                    whole = np.array([drawn(k, pixel, drift) for k in range(count)])
                    places = np.flatnonzero(np.isfinite(whole)).astype(float)
                    values = whole[np.isfinite(whole)]
                    try:
                        if name == "winsorized":
                            kept = values[winsorized(values, 3.0)]
                        elif name == "straight":
                            kept = straight(values, 4.0, 3.0)
                        else:
                            kept = values[drift_clipped(values, places, 3.0)]
                    except AssertionError:
                        lines.append("tie")
                        continue
                    lines.append(f"{len(kept)} {kept.mean() if len(kept) > 0 else np.nan}")
    (HERE / "rules.txt").write_text("\n".join(lines) + "\n")
    print(len(lines), lines.count("tie"))


main()
