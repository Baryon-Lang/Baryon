"""Records AstroPy 8.0.3's `sigma_clip` and `sigma_clipped_stats` of images and stacks along an
axis, with NumPy 2.5.5 (roadmap 4.2.19.10): `cases.txt`, three lines a case, and `clipped.txt`,
five lines of results a case, which `clipped.byn` finds again. Run: `python record.py`.

A case is its rank, shape, axis, `sigma`, `maxiters` (0 for None), `cenfunc`, `stdfunc`,
`std_ddof`, whether it has a mask, and its `mask_value`, `~` for None; then the values, then the
mask. The results are the array clipped along the axis, the array clipped as a whole, and the
mean, median and standard deviation of each line. Every float is the shortest text that reads
back as itself, so the test compares bits.
"""

import warnings
from pathlib import Path

import numpy as np
from astropy.stats import sigma_clip, sigma_clipped_stats

HERE = Path(__file__).resolve().parent


def text(values: np.ndarray) -> str:
    """The values in C order."""
    return " ".join(repr(float(value)) for value in np.ravel(values))


def data_of(random: np.random.Generator, shape: tuple[int, ...]) -> np.ndarray:
    """Values with outliers, and in some cases ties, NaNs, infinities or nothing else."""
    data = random.normal(10, 3, shape)
    if random.random() < 0.3:
        data = np.round(data)
    data[random.random(shape) < 0.06] *= 8
    if random.random() < 0.5:
        data[random.random(shape) < 0.08] = np.nan
    if random.random() < 0.2:
        data[random.random(shape) < 0.04] = np.inf
    if random.random() < 0.05:
        data[...] = np.nan
    return data


def main() -> None:
    """Records 50 cases."""
    warnings.simplefilter("ignore")
    random = np.random.default_rng(5)
    cases, results = [], []
    for _ in range(50):
        rank = int(random.integers(2, 4))
        shape = tuple(int(size) for size in random.choice([1, 2, 3, 5, 9], rank))
        data = data_of(random, shape)
        axis = int(random.integers(-rank, rank))
        maxiters = int(random.choice([1, 2, 5, 0]))
        options = {
            "sigma": float(random.choice([1.5, 2.0, 3.0])),
            "maxiters": None if maxiters == 0 else maxiters,
            "cenfunc": str(random.choice(["median", "mean"])),
            "stdfunc": str(random.choice(["std", "mad_std"])),
        }
        ddof = int(random.integers(0, 3))
        masked = random.random() < 0.4
        mask = random.random(shape) < 0.1 if masked else np.zeros(shape, bool)
        mask_value = 10.0 if random.random() < 0.15 else None
        fields = [rank, *shape, axis, options["sigma"], maxiters]
        fields += [options["cenfunc"], options["stdfunc"], ddof, int(masked)]
        fields += ["~" if mask_value is None else mask_value]
        cases.append(" ".join(str(field) for field in fields))
        cases.append(text(data))
        cases.append(" ".join(str(int(one)) for one in mask.ravel()))
        results.append(text(sigma_clip(data, axis=axis, masked=False, **options)))
        results.append(text(sigma_clip(data, **options).filled(np.nan)))
        stats = sigma_clipped_stats(
            data, mask if masked else None, mask_value, axis=axis, std_ddof=ddof, **options
        )
        if stats[0] is np.ma.masked:  # every value masked: AstroPy gives no arrays, Baryon NaNs
            stats = [np.full(np.delete(shape, axis), np.nan)] * 3
        results += [text(one) for one in stats]
    (HERE / "cases.txt").write_text("\n".join(cases) + "\n")
    (HERE / "clipped.txt").write_text("\n".join(results) + "\n")


main()
