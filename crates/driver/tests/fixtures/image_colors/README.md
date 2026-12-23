# Colour conversions

The files [`../../build/image_colors.rs`](../../build/image_colors.rs) reads (roadmap 4.8.2.1).

| File | What it is |
| --- | --- |
| `colors.txt` | 1,457 conversions and colour differences: a kind, the numbers given, `=`, and the numbers wanted |
| `check.byn` | The program that compares the library with them, and takes each result back |
| `record.py` | The script that writes `colors.txt` from the standards, to 40 digits |

The script works from the standards' chromaticities and formulas, and shares no code with the
library. Its CIEDE2000 values also agree with `scikit-image` 0.26 and `colour-science` 0.4.7 to
4e-14, checked by hand when they were recorded.

## How near

Everything is held to 1e-14, as a fraction of 1 or of the value where that is larger, except the
way back through the sRGB curve. The largest errors on Linux, in this list and in one of 3,030
random colours and 6,007 pairs made the same way:

| Kind | From the reference | After coming back |
| --- | --- | --- |
| `linear` and `encoded`, the sRGB curve | 5.7e-16 | 3.0e-8 and 4.5e-16 |
| `xyz`, `rgb`, `d50`, `d65` | 4.4e-16 | 7.1e-16 |
| `lab65`, `lab50` | 2.4e-15 | 3.6e-15 |
| `lch`, and `polar`, its inverse | 2.9e-16 | 7.5e-16 of the chroma |
| `hsv`, `hsl`, `cmyk` | 4.4e-16 | 1.3e-15 |
| `difference`, CIEDE2000 | 1.4e-15 | |

The curve's 3.0e-8 is the gap between the standard's two pieces, and has a bound of 4e-8. Lab is
measured against the white the program gives, in `f64`: the last digit of the white moves a* by up
to 5e-14, whatever the method.

## Regenerating

With `mpmath` 1.3 or later installed, run this from this directory:

```sh
python3 record.py
```
