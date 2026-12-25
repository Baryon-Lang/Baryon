# Cosine transforms, lengths and shifts

This page has what the `fft` module takes from `scipy.fft` beside the plain transforms on
[Linear algebra and FFT](linear-algebra.md#fft): the length and scale of a transform, the cosine and
sine transforms, and the order of frequencies. The names, arguments and results are SciPy's.

```python
from fft import dct, fft, fftfreq, fftshift, idct, next_fast_len
from math import cos, exp


def main():
    x = Array([1.0, 2.0, 1.0, -1.0, 1.5])
    y = fft(x)
    print(f"{y[0]:.3f} {y[1]:.3f}")
    print(next_fast_len(4099), len(fft(x, n=8)))
    print(fftshift(fftfreq(5, 0.2)))

    # A smooth signal is nearly all in its first cosines: half of them are enough.
    n = 100
    signal = Array([exp(-3.0 * k / n) * cos(100.0 * (k / n) ** 2) for k in range(n)])
    waves = dct(signal, norm="ortho")
    waves[50:] = 0.0
    error = signal - idct(waves, norm="ortho")
    print(f"{abs(error).max():.4f}")
```

```text
4.500+0.000j 2.082-1.651j
4116 8
[-2. -1.  0.  1.  2.]
0.0830
```

## The length and scale of a transform

`fft`, `ifft`, `rfft` and `irfft` take `n`, which cuts the signal or adds zeros at its end, and
`norm`:

| `norm` | Forward | Back |
| --- | --- | --- |
| `"backward"`, the default | Not scaled | Divided by n |
| `"ortho"` | Divided by √n | Divided by √n |
| `"forward"` | Divided by n | Not scaled |

`fft`, `ifft`, `fft2`, `ifft2`, `fftn` and `ifftn` take real numbers as well as complex ones.
`next_fast_len(n)` is the next length whose transform is quick, and `prev_fast_len(n)` the last one
before; a length with a large prime factor takes about six times as long.

## The transforms of a matrix

`fft(a)` and `ifft(a)` of a matrix transform each row, and `axis=0` each column, which suits many
signals of one length. A call for each row takes a tenth to a half longer. `fft2` and its relations transform both ways, and take `s`, the shape to cut the
matrix to or fill with zeros, and `norm`:

```python
from fft import fft, fft2, fftshift, ifft2


def main():
    signals = Array([[1.0, 2.0, 1.0, 0.0], [0.0, 1.0, 0.0, -1.0]])
    print(abs(fft(signals)))
    print(fft(signals, axis=0)[1, :])
    spectrum = fft2(signals, s=(4, 4), norm="ortho")
    print(f"{spectrum[0, 0]:.2f}", ifft2(spectrum, norm="ortho").shape)
    print(fftshift(signals, axes=1))
```

```text
[[4. 2. 0. 2.]
 [0. 2. 0. 2.]]
[1.+0.j 1.+0.j 1.+0.j 1.+0.j]
1.00+0.00j (4, 4)
[[ 1.  0.  1.  2.]
 [ 0. -1.  0.  1.]]
```

`axes` of the two-dimensional transforms is `(-2, -1)`; `(1, 0)` gives the lengths of `s` in the
other order, and makes `rfft2` keep half of the rows, not of the columns.

`fft`, `ifft`, `fft2` and `ifft2` hold one matrix of the size of the result while they run, and
give the bits of the transforms of the rows and columns taken one by one. Times in milliseconds on a
2.3 GHz Xeon, for square matrices of complex numbers, against SciPy 1.18.1:

| Call | Side | One core | Four cores | SciPy, one core | SciPy, `workers=4` |
| --- | ---: | ---: | ---: | ---: | ---: |
| `fft(a)` | 1,024 | 7.9 | 4.2 | 5.7 | 4.9 |
| `fft(a, axis=0)` | 1,024 | 7.9 | 3.4 | 9.0 | 8.8 |
| `fft2(a)` | 1,024 | 14.2 | 6.0 | 11.3 | 11.3 |
| `fft(a)` | 2,048 | 40 | 23 | 32 | 30 |
| `fft(a, axis=0)` | 2,048 | 47 | 25 | 63 | 65 |
| `fft2(a)` | 2,048 | 78 | 33 | 73 | 74 |

## Cosine and sine transforms

`dct(x)` writes a signal as a sum of cosines and `dst(x)` as a sum of sines, with real numbers
throughout. `idct` and `idst` undo them, called with the same `type` and `norm`. With `norm="ortho"`
the sum of squares stays the same, as for MATLAB's `dct`. The types, for `n` values:

| `type` | `dct(x)[k]` | `dst(x)[k]` |
| --- | --- | --- |
| 1 | `x[0] + (-1)**k * x[n-1] + 2 * sum(x[j] * cos(π k j / (n - 1)))` | `2 * sum(x[j] * sin(π (k + 1) (j + 1) / (n + 1)))` |
| 2, the default | `2 * sum(x[j] * cos(π k (2 j + 1) / 2 n))` | `2 * sum(x[j] * sin(π (k + 1) (2 j + 1) / 2 n))` |
| 3 | `x[0] + 2 * sum(x[j] * cos(π (2 k + 1) j / 2 n))` | `(-1)**k * x[n-1] + 2 * sum(x[j] * sin(π (2 k + 1) (j + 1) / 2 n))` |
| 4 | `2 * sum(x[j] * cos(π (2 k + 1) (2 j + 1) / 4 n))` | `2 * sum(x[j] * sin(π (2 k + 1) (2 j + 1) / 4 n))` |

The sums leave out the terms written on their own. Type 3 undoes type 2 but for the factor `2 n`,
which is why `idct` is the safer way back.

For a matrix, `dct(a)` transforms each row and `dct(a, axis=0)` each column; `dctn`, `idctn`, `dstn`
and `idstn` transform both, as JPEG does to a picture's blocks. One transform costs what a complex
Fourier transform of `2 * n` points does.

## The order of frequencies

A transform gives the frequencies from 0 up, then the negative ones. `fftshift` puts 0 in the
middle, for a plot or a picture, and `ifftshift` puts it back; the two differ for an odd length.
Both take a vector or a matrix, and `axes=` moves one axis of a matrix alone, as after an `fft` of
each row.

## Accuracy

The tests compare 465 transforms with SciPy 1.18.1, of every type, scale and length from 2 to 30, to
11 decimals, and 2,200 numbers from transforms of matrices, along each axis and both.

## Differences from SciPy

- `rfft` and `irfft` take a vector, and `fftn` and `ifftn` have the default scale and every axis
  alone. `axes=` of a shift is one axis, not a tuple.
- `dct` and the rest have no `axes=`, `overwrite_x=`, `workers=` or `orthogonalize=`.
- Not built: `rfftn`, `irfftn`, `hfft`, `ihfft`, `fht`, and `set_workers`; long transforms use every
  core by themselves.
