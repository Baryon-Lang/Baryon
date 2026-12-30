# Lomb-Scargle periodograms: `astrobaryon.timeseries`

`astrobaryon.timeseries` finds periodic signals in unevenly sampled data with AstroPy's
`LombScargle` class (roadmap 4.2.9.2), and in several filters at once with
[`LombScargleMultiband`](#several-filters). A *periodogram* gives, for each trial frequency, how
much better a sinusoid of that frequency fits the data than a constant does. The
Lomb-Scargle periodogram (Lomb 1976, Scargle 1982) works for observations taken at any times,
such as a star seen on the clear nights of a season, and its *generalized* form (Zechmeister
and Kurster 2009) weights each observation by its error and lets the mean float with the fit.
The *false-alarm probability* of a peak is the chance that noise alone gives a peak as high
somewhere in the periodogram.

Every method gives AstroPy 8.0.3's power to within the rounding the fit's own conditioning
allows; [Validation](#validation) gives the bounds.

```python
from linalg import LinAlgError
from math import pi, sin

from astrobaryon.timeseries import LombScargle


def main() -> Raises[None, ValueError | RuntimeError | LinAlgError]:
    # A star observed on 40 uneven nights; its brightness swings with a 2.5-day period.
    t = Array.zeros(40)
    y = Array.zeros(40)
    for j in range(40):
        t[j] = 0.7 * f64(j) + 0.3 * sin(1.7 * f64(j * j))
        y[j] = 10.0 + 0.8 * sin(2.0 * pi * t[j] / 2.5) + 0.1 * sin(13.0 * f64(j))
    ls = LombScargle(t, y, 0.1)
    frequency, power = ls.autopower()
    best = power.argmax()
    print(f"{len(frequency)} frequencies; best period {1.0 / frequency[best]:.4f} days")
    print(f"peak power {power[best]:.4f}")
    print(f"false-alarm probability {ls.false_alarm_probability(power[best]):.3g}")
    print(f"level for 1%: {ls.false_alarm_level(0.01):.4f}")
    print(ls.model_parameters(frequency[best]))
```

This prints:

```text
501 frequencies; best period 2.5000 days
peak power 0.9820
false-alarm probability 1.86e-29
level for 1%: 0.4359
[-0.01741242  0.8044258   0.00708307]
```

## What it holds

| Name | Gives |
| --- | --- |
| `LombScargle(t, y, dy=None, fit_mean=True, center_data=True, nterms=1, normalization="standard")` | The periodogram of observations `y` at times `t`, with errors `dy`: an array, one number for all, or None for equal weights |
| `.autofrequency(samples_per_peak=5, nyquist_factor=5, minimum_frequency=None, maximum_frequency=None)` | A regular grid of frequencies fine enough to resolve each peak, up to `nyquist_factor` times the average Nyquist frequency; with `return_freq_limits=True`, its first and last frequency |
| `.power(frequency, normalization=None, method="auto", assume_regular_frequency=False)` | The periodogram at each frequency, or at one |
| `.autopower(method="auto", normalization=None, samples_per_peak=5, nyquist_factor=5, minimum_frequency=None, maximum_frequency=None)` | The `autofrequency` grid and the periodogram on it |
| `.model(t, frequency)` | The best-fit model at `frequency`, at the times `t` |
| `.model_parameters(frequency)`, `.offset()` | The best fit's parameters (offset, then each harmonic's sine and cosine amplitudes), and the mean taken from the data first |
| `.design_matrix(frequency, t=None)` | The model's columns, at the observed times divided by their errors, or at `t` |
| `.distribution(power, cumulative=False)` | The probability density (or cumulative probability) of a power at one frequency for pure noise |
| `.false_alarm_probability(power, method="baluev", ...)` | The probability that noise gives a highest peak above `power`, by `"baluev"`, `"davies"`, `"naive"`, `"bootstrap"` or `"single"` |
| `.false_alarm_level(false_alarm_probability, method="baluev", ...)` | The power whose false-alarm probability is the one given |

- **Methods.** `"slow"` and `"cython"` compute the generalized periodogram term by term,
  `"scipy"` calls SciPy's classic periodogram (no floating mean), `"chi2"` fits a model of
  `nterms` harmonics at each frequency, and `"fast"` and `"fastchi2"` build the same sums from
  a non-uniform FFT on a regular grid. `"auto"` picks as AstroPy does: `"fastchi2"` or
  `"chi2"` for several terms, `"fast"` for more than 200 regular frequencies, `"scipy"` for
  data without errors and no floating mean, `"cython"` otherwise.
- **The fast methods' settings** are keyword arguments of `power` and `autopower`:
  `use_fft=True`, `algorithm="lra"` (Ruiz-Antolin and Townsend's low-rank approximation;
  any other name is Press and Rybicki's `"fasper"`, as in AstroPy's code), `oversampling=5`
  and `mfft=4` for `"fasper"`, and `eps=5e-13` for `"lra"`.
- **Normalizations.** `"standard"` is the share of the variance the sinusoid explains, from 0
  to 1; `"model"` divides by the variance left; `"log"` is minus the log of the share left;
  `"psd"` is half the drop in chi-squared, in the square of `y`'s unit over `dy`'s.
- **False-alarm methods.** `"baluev"` (Baluev 2008) is AstroPy's default and the best of the
  approximations; `"davies"` is its upper bound; `"naive"` treats the grid as independent
  frequencies; `"bootstrap"` resamples the data `n_bootstraps=1000` times, a keyword with
  `random_seed`. They need one term and centred data or a floating mean.

## Several filters

A telescope often observes a star through several colour filters, or *bands*, on different
nights. Each band alone may hold too few observations to show the period.
`LombScargleMultiband` (roadmap 4.2.9.7) searches them together, by the method of VanderPlas and
Ivezic (2015): at each frequency it fits one sinusoid that every band shares, and a smaller
correction for each band.

```python
from linalg import LinAlgError
from math import pi, sin

from astrobaryon.timeseries import LombScargleMultiband


def main() -> Raises[None, ValueError | LinAlgError]:
    # A 0.6-day pulsating star, observed 45 times in turn through three filters.
    filters = ["g", "r", "i"]
    means = [15.2, 14.8, 14.7]
    t = Array.zeros(45)
    y = Array.zeros(45)
    bands: list[str] = []
    for j in range(45):
        t[j] = 0.9 * f64(j) + 0.4 * sin(1.7 * f64(j * j))
        y[j] = means[j % 3] + 0.3 * sin(2.0 * pi * t[j] / 0.6) + 0.02 * sin(13.0 * f64(j))
        bands.append(filters[j % 3].copy())
    ls = LombScargleMultiband(t, y, bands, 0.02)
    frequency, power = ls.autopower(samples_per_peak=20.0)
    best = frequency[power.argmax()]
    print(f"best period {1.0 / best:.4f} days, power {power.max():.4f}")
    # The brightness in each filter at two moments, a row for each of g, i and r.
    print(ls.model(Array([0.0, 0.15]), best))
```

This prints:

```text
best period 0.6001 days, power 0.9956
[[15.20785195 15.49637987]
 [14.70650491 15.00446965]
 [14.80151127 15.10004918]]
```

| Name | Gives |
| --- | --- |
| `LombScargleMultiband(t, y, bands, dy=None, normalization="standard", nterms_base=1, nterms_band=1, reg_base=None, reg_band=1e-6, regularize_by_trace=True, center_data=True, fit_mean=True)` | The periodogram of observations `y` at times `t`, each through the filter named in `bands`, a `list[str]`. The shared model has `nterms_base` harmonics and each band's own `nterms_band` |
| `.autofrequency(...)`, `.autopower(method="flexible", sb_method="auto", normalization="standard", ...)` | The frequency grid, with the arguments `LombScargle` takes, and the periodogram on it |
| `.power(frequency, method="flexible", sb_method="auto", normalization="standard")` | The periodogram at each frequency, or at one |
| `.model(t, frequency, bands_fit=None)` | The best-fit model at `frequency`: a row for each band, sorted by name unless `bands_fit` lists others, and a column for each time |
| `.model_parameters(frequency)` | The shared model's offset and each harmonic's sine and cosine amplitudes, then the same for each band |
| `.offset()` | The mean taken first from each observation: its band's |

- **Regularization.** The shared model and the bands' could trade the same signal between them.
  `reg_band` breaks the tie by pulling the bands' parameters toward 0, and a larger value makes
  the bands more alike. `reg_base` does the same to the shared parameters. Both are multiplied by
  the trace of the fit's matrix, which grows with the data, unless `regularize_by_trace=False`.
- **Methods.** `"flexible"` is that fit; its power is always the `"standard"` one, whatever
  `normalization` says, as in AstroPy. `"fast"` computes a `LombScargle` periodogram of each band
  by the method `sb_method` and averages them, each weighted by the sum of its squares; it uses
  `nterms_base`, `fit_mean` and `normalization` and ignores the regularization and `nterms_band`.
  It is much faster and enough when every band is well observed.

## Cost

`"slow"`, `"cython"`, `"scipy"` and `"chi2"` take about n sines and cosines per frequency (n
times `nterms` for `"chi2"`), so N frequencies cost n N. `"fast"` takes three non-uniform FFTs
of about max(n, N) points, and `"fastchi2"` 3 `nterms` of them. A bootstrap computes
`n_bootstraps` whole periodograms.

These four methods and `LombScargleMultiband`'s `"flexible"` divide their frequencies among the
cores when the observations times the frequencies reach 16,384, and a bootstrap its periodograms,
with the same bits on any number of cores. In a `--release` build, on one core and on four of a
2.1 GHz Xeon, for 3,000 observations at 5,000 frequencies, and a bootstrap of 1,000 periodograms of
500 observations:

| Periodogram | One core | Four cores |
| --- | --- | --- |
| `"slow"` | 0.20 s | 0.054 s |
| `"cython"` | 0.15 s | 0.038 s |
| `"scipy"` | 0.12 s | 0.031 s |
| `"chi2"`, two harmonics | 0.55 s | 0.14 s |
| `"flexible"`, three bands | 0.32 s | 0.10 s |
| Bootstrap | 4.5 s | 1.5 s |

`"fast"` runs the 14 or so Fourier transforms of each non-uniform one together, two numbers at a
time, from one table of sines and cosines. On one star's light curve from TESS (16,556 points, 3,150
frequencies), one core of a 2.1 GHz Xeon, release build, best of 20, `autopower` takes 30 ms and
AstroPy 8.0.3 takes 55 ms.

