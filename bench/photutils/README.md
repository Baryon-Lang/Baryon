# Photutils-Baryon against Photutils

The Photutils-Baryon benchmark (roadmap 4.7.15): the steps of measuring a crowded field, timed
in Baryon and in Photutils on the same image, with both answers checked against each other.
Performance work on Photutils-Baryon starts from these numbers and is measured against them.
[The survey field](survey/README.md) measures one realistic image end to end instead, and compares
every result; [the galaxy field](galaxies/README.md) does the same for isophotes, profiles and model
fits.

## Run it

You need Linux, a built `baryon`, Python 3 with Photutils 3.1.1, and a second Python with Photutils
3.2.0 for the grouped fits.

```sh
cargo build --release --package driver --package runtime
python3 -m venv target/newer && target/newer/bin/pip install photutils==3.2.0
python3 bench/photutils/run.py --baryon target/release/baryon \
    --newer target/newer/bin/python
```

| Option | Effect | Default |
| --- | --- | --- |
| `--runs <n>` | Runs of each case on each side; the fastest counts | 3 |
| `--only <a,b,...>` | Run only the named cases | every case |
| `--newer <path>` | The Python with Photutils 3.2.0; only `psf_groups` needs it | none |
| `--side <n>` | The field's rows and columns | 4096 |
| `--stars <n>` | How many stars the fits measure; the field holds 20 times as many | 1000 |
| `--baryon <path>` | The compiler to build `main.byn` with | `baryon` on the `PATH` |

The run takes about two minutes. It writes a 130 MB image in a temporary directory.

## How it is timed

- **The field** is drawn once, by Photutils and NumPy: round Gaussian stars 2.7 pixels wide on a
  sky of 10 counts with a noise of 2. Both sides read the same file.
- **Baryon**: `main.byn`, built with `baryon build --release`, runs one case in one process and
  times the work alone with `time.perf_counter`, after the image is read. It runs once on every
  core and once on one, held there by `taskset`.
