# A field of galaxies in Photutils-Baryon and Photutils

The end-to-end check of Photutils-Baryon's galaxy measurements (roadmap 4.7.41): nine galaxies
measured by fitted ellipses, by circles and by a model, once in Baryon and once in Photutils 3.1.1
and AstroPy 8.0.3, step for step. It answers two questions: does Baryon measure the same thing, and
how long does each take?

[The survey field](../survey/README.md) asks the same of finding sources and measuring stars.

## Run it

You need Linux, a built `baryon`, a C compiler and Python 3 with Photutils 3.1.1.

```sh
cargo build --release --package driver --package runtime
python3 bench/photutils/galaxies/run.py --baryon target/release/baryon
```

| Option | Effect | Default |
| --- | --- | --- |
| `--runs <n>` | Runs of each side; each step's fastest counts | 3 |
| `--baryon <path>` | The compiler to build `main.byn` with | `baryon` on the `PATH` |

The run takes about seven minutes, nearly all of it Photutils' isophotes.

## The field

[`field.py`](field.py) draws 1024 by 1024 pixels with AstroPy and NumPy from a fixed seed: Sérsic
profiles blurred to a seeing of 3 pixels, on a sky of 100 electrons with photon noise and a read
noise of 5. Each galaxy is measured in its own cutout, 141 to 261 pixels a side, from a first guess
that is a little wrong. Most of them are awkward in a way that real ones are:

| Galaxy | What is awkward |
| --- | --- |
| Spiral, elliptical | Nothing: a disc with a bulge, and a large one with a steep centre |
| Nearly round | An ellipticity of 0.03, so its position angle is hardly defined |
| Very flat | An ellipticity of 0.85, whose inner ellipses are less than a pixel wide |
| Cut by the edge | Its centre is 14 pixels from the edge of the image |
| Star on the disc | A bright star, masked, inside the ellipses |
| Faint | Even at its half-light radius, under three times the noise of a pixel |
| Companion | A second galaxy 37 pixels away, not masked |
| Boxy bulge | A bulge rounder than its disc, so the shape changes with radius |

## The steps

| Step | What it does |
| --- | --- |
| `isophotes` | `Ellipse.fit_image` out to 50 to 110 pixels and in to the centre, about 54 ellipses a galaxy; 20 measurements of each are compared, the iterations and stop code included |
| `ellipse_model` | `build_ellipse_model` of each galaxy's ellipses |
| `radial` | `RadialProfile` in rings one pixel wide, with errors and the mask |
| `growth` | `CurveOfGrowth` and `EllipticalCurveOfGrowth` at every pixel of radius, normalized, and the radii that hold 20, 50 and 80% of the light |
| `sersic` | `TRFLSQFitter` of a `Sersic2D` with bounds to every unmasked pixel, weighted by its error |

The times and results are taken as in the survey field: each program is one process, Photutils runs
on one core with NumPy's libraries held to one thread, and imports are not counted.

## Results

Linux x86-64, a shared cloud machine with 4 cores (Intel Xeon, 2.1 GHz), 2026-12-23: Photutils
3.1.1, AstroPy 8.0.3, NumPy 2.5.5. Seconds, fastest of 3; `faster` is Photutils' time over
Baryon's, on 4 cores and then on one.

```text
step           Photutils   Baryon   1 core   faster   1 core
isophotes        105.052    0.730    0.751    143.9    139.8
ellipse_model      0.149    0.117    0.113      1.3      1.3
radial             0.270    0.086    0.088      3.1      3.1
growth             0.436    0.189    0.184      2.3      2.4
sersic             0.877    0.789    1.426      1.1      0.6
total            106.783    1.911    2.562     55.9     41.7
```

**The results are the same.** 23,819 values are compared. Every value of all 485 isophotes has
Photutils' bits, and so has every pixel compared of the model images and every value of the
profiles and curves; the radii that hold a share of the light agree to 2 × 10⁻¹⁶. The awkward
galaxies stop where Photutils stops, with the same codes. The Sérsic fits agree to 2.7 × 10⁻⁶ of a
value, an angle of 0.006 radians, and to 8 × 10⁻⁷ or better in the other eight galaxies: neither
side has the model's derivatives, so both estimate them by differences and stop when a step gains
too little. Both fit equally well: their sums of squared residuals, 19,000 to 70,000, differ by
1 × 10⁻⁸ at most.

For this comparison Python runs on Baryon's `sin`, `exp` and `**`, which give the float nearest the
exact value ([how](../../../crates/driver/tests/fixtures/rounded/README.md)). The C library's are
now and then one last bit off. A fit of an ellipse repeats up to 50 times on what the last round
gave, so that one bit can end it elsewhere: Photutils on the C library's functions differs from
Photutils on these by as much as Baryon does. The times are of Python as it is installed.

**Isophotes are about 100 times as fast on one core.** Photutils samples each ellipse point by point in
Python. The other steps' inner loops are compiled on both sides.

**The Sérsic fit is level with AstroPy's on four cores and slower on one**, 1.4 s against 0.88. It
took 2.5 s on either before roadmap 4.7.42, which first factors the tall matrix of derivatives to a
small square one, as LAPACK does, and shares the model's values out between the cores. Half of what
is left is `**`, which Baryon raises one number at a time and NumPy eight. Since roadmap 4.7.43 the
model works out its radii, powers and exponentials in loops of their own, and the step takes 1.1 s
on one core, with the same digits; the table is from before.
