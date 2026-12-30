# Statistics without the NaNs, recorded from NumPy

`nan.txt` is what NumPy 2.5.5 prints for the program `nan.byn`: medians of a stack of images, the
statistics that leave out the NaNs of one, two and three dimensions, whole and along each axis, and
several percentiles at once. [`../../build/stats_nan.rs`](../../build/stats_nan.rs) compares the
program's output with it (roadmap 4.2.19.31). `large.txt` is the same for `large.byn`, whose arrays
are large enough to be shared among the cores (roadmap 4.2.19.41).
`extremes.byn` has no recorded output: it compares `nanmin` and `nanmax` with a plain loop itself
(roadmap 4.2.19.42). To record one again, run this in
this directory with the program's name as its argument:

```text
import sys

import numpy as np


class Array:
    """Baryon's names for making arrays."""

    zeros = staticmethod(np.zeros)

    def __new__(cls, values):
        return np.array(values)

    def __class_getitem__(cls, element_and_rank):
        return cls


names = "isnan median nanmax nanmean nanmedian nanmin nanpercentile nanstd nansum percentile".split()
scope = {"Array": Array, "f64": float, "nan": np.nan, "inf": np.inf}
scope.update({name: getattr(np, name) for name in names})
source = open(sys.argv[1]).read()
exec(source[source.index("def "):] + "\nmain()", scope)
```