- **Photutils**: `photutils_cases.py` runs the same case the same way, in a fresh Python process
  for each run, as Photutils comes. The grouped fits are compared with 3.2.0, since Baryon counts
  a pixel that two stars share once, as
  [3.2.0 does](../../docs/reference/photutils-coverage.md#faults-fixed-in-photutils-320). The rest
  are compared with 3.1.1.
- **The answers** must agree to one part in 10⁹, with two exceptions. The grouped fits agree to
  one part in 10⁶, since Photutils estimates the derivatives that Baryon works out. The
  background agrees to one part in 10⁴: a rejected box is filled from the ten nearest, and boxes
  at equal distances tie for the last place, where each side takes its own
  ([Backgrounds](../../docs/reference/photutils-background.md)).

| Case | What is timed |
| --- | --- |
| `background` | `Background2D` in boxes of 64 pixels, then the background and its noise at every pixel |
| `star_finder` | `DAOStarFinder` over the whole image |
| `detect` | `detect_sources`, 5 times the noise, at least 10 pixels |
| `deblend` | `deblend_sources` of what `detect` found |
| `catalog` | `SourceCatalog` of the deblended sources: Kron fluxes, centroids and widths |
| `catalog_all` | The same with thirteen measurements read: those three, orientations, eccentricities, perimeters, Gini coefficients, extremes, sums, half-light radii, and quadratic and windowed centroids |
| `apertures` | 100,000 circles of 4 pixels, exact overlap |
| `rectangles` | 100,000 rectangles 9 by 5 pixels turned half a radian, exact overlap |
| `polygons` | 100,000 regular polygons of 16 corners, 4 pixels from the centre, exact overlap |
| `psf_alone` | `PSFPhotometry` of 1,000 stars, each fitted by itself |
| `psf_groups` | The same, with stars within 10 pixels of each other fitted together |

## Results

Linux x86-64, a shared cloud machine with 4 cores (Intel Xeon, 2.3 GHz) and 15 GB of memory,
2026-12-22, every case with Photutils 3.1.1, AstroPy 8.0.3, NumPy 2.5.5, SciPy 1.18.1 and Python
3.13.18. Seconds, fastest of 3; `faster` is Photutils' time over Baryon's on 4 cores.

```text
case          Photutils    Baryon    1 core   faster  checksum
background        2.163     0.909     1.798      2.4  agree
star_finder       2.328     0.627     1.101      3.7  agree
detect            0.199     0.174     0.197      1.1  agree
deblend           0.154     0.061     0.167      2.5  agree
catalog           0.404     0.286     0.675      1.4  agree
catalog_all       0.770     0.317     0.868      2.4  agree
apertures         0.336     0.064     0.222      5.3  agree
rectangles        0.360     0.096     0.345      3.7  agree
polygons          0.621     0.132     0.455      4.7  agree
psf_alone         1.963     0.149     0.185     13.1  agree
psf_groups        1.954     0.160     0.188     12.2  agree
```

The machine is shared, so a case can move by 20% from run to run, and Photutils' fits by half.
`catalog`, `catalog_all` and `apertures` were timed on 2026-12-24 with the arcs of roadmap 4.7.48,
in the same minutes as without them: 0.71, 0.94 and 0.30 s on one core. `rectangles` and `polygons`
were timed on 2026-12-25 with roadmap 4.7.84, beside Photutils 3.2.0. Baryon 1.0.0 took 0.583 and
0.690 s on one core in the same minutes, 0.160 and 0.190 s on four. On 2 and
3 cores Baryon takes 0.523 and 0.356 s for `catalog`, 0.564 and 0.454 s for `catalog_all`;
Photutils runs on one core.
`deblend` was timed on 2026-12-25 with roadmap 4.7.85, beside Photutils 3.2.0; Baryon 1.0.0 took 0.204
s on one core in the same minutes and 0.104 on four.

What they say:

- **Fitting stars is where Baryon is far ahead**, 12 to 13 times: Photutils runs
  AstroPy's fitter, written in Python, once for each star, and Baryon a compiled one.
- **Finding stars and measuring the background are 2 to 4 times faster** on 4 cores, and ahead on
  one core too.
- **Apertures are 4 to 5 times faster** on 4 cores. On one core circles are 1.5 times faster,
  polygons 1.4 times and rectangles level, where Photutils' compiled code does the same work one
  edge pixel at a time.
- **Detecting and deblending are level on one core**, where `deblend` takes a tenth longer.
  Photutils does these in compiled code too. On four cores `deblend` is 2.5 times faster.
- **`catalog` is slower on one core in the table and faster on four**, for about 18,000 sources. The
  table is from before roadmap 4.7.94, when Baryon measured everything as the catalog was made. Now it
  measures the dear things when they are first read, as Photutils does, and the three properties take
  0.41 s on one core and 0.19 on four; the thirteen take what they took.

### Every shape, size and method

`aperture_photometry` on one core, its time over that of Baryon 0.5.0, whose digits it gives
(roadmap 4.7.48 and 4.7.68). Below 1 is faster. `r` is the radius or the longer half-width in
pixels, `subpixel` takes 5 by 5 samples, and the rows of 0.4 and 2 pixels time 10,000 apertures.
Measured on 2026-12-24, each the fastest of 20 runs taken in turns, before roadmap
4.7.84, which makes exact rectangles, their rings and polygons faster again
([below](#rectangles-and-polygons-by-the-column)).

| r | Method | Circle | Its ring | Ellipse | Its ring | Rectangle | Its ring | Polygon |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 0.4 | `exact` | 0.81 | 0.62 | 0.96 | 0.99 | 0.31 | 0.26 | 0.19 |
| 0.4 | `center` | 0.90 | 0.71 | 0.90 | 0.90 | 0.97 | 0.87 | 0.42 |
| 0.4 | `subpixel` | 0.82 | 0.86 | 0.93 | 0.96 | 1.00 | 1.01 | 0.64 |
| 2 | `exact` | 0.49 | 0.56 | 0.86 | 0.92 | 0.26 | 0.24 | 0.16 |
| 2 | `center` | 0.69 | 0.72 | 0.72 | 0.74 | 0.90 | 0.86 | 0.33 |
| 2 | `subpixel` | 0.69 | 0.86 | 0.90 | 0.89 | 0.95 | 0.94 | 0.61 |
| 12 | `exact` | 0.55 | 0.62 | 0.73 | 0.72 | 0.33 | 0.34 | 0.11 |
| 12 | `center` | 0.45 | 0.62 | 0.48 | 0.54 | 0.65 | 0.73 | 0.15 |
| 12 | `subpixel` | 0.67 | 0.87 | 0.73 | 0.65 | 0.88 | 0.98 | 0.30 |
| 60 | `exact` | 0.58 | 0.86 | 0.58 | 0.58 | 0.46 | 0.50 | 0.07 |
| 60 | `center` | 0.43 | 0.64 | 0.44 | 0.48 | 0.75 | 0.76 | 0.08 |
| 60 | `subpixel` | 0.65 | 0.92 | 0.54 | 0.54 | 0.91 | 1.00 | 0.12 |
| 300 | `exact` | 0.59 | 0.93 | 0.42 | 0.49 | 0.68 | 0.77 | 0.06 |
| 300 | `center` | 0.44 | 0.67 | 0.38 | 0.43 | 0.73 | 0.74 | 0.06 |
| 300 | `subpixel` | 0.56 | 0.96 | 0.44 | 0.45 | 0.91 | 1.00 | 0.07 |

With errors and a mask, and at 1 and 4 pixels, the ratios lie in the same range. Three things make
them so. A circle's and an ellipse's fractions are found a few rows at a time, few enough to stay in
the nearest cache: finding a whole box first made a circle of 900 pixels a tenth slower. An aperture
of a few pixels is still asked for one pixel at a time, as preparing the rows costs more than it
saves. And the table is filled a column at a time, which saves every aperture 25 nanoseconds.

### Polygons by their corners

20,000 regular polygons 4 pixels from the centre, in milliseconds, before and after roadmap 4.7.84.
Measured on 2026-12-25 beside Photutils 3.2.0, which runs on one core:

| Corners | Photutils | Before, 1 core | After, 1 core | Before, 4 cores | After, 4 cores |
| --- | --- | --- | --- | --- | --- |
| 6 | 49 | 99 | 51 | 24 | 12 |
| 7 | 54 | 106 | 56 | 27 | 14 |
| 12 | 70 | 127 | 69 | 29 | 17 |
| 50 | 230 | 312 | 180 | 76 | 44 |
| 500 | 2,535 | 2,958 | 1,401 | 766 | 354 |

The weights are the same to the last bit before and after. With more than 128 corners the few left
in a pixel's column are kept in lists, since there are often too many for the fixed arrays.

### Rectangles and polygons by the column

Two things make an exact rectangle or polygon faster since roadmap 4.7.84. The pixels no side
crosses are settled in plain loops along each row, several in each instruction. And the shape is cut
to a column of pixels once, then to the bottom and top of each pixel in it, where each pixel used to
be cut from the whole shape. The time of 4,000 apertures over that of Baryon 1.0.0, on one core,
with the same sums to the last bit:

| Aperture | Time |
| --- | --- |
| Rectangle, 1 by 1 pixel | 0.98 |
| Rectangle, 2 by 2 | 0.69 |
| Rectangle, 4 by 3 | 0.59 |
| Rectangle, 9 by 5, with errors and a mask | 0.58 |
| Rectangle, 60 by 30 | 0.56 |
| Frame, 6 by 4.8 inside 10 by 8 | 0.55 |
| Triangle, 1 pixel from its centre | 0.90 |
| Hexagon, 3 pixels, with errors and a mask | 0.67 |
| Regular polygon of 100 corners, 8 pixels | 0.58 |
| Regular polygon of 400 corners, 12 pixels | 0.45 |
| Star of 9 points, 6 pixels | 0.33 |
| Star of 80 points, 6 pixels | 0.50 |

A box of four pixels or fewer is still asked for one pixel at a time: preparing its rows costs more
than it saves.

### Measures of a whole image

Four measures of the field, or of its lower left corner, and 100,000 positions among 100,000
scattered points, in milliseconds, before and after roadmap 4.7.86, which kept every bit. Measured
on 2026-12-25, each the fastest of 3 runs; AstroPy 8.0.3, Photutils 3.2.0 and SciPy 1.18.1 run on
one core.

| Measure | Python | Before, 1 core | After, 1 core | Before, 4 cores | After, 4 cores |
| --- | --- | --- | --- | --- | --- |
| `sigma_clipped_stats`, 1024 by 1024 | 112 | 23 | 23 | 21 | 14 |
| `sigma_clipped_stats`, 4096 by 4096 | 2,597 | 743 | 741 | 515 | 286 |
| `detect_threshold`, 1024 by 1024 | 174 | 41 | 37 | 40 | 23 |
| `detect_threshold`, 4096 by 4096 | 4,575 | 1,463 | 1,367 | 1,079 | 537 |
| `gini`, 1024 by 1024 | 15 | 64 | 44 | 30 | 17 |
| `gini`, 4096 by 4096 | 462 | 1,495 | 995 | 770 | 377 |
| `calc_total_error`, 4096 by 4096 | 130 | 150 | 60 | 127 | 20 |
| `ShepardIDWInterpolator`, 8 neighbours | 202 | 544 | 289 | 539 | 85 |
| `KDTree.query`, 8 neighbours | 165 | 222 | 224 | 222 | 67 |

- **Clipping** makes up to ten passes over the pixels. The mean and the standard deviation of a pass
  are now added in pieces that one core's cache holds, cut where NumPy's pairwise sum cuts them, and
  joined in its order. Packing the kept values together stays on one core, but no longer waits on a
  comparison for each.
- **The Gini coefficient** is a sort. Before, the pixels' places were sorted, and then the pixels
  fetched; NumPy sorts eight numbers at a time, which this processor's AVX-512 instructions allow.
- **Scattered points** were searched for twice each, once for the nearest and once for any other as
  near as the last. One neighbour more in the first search answers both. SciPy's compiled search is
  still faster on one core.
- `MMMBackground` and the other estimators called on a whole image stay on one core, level with
  Photutils: they follow AstroPy's compiled clipping, whose sums run in the order that its search
  for the median leaves, so adding them in any other order would change the last digits.

### Why one core is slower

Measured on 2026-12-23 by timing each step inside the two programs:

- **Memory comes in small pieces** (`deblend`, and part of `catalog`). A new array of 128 MB is
  handed over by Linux 4 KB at a time, and the program stops for each piece. NumPy asks for 2 MB at
  a time. When Baryon does too, `deblend` takes 208 ms on one core in place of 241, where Photutils
  took 218 in the same minutes, and `catalog` about a fifth less. Roadmap 4.2.14.10 changes the
  runtime so.
- **The catalogue measures what a program may never read** (`catalog`). Of the 0.8 s the
  catalogue takes with large pieces of memory, 0.35 s go to half-light radii and to the windowed
  centroids that need them. Photutils works each out when it is first read, and keeps it. Baryon
  cannot keep a property's first value yet, and working one out at every read would be slower:
  `x_centroid_win` and `y_centroid_win` would each measure both, and `catalog.x_centroid_win[i]` in
  a loop would measure every source each time round.
- **Aperture statistics are all worked out at once** (`ApertureStats`, which no case here times).
  The mean of 5,000 circles of 5 pixels takes 46 ms on one core, and Photutils 13, for the
  catalogue's reason: the sums with exact overlap, about a third of it, and the medians, moments and
  biweights are measured though the program reads only the mean.

Exact circles were on this list. They need an arcsine and a sine for each edge pixel, half of the
time of a 4-pixel circle when worked out one at a time and rounded correctly. Since roadmap 4.7.48
an aperture's edge pixels are gathered first and their arcs worked out eight at a time, with the
same bits.

A new case is a function in `main.byn`, its twin in `photutils_cases.py`, and a line in `run.py`'s
`CASES`, with its checksum printed the same way on both sides.
