"""Holds the TESS period search's answers against the truth, for Baryon and AstroPy alike.

    python3 accuracy.py planted <truth.csv> <catalog.fits>...
    python3 accuracy.py cuts <truth.csv> <default.fits> <plain.fits> <planted.fits>
    python3 accuracy.py shapes <truth.csv> <catalog.fits> <shapes.fits>
    python3 accuracy.py nasa <nasa-detections.csv> <catalog.fits>...
    python3 accuracy.py waves <light curves> <baryon.fits> <astropy.fits> [--stars 40]

`planted` counts the planted transits (`plant.py`) each catalog has at the right period and time,
by how strong they are, and how close their periods, depths and lengths are. `cuts` counts them
again above some signals to noise, beside the dips the same search reports in stars with nothing
planted. `shapes` holds the lengths, depths and planet sizes that `main --shapes` measures for the
planted transits it finds against the true ones, beside the search's box. `nasa` does what `planted` does for the signals NASA's own search found in the sample
(`detections.py`). `waves` works out the exact height of the Lomb-Scargle peak in 50-digit
arithmetic for the stars where the two catalogs differ most, and says which program is closer. It
needs `mpmath`.
"""

import argparse
import csv
import pathlib

import numpy as np
from astropy.table import Table

from plant import SUN, YEAR, quiet

BASELINE = 26.3  # days, from the first point of sector 20 to the last


def verdict(star, period, middle, length):
    """Whether the search found a transit of this period, middle and length: `yes`; `multiple`
    when it found it at half, a third, twice or three times the period; or `no`.

    The found period counts as right when it stays within the transit's length of the true one
    over the whole sector, and the found middle when it falls inside a transit."""
    if star["points"] == 0:
        return "no"
    for name, factor in [("yes", 1.0), ("multiple", 0.5), ("multiple", 2.0),
                         ("multiple", 1.0 / 3.0), ("multiple", 3.0)]:
        true = period * factor
        if abs(star["period"] - true) * BASELINE / true < length:
            step = min(true, period)
            off = (star["transit_time"] - middle + 0.5 * step) % step - 0.5 * step
            if name == "multiple" or middle != middle or abs(off) < length:
                return name
    return "no"


def rows(path):
    """The rows of a CSV file, its numbers as floats and its empty cells as NaN."""
    def number(text):
        try:
            return float(text) if text else float("nan")
        except ValueError:
            return text
    with open(path, newline="") as file:
        return [{key: number(value) for key, value in row.items()} for row in csv.DictReader(file)]


def spread(values):
    """The median and the middle 68% of `values`, as text, in percent."""
    if len(values) == 0:
        return "none"
    low, middle, high = np.percentile(100.0 * np.array(values), [16, 50, 84])
    return f"{middle:+.3f}% ({low:+.3f}% to {high:+.3f}%)"


def planted(truth, catalogs):
    """Prints the share of planted transits found, by strength, and how close they are."""
    bins = [(5, 8), (8, 11), (11, 14), (14, 17), (17, 20)]
    for path in catalogs:
        stars = {int(star["tic"]): star for star in Table.read(path)}
        found = [(row, stars[int(row["tic"])]) for row in rows(truth)]
        kinds = [verdict(star, row["period"], row["middle"], row["length"]) for row, star in found]
        print(f"\n{path}: {kinds.count('yes')} of {len(kinds)} found, "
              f"{kinds.count('multiple')} more at a multiple of the period")
        for low, high in bins:
            chosen = [kind for kind, (row, _) in zip(kinds, found) if low <= row["signal"] < high]
            print(f"  signal to noise {low:>2} to {high:<2}: "
                  f"{chosen.count('yes')} of {len(chosen)}")
        right = [pair for pair, kind in zip(found, kinds) if kind == "yes"]
        for name, ours in [("period", "period"), ("depth", "depth"), ("length", "duration")]:
            errors = [star[ours] / row[name] - 1 for row, star in right]
            print(f"  {name:<7} off by", spread(errors))


