"""Records AstroPy 8.0.3's information criteria, count statistics, biweight covariance, exposure
tools, `SigmaClippedStats` and `RipleysKEstimator` for `rest.byn` to check AstroBaryon's against,
in `rest.txt` (roadmap 4.2.9.6).

Run with AstroPy 8.0.3, NumPy 2.5.5 and SciPy 1.18 on Baryon's correctly rounded functions:
`../rounded/README.md` gives the variables to set. Each line is one case, its parts split by
" ; ": the kind of case, then its inputs, then AstroPy's results, every float written as Python's
shortest text for it, and an array row after row.
"""

import warnings

import numpy as np
from astropy.stats import (
    RipleysKEstimator,
    SigmaClippedStats,
    akaike_info_criterion,
    akaike_info_criterion_lsq,
    bayesian_info_criterion,
    bayesian_info_criterion_lsq,
    binned_binom_proportion,
    biweight_midcorrelation,
    biweight_midcovariance,
    cdf_from_intervals,
    fold_intervals,
    histogram_intervals,
    interval_overlap_length,
    kuiper,
    signal_to_noise_oir_ccd,
)


def words(values):
    """The numbers `values` as text."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def line(out, *parts):
    """Adds one case to `out`: each part is text or numbers."""
    out.append(" ; ".join(part if isinstance(part, str) else words(part) for part in parts))


def criteria_case(rng, out):
    """The four information criteria and the signal-to-noise ratio of a star."""
    n_params = int(rng.integers(1, 12))
    n_samples = int(rng.integers(n_params + 2, 700))
    value = float(rng.uniform(-300, 300))
    ssr = float(rng.uniform(0.01, 500))
    ccd = [float(v) for v in rng.uniform([1, 0, 0, 0, 0, 1, 0.5], [900, 90, 20, 2, 12, 80, 4])]
    results = [
        akaike_info_criterion(value, n_params, n_samples),
        akaike_info_criterion_lsq(ssr, n_params, n_samples),
        bayesian_info_criterion(value, n_params, n_samples),
        bayesian_info_criterion_lsq(ssr, n_params, n_samples),
        signal_to_noise_oir_ccd(*ccd),
    ]
    line(out, "criteria", f"{n_params} {n_samples}", [value, ssr, *ccd], results)


def binned_case(rng, out):
    """The success rate in equal bins, in a range, and between edges, some bins empty."""
    n = int(rng.integers(5, 90))
    x = np.round(rng.normal(20.0, 2.0, n), 2)
    success = rng.random(n) < 0.6
    bins = int(rng.integers(1, 9))
    span = (17.0, 24.0)
    edges = np.sort(rng.uniform(15.0, 25.0, 5))
    interval = str(rng.choice(["wilson", "wald"]))
    results = [
        binned_binom_proportion(x, success, bins, None, 0.9, interval),
        binned_binom_proportion(x, success, bins, span, 0.9, interval),
        binned_binom_proportion(x, success, edges, None, 0.9, interval),
    ]
    flat = [np.concatenate([np.ravel(part) for part in result]) for result in results]
    line(out, "binned", f"{bins} {interval}", x, success.astype(float), edges, *flat)


def biweight_case(rng, out):
    """The midcovariance of a few variables with outliers, about their medians and about given
    centres, and the midcorrelation of the first two."""
    rows = int(rng.integers(2, 6))
    columns = int(rng.integers(5, 120))
    centre = rng.uniform(-9, 9, (rows, 1))
    data = rng.normal(centre, rng.uniform(0.1, 5, (rows, 1)), (rows, columns))
    data[1] += rng.uniform(-2, 2) * data[0]
    data[rng.random((rows, columns)) < 0.05] *= 40.0
    if rng.random() < 0.2:
        data[0] = np.round(data[0] / 100.0)
    modified = bool(rng.random() < 0.5)
    c = float(rng.choice([9.0, 6.0]))
    centres = np.round(np.mean(data, axis=1), 1)
    with warnings.catch_warnings(), np.errstate(all="ignore"):
        warnings.simplefilter("ignore")
        results = [
            biweight_midcovariance(data, c, None, modified),
            biweight_midcovariance(data, c, centres, modified),
            [biweight_midcorrelation(data[0], data[1], c, None, modified)],
        ]
    line(out, "biweight", f"{rows} {int(modified)}", [c], data, centres, *results)


def exposure_case(rng, out):
    """Weighted intervals folded, their distribution at some phases, their exposure in bins, and
    Kuiper's test of phases against them."""
    count = int(rng.integers(1, 7))
    starts = np.round(rng.uniform(-3.0, 5.0, count), 3)
    ends = starts + np.round(rng.uniform(0.01, 3.0, count), 3)
    weights = rng.uniform(0.5, 3.0, count)
    intervals = [tuple(float(v) for v in row) for row in zip(starts, ends, weights)]
    breaks, totals = fold_intervals(intervals)
    if np.any(totals < 0):
        return  # rounding left a phase nobody watched just below 0, which AstroPy refuses
    bins = int(rng.integers(1, 20))
    phases = rng.uniform(-0.1, 1.1, 8)
    phases[0] = breaks[len(breaks) // 2]
    sample = rng.uniform(0.0, 1.0, 12)
    cdf = cdf_from_intervals(breaks, totals)
    first, second = np.round(rng.uniform(-1, 1, (2, 2)), 1)
    overlap = interval_overlap_length(tuple(np.sort(first)), tuple(np.sort(second)))
    line(
        out, "exposure", f"{count} {bins}", np.array(intervals), phases, sample,
        np.sort(first), np.sort(second), breaks, totals, cdf(phases),
        histogram_intervals(bins, breaks, totals), kuiper(sample, cdf), [overlap],
    )


def clipped_case(rng, out):
    """Every statistic of an image clipped as a whole, with outliers and masked pixels."""
    shape = (int(rng.integers(2, 9)), int(rng.integers(2, 12)))
    image = rng.normal(100.0, 5.0, shape)
    image[rng.random(shape) < 0.1] *= 9.0
    image[0, 0] = 77.0
    mask = rng.random(shape) < 0.15
    mask[1, 1] = False
    sigma = float(rng.choice([3.0, 2.0, 1.5]))
    stats = SigmaClippedStats(image, mask=mask, mask_value=77.0, sigma=sigma)
    results = [
        stats.min(), stats.max(), stats.sum(), stats.mean(), stats.median(), stats.mode(),
        stats.mode(2.5, 1.5), stats.std(), stats.std(ddof=1), stats.var(), stats.var(ddof=1),
        stats.biweight_location(), stats.biweight_scale(), stats.mad_std(),
    ]
    line(out, "clipped", f"{shape[0]} {shape[1]}", [sigma], image, mask.astype(float), results)


def ripley_case(rng, out):
    """Ripley's K with every edge correction, and L and H, for points in a rectangle."""
    count = int(rng.integers(3, 60))
    left, bottom = np.round(rng.uniform(-5, 5, 2), 1)
    width, height = np.round(rng.uniform(1, 9, 2), 1)
    points = rng.uniform([left, bottom], [left + width, bottom + height], (count, 2))
    radii = np.linspace(0.05, 0.6 * min(width, height), 5)
    box = [float(v) for v in (width * height, left + width, bottom + height, left, bottom)]
    estimator = RipleysKEstimator(*box)
    modes = ["none", "translation", "ohser", "var-width", "ripley"]
    results = [estimator(points, radii, mode) for mode in modes]
    results += [estimator.Lfunction(points, radii, "ripley")]
    results += [estimator.Hfunction(points, radii, "none"), estimator.poisson(radii)]
    line(out, "ripley", str(count), box, points, radii, np.array(results))


def main():
    """Writes `rest.txt` beside this file."""
    rng = np.random.default_rng(42960)
    out = []
    cases = [criteria_case, binned_case, biweight_case, exposure_case, clipped_case, ripley_case]
    for case in cases:
        for _ in range(40):
            case(rng, out)
    with open(__file__.replace("record.py", "rest.txt"), "w") as file:
        file.write("\n".join(out) + "\n")


main()
