"""Records Photutils 3.1.1's `DAOStarFinder` and `IRAFStarFinder` for `finders.byn`.

Run it with Photutils 3.1.1 and NumPy 2.5.5 installed and NumPy's AVX-512 code turned off, as
for the other recorders, so that NumPy's `exp`, `log10`, `sin` and `cos` are glibc's:

    NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python record_finders.py

It writes `finders.txt`, six lines a case:

1. `case k finder=dao|iraf shape=RxC threshold=VALUE|image fwhm=F ratio=R theta=T
   sigma_radius=S exclude_border=0|1 n_brightest=none|N peak_max=none|P separation=none|D
   scale=0|1 sharpness=none|LO,HI roundness=none|LO,HI min_n_pixels=N`;
2. the image, row by row;
3. the threshold image, or `-`;
4. the given positions, `x,y` pairs, or `-`;
5. the mask's 0s and 1s, or `-`;
6. `none`, `error: message`, or one row a star, `;`-separated, each the table's columns
   joined by commas.

The images are stars of random widths and shapes on a noisy sky. Every float is written with
`repr`, so it reads back to the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import pathlib
import warnings

import numpy as np
import photutils
from photutils.detection import DAOStarFinder, IRAFStarFinder

HERE = pathlib.Path(__file__).resolve().parent
CASES = 200


def image(rng, rows, columns):
    """Stars of random widths, shapes and angles on a noisy sky."""
    yy, xx = np.mgrid[0:rows, 0:columns]
    data = rng.normal(0.0, 1.0, (rows, columns))
    for _ in range(rng.integers(0, 10)):
        y, x = rng.uniform(-3, rows + 3), rng.uniform(-3, columns + 3)
        sy, sx = rng.uniform(0.7, 3.5), rng.uniform(0.7, 3.5)
        data += rng.uniform(10, 150) * np.exp(-(yy - y) ** 2 / (2 * sy**2)
                                             - (xx - x) ** 2 / (2 * sx**2))
    if rng.random() < 0.2:
        data = np.round(data, 1)
    return data


def pick(rng, choices):
    """One of `choices`."""
    return choices[int(rng.integers(0, len(choices)))]


def arguments(rng, kind):
    """Random finder keywords, and the header fields that name them."""
    kwargs = {"fwhm": float(np.round(rng.uniform(1.0, 5.0), 2))}
    if rng.random() < 0.4:
        kwargs["sigma_radius"] = float(np.round(rng.uniform(0.8, 2.5), 2))
    if kind == "dao" and rng.random() < 0.4:
        kwargs["ratio"] = float(np.round(rng.uniform(0.3, 1.0), 2))
        kwargs["theta"] = float(np.round(rng.uniform(-90, 400), 1))
    if kind == "iraf" and rng.random() < 0.3:
        kwargs["min_n_pixels"] = int(rng.integers(1, 12))
    if rng.random() < 0.3:
        kwargs["exclude_border"] = True
    if rng.random() < 0.25:
        kwargs["n_brightest"] = int(rng.integers(1, 8))
    if rng.random() < 0.2:
        kwargs["peak_max"] = float(np.round(rng.uniform(10, 120), 1))
    if rng.random() < 0.4:
        kwargs["min_separation"] = float(pick(rng, [0.0, 1.5, 3.0, 5.0, 7.5]))
    if kind == "dao" and rng.random() < 0.2:
        kwargs["scale_threshold"] = False
    if rng.random() < 0.3:
        lo = float(np.round(rng.uniform(-0.5, 0.6), 2))
        kwargs["sharpness_range"] = None if rng.random() < 0.3 else (lo, lo + 1.5)
    if rng.random() < 0.3:
        lo = float(np.round(rng.uniform(-1.0, 0.1), 2))
        kwargs["roundness_range"] = None if rng.random() < 0.3 else (lo, lo + 0.8)
    return kwargs


def header(case, kind, shape, threshold_text, kwargs, defaults):
    """The case's header line."""
    merged = dict(defaults)
    merged.update(kwargs)
    def text(value):
        if value is None:
            return "none"
        if isinstance(value, bool):
            return str(int(value))
        if isinstance(value, tuple):
            return f"{float(value[0])!r},{float(value[1])!r}"
        if isinstance(value, (int, np.integer)):
            return str(int(value))
        return repr(float(value))
    fields = [f"case {case}", f"finder={kind}", f"shape={shape[0]}x{shape[1]}",
              f"threshold={threshold_text}"]
    for key, name in (("fwhm", "fwhm"), ("ratio", "ratio"), ("theta", "theta"),
                      ("sigma_radius", "sigma_radius"), ("exclude_border", "exclude_border"),
                      ("n_brightest", "n_brightest"), ("peak_max", "peak_max"),
                      ("min_separation", "separation"), ("scale_threshold", "scale"),
                      ("sharpness_range", "sharpness"), ("roundness_range", "roundness"),
                      ("min_n_pixels", "min_n_pixels")):
        fields.append(f"{name}={text(merged.get(key))}")
    return " ".join(fields)