def cuts(truth, default, plain, planted_too):
    """Prints, for some least signals to noise, how many planted transits a search finds and how
    many dips it reports in the quiet stars of the catalog `default` with nothing planted in
    them. `plain` is the search's catalog of the real light curves and `planted_too` its catalog
    of the planted ones."""
    stars = {int(star["tic"]): star for star in Table.read(planted_too)}
    found = [star["depth_snr"] for row in rows(truth) for star in [stars[int(row["tic"])]]
             if verdict(star, row["period"], row["middle"], row["length"]) == "yes"]
    hosts = set(quiet(Table.read(default)))
    false = [star["depth_snr"] for star in Table.read(plain) if int(star["tic"]) in hosts]
    print(f"{planted_too}: {len(found)} found, {len(false)} quiet stars")
    for least in [0, 7, 8, 9, 10]:
        print(f"  signal to noise above {least:>2}: {sum(snr > least for snr in found)} found, "
              f"{sum(snr > least for snr in false)} dips where nothing was planted")


def shapes(truth, catalog, measured):
    """Prints how close the measured shapes of the planted transits found are, and how often the
    true value lies within one and two of the stated errors: 68% and 95% when those are right."""
    stars = {int(star["tic"]): star for star in Table.read(catalog)}
    fits = {int(shape["tic"]): shape for shape in Table.read(measured)}
    errors = {name: [] for name in ["depth", "box depth", "length", "box length", "size"]}
    pulls = {name: [] for name in ["depth", "length", "size"]}
    for row in rows(truth):
        star, fit = stars[int(row["tic"])], fits[int(row["tic"])]
        if verdict(star, row["period"], row["middle"], row["length"]) != "yes":
            continue
        # `plant.py` draws where the planet crosses and keeps the length that gives.
        across = 13.0 / 24.0 * (row["period"] / YEAR) ** (1.0 / 3.0)
        impact2 = max(1.0 - (row["length"] / across) ** 2, 0.0)
        dark = 1.0 - np.sqrt(1.0 - impact2)
        bright = 1.0 - SUN[0] * dark - SUN[1] * dark**2
        size = np.sqrt(row["depth"] * (1.0 - SUN[0] / 3.0 - SUN[1] / 6.0) / bright)
        # Its length is of the planet's middle in front of the star; the shape's is from the
        # first touch to the last.
        length = row["length"] * np.sqrt(((1.0 + size) ** 2 - impact2) / (1.0 - impact2))
        errors["box depth"].append(star["depth"] / row["depth"] - 1.0)
        errors["box length"].append(star["duration"] / row["length"] - 1.0)
        for name, true, value, error in [
                ("depth", row["depth"], fit["depth"], fit["depth_error"]),
                ("length", length, fit["duration"], fit["duration_error"]),
                ("size", size, fit["ratio"], fit["ratio_error"])]:
            errors[name].append(value / true - 1.0)
            pulls[name].append(abs(value - true) / error)
    print(f"{len(errors['size'])} planted transits found and measured")
    for name, values in errors.items():
        print(f"  {name:<10} off by {spread(values)}")
    for name, values in pulls.items():
        print(f"  {name:<10} within one error {100 * np.mean(np.array(values) < 1.0):.0f}%, "
              f"within two {100 * np.mean(np.array(values) < 2.0):.0f}%")


def nasa(truth, catalogs):
    """Prints each signal NASA's search found beside what each catalog has for its star. Signals
    outside the periods this search tries, 0.5 to 13 days, are left out."""
    signals = [row for row in rows(truth) if 0.5 <= row["period"] <= 13.0]
    for path in catalogs:
        stars = {int(star["tic"]): star for star in Table.read(path)}
        print(f"\n{path}")
        kinds = {}
        for row in signals:
            star = stars[int(row["tic"])]
            kind = verdict(star, row["period"], row["middle"], row["length"])
            kinds.setdefault(row["kind"], []).append(kind)
            print(f"  {row['kind']:<8}{row['name']:<14} {kind:<8} period {row['period']:9.5f} "
                  f"{star['period']:9.5f}  depth {100 * row['depth']:7.3f}% "
                  f"{100 * star['depth']:7.3f}%  "
                  f"length {24 * row['length']:5.2f} h {24 * star['duration']:5.2f} h")
        for kind, found in kinds.items():
            print(f"  {kind}: {found.count('yes')} of {len(found)} at NASA's period, "
                  f"{found.count('multiple')} at a multiple of it")