`LombScargleMultiband`'s `"flexible"` method takes n sines and cosines per harmonic and
solves one system of all the bands' parameters at each frequency: 900 observations in three bands
at 11,250 frequencies took 0.29 s in a `--release` build on one core of the development
container, where AstroPy took 2.0 s. `"fast"` took 0.05 s, and AstroPy 0.06 s.

`"fast"` and `"fastchi2"` share their sums among the cores from about 1,000 times and frequencies
together: three sums for `"fast"`, two without a floating mean, and three times `nterms` for
`"fastchi2"`. Each core holds the grid of the sum it is on, and each result has the same bits on any
number of cores. For 100,000 observations at 100,000 frequencies, in milliseconds:

| Method | One core | Four cores | Four cores, 1.0.0 |
| --- | --- | --- | --- |
| `"fast"` | 226 | 126 | 225 |
| `"fast"`, `algorithm="fasper"` | 124 | 58 | 92 |
| `"fastchi2"`, two terms | 458 | 262 | 520 |

## For AstroPy users

| AstroPy | AstroBaryon |
| --- | --- |
| `LombScargle(t, y, dy).autopower()` | The same |
| `ls.power(frequency, method="fast", method_kwds={"use_fft": False})` | `ls.power(frequency, method="fast", use_fft=False)`: the dictionary's entries are keyword arguments |
| `method_kwds={"n_bootstraps": 100, "random_seed": 1}` | `n_bootstraps=100, random_seed=1` |
| Times as `Time` or `TimeDelta`, values as a `Quantity` | Not built: plain numbers in one unit, frequencies in its inverse |
| `t`, `y` and `dy` broadcast together | `y` and `dy` have one value per time, or one for all; another length raises `ValueError` with AstroBaryon's message |
| `NotImplementedError` from the false-alarm statistics | `RuntimeError` with AstroPy's message; Python's `NotImplementedError` is a `RuntimeError` |
| `method_kwds` given to a method that takes none | Ignored; AstroPy raises `TypeError` |
| `power` of a multidimensional frequency array | One-dimensional arrays and single numbers only |
| An empty frequency grid with a fast method | `ValueError`; AstroPy raises `IndexError` |
| A negative `nterms` | `ValueError`; AstroPy gives a power of 0 |
| A fast method's `mfft` outside 1 to the grid's size or 170, or `oversampling` below 1 | `ValueError` with AstroBaryon's message; AstroPy raises `IndexError`, `ValueError` or `OverflowError` from inside its sums |
| An `oversampling` whose grid no array can hold | `ValueError` with NumPy's message, `Maximum allowed dimension exceeded`, as AstroPy |
| Finite times near 1e308 with a fast method, whose place on the grid is infinite | `ValueError` with AstroBaryon's message; AstroPy gives NaN, or a `ValueError` from inside NumPy |
| NaN or infinite times with a fast method | `ValueError` with AstroBaryon's message, where AstroPy's comes from inside NumPy |
| `LombScargleMultiband` with `bands` a NumPy array of text | `bands` is a `list[str]` |
| `LombScargleMultiband.model` of observations that do not begin with one of each band in sorted order | Each band's own mean. AstroPy 8.0.3 looks the mean up by the band's place among the observations, so sorted by band it can add one band's mean to every row |
| `LombScargleMultiband.model` with `bands_fit` naming some of the bands | Those bands' rows; AstroPy raises `ValueError` from inside NumPy |
| A list for `reg_base` or `reg_band`, one value for each parameter | Not built: one number for all of them |
| `LombScargleMultiband`'s `offset(t_fit, bands_fit)`, `design_matrix` and `from_timeseries` | Not built. The first two have the faults above: a mean by the wrong band, and an error for data with one error each |

