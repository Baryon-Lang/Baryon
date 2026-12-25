# Spectra and peaks

The rest of the `signal` module (roadmap 3.36.3): which frequencies a signal holds and when, where
its peaks are, and how to smooth, resample and convolve it. The names, arguments, defaults and
results are those of `scipy.signal`; the [filters](signal-filters.md) have a page of their own.

This program finds two waves in noise stronger than either:

```python
from math import pi, sin
from random import default_rng
from signal import find_peaks, savgol_filter, spectrogram, welch


def main() -> Raises[None, ValueError]:
    rate = 1000.0
    rng = default_rng(3)
    times = Array([f64(k) / rate for k in range(4000)])
    x = Array([sin(2.0 * pi * 125.0 * t) + 0.5 * sin(2.0 * pi * 250.0 * t) for t in times])
    x += rng.normal(0.0, 0.8, size=4000)

    f, power = welch(x, rate, nperseg=512)
    peaks, found = find_peaks(power, height=0.01)
    for k in range(len(peaks)):
        print(f"{f[peaks[k]]:6.1f} Hz {found.peak_heights[k]:.4f}")

    f, t, by_time = spectrogram(x, rate, nperseg=256)
    print(by_time.shape, t[0], t[1])

    smooth = savgol_filter(power, 9, 2)
    print(f"{power.max():.4f} {smooth.max():.4f}")
```

```text
 125.0 Hz 0.1660
 250.0 Hz 0.0450
(129, 17) 0.128 0.352
0.1660 0.0622
```

## Spectra

| Function | Gives |
| --- | --- |
| `welch(x, fs, nperseg=256)` | The frequencies and the power at each, averaged over segments: the one to start with |
| `periodogram(x, fs)` | The same from the whole signal at once: the finest frequencies, and noise that never averages out |
| `csd(x, y, fs)`, `coherence(x, y, fs)` | The power two signals share, and how closely they follow each other, from 0 to 1 |
| `spectrogram(x, fs)` | The frequencies, the times and the power, a row for each frequency and a column for each time |
| `stft(x, fs)`, `istft(Zxx, fs)` | The complex transform about each time, and the signal back from it |
| `lombscargle(x, y, freqs)` | The power at angular frequencies of your choice, of samples taken at uneven times |

`window` is a name, `("kaiser", 8.0)`, or an array, which then sets the length of a segment.
`scaling="density"` is power in each unit of frequency, for noise, and `"spectrum"` the power of a
line, for a wave. `detrend="constant"` takes the mean from each segment; pass `None` to keep it.

The cost is one Fourier transform for each segment; `lombscargle` costs samples times frequencies.

## Peaks

`find_peaks(x)` gives the positions of the peaks and a `PeakProperties` with what it measured. Each
condition is the least a peak must have: `height`, `threshold`, `distance`, `prominence`, `width`
and `plateau_size`. For noisy data take `prominence`, how far a peak stands above the dips beside
it. A measure is there when its condition was asked for, `found.prominences` after `prominence=0.0`,
and empty otherwise.

`peak_prominences(x, peaks)` and `peak_widths(x, peaks)` measure peaks found before, and
`argrelmax(x, order=5)` and `argrelmin` give the values higher or lower than `order` neighbours on
each side.

## Smoothing and resampling

| Function | Does |
| --- | --- |
| `savgol_filter(x, window_length, polyorder)` | Fits a polynomial about each sample: keeps the height and width of peaks, and gives derivatives with `deriv` |
| `medfilt(x, 5)` | Takes the median about each sample: takes out spikes and keeps steps. Images too |
| `wiener(x)` | Moves each value towards the mean about it by how much of the variation is noise. Images too |
| `detrend(x)` | Takes a straight line, or the mean, from the signal |
| `resample(x, num)` | The same time in `num` samples, by Fourier transform: for a signal that repeats |
| `resample_poly(x, up, down)`, `decimate(x, q)` | Another rate by a filter: for one that does not repeat |
| `hilbert(x)` | The analytic signal: `abs(z)` of its values is the envelope of the wave |

`savgol_filter`, `detrend`, `resample`, `resample_poly`, `decimate`, `hilbert`, `welch` and
`periodogram` take a matrix too, with a signal in each row, or in each column with `axis=0`. As in
SciPy, `resample` and `resample_poly` go down the columns unless told otherwise:
`resample(x, 100, axis=1)` gives each row 100 samples.

## Convolution

`convolve(a, b, mode)` and `correlate(a, b, mode)` take two signals or two images and choose
between adding up products and Fourier transforms by their sizes; `fftconvolve`, `convolve2d`,
`correlate2d` and `sepfir2d` do it one way. `correlation_lags` gives the shift that each value of a
correlation is for, and `deconvolve` undoes a convolution with a signal that does not start with 0.
`mode` is `"full"`, `"same"` or `"valid"`.

## Test signals

`chirp`, `square`, `sawtooth`, `gausspulse` and `unit_impulse` make waves to try a program on.

## Accuracy

The tests compare every function with SciPy 1.18.1, to 11 decimals. `savgol_coeffs` parts from it
for a high degree: at degree 11 of 51 samples SciPy keeps 4 decimals, where Baryon keeps 12.

## Differences from SciPy

- `find_peaks` takes the least value of each condition, not a pair of least and greatest. Choose
  from the result: `peaks[found.prominences <= 0.6]`.
- `csd`, `coherence`, `spectrogram`, `stft` and the peak functions take one signal at a time, without
  `axis=`, and so do `welch` and `periodogram` with a `window` that is not a name. No function takes
  complex values.
- `ShortTimeFFT` is not built: `stft`, `istft` and `spectrogram` do its work. For the complex values
  of `spectrogram(mode="complex")` take `stft`; `mode="phase"` is not built.
- Give the window of `spectrogram` by keyword, `window="hann"`.
- `resample` takes `axis` by keyword, and with a matrix `window` is a name. `resample_poly` with a
  matrix takes `window` as a name and a parameter.
- `resample_poly` pads with a constant, not by `padtype="median"` or `"line"`.
- `lombscargle` has no `normalize="amplitude"`.
- Not built: `cspline2d` and its relatives, `find_peaks_cwt`, `czt`, `zoom_fft`, `envelope`,
  `max_len_seq`, `order_filter` and `vectorstrength`.
