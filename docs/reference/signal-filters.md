# Filters

The `signal` module has the filters of `scipy.signal`, under SciPy's names and with its arguments,
defaults and results (roadmap 3.36), so `from scipy.signal import butter` becomes
`from signal import butter`. This page has their design and use;
[Spectra and peaks](signal-spectra.md) has the rest of the module.

This program takes a 50 Hz hum off a 3 Hz wave, and then prints what another filter lets through:

```python
from math import log10, pi, sin
from signal import butter, freqz, sosfiltfilt


def main():
    rate = 200.0
    times = Array([f64(k) / rate for k in range(400)])
    wave = Array([sin(2.0 * pi * 3.0 * t) for t in times])
    hum = Array([0.5 * sin(2.0 * pi * 50.0 * t) for t in times])
    sos = butter(4, 20.0, "lowpass", output="sos", fs=rate)
    clean = sosfiltfilt(sos, wave + hum)
    print(f"{abs(clean - wave)[50:350].max():.5f}")

    b, a = butter(4, [5.0, 20.0], "bandpass", fs=rate)
    w, h = freqz(b, a, 8, fs=rate)
    for k in range(1, 4):
        print(f"{w[k]:5.1f} Hz {20.0 * log10(abs(h[k])):8.2f} dB")
```

```text
0.00006
 12.5 Hz    -0.00 dB
 25.0 Hz   -12.70 dB
 37.5 Hz   -32.64 dB
```

## Which function

| To | Take |
| --- | --- |
| Smooth a recorded signal, or keep one band of it | `butter(N, Wn, btype, output="sos", fs=rate)`, then `sosfiltfilt(sos, x)`, which runs the filter forward and back so that nothing moves in time |
| Filter as the samples come in | `sosfilt(sos, x, zi=state)`, which returns the state to go on from. `sosfilt_zi(sos)` is the state after a long run of ones |
| Fall off faster than Butterworth's filter | `cheby1`, `cheby2` or `ellip`, which ripple by as many decibels as you allow. `ellip` needs `rs` above `rp` |
| Find the order from what the filter must do | `iirdesign(wp, ws, gpass, gstop)`, or `buttord`, `cheb1ord`, `cheb2ord` and `ellipord` |
| Delay every frequency by the same time | `firwin(numtaps, cutoff)` or `firwin2(numtaps, freq, gain)`, then `lfilter(taps, 1.0, x)`. `kaiserord(ripple, width)` gives the number of coefficients and the `beta` of Kaiser's window, `kaiser_atten(numtaps, width)` the attenuation such a filter reaches, and `kaiser_beta(attenuation)` its `beta` |
| Take out one tone, or pass it alone | `iirnotch(w0, Q, fs=rate)` or `iirpeak`, for a band `w0 / Q` wide around `w0`, and `iircomb(w0, Q, "notch", rate)` for all its multiples too |
| Run a filter given as `b` and `a` | `lfilter(b, a, x)` or `filtfilt(b, a, x)`; `lfilter_zi` and `lfiltic` give a state to start from. A NaN in `x` spoils every later value, but with one number in `a`, as for `firwin`, only the next `len(b)` |
| See what a filter does to each frequency | `freqz(b, a, fs=rate)` or `freqz_sos(sos)`, and `freqs(b, a)` for one of continuous time |
| See how late a filter passes each frequency | `group_delay((b, a), fs=rate)`, in samples. `sosfiltfilt` and `filtfilt` have none |
| Change the form of a filter | `tf2zpk`, `zpk2tf`, `tf2sos`, `zpk2sos`, `sos2tf`, `sos2zpk` |

`Wn` is a band edge in half-cycles a sample, so 1 is the fastest a sampled signal can hold. With
`fs`, the sampling rate, it is in the rate's units instead. A band has two: `[5.0, 20.0]`.

## Many signals at once

`lfilter`, `filtfilt`, `sosfilt` and `sosfiltfilt` take a matrix too, and filter each row. With
`axis=0` they filter each column, as for a table with a row for each time and a column for each
detector:

```python
from random import default_rng
from signal import butter, sosfiltfilt


def main() -> Raises[None, ValueError]:
    detectors = default_rng(1).normal(size=(1000, 4))
    sos = butter(4, 0.1, output="sos")
    smooth = sosfiltfilt(sos, detectors, axis=0)
    print(smooth.shape, smooth.std() < detectors.std())
```

```text
(1000, 4) True
```

`lfilter` with `zi=` then takes and gives a matrix of states, a row for each row of the signals or
with `axis=0` a column for each column. A matrix costs as much as its signals one after
another, and the cores share a large one in `lfilter` and `sosfilt`.

## One tone

A notch takes a hum out and leaves its neighbours, 10 Hz away here, as they were. The higher `Q`,
the narrower the notch and the longer it rings:

```python
from math import pi, sin
from signal import filtfilt, freqz, group_delay, iirnotch


def main():
    rate = 1000.0
    b, a = iirnotch(60.0, 30.0, fs=rate)
    wave = Array([sin(2.0 * pi * 5.0 * f64(k) / rate) for k in range(2000)])
    hum = Array([0.3 * sin(2.0 * pi * 60.0 * f64(k) / rate) for k in range(2000)])
    clean = filtfilt(b, a, wave + hum)
    print(f"{abs(clean - wave)[500:1500].max():.3f}")

    w, h = freqz(b, a, Array([50.0, 60.0, 70.0]), fs=rate)
    print(f"{abs(h[0]):.3f} {abs(h[1]):.3f} {abs(h[2]):.3f}")
    w, delay = group_delay((b, a), Array([5.0, 59.0]), fs=rate)
    print(f"{delay[0]:.2f} {delay[1]:.2f}")
```

```text
0.006
0.996 0.000 0.994
0.09 80.22
```

The delay is what the notch costs: 0.1 samples at 5 Hz, 80 next to the tone.

## Three forms of a filter

`output` is `"ba"`, `"sos"` or `"zpk"`, and is written as text in the call, because the result's
type depends on it.

- `"ba"`, the default, gives `(b, a)`, the coefficients of two polynomials. Above order 8 or so, or
  for a narrow band, their rounding spoils the filter.
- `"sos"` gives second-order sections, a row of six numbers for each two poles. They keep their
  digits at any order, so take them to filter.
- `"zpk"` gives the zeros, the poles and the gain.

## Windows

`signal.windows` has the 23 windows of `scipy.signal.windows`, as `hann(51)` or `kaiser(51, 8.0)`.
`sym=False` gives the periodic window that spectra take. `get_window("hann", 512)` finds one by
name, and `get_window(("kaiser", 8.0), 512)` one with a parameter; the functions that take a
`window` take the same names.

## Accuracy

Designs match SciPy 1.18.1 to 10 digits, and windows and outputs to 11 decimals; the tests compare
about 1,600 lines. What is left is in the last bits of the roots.

## Differences from SciPy

- `lfilter`, `filtfilt`, `sosfilt` and `sosfiltfilt` take one signal or a matrix of them. `sosfilt`
  takes `zi=` for one signal only. Complex signals and arrays of three axes are not built.
- A bad argument panics with the message that SciPy raises.
- `freqz` takes one filter at a time, and the design functions take a `list` of two edges where
  SciPy also takes a tuple.
- `group_delay` gives 0 for a frequency that the filter takes out altogether, where SciPy gives 0 or
  what rounding left. Its first argument is a pair of arrays, or `(taps, 1.0)`.
- Not built: Bessel's filters, `remez` and `firls`.
  [Linear systems](linear-systems.md) says which of the system classes are.