## Validation

[`record.py`](../../crates/driver/tests/fixtures/lombscargle/record.py) in
`tests/fixtures/lombscargle/` records AstroPy 8.0.3's answers for 220 `power` calls (each
method, normalization, mean and centring setting, 0 to 3 terms, errors none, one or many,
regular and irregular grids, times offset up to 59000), 30 `autopower` calls by `"auto"`, 40
models and fits, 60 sets of distributions and false-alarm probabilities and levels, and 4
bootstraps, whose resamplings NumPy's generator picks in both. `lombscargle.byn` compares each array with
AstroPy's relative to its largest value:

| Result | Largest difference allowed | Largest seen |
| --- | --- | --- |
| Powers by every method, models and fitted parameters | 1e-14 times the condition number of the fit's normal equations | 4e-15 times |
| Frequency grids and limits, distributions | 0 (the same bits) | 0 |
| Offsets | 1e-15 | 4e-16 |
| False-alarm probabilities, levels | 1e-13, 1e-14 | 3e-14, 2e-15 |
| Bootstrap probabilities and levels | 5e-12 | 1.1e-12 |

The chief designer approved these bounds on 2026-12-21. A singular fit, whose condition
number is infinite, such as a single frequency of 0, must raise the same error as AstroPy,
give NaN where AstroPy does, and give finite values where AstroPy's are finite; its digits are
rounding noise in both libraries and are not compared.

