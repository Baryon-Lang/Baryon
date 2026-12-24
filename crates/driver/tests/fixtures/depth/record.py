"""Records Photutils 3.1.1's `ImageDepth` and `make_random_cmap` results for `depth.byn` to
check Baryon's against, into `depth.txt`.

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

Baryon's `default_rng` gives NumPy's numbers, so a seed places the same apertures and every result
can be compared to the bit.

One case per line, its kind first, its inputs, then `=>` and the results, every float written
with `repr` so it reads back to the same bits and every image in row order after its shape:

- `cmap n seed => values` (`n` rows of red, green, blue and alpha)
- `depth rows columns data mask|None radius n_sigma mask_pad n_apertures n_iters overlap seed
  zeropoint clip => flux_limit mag_limit used(n_iters) flux_limits mag_limits count fluxes`,
  `clip` being `default`, `none` or a sigma, and `fluxes` the first iteration's

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

from pathlib import Path

import numpy as np
from astropy.stats import SigmaClip
from photutils.utils import ImageDepth, make_random_cmap

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def ints(values):
    """The whole numbers of `values`, in C order."""
    return " ".join(str(int(v)) for v in np.ravel(values))


def cmap_case(rng):
    """One `make_random_cmap` line."""
    n, seed = int(rng.integers(1, 40)), int(rng.integers(0, 2**40))
    colors = make_random_cmap(n_colors=n, seed=seed).colors
    return f"cmap {n} {seed} => {floats(colors)}"


def depth_case(rng):
    """One `ImageDepth` line."""
    rows, columns = int(rng.integers(25, 50)), int(rng.integers(25, 50))
    data = rng.normal(0.0, rng.uniform(0.5, 3.0), (rows, columns))
    mask = None
    if rng.random() < 0.7:
        mask = np.zeros((rows, columns), dtype=bool)
        for _ in range(int(rng.integers(0, 5))):
            y, x = int(rng.integers(rows)), int(rng.integers(columns))
            data[max(y - 2, 0):y + 3, max(x - 2, 0):x + 3] += 50.0
            mask[max(y - 2, 0):y + 3, max(x - 2, 0):x + 3] = True
    radius = float(rng.uniform(1.0, 4.0))
    n_sigma = float(rng.uniform(1.0, 6.0))
    pad = float(rng.choice([0.0, 0.0, rng.uniform(0, 3)]))
    overlap = bool(rng.random() < 0.6)
    n_apertures = int(rng.integers(5, 60 if overlap else 15))
    n_iters = int(rng.integers(1, 5))
    seed = int(rng.integers(0, 2**40))
    zeropoint = float(rng.uniform(0, 30))
    choice = rng.random()
    if choice < 0.5:
        clip_text, keywords = "default", {}
    elif choice < 0.75:
        clip_text, keywords = "none", {"sigma_clip": None}
    else:
        sigma = float(rng.uniform(1.5, 4.0))
        clip_text, keywords = repr(sigma), {"sigma_clip": SigmaClip(sigma=sigma)}
    depth = ImageDepth(radius, n_sigma=n_sigma, mask_pad=pad, n_apertures=n_apertures,
                       n_iters=n_iters, overlap=overlap, seed=seed, zeropoint=zeropoint,
                       progress_bar=False, **keywords)
    inputs = (f"depth {rows} {columns} {floats(data)} "
              f"{'None' if mask is None else ints(mask)} {radius!r} {n_sigma!r} {pad!r} "
              f"{n_apertures} {n_iters} {int(overlap)} {seed} {zeropoint!r} {clip_text}")
    try:
        flux, mag = depth(data, mask)
    except ValueError as error:
        return f"{inputs} => error {error}"
    first = np.asarray(depth.fluxes[0])
    return (f"{inputs} => {float(flux)!r} {float(mag)!r} {ints(depth.n_apertures_used)} "
            f"{floats(depth.flux_limits)} {floats(depth.mag_limits)} {len(first)} "
            f"{floats(first)}")


def main():
    """Writes `depth.txt`."""
    np.seterr(all="ignore")
    rng = np.random.default_rng(4714)
    lines = [cmap_case(rng) for _ in range(20)]
    lines += [depth_case(rng) for _ in range(36)]
    (HERE / "depth.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
