"""Plants transits of known period, depth, length and time in the light curves of quiet stars, so
that what a search finds can be held against the truth.

Usage: `python3 plant.py <light curves> <catalog.fits> <new directory> [--count 500]`

`<catalog.fits>` is the search's catalog of those light curves; it says which stars are quiet:
their light follows no wave, and the strongest dip already in them is weak. The planted files
are real light curves, noise and gaps included, whose flux is multiplied by a planet's transits.
`truth.csv` in the new directory holds what was planted in each. The draws are fixed by a seed.
"""

import argparse
import csv
import pathlib

import numpy as np
from astropy.io import fits
from astropy.table import Table

SEED = 20261223
SUN = (0.36, 0.22)  # the limb darkening of a star like the Sun in TESS's band, quadratic
YEAR = 365.25


def transit(t, period, middle, depth, impact):
    """The share of a star's light left at the times `t`, and the transit's length in days.

    The planet is small beside a star like the Sun and crosses it at `impact` of the star's
    radius from the centre, so it hides the light of the patch behind it: a rounded dip,
    `depth` deep at the middle, as limb darkening makes it. A planet on a circular orbit takes
    13 hours to cross the Sun's middle from a year's orbit, and less in proportion to the cube
    root of the period."""
    length = 13.0 / 24.0 * (period / YEAR) ** (1.0 / 3.0) * np.sqrt(1.0 - impact**2)
    phase = (t - middle + 0.5 * period) % period - 0.5 * period
    along = 2.0 * phase / length * np.sqrt(1.0 - impact**2)
    outside = along**2 + impact**2
    height = np.sqrt(np.clip(1.0 - outside, 0.0, None))
    light = 1.0 - SUN[0] * (1.0 - height) - SUN[1] * (1.0 - height) ** 2
    top = np.sqrt(1.0 - impact**2)
    most = 1.0 - SUN[0] * (1.0 - top) - SUN[1] * (1.0 - top) ** 2
    return 1.0 - np.where(outside < 1.0, depth * light / most, 0.0), length


def quiet(catalog):
    """The stars of `catalog` with no wave and no strong dip of their own."""
    return [int(row["tic"]) for row in catalog
            if row["points"] > 0 and row["wave_power"] < 0.02 and row["depth_snr"] < 10.0]


def main():
    """Draws the planets, writes the light curves and the truth."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("curves", type=pathlib.Path)
    parser.add_argument("catalog", type=pathlib.Path)
    parser.add_argument("directory", type=pathlib.Path)
    parser.add_argument("--count", type=int, default=500)
    args = parser.parse_args()
    args.directory.mkdir(parents=True, exist_ok=True)
    files = {int(path.name.split("-")[2]): path for path in args.curves.glob("*_lc.fits")}
    stars = quiet(Table.read(args.catalog))
    print(f"{len(stars)} quiet stars")
    draw = np.random.default_rng(SEED)
    truth = []
    for number in range(1, args.count + 1):
        host = stars[int(draw.integers(len(stars)))]
        period = float(np.exp(draw.uniform(np.log(0.6), np.log(12.0))))
        impact = float(draw.uniform(0.0, 0.8))
        signal = float(draw.uniform(5.0, 20.0))
        with fits.open(files[host]) as hdus:
            curve = hdus[1].data
            t = curve["TIME"].astype(float)
            flux = curve["PDCSAP_FLUX"].astype(float)
            good = np.isfinite(t) & np.isfinite(flux) & (curve["QUALITY"] == 0)
            middle = float(t[good].min() + draw.uniform(0.0, period))
            light, length = transit(t, period, middle, 1.0, impact)
            # The noise from one point to the next, which a star's slow changes leave alone.
            noise = np.median(np.abs(np.diff(flux[good]))) / np.median(flux[good]) / 0.954
            inside = int(((light < 1.0) & good).sum())
            depth = signal * noise / np.sqrt(max(inside, 1))
            curve["PDCSAP_FLUX"] = flux * (1.0 - depth * (1.0 - light))
            hdus.writeto(args.directory / f"planted-s0020-{number:016}-0000-s_lc.fits",
                         overwrite=True)
        truth.append([number, host, period, middle, length, depth, signal])
    with open(args.directory / "truth.csv", "w", newline="") as file:
        writer = csv.writer(file)
        writer.writerow(["tic", "host", "period", "middle", "length", "depth", "signal"])
        writer.writerows(truth)


if __name__ == "__main__":
    main()
