# Statistics without the NaNs, recorded from NumPy

`nan.txt` is what NumPy 2.5.5 prints for the program `nan.byn`: medians of a stack of images, the
statistics that leave out the NaNs of one, two and three dimensions, whole and along each axis, and
several percentiles at once. [`../../build/stats_nan.rs`](../../build/stats_nan.rs) compares the
program's output with it (roadmap 4.2.19.31). To record it again, run this in this directory:

```text
import numpy as np


class Array:
    """Baryon's names for making arrays."""

    zeros = staticmethod(np.zeros)

    def __new__(cls, values):
        return np.array(values)


names = "median nanmax nanmean nanmedian nanmin nanpercentile nanstd nansum percentile".split()
scope = {"Array": Array, "nan": np.nan, "inf": np.inf, **{name: getattr(np, name) for name in names}}
source = open("nan.byn").read()
exec(source[source.index("def main"):] + "\nmain()", scope)
```
