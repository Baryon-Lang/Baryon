# 0115. `signal` follows `scipy.signal`

Status: Accepted
Date: 2026-12-24
Roadmap: 3.36

## Context

SciPy's user guide has a chapter on signal processing, and `scipy.signal` is what a laboratory's
Python opens after NumPy: filters, spectra, peaks. Baryon had its transforms in `fft` and its
image filters in `ndimage`, and nothing for the rest. A module needs a name and a layout before
its first function ships, because every program then depends on them.

[Decision 0040](0040-linear-algebra-and-fft.md) answered the same questions for `linalg` and `fft`,
and `integrate`, `optimize`, `interpolate`, `spatial`, `ndimage`, `special` and `stats` have
followed it since.

## Decision

`signal` follows 0040: the last part of SciPy's module name, SciPy's function names, argument names,
defaults and results, written in Baryon and tested against SciPy.

- **Modules.** `signal` has the functions of `scipy.signal`, and `signal.windows` those of
  `scipy.signal.windows`. Moving a program over is dropping `scipy.` from its imports.
- **Results.** A tuple stays a tuple. SciPy's dict of properties from `find_peaks` is the struct
  `PeakProperties` with the dict's keys as its fields, `found.prominences`.
- **`output="ba"`, `"zpk"` and `"sos"`.** Their results have different types, so each is an
  overload of the design function, chosen when the program compiles. `output` has to be written
  as text in the call.
- **Failures.** A bad argument, such as a band edge above half the sampling rate, is a bug and
  panics with SciPy's message, as shapes do in 0040.
- **Elements.** Signals are `Array[f64, 1]` and images `Array[f64, 2]`. A signal in each row of an
  array is a loop over the rows.
- **SciPy's older forms.** `stft`, `istft` and `spectrogram` are built and `ShortTimeFFT` is not:
  SciPy calls the three functions legacy but keeps them, and they are what programs call.

## Alternatives

- **A name of our own**, such as `filters` or `dsp`. It would avoid Python's own `signal`, which
  handles operating-system signals such as Ctrl-C. But a user of SciPy looks for `signal`, and
  Baryon has no other module of that name. One for the operating system would need another.
- **Filters in `ndimage`, peaks in `stats`.** No new module, and nobody would find them.
- **One type for every filter**, with methods `to_sos()` and `to_zpk()`. Cleaner, and every line of
  SciPy code would need rewriting.

## Consequences

- `signal` becomes a name of the standard library, so a program's own `signal.byn` has to be
  renamed, as for any module.
- The three outputs, one edge or two, and three kinds of window make many short overloads. They are
  kept together, away from the code that does the work.
- What `scipy.signal` has and `signal` lacks is listed in the reference, on
  [Filters](../reference/signal-filters.md) and [Spectra and peaks](../reference/signal-spectra.md).