def exact_height(t, y, error, frequency):
    """The Lomb-Scargle power at `frequency` in 50-digit arithmetic: how much of the weighted
    scatter about the mean a sine wave with a free mean takes away."""
    from mpmath import matrix, mp, mpf

    mp.dps = 50
    turn = 2 * mp.pi * mpf(float(frequency))
    sums = matrix(3, 3)
    sides = matrix(3, 1)
    squares = mpf(0)
    for time, value, sigma in zip(t.tolist(), y.tolist(), error.tolist()):
        weight = 1 / mpf(sigma) ** 2
        cosine, sine = mp.cos_sin(turn * mpf(time))
        terms = (mpf(1), cosine, sine)
        for i in range(3):
            sides[i] += weight * terms[i] * mpf(value)
            for j in range(3):
                sums[i, j] += weight * terms[i] * terms[j]
        squares += weight * mpf(value) ** 2
    fit = mp.lu_solve(sums, sides)
    level = sides[0] ** 2 / sums[0, 0]
    return (sum(fit[i] * sides[i] for i in range(3)) - level) / (squares - level)


def one_wave(item):
    """The exact height for one star, and how far each program's is from it."""
    from search import cleaned, read

    path, ours, theirs = item
    t, flux, error, _, _ = cleaned(*read(path))
    exact = exact_height(t, flux, error, 1.0 / ours["wave_period"])
    return ours["tic"], float(exact), float(abs(ours["wave_power"] - exact)), float(
        abs(theirs["wave_power"] - exact))


def waves(curves, baryon, astropy, count):
    """Prints how far the Lomb-Scargle heights of each program are from the exact ones."""
    import multiprocessing

    names = ("tic", "wave_period", "wave_power")
    left, right = ([{name: row[name].item() for name in names} for row in Table.read(path)]
                   for path in (baryon, astropy))
    files = {int(path.name.split("-")[2]): path for path in curves.glob("*_lc.fits")}
    pairs = sorted(zip(left, right), key=lambda pair: -abs(
        pair[0]["wave_power"] - pair[1]["wave_power"]))
    print(f"periods equal for {sum(a['wave_period'] == b['wave_period'] for a, b in pairs)} "
          f"of {len(pairs)} stars")
    items = [(files[a["tic"]], a, b) for a, b in pairs[:count]]
    with multiprocessing.Pool(4) as pool:
        results = pool.map(one_wave, items, chunksize=1)
    for tic, exact, ours, theirs in results[:10]:
        print(f"  TIC {tic:<10} exact {exact:.12f}  Baryon off by {ours:.1e}, "
              f"AstroPy by {theirs:.1e}")
    ours, theirs = (np.array([result[k] for result in results]) for k in (2, 3))
    print(f"of the {len(results)} stars where they differ most, Baryon is closer for "
          f"{int((ours < theirs).sum())}, AstroPy for {int((theirs < ours).sum())}")
    print(f"median distance from exact: Baryon {np.median(ours):.1e}, "
          f"AstroPy {np.median(theirs):.1e}")


def main():
    """Runs the comparison the command names."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    kinds = parser.add_subparsers(dest="kind", required=True)
    for name in ["planted", "nasa"]:
        kind = kinds.add_parser(name)
        kind.add_argument("truth", type=pathlib.Path)
        kind.add_argument("catalogs", nargs="+")
    cut = kinds.add_parser("cuts")
    for name in ["truth", "default", "plain", "planted_too"]:
        cut.add_argument(name)
    shape = kinds.add_parser("shapes")
    for name in ["truth", "catalog", "measured"]:
        shape.add_argument(name)
    wave = kinds.add_parser("waves")
    wave.add_argument("curves", type=pathlib.Path)
    wave.add_argument("baryon")
    wave.add_argument("astropy")
    wave.add_argument("--stars", type=int, default=40)
    args = parser.parse_args()
    if args.kind == "waves":
        waves(args.curves, args.baryon, args.astropy, args.stars)
    elif args.kind == "shapes":
        shapes(args.truth, args.catalog, args.measured)
    elif args.kind == "cuts":
        cuts(args.truth, args.default, args.plain, args.planted_too)
    else:
        {"planted": planted, "nasa": nasa}[args.kind](args.truth, args.catalogs)


if __name__ == "__main__":
    main()
