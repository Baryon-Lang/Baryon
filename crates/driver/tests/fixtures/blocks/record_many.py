"""Records `many.txt`, what `many.byn` prints, with NumPy 2.5 and AstroPy 8.0.3:
`python3 record_many.py > many.txt` (roadmap 4.2.9.11)."""

import warnings

import numpy as np
from astropy.stats import histogram as fitted
from astropy.visualization import HistEqStretch

warnings.simplefilter("ignore")
i = np.arange(300000)
x = (i * 7919 % 100003).astype(float) * (i * 31 % 1009).astype(float) * 1e-6
weights = (i % 97) * 0.01
print(*np.histogram(x, 6))
print(np.histogram(x, 5, range=(10.0, 20.0))[0])
print(np.histogram(x, np.array([0.0, 1.0, 1.0, 10.0, 50.0, 90.0]))[0])
print(np.histogram(x, 3, weights=weights)[0])
print(np.histogram(x, 40000)[0][:8])
for rule in ["scott", "freedman"]:
    counts, edges = fitted(x, rule)
    print(rule, len(counts), counts[:5], edges[1])
x[250000] = np.nan
print(fitted(x, np.array([0.0, 1.0, 10.0]))[0], fitted(x, np.array([0.0, np.nan, 10.0]))[0])
print(HistEqStretch(x)(np.array([-0.5, 0.0, 0.001, 0.25, 0.5, 0.99, 1.0, 2.0])))
