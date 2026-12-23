# Lomb-Scargle periodograms: `astrobaryon.timeseries`

`astrobaryon.timeseries` finds periodic signals in unevenly sampled data with AstroPy's
`LombScargle` class (roadmap 4.2.9.2). A *periodogram* gives, for each trial frequency, how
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

## Cost

`"slow"`, `"cython"`, `"scipy"` and `"chi2"` take about n sines and cosines per frequency (n
times `nterms` for `"chi2"`), so N frequencies cost n N. `"fast"` takes three non-uniform FFTs
of about max(n, N) points, and `"fastchi2"` 3 `nterms` of them. A bootstrap computes
`n_bootstraps` whole periodograms.

`"fast"` runs the 14 or so Fourier transforms of each non-uniform one together, two numbers at a
time, from one table of sines and cosines. On one star's light curve from TESS (16,556 points, 3,150
frequencies), one core of a 2.1 GHz Xeon, release build, best of 20, `autopower` takes 30 ms and
AstroPy 8.0.3 takes 55 ms.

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
| Bootstrap resampling by NumPy's PCG64 | Baryon's `Philox`, seeded by `random_seed`: the resamplings differ from AstroPy's, so the estimates differ by the bootstrap's own spread |
| `power` of a multidimensional frequency array | One-dimensional arrays and single numbers only |
| An empty frequency grid with a fast method | `ValueError`; AstroPy raises `IndexError` |
| A negative `nterms` | `ValueError`; AstroPy gives a power of 0 |
| A fast method's `mfft` outside 1 to the grid's size or 170, or `oversampling` below 1 | `ValueError` with AstroBaryon's message; AstroPy raises `IndexError`, `ValueError` or `OverflowError` from inside its sums |
| An `oversampling` whose grid no array can hold | `ValueError` with NumPy's message, `Maximum allowed dimension exceeded`, as AstroPy |
| Finite times near 1e308 with a fast method, whose place on the grid is infinite | `ValueError` with AstroBaryon's message; AstroPy gives NaN, or a `ValueError` from inside NumPy |
| NaN or infinite times with a fast method | `ValueError` with AstroBaryon's message, where AstroPy's comes from inside NumPy |

## Validation

[`record.py`](../../crates/driver/tests/fixtures/lombscargle/record.py) in
`tests/fixtures/lombscargle/` records AstroPy 8.0.3's answers for 220 `power` calls (each
method, normalization, mean and centring setting, 0 to 3 terms, errors none, one or many,
regular and irregular grids, times offset up to 59000), 30 `autopower` calls by `"auto"`, 40
models and fits, 60 sets of distributions and false-alarm probabilities and levels, and 4
bootstraps, drawn as AstroBaryon draws them. `lombscargle.byn` compares each array with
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
