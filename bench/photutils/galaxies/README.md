# A field of galaxies in Photutils-Baryon and Photutils

The end-to-end check of Photutils-Baryon's galaxy measurements (roadmap 4.7.41): nine galaxies
measured by fitted ellipses, by circles and by a model, once in Baryon and once in Photutils 3.2.0
and AstroPy 8.0.3, step for step. It answers two questions: does Baryon measure the same thing, and
how long does each take?

[The survey field](../survey/README.md) asks the same of finding sources and measuring stars.

## Run it

You need Linux, a built `baryon`, a C compiler and Python 3 with Photutils 3.2.0.

```sh
cargo build --release --package driver --package runtime
python3 bench/photutils/galaxies/run.py --baryon target/release/baryon
```

| Option | Effect | Default |
| --- | --- | --- |
| `--runs <n>` | Runs of each side; each step's fastest counts | 3 |
| `--baryon <path>` | The compiler to build `main.byn` with | `baryon` on the `PATH` |

The run takes about a minute.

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
| `isophotes` | `Ellipse.fit_image` out to 50 to 110 pixels and in to the centre, about 54 ellipses a galaxy |
| `ellipse_model` | `build_ellipse_model` of each galaxy's ellipses |
| `radial` | `RadialProfile` in rings one pixel wide, with errors and the mask |
| `growth` | `CurveOfGrowth` and `EllipticalCurveOfGrowth` at every pixel of radius, normalized, and the radii that hold 20, 50 and 80% of the light |
| `sersic` | `TRFLSQFitter` of a `Sersic2D` with bounds to every unmasked pixel, weighted by its error |

The times and results are taken as in the survey field: each program is one process, Photutils runs
on one core with NumPy's libraries held to one thread, and imports are not counted.

## Results

Linux x86-64, a shared cloud machine with 4 cores (Intel Xeon, 2.1 GHz), 2026-12-24: Photutils
3.2.0, AstroPy 8.0.3, NumPy 2.5.5. Seconds, fastest of 3; `faster` is Photutils' time over
Baryon's, on 4 cores and then on one.

```text
step           Photutils   Baryon   1 core   faster   1 core
isophotes          3.051    0.155    0.157     19.7     19.4
ellipse_model      0.095    0.094    0.093      1.0      1.0
radial             0.231    0.076    0.076      3.0      3.0
growth             0.377    0.158    0.155      2.4      2.4
sersic             0.774    0.525    0.577      1.5      1.3
total              4.528    1.008    1.058      4.5      4.3
```

**The profiles and curves are the same.** Every value has Photutils' bits, but for the radii that
hold a share of the light, which agree to 2 × 10⁻¹⁶. The Sérsic fits agree to 9.5 × 10⁻⁶ of a value:
neither side has the model's derivatives, so both estimate them by differences and stop when a step
gains too little.

**The isophotes are the same where they are steady.** 410 of the 485 agree to 1 part in 10⁶. In the
other 75, most of them in the faint outskirts, the last bit of a pixel decides where the fit ends:
each is one where Photutils 3.2.0 differs from itself when every pixel is changed by one part in
10¹⁴. So the run only times them, and the
[isophote tests](../../../docs/reference/photutils-isophote.md#validation) check them.

For this comparison Python runs on Baryon's `sin`, `exp` and `**`, which give the float nearest the
exact value ([how](../../../crates/driver/tests/fixtures/rounded/README.md)). The C library's are
now and then one last bit off. A fit of an ellipse repeats up to 50 times on what the last round
gave, so that one bit can end it elsewhere: Photutils on the C library's functions differs from
Photutils on these by as much as Baryon does. The times are of Python as it is installed.

**Isophotes are about 20 times as fast on one core.** Photutils samples each ellipse in Python, with
NumPy since 3.2.0. The other steps' inner loops are compiled on both sides. Against Photutils 3.1.1,
which this page compared until 2026-12-24, Baryon took 0.75 s and Photutils 105.

**The Sérsic fit is a little ahead on one core.** Roadmap 4.7.42 first factors the tall matrix of
derivatives to a small square one, as LAPACK does, and shares the model's values out between the
cores; 4.7.43 works out radii, powers and exponentials in loops of their own.
