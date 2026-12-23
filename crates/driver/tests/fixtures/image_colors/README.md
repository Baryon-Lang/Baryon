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

## Regenerating

With `mpmath` 1.3 or later installed, run this from this directory:

```sh
python3 record.py
```
