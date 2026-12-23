"""Records Photutils 3.1.1's `find_peaks` for `peaks.byn`.

Run it with Photutils 3.1.1 and NumPy 2.5.5 installed and NumPy's AVX-512 code turned off, as
for the other recorders:

    NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python record_peaks.py

It writes `peaks.txt`, six lines a case:

1. `case k shape=RxC threshold=VALUE|image box=R,C|R footprint=yes|no mask=yes|no
   border=none|N n_peaks=none|N separation=none|VALUE`;
2. the image, row by row, `nan` included;
3. the threshold image, or `-`;
4. the footprint, `RxC` then its 0s and 1s row by row, or `-`;
5. the mask's 0s and 1s, or `-`;
6. `none`, `error: message`, or the rows `id,x_peak,y_peak,peak_value` joined by spaces.

The images are stars on a noisy sky, some rounded to whole numbers or cut at a saturation level
so that equal pixels and plateaus occur. Every float is written with `repr`, so it reads back to
the same bits.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import pathlib
import warnings

import numpy as np
import photutils
from photutils.detection import find_peaks

HERE = pathlib.Path(__file__).resolve().parent
CASES = 200


def image(rng, rows, columns):
    """Stars on a noisy sky, sometimes rounded or saturated."""
    yy, xx = np.mgrid[0:rows, 0:columns]
    data = rng.normal(10.0, 2.0, (rows, columns))
    for _ in range(rng.integers(0, 12)):
        y, x = rng.uniform(-2, rows + 2), rng.uniform(-2, columns + 2)
        sigma = rng.uniform(0.6, 3.0)
        data += rng.uniform(5, 200) * np.exp(-((yy - y) ** 2 + (xx - x) ** 2) / (2 * sigma**2))
    choice = rng.random()
    if choice < 0.3:
        data = np.round(data)
    elif choice < 0.5:
        data = np.minimum(np.round(data, 1), rng.uniform(30, 80))
    elif choice < 0.55:
        data = data - 40.0
    return data


def arguments(rng, rows, columns):
    """Random `find_peaks` keywords, and the header fields that name them."""
    kwargs, fields = {}, []
    if rng.random() < 0.15:
        box = (int(rng.integers(1, 8)), int(rng.integers(1, 8)))
        kwargs["box_size"] = box
        fields.append(f"box={box[0]},{box[1]}")
    else:
        box = int(rng.integers(1, 12))
        kwargs["box_size"] = box
        fields.append(f"box={box}")
    footprint = None
    if rng.random() < 0.15:
        footprint = rng.random((int(rng.integers(1, 7)), int(rng.integers(1, 7)))) < 0.6
        footprint[footprint.shape[0] // 2, footprint.shape[1] // 2] = True
        kwargs["footprint"] = footprint
    fields.append(f"footprint={'yes' if footprint is not None else 'no'}")
    mask = None
    if rng.random() < 0.25:
        mask = rng.random((rows, columns)) < 0.05
        kwargs["mask"] = mask
    fields.append(f"mask={'yes' if mask is not None else 'no'}")
    border = None
    if rng.random() < 0.25:
        border = int(rng.integers(0, 8))
        kwargs["border_width"] = border
    fields.append(f"border={'none' if border is None else border}")
    n_peaks = None
    if rng.random() < 0.25:
        n_peaks = int(rng.integers(1, 10))
        kwargs["n_peaks"] = n_peaks
    fields.append(f"n_peaks={'none' if n_peaks is None else n_peaks}")
    separation = None
    if rng.random() < 0.4:
        separation = float(rng.choice([0.0, 0.5, 1.0, 1.2, 1.5, 2.0, 2.5, 3.7, 4.0, 5.5, 8.0]))
        kwargs["min_separation"] = separation
    fields.append(f"separation={'none' if separation is None else repr(separation)}")
    return kwargs, fields, footprint, mask


def bad_case(case, rng, data, kwargs):
    """Every so often, an argument Photutils refuses or an image with no peaks."""
    kind = case % 25
    if kind == 5:
        kwargs["n_peaks"] = 0
    elif kind == 10:
        kwargs["min_separation"] = -1.0
    elif kind == 15:
        kwargs["border_width"] = -2
    elif kind == 20:
        data[:] = 7.0
    elif kind == 24:
        kwargs["mask"] = np.zeros((data.shape[0] + 1, data.shape[1]), dtype=bool)


def main():
    assert photutils.__version__ == "3.1.1", photutils.__version__
    rng = np.random.default_rng(4781)
    lines = []
    for case in range(CASES):
        rows, columns = int(rng.integers(1, 40)), int(rng.integers(1, 40))
        data = image(rng, rows, columns)
        if rng.random() < 0.15:
            data[rng.random((rows, columns)) < 0.03] = np.nan
        kwargs, fields, footprint, mask = arguments(rng, rows, columns)
        if rng.random() < 0.2:
            threshold = np.round(rng.uniform(5, 30, (rows, columns)), 2)
            threshold_text = "image"
        else:
            threshold = float(np.round(rng.uniform(0, 40), 2))
            threshold_text = repr(threshold)
        bad_case(case, rng, data, kwargs)
        if "mask" in kwargs:
            mask = kwargs["mask"]
            fields = [f if not f.startswith("mask=") else "mask=yes" for f in fields]
        for key, name, empty in (("n_peaks", "n_peaks", "none"),
                                 ("min_separation", "separation", "none"),
                                 ("border_width", "border", "none")):
            value = kwargs.get(key)
            text = empty if value is None else repr(value)
            fields = [f if not f.startswith(name + "=") else f"{name}={text}" for f in fields]
        try:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                table = find_peaks(data, threshold, **kwargs)
            if table is None:
                result = "none"
            else:
                result = " ".join(
                    f"{row['id']},{row['x_peak']},{row['y_peak']},{float(row['peak_value'])!r}"
                    for row in table)
        except (ValueError, TypeError) as error:
            result = f"error: {error}"
        header = (f"case {case} shape={rows}x{columns} threshold={threshold_text} "
                  + " ".join(fields))
        lines += [
            header,
            " ".join(repr(float(v)) for v in data.reshape(-1)),
            " ".join(repr(float(v)) for v in threshold.reshape(-1))
            if threshold_text == "image" else "-",
            (f"{footprint.shape[0]}x{footprint.shape[1]} "
             + " ".join(str(int(v)) for v in footprint.reshape(-1)))
            if footprint is not None else "-",
            " ".join(str(int(v)) for v in mask.reshape(-1)) if mask is not None else "-",
            result,
        ]
    (HERE / "peaks.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()
