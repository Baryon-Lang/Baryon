# TESS period search

A search of real light curves from NASA's TESS satellite for waves and for planets, written in
Baryon and in AstroPy, timed on the same files and held against the truth. **Both find the same
planets, and Baryon takes 56% of the time** on four cores ([results](#results),
[accuracy](#accuracy)). It is part of the 1.0.0 release demo;
[the plan](../../../docs/design/tess-period-search-demo.md) says why it looks the way it does and
what each step computes.

| File | What it is |
| --- | --- |
| [`main.byn`](main.byn), [`light_curve.byn`](light_curve.byn), [`star.byn`](star.byn), [`folded.byn`](folded.byn) | The search: read, clean, search, list the candidates and draw them |
| [`shape.byn`](shape.byn), [`transit.byn`](transit.byn) | Measuring the transits found: length, depth and the planet's size ([shapes](#measuring-the-planets)) |
| [`search.py`](search.py) | The same search with AstroPy, SciPy and NumPy |
| [`fetch.py`](fetch.py) | Downloads a sample of a sector, or all of it, from the archive's public copy |
| [`run.py`](run.py) | Times both programs and compares their catalogs star by star |
| [`known-planets.csv`](known-planets.csv) | Six published planets in the sector, with the paper each period is from |
| [`detections.py`](detections.py) | Fetches what NASA's own search found in the sample |
| [`plant.py`](plant.py) | Plants transits of known period, depth and length in quiet stars |
| [`accuracy.py`](accuracy.py) | Holds the catalogs against the planted transits, NASA's detections and 50-digit arithmetic |

## Run it

From the repository root, on Linux with 4 cores, and Python with `astropy`, `scipy` and
`mpmath`:

```sh
cargo build --release --package driver --package runtime
cd bench/applications/tess
python3 fetch.py /tmp/tess                          # 1,000 stars, 1.9 GB
python3 run.py /tmp/tess --baryon ../../../target/release/baryon --keep /tmp/catalogs
/tmp/catalogs/tess /tmp/tess stars.fits --figure planets.png
```

The last line lists the stars that may have a planet and draws the strongest six, folded on their
periods. For the accuracy figures:

```sh
python3 detections.py /tmp/tess
python3 accuracy.py nasa /tmp/tess/nasa-detections.csv /tmp/catalogs/*-4.fits
python3 accuracy.py waves /tmp/tess /tmp/catalogs/baryon-4.fits /tmp/catalogs/astropy-4.fits
python3 plant.py /tmp/tess /tmp/catalogs/baryon-4.fits /tmp/planted
/tmp/catalogs/tess /tmp/planted planted-baryon.fits
python3 search.py /tmp/planted planted-astropy.fits --processes 4
python3 accuracy.py planted /tmp/planted/truth.csv planted-*.fits
python3 accuracy.py cuts /tmp/planted/truth.csv /tmp/catalogs/baryon-4.fits \
    /tmp/catalogs/baryon-4.fits planted-baryon.fits
```

`main --help` lists the program's options, among them `--period-step`, which spaces the trial
periods more finely, `--objective snr`, AstroPy's other way to rank dips
([accuracy](#accuracy)), and `--shapes`, which measures each transit found
([below](#measuring-the-planets)).

## The stars

1,000 of the 19,967 stars TESS measured every 2 minutes in sector 20 (2019-12-24 to 2020-01-20):
six with a published planet, chosen so that the right answer is known, and every k-th of the
others by star number, so nothing else about them was chosen. A star has about 16,500 good points,
and its search tries about 3,150 waves and 33,000 transit periods by 7 lengths.

## Results

Measured on 2026-12-24 with release builds on a 4-core virtual machine, an Intel Xeon at 2.1 GHz
shared with others, against AstroPy 8.0.3, SciPy 1.18.1 and NumPy 2.5.5. The Baryon library is the
one with [#2639](https://github.com/Baryon-Lang/Baryon/pull/2639) and
[#2665](https://github.com/Baryon-Lang/Baryon/pull/2665).

| 1,000 stars | AstroPy, 4 processes | Baryon, 4 cores | AstroPy, 1 core | Baryon, 1 core |
| --- | --- | --- | --- | --- |
| **Whole run** | **999 s** | **558 s** | **3,693 s** | **2,137 s** |
| Per star | 1.00 s | 0.56 s | 3.69 s | 2.14 s |
| Read the files | 9.9 s | 3.5 s | 9.8 s | 3.8 s |
| Clean and flatten | 2.7 s | 2.7 s | 2.5 s | 2.7 s |
| Wave search | 75.7 s | 46.5 s | 71.3 s | 36.5 s |
| Transit search | 3,902 s | 2,177 s | 3,610 s | 2,094 s |

The steps are summed over the cores, so on four cores they add up to about four times the run. On
four cores the two programs ran in turn, twice each, and the faster run of each counts; the slower
ones took 1,040 s and 579 s. A Baryon run an hour earlier took 500 s, but with no AstroPy run beside
it: the machine's speed drifts, so it does not count. On one core each ran once, both at the same
time on cores of their own, while a third and fourth core did other work for part of it.

- **On four cores Baryon takes 56% of the time** that AstroPy takes on four processes, which is how
  an astronomer would run 20,000 independent stars. On one core it takes 58%. Against the AstroPy
  program as first written, on one core, Baryon on four cores is 6.6 times faster.
- **AstroPy's transit search is compiled C,** not Python, and it is 97% of the run. The lead is
  Baryon over C.
- **What limits it now** is adding each point to its bin at each trial period, in the order that
  keeps AstroPy's bits, and one division for each point and period.
- **Cleaning takes about as long as in Python.** It took twice as long until #2639 made the running
  median, 721 points wide, faster. The median by itself is still behind SciPy's, 1.6 ms a star
  against 1.2.

## Accuracy

**The two programs give the same answers.** For all 1,000 stars, every transit's period, length,
time, depth, signal to noise and count is the same to the bit, and so is every wave's period. The
heights of the wave peaks differ by at most 1e-13 on a scale of 0 to 1. Whatever one program
finds or misses, so does the other. Baryon writes the same catalog, byte for byte, on one core and
on four.

**Planted transits.** 500 transits of known period (0.6 to 12 days), depth and length, rounded as
a star like the Sun makes them, in the real light curves of quiet stars:

| Signal to noise | Planted | Found by both programs | Both, with `--objective snr` | Baryon, with a finer grid |
| --- | --- | --- | --- | --- |
| 5 to 8 | 96 | 30 | 44 | 29 |
| 8 to 11 | 112 | 96 | 104 | 95 |
| 11 to 14 | 94 | 89 | 91 | 89 |
| 14 to 17 | 100 | 100 | 100 | 100 |
| 17 to 20 | 98 | 98 | 98 | 98 |
| All | 500 | 413 | 437 | 411 |

A transit counts as found when its period stays within the transit's length of the true one over
the whole sector and its middle falls within one length of the true middle. Half or twice the
period does not count: six more came out at such a multiple. For those found, two thirds of the
periods are within about 0.05% of the true ones. Depths come out 10% too shallow at the median: a
flat box is fitted to a rounded dip, and the running median, which bends a little into each
transit, probably takes some more.

**Ranking dips by signal to noise finds no more planets in practice.** AstroPy's default objective,
the likelihood, overrates a box that covers much of a short period, and some weak planets lose to
one. `--objective snr`, an option of AstroPy's that both programs have, ranks each dip by its depth
over its error, and the right period comes out on top for 437 transits instead of 413. But it also
gives stars without a planet stronger dips. Counted above a least signal to noise, which any search
needs, the two rankings are about equal:

| Signal to noise above | Default: planted found | Default: false dips | `snr`: planted found | `snr`: false dips |
| --- | --- | --- | --- | --- |
| no limit | 413 | 563 | 437 | 563 |
| 7 | 380 | 37 | 388 | 53 |
| 8 | 346 | 16 | 351 | 23 |
| 9 | 303 | 7 | 307 | 12 |

The false dips are the strongest of each of the 563 quiet stars that the transits were planted in,
searched with nothing planted. Those stars were chosen from the default search, which favours it a
little: none has a dip above 10 there. The option takes both programs longer ([BLS
cost](../../../docs/reference/astrobaryon-bls.md#cost)), and the timings here use the default.

**Nor does a finer grid.** The last column of the first table spaced the trial periods at 0.53 of
AstroPy's step, to spend the time it saves. The weak transits are lost in the noise, not between
trial periods, so Baryon's speed buys more stars in the same time, not better answers for each.
More trial lengths were not tried.

**NASA's own search.** The mission's pipeline, whose method is another one, reports a signal
within the trial periods for 24 of the stars. Both programs find:

| Signal | At NASA's period | At a multiple of it | Not found |
| --- | --- | --- | --- |
| 6 published planets | 6 | 0 | 0 |
| 10 probable eclipsing binaries | 5 | 2 | 3 |
| 8 others, not vouched for | 1 | 0 | 7 |

The binaries are those with a dip over 3% deep or a second dip at the same period, not taken from a
published catalog. Most of the misses are stars whose own light changes over hours: a box of the
longest trial length fits those changes better than the dip. NASA's method takes them out first.

| Planet | Published period | Found | NASA's depth | Found | NASA's length | Found |
| --- | --- | --- | --- | --- | --- | --- |
| WASP-12 b | 1.0914 d | 1.0914 d | 1.55% | 1.29% | 2.96 h | 2.88 h |
| XO-2 N b | 2.6159 d | 2.6168 d | 1.32% | 1.21% | 2.65 h | 1.92 h |
| HAT-P-33 b | 3.4745 d | 3.4825 d | 1.21% | 0.99% | 4.36 h | 3.84 h |
| XO-6 b | 3.7650 d | 3.7651 d | 1.35% | 1.06% | 3.03 h | 2.88 h |
| HAT-P-9 b | 3.9228 d | 3.9229 d | 1.28% | 1.12% | 3.30 h | 2.88 h |
| XO-4 b | 4.1251 d | 4.1251 d | 0.85% | 0.76% | 4.43 h | 3.84 h |

NASA fits a planet's rounded transit after the search, which is why its depths are larger.

[Measuring the transits](#measuring-the-planets) after the search does the same here.

**Against exact arithmetic.** For the 40 stars where the two programs' wave heights differ most, the
exact height was worked out in 50-digit arithmetic. Baryon is the closer one for 26 of them and
AstroPy for 14; the median distances are 5e-15 and 1.2e-14. The first run had Baryon behind on all
40, up to 1e-12 off, which found a mean that lost digits; #2510 fixes it.

## Measuring the planets

`BoxLeastSquares` finds a planet with a flat box, which is quick but reads a real transit as too
shallow and too short. With `--shapes shapes.fits` the program then measures each star's strongest
dip as what it is, a round planet crossing a disc that is darker toward its edge, and writes the
transit's length, its depth and the planet's size against its star's, each with its error. AstroPy
has no such fit, so these times and answers stand beside the comparison above, not in it.

It fits the light curve as it was before the running median, with a straight line under each
transit, so the median's bend into the dip does not matter. It draws 7,200 shapes as often as each
is likely (Goodman and Weare 2010), because a planet's edge covers only one or two points and the
usual errors, from the curvature at the best fit, came out several times too small.

| 413 planted transits found | The search's box | The measured shape | True value within one error | Within two |
| --- | --- | --- | --- | --- |
| Depth, off at the median | -10.3% | +0.3% | 65% | 93% |
| Length, off at the median | -8.7% | +0.6% | 70% | 94% |
| Planet's size, off at the median | not given | +1.5% | 77% | 98% |

Errors that are right hold the true value 68% and 95% of the time. The middle two thirds of the
sizes are between 6% too small and 8% too large. Both the planted transits and the shape give the
star the Sun's limb darkening, so the table does not test that choice; the planets below do.

NASA's fits of the six published planets, from the same light curves:

| Planet | NASA's length | Measured | NASA's depth | Measured | NASA's size | Measured |
| --- | --- | --- | --- | --- | --- | --- |
| WASP-12 b | 2.96 ± 0.02 h | 2.99 ± 0.02 h | 1.554 ± 0.008% | 1.537 ± 0.006% | 0.1167 ± 0.0006 | 0.1151 ± 0.0005 |
| XO-2 N b | 2.65 ± 0.04 h | 2.67 ± 0.03 h | 1.316 ± 0.015% | 1.297 ± 0.013% | 0.1046 ± 0.0019 | 0.1056 ± 0.0010 |
| HAT-P-33 b | 4.36 ± 0.03 h | 4.42 ± 0.05 h | 1.213 ± 0.008% | 1.218 ± 0.009% | 0.1033 ± 0.0007 | 0.1019 ± 0.0010 |
| XO-6 b | 3.03 ± 0.02 h | 3.02 ± 0.02 h | 1.347 ± 0.009% | 1.382 ± 0.008% | 0.1149 ± 0.0005 | 0.1150 ± 0.0006 |
| HAT-P-9 b | 3.30 ± 0.05 h | 3.32 ± 0.05 h | 1.279 ± 0.019% | 1.280 ± 0.017% | 0.1067 ± 0.0015 | 0.1054 ± 0.0016 |
| XO-4 b | 4.43 ± 0.04 h | 4.46 ± 0.02 h | 0.850 ± 0.006% | 0.852 ± 0.007% | 0.0861 ± 0.0007 | 0.0849 ± 0.0004 |

The sizes are within 1.4% of NASA's. WASP-12 b's size and XO-6 b's depth differ by two to three
errors: every star is given the Sun's limb darkening here, and the errors do not include that,
which probably explains it. Measuring takes 0.4 to 0.8 s a star. `accuracy.py shapes` gives the
first table:

```sh
/tmp/catalogs/tess /tmp/planted planted-baryon.fits --shapes shapes.fits
python3 accuracy.py shapes /tmp/planted/truth.csv planted-baryon.fits shapes.fits
```

## The candidates

With `--figure` the program lists the stars whose dip is strong, seen at least three times,
shallower than 3%, and the same at odd and even transits. It lists 18,
and the six published planets are the strongest five and the seventh. The other twelve are not
claimed as planets: eleven repeat within 1.1 days, as the waves of a pulsating or spotted star
do. The cuts were chosen after looking at these results, so they say what a planet looks like
here, not how well the cuts would do on other stars.
