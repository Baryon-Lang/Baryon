"""Records Photutils 3.1.1's background estimators called on their own for `calc.byn`.

Run it with Photutils 3.1.1, AstroPy 8.0.2 and NumPy 2.5.5 installed and NumPy's AVX-512 code
turned off, as for `record.py`:

    NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python record_calc.py

It writes `calc.txt`, three lines a case:

1. `case k shape=N|RxC estimator=name[,a,b] clip=CLIP`, the estimator and clipper written as
   in `record_local.py`;
2. the data, row by row, `nan` and `inf` included;
3. the estimate with no axis.

Every float is written with `repr`, so it reads back to the same bits.
"""

import pathlib
import warnings

import numpy as np
import photutils
from record_local import estimator

HERE = pathlib.Path(__file__).resolve().parent
CASES = 200


def main():
    assert photutils.__version__ == "3.1.1", photutils.__version__
    rng = np.random.default_rng(4734)
    lines = []
    for case in range(CASES):
        if rng.random() < 0.5:
            shape = (int(rng.integers(1, 700)),)
        else:
            shape = (int(rng.integers(1, 30)), int(rng.integers(1, 30)))
        data = np.round(rng.normal(10.0, 2.0, shape) + rng.exponential(1.0, shape)
                        * (rng.random(shape) < 0.1) * 30.0, 3)
        if rng.random() < 0.2:
            data = np.round(data)
        flat = data.reshape(-1)
        for _ in range(rng.integers(0, 6) if rng.random() < 0.5 else 0):
            flat[rng.integers(0, flat.size)] = rng.choice([np.nan, np.inf, -np.inf])
        if case % 29 == 3:
            flat[:] = np.nan
        est, etext, ctext = estimator(rng)
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            if hasattr(est, "calc_background"):
                value = est.calc_background(data)
            else:
                value = est.calc_background_rms(data)
        size = f"{shape[0]}" if len(shape) == 1 else f"{shape[0]}x{shape[1]}"
        lines += [f"case {case} shape={size} estimator={etext} clip={ctext}",
                  " ".join(repr(float(v)) for v in flat), repr(float(value))]
    (HERE / "calc.txt").write_text("\n".join(lines) + "\n")
    print(f"{CASES} cases")


if __name__ == "__main__":
    main()
