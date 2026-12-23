# AstroPy's fits with tied parameters

The fixtures of `crates/driver/tests/build/astrobaryon_tied.rs` (roadmap 4.2.7.2).

| File | What it is |
| --- | --- |
| `ties.txt` | 48 fits AstroPy 8.0.3 made with SciPy 1.18, half by `LevMarLSQFitter` and half by `TRFLSQFitter`, each with one of four ties: two `Gaussian1D` added with a shared width, a fixed ratio of amplitudes, or a fixed separation and a shared width, and a `Gaussian2D` whose `y_stddev` is twice its `x_stddev`; with weights, a fixed parameter, a bound and `estimate_jacobian`. Each holds the start, the constraints, the data and options, and AstroPy's fitted parameters, counts, status and `param_cov` |
| `record.py` | The script that writes `ties.txt` |
| `ties.byn` | The program that runs each fit with the matching tie function and compares it with AstroPy's |

`ties.txt` was written with AstroPy 8.0.3, NumPy 2.5.5 and SciPy 1.18.1:

```sh
NPY_DISABLE_CPU_FEATURES="X86_V4 AVX512_ICL AVX512_SPR" python3 -I record.py
```

The variable turns off NumPy's AVX-512 `exp` and `power`, whose last bits can differ from the C
library's, so the fits are what AstroPy gives on any other processor. The data come from a fixed
seed, so the file comes out the same each time.
