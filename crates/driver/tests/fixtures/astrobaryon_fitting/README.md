# AstroPy's fits

The fixtures of `crates/driver/tests/build/astrobaryon_fitting.rs` (roadmap 4.2.7.1).

| File | What it is |
| --- | --- |
| `fits.txt` | 120 fits AstroPy 8.0.3 made with SciPy 1.18, half by `LevMarLSQFitter` and half by `TRFLSQFitter`, of `Gaussian1D`, `Gaussian2D`, `Moffat2D` and `Const2D` to noisy data: on lines and grids, with weights, fixed parameters, bounds that bind, five calls allowed, `estimate_jacobian`, `filter_non_finite`, and data that are not finite. Each holds the start, the constraints, the data and options, and AstroPy's fitted parameters, counts, status and `param_cov`, or its error |
| `least_squares.txt` | As many fits by `LMLSQFitter` and `DogBoxLSQFitter` (roadmap 4.2.19.14), none that ran out of 100 calls, since such a fit ends wherever its last bits led it, by up to 1% in AstroPy too |
| `record.py` | The script that writes both |
| `fits.byn` | The program that runs each fit and compares it with AstroPy's; the test puts the other two fitters' names in it for `least_squares.txt` |
| `edges.byn`, `edges.txt` | A fit of `Gaussian1D` with odd settings by those two fitters, and what it prints, checked by hand against AstroPy 8.0.3 on 2026-12-24 |

`fits.txt` was written with AstroPy 8.0.3, NumPy 2.5.5 and SciPy 1.18.1:

```sh
NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py
```

The variable turns off NumPy's AVX-512 `exp` and `power`, whose last bits can differ from the C
library's, so the fits are what AstroPy gives on any other processor. The data come from a fixed
seed, so the file comes out the same each time.

`LevMarLSQFitter`'s fits match to the last bit, counts and `param_cov` included: the covariance
takes LAPACK's `dtrti2` and NumPy's `invR @ invR.T` with fused multiply-adds in the order OpenBLAS
uses for so few parameters. `TRFLSQFitter`'s match to 1e-12 with a model's derivatives; with
derivatives by differences, parameters match to 1.1e-7 and `param_cov` to 4.4e-7, since
`least_squares`'s singular value decompositions are not LAPACK's and differences magnify that; the
test's bounds and why are in `tolerances()` of the test.
