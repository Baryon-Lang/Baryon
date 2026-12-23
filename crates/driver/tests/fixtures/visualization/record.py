"""Records AstroPy 8.0.3's stretches, intervals and normalizations for `stretches.byn` to check
Baryon's against, into `stretches.txt`.

Usage: NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py

NumPy's AVX-512 logarithms, exponentials and powers round differently from the C library's in
the last bit; without them NumPy's are the C library's, which Baryon's `math` calls too.

One case per line, its kind first, then its inputs, `=>` and the results, every float written
with `repr` so it reads back to the same bits. A stretch is written as its name and parameters:
`linear slope intercept`, `sqrt`, `squared`, `power a`, `contrastbias contrast bias`,
`invcontrastbias contrast bias`, `powerdist a`, `invpowerdist a`, `log a`, `invlog a`,
`asinh a`, `sinh a`, `histeq m data...` and `invhisteq m data...`; `inverse` before one means
its `inverse`. An optional number is a float or `None`.

- `stretch <stretch> clip invalid n values => results`, `invalid` given only to the square
  root, power and log stretches, which take it
- `composite k <stretch>... clip n values => results`, the stretches applied in order
- `interval <interval> clip n values => vmin vmax results`, the interval one of
  `manual vmin vmax`, `minmax`, `asymmetric lower upper`, `percentile p` and
  `symmetric radius midpoint`
- `zscale n_samples contrast max_reject min_npixels krej max_iterations n values => vmin vmax`
- `norm rows columns image <interval>|none vmin vmax <stretch> clip invalid call_clip
  call_invalid m points => vmin vmax normalized inverse`: `ImageNormalize(image, ...)` called
  on the image, then `inverse(points)`; the word `error` for both when `vmin` is above `vmax`
- `simple rows columns image name power asinh_a vmin vmax min_percent max_percent percent clip
  log_a invalid sinh_a => vmin vmax normalized`: `simple_norm(image, ...)` called on the image

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings
from pathlib import Path

import numpy as np
from astropy.visualization import (AsinhStretch, AsymmetricPercentileInterval,
                                   ContrastBiasStretch, HistEqStretch, ImageNormalize,
                                   LinearStretch, LogStretch, ManualInterval, MinMaxInterval,
                                   PercentileInterval, PowerDistStretch, PowerStretch,
                                   SinhStretch, SqrtStretch, SquaredStretch, SymmetricInterval,
                                   ZScaleInterval, simple_norm)
from astropy.visualization.stretch import (InvertedContrastBiasStretch, InvertedHistEqStretch,
                                           InvertedLogStretch, InvertedPowerDistStretch)

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def optional(value):
    """A float by `repr`, or `None`."""
    return "None" if value is None else repr(float(value))


def unit_values(rng, n):
    """`n` values mostly in 0 to 1, with some outside, exact ends and non-finite ones."""
    values = rng.uniform(-0.3, 1.3, n)
    for k in range(n):
        u = rng.random()
        if u < 0.05:
            values[k] = np.nan
        elif u < 0.08:
            values[k] = rng.choice([np.inf, -np.inf])
        elif u < 0.14:
            values[k] = rng.choice([0.0, 1.0])
    return values


def stretch_spec(rng, names=None):
    """A random stretch, its words and whether it takes `invalid`."""
    name = str(rng.choice(names or [
        "linear", "sqrt", "squared", "power", "contrastbias", "invcontrastbias", "powerdist",
        "invpowerdist", "log", "invlog", "asinh", "sinh", "histeq", "invhisteq"]))
    if name == "linear":
        slope, intercept = rng.uniform(-2, 3), rng.uniform(-0.5, 0.5)
        if rng.random() < 0.3:
            slope, intercept = 1.0, 0.0
        return LinearStretch(slope, intercept), f"linear {slope!r} {intercept!r}", False
    if name == "sqrt":
        return SqrtStretch(), "sqrt", True
    if name == "squared":
        return SquaredStretch(), "squared", True
    if name == "power":
        a = float(rng.choice([2.0, 0.5, rng.uniform(0.05, 0.95), rng.uniform(1.1, 4.0)]))
        return PowerStretch(a), f"power {a!r}", True
    if name in ("contrastbias", "invcontrastbias"):
        contrast, bias = rng.uniform(0.2, 3.0), rng.uniform(0.0, 1.0)
        cls = ContrastBiasStretch if name == "contrastbias" else InvertedContrastBiasStretch
        return cls(contrast, bias), f"{name} {contrast!r} {bias!r}", False
    if name in ("powerdist", "invpowerdist"):
        a = float(rng.choice([1000.0, rng.uniform(0.01, 0.9), rng.uniform(1.5, 5000.0)]))
        cls = PowerDistStretch if name == "powerdist" else InvertedPowerDistStretch
        return cls(a), f"{name} {a!r}", False
    if name == "log":
        a = float(rng.choice([1000.0, rng.uniform(0.01, 10.0), rng.uniform(10.0, 1e5)]))
        return LogStretch(a), f"log {a!r}", True
    if name == "invlog":
        a = float(rng.choice([1000.0, rng.uniform(0.01, 10.0), rng.uniform(10.0, 1e5)]))
        return InvertedLogStretch(a), f"invlog {a!r}", False
    if name in ("asinh", "sinh"):
        a = float(rng.uniform(0.01, 1.0))
        cls = AsinhStretch if name == "asinh" else SinhStretch
        return cls(a), f"{name} {a!r}", False
    m = int(rng.integers(2, 40))
    data = rng.normal(0.0, 1.0, m) ** 2
    if m > 2 and rng.random() < 0.3:
        data[int(rng.integers(m))] = np.nan
    cls = HistEqStretch if name == "histeq" else InvertedHistEqStretch
    if name == "invhisteq":
        data = np.sort(data[np.isfinite(data)])
        data = (data - data.min()) / (data.max() - data.min())
    return cls(data), f"{name} {len(data)} {floats(data)}", False


def maybe_inverse(rng, stretch, words, invalid):
    """`stretch` or, sometimes, its inverse, with its words."""
    if rng.random() < 0.3:
        inverse = stretch.inverse
        return inverse, f"inverse {words}", inverse._supports_invalid_kw
    return stretch, words, invalid


def interval_spec(rng):
    """A random interval and its words."""
    kind = str(rng.choice(["manual", "minmax", "asymmetric", "percentile", "symmetric"]))
    if kind == "manual":
        vmin = rng.choice([None, rng.uniform(-1, 0.5)])
        vmax = rng.choice([None, rng.uniform(0.5, 2)])
        return ManualInterval(vmin, vmax), f"manual {optional(vmin)} {optional(vmax)}"
    if kind == "minmax":
        return MinMaxInterval(), "minmax"
    if kind == "asymmetric":
        lower = rng.choice([None, rng.uniform(0, 40)])
        upper = rng.choice([None, rng.uniform(60, 100)])
        return (AsymmetricPercentileInterval(lower, upper),
                f"asymmetric {optional(lower)} {optional(upper)}")
    if kind == "percentile":
        p = float(rng.choice([99.5, 90.0, 100.0, rng.uniform(1, 100)]))
        return PercentileInterval(p), f"percentile {p!r}"
    radius = rng.choice([None, rng.uniform(0.1, 2)])
    midpoint = float(rng.uniform(-0.5, 0.5))
    words = f"symmetric {optional(radius)} {midpoint!r}"
    return SymmetricInterval(radius, midpoint=midpoint), words


def sky_image(rng, n):
    """`n` values like an image's: noise on a sky level with a gradient, sources and bad
    values."""
    values = rng.normal(100.0, rng.uniform(1, 20), n) + np.linspace(0, rng.uniform(0, 30), n)
    for _ in range(int(rng.integers(0, 8))):
        start = int(rng.integers(n))
        values[start:start + int(rng.integers(1, 40))] += rng.uniform(50, 5000)
    if rng.random() < 0.3:
        values[rng.random(n) < 0.02] = np.nan
    if rng.random() < 0.2:
        values = np.round(values)
    return values


def main():
    """Writes `stretches.txt`."""
    rng = np.random.default_rng(20261219)
    lines = []
    for _ in range(300):
        stretch, words, invalid = maybe_inverse(rng, *stretch_spec(rng))
        clip = bool(rng.random() < 0.5)
        values = unit_values(rng, int(rng.integers(1, 30)))
        bad = rng.choice([None, -1.0, 0.25]) if invalid else None
        if invalid:
            got = stretch(values.copy(), clip=clip, invalid=bad)
        else:
            got = stretch(values.copy(), clip=clip)
        lines.append(f"stretch {words} {int(clip)} {optional(bad)} {len(values)} "
                     f"{floats(values)} => {floats(got)}")
    for _ in range(80):
        k = int(rng.integers(2, 4))
        specs = [maybe_inverse(rng, *stretch_spec(rng))[:2] for _ in range(k)]
        combined = specs[0][0]
        for stretch, _ in specs[1:]:
            combined = stretch + combined
        clip = bool(rng.random() < 0.5)
        values = unit_values(rng, int(rng.integers(1, 20)))
        got = combined(values.copy(), clip=clip)
        lines.append(f"composite {k} {' '.join(w for _, w in specs)} {int(clip)} {len(values)} "
                     f"{floats(values)} => {floats(got)}")
    for _ in range(120):
        interval, words = interval_spec(rng)
        clip = bool(rng.random() < 0.5)
        values = unit_values(rng, int(rng.integers(1, 30))) * rng.uniform(0.5, 100)
        if not np.isfinite(values).any():
            values[0] = 0.5
        vmin, vmax = interval.get_limits(values)
        got = interval(values.copy(), clip=clip)
        lines.append(f"interval {words} {int(clip)} {len(values)} {floats(values)} => "
                     f"{float(vmin)!r} {float(vmax)!r} {floats(got)}")
    for _ in range(120):
        n_samples = int(rng.choice([1000, 600, int(rng.integers(5, 300))]))
        contrast = float(rng.choice([0.25, 0.0, rng.uniform(0.05, 1)]))
        max_reject = float(rng.choice([0.5, rng.uniform(0.05, 0.95)]))
        min_npixels = int(rng.choice([5, int(rng.integers(1, 50))]))
        krej = float(rng.choice([2.5, rng.uniform(0.5, 4)]))
        max_iterations = int(rng.choice([5, int(rng.integers(1, 10))]))
        values = sky_image(rng, int(rng.choice([int(rng.integers(5, 200)),
                                                int(rng.integers(200, 2500))])))
        if not np.isfinite(values).any():
            values[0] = 1.0
        vmin, vmax = ZScaleInterval(n_samples, contrast, max_reject, min_npixels, krej,
                                    max_iterations).get_limits(values)
        lines.append(f"zscale {n_samples} {contrast!r} {max_reject!r} {min_npixels} {krej!r} "
                     f"{max_iterations} {len(values)} {floats(values)} => "
                     f"{float(vmin)!r} {float(vmax)!r}")
    for _ in range(80):
        rows, columns = int(rng.integers(1, 9)), int(rng.integers(1, 9))
        image = sky_image(rng, rows * columns).reshape(rows, columns)
        if not np.isfinite(image).any():
            image[0, 0] = 1.0
        if rng.random() < 0.5:
            interval, interval_words = interval_spec(rng)
        else:
            interval, interval_words = None, "none"
        vmin = rng.choice([None, float(np.nanmin(image)) + rng.uniform(-10, 10)])
        vmax = rng.choice([None, float(np.nanmax(image)) + rng.uniform(-10, 10)])
        if vmin is not None and vmax is not None and vmin > vmax:
            vmin, vmax = vmax, vmin
        stretch, stretch_words, _ = stretch_spec(rng, [
            "linear", "sqrt", "power", "log", "asinh", "sinh", "powerdist", "contrastbias"])
        clip = bool(rng.random() < 0.5)
        bad = rng.choice([None, -1.0, 0.5])
        call_clip = rng.choice([None, False, True])
        call_bad = rng.choice([None, 0.75])
        norm = ImageNormalize(image, interval=interval, vmin=vmin, vmax=vmax, stretch=stretch,
                              clip=clip, invalid=bad)
        points = np.linspace(0.0, 1.0, int(rng.integers(1, 6)))
        if norm.vmin <= norm.vmax:
            normalized = floats(np.ma.getdata(norm(image, clip=call_clip, invalid=call_bad)))
            inverse = floats(norm.inverse(points))
        else:
            normalized, inverse = "error", ""
        call_clip_word = "None" if call_clip is None else str(int(call_clip))
        lines.append(f"norm {rows} {columns} {floats(image)} {interval_words} {optional(vmin)} "
                     f"{optional(vmax)} {stretch_words} {int(clip)} {optional(bad)} "
                     f"{call_clip_word} {optional(call_bad)} {len(points)} {floats(points)} => "
                     f"{float(norm.vmin)!r} {float(norm.vmax)!r} {normalized} {inverse}")
    for _ in range(60):
        rows, columns = int(rng.integers(1, 9)), int(rng.integers(1, 9))
        image = sky_image(rng, rows * columns).reshape(rows, columns)
        if not np.isfinite(image).any():
            image[0, 0] = 1.0
        name = str(rng.choice(["linear", "sqrt", "power", "log", "asinh", "sinh"]))
        power = float(rng.choice([1.0, rng.uniform(0.2, 3)]))
        asinh_a = float(rng.choice([0.1, rng.uniform(0.01, 1)]))
        sinh_a = float(rng.choice([0.3, rng.uniform(0.01, 1)]))
        log_a = float(rng.choice([1000.0, rng.uniform(1, 1e4)]))
        choice = int(rng.integers(4))
        vmin = vmax = min_percent = max_percent = percent = None
        if choice == 0:
            percent = float(rng.uniform(50, 100))
        elif choice == 1:
            min_percent = rng.choice([None, rng.uniform(0, 30)])
            max_percent = rng.choice([None, rng.uniform(70, 100)])
            if min_percent is None and max_percent is None:
                min_percent = 5.0
        elif choice == 2:
            vmin = rng.choice([None, float(np.nanmin(image))])
            vmax = rng.choice([None, float(np.nanmax(image)) + 1.0])
            if vmin is None and vmax is None:
                vmax = float(np.nanmax(image)) + 2.0
        clip = bool(rng.random() < 0.5)
        bad = rng.choice([None, -1.0])
        norm = simple_norm(image, name, power=power, asinh_a=asinh_a, vmin=vmin, vmax=vmax,
                           min_percent=min_percent, max_percent=max_percent, percent=percent,
                           clip=clip, log_a=log_a, invalid=bad, sinh_a=sinh_a)
        normalized = np.ma.getdata(norm(image))
        lines.append(f"simple {rows} {columns} {floats(image)} {name} {power!r} {asinh_a!r} "
                     f"{optional(vmin)} {optional(vmax)} {optional(min_percent)} "
                     f"{optional(max_percent)} {optional(percent)} {int(clip)} {log_a!r} "
                     f"{optional(bad)} {sinh_a!r} => {float(norm.vmin)!r} {float(norm.vmax)!r} "
                     f"{floats(normalized)}")
    (HERE / "stretches.txt").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    with warnings.catch_warnings():
        warnings.simplefilter("ignore")
        with np.errstate(all="ignore"):
            main()
