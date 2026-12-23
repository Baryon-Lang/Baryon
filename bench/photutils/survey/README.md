# A survey field in Photutils-Baryon and Photutils

The end-to-end check of Photutils-Baryon (roadmap 4.7.37): one realistic image measured from its
raw counts to its fitted stars, each program feeding every step with what its own last step
found. It is written once in Baryon and once in Photutils 3.1.1, step for step, and it answers two
questions: does Baryon measure the same thing, and how long does each take?

[The case-by-case benchmark](../README.md) times single steps on a plain field of stars. Here a
difference in an early step, such as one pixel more in one source, would reach every later one.

## Run it

You need Linux, a built `baryon`, a C compiler and Python 3 with Photutils 3.1.1.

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
read. Python's imports are not counted. Photutils runs on one core with NumPy's libraries held to
one thread, so the one-core columns compare like with like. Left free it is no faster, 4.20 s against
4.15: neither it nor NumPy uses a second core for these steps.

## Results

Linux x86-64, a shared cloud machine with 4 cores (Intel Xeon, 2.1 GHz), 2026-12-23: Photutils
3.1.1, AstroPy 8.0.3, NumPy 2.5.5. Seconds, fastest of 7; `faster` is Photutils' time over Baryon's, on 4 cores
and then on one.

```text
background       0.655    0.322    0.628      2.0      1.0
smooth           0.118    0.072    0.117      1.6      1.0
detect           0.065    0.054    0.067      1.2      1.0
deblend          0.032    0.020    0.042      1.6      0.8
catalog          0.308    0.170    0.445      1.8      0.7
apertures        0.132    0.068    0.218      1.9      0.6
star_finder      0.487    0.189    0.308      2.6      1.6
psf              2.324    0.059    0.095     39.5     24.5
total            4.121    0.954    1.921      4.3      2.1
```

**The results are the same.** At 2048 pixels a side every pixel sum, centroid, flux, error, area and
flag has Photutils' bits, and the PSF fits agree to 7.8 × 10⁻¹⁶ of a value. For this comparison
Python runs on Baryon's correctly rounded `sin`, `exp` and `**`
([how](../../../crates/driver/tests/fixtures/rounded/README.md)); on the C library's, a last bit
differs here and there. At 4096 pixels a side, four of
the grouped PSF fits, two pairs of blended stars, stop up to 5 × 10⁻⁷ of a value apart. Baryon's
are the better fits: their sums of squared residuals are lower, by 4 × 10⁻⁹ of 78 and 1.1 × 10⁻⁷ of
401. Photutils estimates the derivatives that Baryon works out, and stops a little early. The rest
has Photutils' bits there too.

**Baryon is faster at every step on four cores.** The whole field is four times as fast on four
cores and twice on one, mostly through the PSF fits, which Photutils runs in Python.

**On one core three steps are slower than Photutils**, whose loops for them are compiled too:

- **The apertures and the catalog** take about 1.6 and 1.4 times as long. Photutils works a
  property out when it is first read and keeps it, and Baryon has no property that can keep its
  value, so `ApertureStats` and `SourceCatalog` measure everything when they are made. This field
  reads one property of `ApertureStats`, the median; with only that measured the step takes 0.11 s,
  less than Photutils' 0.13. In the catalog the measurements not read cost about 0.05 s, and copying
  the images, where Photutils refers to them, about as much again. Its local backgrounds are level.
- **Deblending** takes 1.25 times as long, 8 ms on this field. Baryon's labels are 64-bit numbers
  and Photutils' 32-bit, so copying the image of labels, the largest part, moves twice the memory.
