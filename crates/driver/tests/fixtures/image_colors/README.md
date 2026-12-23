# Colour conversions

The files [`../../build/image_colors.rs`](../../build/image_colors.rs) reads (roadmap 4.8.2.1).

| File | What it is |
| --- | --- |
| `colors.txt` | 1,347 conversions and colour differences: a kind, the numbers given, `=`, and the numbers wanted |
| `check.byn` | The program that compares the library with them, and takes each result back |
| `record.py` | The script that writes `colors.txt` from the standards, to 40 digits |

The script works from the standards' chromaticities and formulas, and shares no code with the
library. Its CIEDE2000 values also agree with `scikit-image` 0.26 and `colour-science` 0.4.7 to
4e-14, checked by hand when they were recorded.

## How near

The largest error on Linux, as a fraction of 1 or of the value where that is larger:

| Kind | From the reference | After coming back | Bound |
| --- | --- | --- | --- |
| The sRGB curve, to light (`linear`) | 3.8e-16 | 3.0e-8 | 1e-14, and 4e-8 back |
| The sRGB curve, from light (`encoded`) | 2.3e-16 | 4.5e-16 | 1e-14, and 4e-8 back |
| `xyz`, `rgb`, `d50`, `d65` | 4.2e-16 | 4.5e-16 | 1e-14 |
| `hsv`, `hsl`, `cmyk` | 3.9e-16 | 6.7e-16 | 1e-14 |
| `lab65`, `lab50` | 7.3e-14 | 1.3e-15 | 1e-13 |
| `lch` | 2.2e-16 | 1.9e-14 | 1e-13 |
| `difference` (CIEDE2000) | 2.9e-14 | | 1e-13 |

Lab's a* is 500 times the difference of two cube roots near 1, so the last bit of X or Y moves it by
about 5e-14: no `f64` method comes nearer. The curve's 3.0e-8 is the gap between the standard's two
pieces.

## Regenerating

With `mpmath` 1.3 or later installed, run this from this directory:

```sh
python3 record.py
```