DEFAULTS = {
    "dao": {"ratio": 1.0, "theta": 0.0, "sigma_radius": 1.5, "exclude_border": False,
            "n_brightest": None, "peak_max": None, "min_separation": None,
            "scale_threshold": True, "sharpness_range": (0.2, 1.0),
            "roundness_range": (-1.0, 1.0), "min_n_pixels": 0},
    "iraf": {"ratio": 1.0, "theta": 0.0, "sigma_radius": 1.5, "exclude_border": False,
             "n_brightest": None, "peak_max": None, "min_separation": None,
             "scale_threshold": False, "sharpness_range": (0.5, 2.0),
             "roundness_range": (0.0, 0.2), "min_n_pixels": 5},
}
COLUMNS = {
    "dao": ("id", "x_centroid", "y_centroid", "sharpness", "roundness1", "roundness2",
            "n_pixels", "peak", "flux", "mag", "daofind_mag"),
    "iraf": ("id", "x_centroid", "y_centroid", "fwhm", "sharpness", "roundness",
             "orientation", "n_pixels", "peak", "flux", "mag"),
}


def bad_case(case, kwargs):
    """Every so often, an argument Photutils refuses."""
    kind = case % 20
    if kind == 7:
        kwargs["fwhm"] = -1.0
    elif kind == 11:
        kwargs["n_brightest"] = 0
    elif kind == 13:
        kwargs["min_separation"] = -2.0
    elif kind == 17:
        kwargs["sigma_radius"] = 0.0


def main():
    assert photutils.__version__ == "3.1.1", photutils.__version__
    rng = np.random.default_rng(4782)
    lines = []
    for case in range(CASES):
        kind = "dao" if case % 2 == 0 else "iraf"
        rows, columns = int(rng.integers(8, 34)), int(rng.integers(8, 34))
        data = image(rng, rows, columns)
        kwargs = arguments(rng, kind)
        bad_case(case, kwargs)
        threshold = float(np.round(rng.uniform(1.0, 8.0), 2))
        threshold_text = repr(threshold)
        if rng.random() < 0.15:
            threshold = np.round(rng.uniform(1.0, 15.0, (rows, columns)), 2)
            threshold_text = "image"
        xycoords = None
        if rng.random() < 0.1:
            xycoords = np.round(rng.uniform(-0.45, 1.0, (int(rng.integers(1, 6)), 2))
                                * [columns - 0.5, rows - 0.5], 2)
            if case % 3:
                xycoords = np.abs(xycoords)
            kwargs["xycoords"] = xycoords
        mask = None
        if rng.random() < 0.15:
            mask = rng.random((rows, columns)) < 0.05
        finder_class = DAOStarFinder if kind == "dao" else IRAFStarFinder
        try:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                finder = finder_class(threshold, **kwargs)
                table = finder.find_stars(data, mask=mask)
            if table is None:
                result = "none"
            else:
                result = ";".join(",".join(repr(float(np.asarray(row[c]))) if c not in
                                           ("id", "n_pixels") else str(int(row[c]))
                                           for c in COLUMNS[kind]) for row in table)
        except (ValueError, TypeError) as error:
            result = f"error: {error}"
        kwargs.pop("xycoords", None)
        lines += [
            header(case, kind, (rows, columns), threshold_text, kwargs, DEFAULTS[kind]),
            " ".join(repr(float(v)) for v in data.reshape(-1)),
            " ".join(repr(float(v)) for v in threshold.reshape(-1))
            if threshold_text == "image" else "-",
            (" ".join(f"{float(x)!r},{float(y)!r}" for x, y in xycoords)
             if xycoords is not None else "-"),
            " ".join(str(int(v)) for v in mask.reshape(-1)) if mask is not None else "-",
            result,
        ]
    (HERE / "finders.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()
