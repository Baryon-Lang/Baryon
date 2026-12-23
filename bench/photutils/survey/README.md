# A survey field in Photutils-Baryon and Photutils

The end-to-end check of Photutils-Baryon (roadmap 4.7.37): one realistic image measured from its
raw counts to its fitted stars, each program feeding every step with what its own last step
found. It is written once in Baryon and once in Photutils 3.1.1, step for step, and it answers two
questions: does Baryon measure the same thing, and how long does each take?

[The case-by-case benchmark](../README.md) times single steps on a plain field of stars. Here a
difference in an early step, such as one pixel more in one source, would reach every later one.

## Run it

You need Linux, a built `baryon` and Python 3 with Photutils 3.1.1.

```sh
cargo build --release --package driver --package runtime
python3 bench/photutils/survey/run.py --baryon target/release/baryon
```

| Option | Effect | Default |
| --- | --- | --- |
| `--runs <n>` | Runs of each side; each step's fastest counts | 3 |
| `--side <n>` | The field's rows and columns | 2048 |
| `--baryon <path>` | The compiler to build `main.byn` with | `baryon` on the `PATH` |

The run takes about a minute. The field needs 38 MB in a temporary directory.

## The field

[`field.py`](field.py) draws it with Photutils and NumPy from a fixed seed: 2,796 stars with a
power law of fluxes, 1,048 exponential galaxies of any shape and angle, a sky of 200 to 265 counts
that slopes and waves, photon noise and a read noise of 5 counts. One pixel in 5,000 and one whole
column are bad, read 0 or 65,535, and are masked.

## The steps

| Step | What it does |
| --- | --- |
| `background` | `Background2D` in boxes of 64 pixels with the median, then the level and noise at every pixel and `calc_total_error` |
| `smooth` | `convolve` with a Gaussian 3 pixels wide in 5 by 5 pixels |
| `detect` | `detect_sources` at 1.5 times the noise, at least 10 pixels |
| `deblend` | `deblend_sources` with 32 levels and a contrast of 0.001 |
| `catalog` | `SourceCatalog` with errors, the mask and a local background, and fourteen measurements: centroids, Kron and segment fluxes with errors, axes, orientations, eccentricities, half-light radii, local backgrounds, maxima and areas |
| `apertures` | At the 2,000 sources: the sigma-clipped median of a ring with `ApertureStats`, and three circles with errors |
| `star_finder` | `DAOStarFinder` over the whole image |
| `psf` | `PSFPhotometry` of the 932 stars found, those within 8 pixels of each other fitted together |

Each program runs in one process and times its steps with `time.perf_counter`, after the image is
read. Python's imports are not counted.

## Results

Linux x86-64, a shared cloud machine with 4 cores (Intel Xeon, 2.1 GHz), 2026-12-23: Photutils
3.1.1, AstroPy 8.0.3, NumPy 2.5.5. Seconds, fastest of 7; `faster` is Photutils' time over Baryon's, on 4 cores
and then on one.

```text
background       0.665    0.315    0.603      2.1      1.1
smooth           0.120    0.087    0.190      1.4      0.6
detect           0.066    0.055    0.064      1.2      1.0
deblend          0.034    0.027    0.050      1.3      0.7
catalog          0.308    0.185    0.504      1.7      0.6
apertures        0.132    0.071    0.229      1.9      0.6
star_finder      0.501    0.187    0.310      2.7      1.6
psf              2.367    0.058    0.094     40.5     25.2
total            4.192    0.986    2.043      4.3      2.1
```

**The results are the same.** At 2048 pixels a side every pixel sum, centroid, flux, error and fit
agrees to 7.8 × 10⁻¹⁶ of its value, and every area and flag is equal. At 4096 pixels a side, four of
the grouped PSF fits stop up to 5 × 10⁻⁷ of a value apart, because Photutils estimates the
derivatives that Baryon works out; the rest agree as before.

**Baryon is faster at every step on four cores, and slower at four steps on one.** Smoothing,
deblending, the catalog and the apertures are compiled code in Photutils too, and take it about
0.6 of Baryon's time on one core. The whole field is twice as fast on one core and four times on four, mostly
through the PSF fits, which Photutils runs in Python.