AstroPy adds with NumPy's `dot` and solves with LAPACK, whose order of addition depends on the
machine, so no other library can match it to the bit; AstroBaryon adds in pairs of pairs, as `sum`
does. On a long light curve, 16,000 points on a level far above its wave, that keeps the digits
that adding in order loses, and `long.byn` checks it against 50-digit sums. Both lose accuracy
where the fit is ill-conditioned, such as several harmonics at the lowest frequencies of a grid,
and the bound scales with that. Checked against 40-digit `mpmath` sums on every case of 40
frequencies or fewer, AstroBaryon's largest error and AstroPy's are the same size for every method:
about 1e-9 of the peak for `"slow"`, `"cython"` and `"chi2"`, 4e-10 for `"fast"` with `"lra"`, 2e-2
for `"fasper"`, the error of the extirpolation itself, and 4e-3 for `"fastchi2"` with `"lra"` on an
ill-conditioned fit of three harmonics. The false-alarm probabilities differ in the last bits
because `special.gammaln` and SciPy's can differ by one unit in the last place at large arguments.
`errors.byn` checks the message of each error AstroPy raises. The recorder runs NumPy on Baryon's
[correctly rounded functions](array-functions.md#correct-rounding).

`LombScargleMultiband` has its own
[recorder](../../crates/driver/tests/fixtures/lombscargle_multiband/record.py): 142 `power` calls
by both methods, 12 of them singular fits at the frequency 0, 12 frequency grids and 40 models
with their parameters and means, of one to four bands with random settings. The grids are
AstroPy's to the bit. Everything else is within 1e-15 times the condition number of the
regularized normal equations, ten times tighter than the bound above; the largest seen is 4e-16
times, for the parameters.
