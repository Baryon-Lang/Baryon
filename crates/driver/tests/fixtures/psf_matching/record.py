"""Records Photutils 3.1.1's PSF-matching windows, `make_kernel`, `make_wiener_kernel` and
`resize_psf` results for `matching.byn` to check Baryon's against, into `matching.txt`.

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

One case per line, its kind first, its inputs, then `=>` and the results, every float written
with `repr` so it reads back to the same bits and every image in row order after its shape:

- `window kind alpha beta rows columns => values`, `kind` one of `split`, `hanning`, `tukey`,
  `cosine` and `tophat`, each reading the parameters it takes
- `kernel|wiener rows columns source target regularization penalty window alpha beta =>
  values` or `=> error message`; `penalty` is `none`, `laplacian` or `biharmonic` (always
  `none` for `kernel`), `window` a window kind or `none`
- `resize rows columns psf input output order => rows columns values`

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

from pathlib import Path

import numpy as np
from photutils.psf_matching import (CosineBellWindow, HanningWindow, SplitCosineBellWindow,
                                    TopHatWindow, TukeyWindow, make_kernel,
                                    make_wiener_kernel, resize_psf)

HERE = Path(__file__).parent
KINDS = ["split", "hanning", "tukey", "cosine", "tophat"]


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def window_of(kind, alpha, beta):
    """The window `kind` with the parameters it takes."""
    if kind == "split":
        return SplitCosineBellWindow(alpha, beta)
    if kind == "hanning":
        return HanningWindow()
    if kind == "tukey":
        return TukeyWindow(alpha)
    if kind == "cosine":
        return CosineBellWindow(alpha)
    return TopHatWindow(beta)


def parameters(rng):
    """A random window kind and parameters."""
    kind = str(rng.choice(KINDS))
    alpha = float(rng.uniform(0, 1)) if rng.random() < 0.9 else float(rng.choice([0.0, 1.0]))
    beta = float(rng.uniform(0, 1 - alpha)) if rng.random() < 0.8 else float(rng.uniform(0, 1))
    return kind, alpha, beta


def window_case(rng):
    """One window line."""
    kind, alpha, beta = parameters(rng)
    rows, columns = int(rng.integers(1, 12)), int(rng.integers(1, 12))
    values = window_of(kind, alpha, beta)((rows, columns))
    return f"window {kind} {alpha!r} {beta!r} {rows} {columns} => {floats(values)}"


def psf(rng, rows, columns):
    """A random, slightly elliptical Gaussian PSF, off centre, with a little noise."""
    y, x = np.mgrid[0:rows, 0:columns]
    sx, sy = rng.uniform(0.6, 3.0), rng.uniform(0.6, 3.0)
    cx = (columns - 1) / 2 + rng.uniform(-0.5, 0.5)
    cy = (rows - 1) / 2 + rng.uniform(-0.5, 0.5)
    found = np.exp(-0.5 * (((x - cx) / sx) ** 2 + ((y - cy) / sy) ** 2))
    return found + rng.uniform(0, 1e-4, found.shape)


def kernel_case(rng, wiener):
    """One `make_kernel` or `make_wiener_kernel` line."""
    rows, columns = 2 * int(rng.integers(2, 9)) + 1, 2 * int(rng.integers(2, 9)) + 1
    source, target = psf(rng, rows, columns), psf(rng, rows, columns)
    regularization = float(10 ** rng.uniform(-6, -1))
    penalty = str(rng.choice(["none", "laplacian", "biharmonic"])) if wiener else "none"
    kind, alpha, beta = parameters(rng)
    if rng.random() < 0.3:
        kind = "none"
    window = None if kind == "none" else window_of(kind, alpha, beta)
    try:
        if wiener:
            found = make_wiener_kernel(source, target, regularization=regularization,
                                       penalty=None if penalty == "none" else penalty,
                                       window=window)
        else:
            found = make_kernel(source, target, regularization=regularization, window=window)
        result = floats(found)
    except ValueError as error:
        result = f"error {error}"
    return (f"{'wiener' if wiener else 'kernel'} {rows} {columns} {floats(source)} "
            f"{floats(target)} {regularization!r} {penalty} {kind} {alpha!r} {beta!r} => "
            f"{result}")


def resize_case(rng):
    """One `resize_psf` line."""
    rows, columns = 2 * int(rng.integers(1, 7)) + 1, 2 * int(rng.integers(1, 7)) + 1
    source = psf(rng, rows, columns)
    scale_in = float(rng.choice([0.1, 0.2, 0.25, 0.3, 0.5, 1.0, 0.13]))
    scale_out = float(rng.choice([0.05, 0.1, 0.2, 0.25, 0.5, 0.11]))
    order = int(rng.integers(0, 6))
    found = resize_psf(source, scale_in, scale_out, order=order)
    return (f"resize {rows} {columns} {floats(source)} {scale_in!r} {scale_out!r} {order} => "
            f"{found.shape[0]} {found.shape[1]} {floats(found)}")


def main():
    """Writes `matching.txt`."""
    rng = np.random.default_rng(4714)
    lines = [window_case(rng) for _ in range(40)]
    lines += [kernel_case(rng, False) for _ in range(30)]
    lines += [kernel_case(rng, True) for _ in range(30)]
    lines += [resize_case(rng) for _ in range(30)]
    (HERE / "matching.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
