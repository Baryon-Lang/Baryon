# Quasi-random points

Random points leave gaps and lumps. The points of `stats.qmc` are chosen to fill a cube evenly,
which makes the mean of a function over them far more exact for the same number of points: this is
quasi-Monte Carlo integration. The module has the names, arguments and points of `scipy.stats.qmc`,
so `from scipy.stats.qmc import Sobol` becomes `from stats.qmc import Sobol`.

## An integral in six dimensions

How far apart are two stars, on average, when each may be anywhere in a cube? The answer is an
integral over the three coordinates of both, six dimensions in all. A grid of 100 places along each
would need a million million points. Here it is over points of Sobol's sequence, beside the same
number of random points:

```python
from math import log, pi, sqrt
from random import default_rng
from stats.qmc import Sobol


def mean_distance(points: Array[f64, 2]) -> f64:
    """The mean distance between two stars, each anywhere in a cube of side 1. A point of six
    dimensions holds the places of both."""
    total = 0.0
    n = points.shape[0]
    for i in range(n):
        x = points[i, 0] - points[i, 3]
        y = points[i, 1] - points[i, 4]
        z = points[i, 2] - points[i, 5]
        total += sqrt(x * x + y * y + z * z)
    return total / n


def main() -> Raises[None, ValueError]:
    # The integral can be worked out by hand, so the error is known.
    exact = (4.0 + 17.0 * sqrt(2.0) - 6.0 * sqrt(3.0) + 21.0 * log(1.0 + sqrt(2.0))) / 105.0
    exact += (42.0 * log(2.0 + sqrt(3.0)) - 7.0 * pi) / 105.0
    print(f"exact {exact:.8f}")
    for m in [8, 12, 16, 20]:
        n = 2**m
        even = mean_distance(Sobol(6, rng=1).random_base2(m))
        random = mean_distance(default_rng(1).random((n, 6)))
        print(f"{n:>8} points: Sobol off by {even - exact:9.1e}, random by {random - exact:9.1e}")
```

```text
exact 0.66170718
     256 points: Sobol off by  -1.3e-03, random by  -1.2e-03
    4096 points: Sobol off by   2.3e-04, random by  -6.5e-03
   65536 points: Sobol off by  -4.2e-05, random by  -4.2e-04
 1048576 points: Sobol off by   4.5e-07, random by   1.7e-04
```

The error of random points falls with the square root of their number: a hundred times the points
for one more digit. Over 20 seeds the typical error with 65,536 points is 7e-4 for random points,
4e-5 for Halton's and 2.5e-5 for Sobol's, which random points would need 50 million for.

Each seed of `rng` gives another set of points that is as even. The spread of the answers for a few
seeds says how exact their mean is:
[`integrate.qmc_quad`](integration.md#qmc_quad-integrals-in-many-dimensions) does that for you.

## Which points to take

| Class | Points | Take it for |
| --- | --- | --- |
| `Sobol(d, scramble, bits, rng)` | Sobol's sequence, up to 1,024 dimensions | Integrals, with 256, 512, 1,024 or another power of 2 points: `random_base2(m)` makes 2 to the `m` |
| `Halton(d, scramble, rng)` | Halton's sequence, in any number of dimensions | Integrals, where the number of points is not known beforehand or not a power of 2 |
| `LatinHypercube(d, scramble, strength, rng)` | One point in every slice of every dimension | Choosing the settings of a few costly runs of a simulation; with `strength=2` every pair of dimensions is even too, for the square of a prime number of points |

Each is made once and then gives points with `random(n)`, a matrix with a row for each point and
every coordinate between 0 and 1:

```python
from stats.qmc import LatinHypercube, discrepancy, scale


def main() -> Raises[None, ValueError]:
    # Five runs of a simulation: a mass from 0.5 to 2 suns and a speed from 10 to 300 km/s.
    runs = LatinHypercube(2, rng=3).random(5)
    print(discrepancy(runs))
    print(scale(runs, Array([0.5, 10.0]), Array([2.0, 300.0])).round(2))
```

```text
0.01704679203373849
[[  1.84  46.04]
 [  0.53  90.2 ]
 [  1.03 219.9 ]
 [  1.31 270.16]
 [  1.49 134.03]]
```

- `random(n)` of `Sobol` and `Halton` goes on where the last call stopped, and `num_generated`
  counts the points. `fast_forward(n)` skips some, and `reset()` starts again with the same points.
  Two programs can share one sequence: the second skips what the first takes.
- `scramble=False` gives the sequences as they were first published. They start at 0, where many
  functions are not finite, and give no second set of points to compare with.
- `integers(low, u_bounds=high, n=n)` gives whole numbers, and with `endpoint=True` `high` may come.
- `scale(points, low, high)` moves points into a box, and with `reverse=True` back into the cube.
  The bounds are an array with one for each dimension, or a number for all.
- `discrepancy(points, method)` is a measure of how uneven the points are, to compare sets of the
  same size: `"CD"`, `"WD"`, `"MD"` or `"L2-star"`. It compares every two points, 2 million pairs in
  8 ms on one core.

## Cost

Points are made on every core, and are the same on any number of them. On one core of a 2.1 GHz
Xeon, 262,144 points of six dimensions take:

| | Baryon | SciPy 1.18.1 |
| --- | ---: | ---: |
| `Sobol` | 5 ms | 7 ms |
| `Halton` | 19 ms | 162 ms |
| `LatinHypercube` | 55 ms | 56 ms |

Draws of sixteen points take 1, 14 and 1 microseconds, and 2, 19 and 18 in SciPy.

## Differences from SciPy

- A seed gives SciPy's points to the last bit. `rng` is a seed and not a `Generator`. Without one
  the points differ from run to run.
- `Sobol` has 1,024 dimensions, where SciPy has 21,201, and up to 62 `bits` of SciPy's 64. It does
  not warn where the first `n` is not a power of 2.
- `integers` takes one pair of bounds for all dimensions.
- `discrepancy` adds each pair of points once and in groups, so for many points its last digits are
  nearer to the true ones: for 2,048 points nine digits are right, and eight of SciPy's.
- Not built: `optimization=`, `PoissonDisk`, `MultivariateNormalQMC`, `MultinomialQMC`,
  `update_discrepancy` and `geometric_discrepancy`.