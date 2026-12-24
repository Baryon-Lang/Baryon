# Searches of a whole box

`minimize` goes down from where you start and stops in the nearest valley. When a function has many,
these four in `optimize` look for the lowest of all, with SciPy's names, results and random numbers.
None can promise it: try a few seeds and compare.

```python
from math import sin, sqrt
from optimize import basinhopping, brute, differential_evolution, dual_annealing


def eggholder(x: Array[f64, 1]) -> f64:
    high = x[1] + 47.0
    return -high * sin(sqrt(abs(x[0] / 2.0 + high))) - x[0] * sin(sqrt(abs(x[0] - high)))


def main() -> Raises[None, ValueError]:
    box = (Array([-512.0, -512.0]), Array([512.0, 512.0]))
    evolved = differential_evolution(eggholder, box, popsize=40, rng=1)
    print(f"{evolved.x[0]:.3f} {evolved.x[1]:.3f} {evolved.fun:.3f}", evolved.nfev)

    annealed = dual_annealing(eggholder, box, rng=1)
    print(f"{annealed.x[0]:.3f} {annealed.x[1]:.3f} {annealed.fun:.3f}", annealed.nfev)

    hopped = basinhopping(eggholder, Array([400.0, 400.0]), T=50.0, stepsize=40.0, rng=1)
    print(f"{hopped.fun:.3f} after {hopped.nit} hops")

    best = brute(eggholder, box, Ns=100)
    print(f"{eggholder(best):.3f} from a grid")
```

```text
512.000 404.232 -959.641 2575
439.481 453.978 -935.338 4058
-1023.631 after 100 hops
-976.911 from a grid
```

The deepest valley is at (512, 404.232). Annealing with this seed ends in another, as SciPy's does,
and `basinhopping`, which has no bounds, finds a deeper one outside the box. All four together take
8 ms in a `--release` build and 0.62 s with SciPy, since nearly all of the time is the function's.

## Which search

| Call | How it looks | Use it |
| --- | --- | --- |
| `differential_evolution(func, bounds)` | Keeps a crowd of points and mixes them | First; it needs no gradient, and can hold variables to whole numbers |
| `dual_annealing(func, bounds)` | One point with jumps that shrink, then L-BFGS-B near the good ones | A smooth function with very many valleys |
| `basinhopping(func, x0)` | Jumps, goes down, and keeps or drops the new valley | Without bounds, when you know how far apart the valleys are |
| `brute(func, ranges)` | Every point of a grid, then Nelder-Mead | One to four variables and a quick function |

`bounds` and `ranges` are a pair of arrays, the least values and the greatest. `args=` holds what
else the function takes. `rng=` is a seed, a whole number; without one each run differs.

`differential_evolution` gives an `EvolutionResult` and `dual_annealing` an `AnnealingResult`. Both
have the lowest point in `x`, its value in `fun`, the function's calls in `nfev`, the rounds in `nit`,
and `success` and `message`, which say how the search ended.

## Settings that matter

- `differential_evolution`: more points (`popsize`, for each variable) and a wider step (`mutation`)
  look around more and take longer. `integrality=Array([1, 0])` holds the first variable to whole
  numbers, `x0` is a point to begin with, and `strategy` names SciPy's twelve ways to mix. It has
  settled when `success` is True.
- `dual_annealing` always runs `maxiter` rounds, each with two calls for every variable. Lower it
  for a slow function, or set `maxfun`.
- `basinhopping`: set `T` near the usual difference in value between valleys and `stepsize` near the
  distance between them. `method=` names how each hop goes down: `"BFGS"`, `"CG"`, `"L-BFGS-B"` or
  `"Nelder-Mead"`.

## Accuracy

With the same seed the four take SciPy 1.18.1's steps. The tests run 40 searches: every count of
rounds and calls of `differential_evolution` and `dual_annealing` is the same, the points agree to 3
decimals and the values to 6. After a very long search, or on another processor, a last digit can
send a search elsewhere, as it can in SciPy.

## Differences from SciPy

- `bounds` and `ranges` are a pair of arrays, not a list of pairs
  ([decision 0071](../decisions/0071-optimize-api.md)); `brute` takes no slices, so every variable
  has `Ns` values.
- `rng` is a seed and not a `Generator`. `seed=` is not taken.
- `differential_evolution` has no `constraints`, `callback`, `disp`, `updating`, `workers` or
  `vectorized`, and `mutation` is a pair; equal numbers are one fixed step. Add a large value to the
  function where a constraint is broken.
- `dual_annealing` has no `minimizer_kwargs` or `callback`, and its `message` is a text and not a
  list.
- `basinhopping` takes `args=` and `method=` in place of `minimizer_kwargs`, and has no `take_step`,
  `accept_test` or `callback`. Its result has the last search's fields only where they are listed in
  `HoppingResult`.
- `brute` returns the point alone, always as an array, without `full_output` or `workers`. `finish`
  is True or False.
- Not built: `shgo` and `direct`.
