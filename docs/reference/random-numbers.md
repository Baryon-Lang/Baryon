# Random numbers

The `random` module has two generators, and both give NumPy's numbers for a seed
([decision 0028](../decisions/0028-philox-random-numbers.md)):

| Generator | Use it for |
| --- | --- |
| [`default_rng(seed)`](#default_rng) | Every program that draws numbers one after another: noise, samples, picks and orders. It draws what NumPy's `np.random.default_rng(seed)` draws |
| [`Philox(seed, stream=k)`](#philox) | A [`prange` loop](parallel-loops.md#random-numbers): each chunk makes a stream of its own, so the result is the same on any number of cores |

There is no generator behind the scenes, as Python's `random.random()` has: a program makes one with
its seed, and passes it to the functions that draw from it.

## `default_rng`

```python
from random import Generator, default_rng


def noisy(rng: InOut[Generator], image: Array[f64, 2]) -> Raises[Array[f64, 2], ValueError]:
    """`image` with normal noise of standard deviation 2."""
    return image + rng.normal(0.0, 2.0, size=(image.shape[0], image.shape[1]))


def main() -> Raises[None, ValueError]:
    rng = default_rng(42)
    print(rng.random(), rng.integers(1, 7, size=5))
    print(noisy(rng, Array.zeros((2, 3))))
```

It prints what the same calls print in Python with NumPy:

```text
0.7739560485559633 [4 3 3 6 1]
[[-3.90207038 -2.60435901  0.25568081]
 [-0.63248518 -0.03360232 -1.70608786]]
```

- `default_rng(seed)` takes an `int` of 0 or more, or a list of them, as `default_rng([run, chip])`.
  A negative one is a `ValueError`. A seed past an `int`'s range is the list of its 32-bit words,
  the lowest first: NumPy's `default_rng(2**64 + 5)` is `default_rng([5, 0, 1])`.
- `default_rng()`, or `default_rng(None)`, takes its seed from the operating system, so every run
  draws other numbers and no run can be repeated.
- Each draw changes the generator, so it is a variable or an `InOut[Generator]` parameter. It moves
  and never copies, since two copies would draw the same numbers.
- One statement may draw from a generator once, or several times as here in one `print`, where the
  draws come in the order written.

The methods, with NumPy's names, defaults and order of arguments:

| Method | Draws |
| --- | --- |
| `random(size)` | A number from 0 up to 1 |
| `uniform(low=0.0, high=1.0, size)` | A number from `low` up to `high` |
| `standard_normal(size)`, `normal(loc=0.0, scale=1.0, size)` | The normal distribution of mean `loc` and standard deviation `scale` |
| `standard_exponential(size)`, `exponential(scale=1.0, size)` | The exponential distribution of mean `scale` |
| `poisson(lam=1.0, size)` | An `int` of the Poisson distribution of mean `lam` |
| `poisson(image)` | One `int` for each mean in an array of rank 1 or 2: photon counts from the counts expected |
| `integers(low, high, size, endpoint=False)` | An `int` from `low` up to but not `high`, or from 0 up to but not `low` where `high` is left out; `endpoint=True` takes the upper end too |
| `permutation(n)`, `permutation(x)` | The numbers from 0 to `n - 1`, or a copy of the rank-1 array `x`, in a random order |
| `shuffle(x)` | Nothing: puts the rank-1 array `x` in a random order in place |
| `choice(a, size, replace=True, p=None, shuffle=True)` | Elements of the rank-1 array `a`, or numbers from 0 to `a - 1`; each once at most with `replace=False`, and as likely as the array `p` says. `choice(n)` gives one `int` |

`size` is a whole number for an array, or a tuple of two or three for a grid or a cube. Without it a
method gives one number. A bad argument, such as a negative `scale`, is a `ValueError` with NumPy's
message.

### How close to NumPy

The numbers are NumPy 2.5's bit for bit, for single numbers and arrays, whatever the order of the
calls: 60 million draws of `random`, `standard_normal` and `standard_exponential` and 4 million of
`poisson` were compared, with none different. The generator is PCG64, seeded through NumPy's
`SeedSequence`, and the normal and exponential numbers come from NumPy's ziggurat tables.

One normal draw in 3,800 and one exponential draw in 2,200 lies in the tail, where NumPy calls the
system's `log1p`, and so does Baryon. The last digit of such a number can differ from one system
to another, in Baryon as in NumPy: about one draw in a million does.
A Poisson number of a mean near 10^18 can differ from NumPy's: there the last digit of a logarithm
alone decides whether a draw is taken.

What differs from NumPy:

- `integers` gives `int`s only, and the other methods `f64`s only: there is no `dtype=` or `out=`.
- `loc`, `scale`, `low`, `high` and the ends of `integers` are single numbers, not arrays. For
  noise that differs from pixel to pixel, write `image + sigma * rng.standard_normal(size=shape)`.
- `size` has at most three dimensions, and a negative one stops the program, as in `Array.zeros`.
- `uniform` over a range that is not finite is a `ValueError`; NumPy raises `OverflowError`.
- Lists are not taken by `choice`, `permutation` and `shuffle`, and arrays only of rank 1.

The other distributions, such as `gamma` and `binomial`, are not built yet.

Cost of one number of an array of 20 million, on one core (release build, Linux, x86-64, NumPy
2.5.5, the best of five runs):

| Call | NumPy | Baryon |
| --- | --- | --- |
| `random` | 3.4 ns | 3.1 ns |
| `standard_normal` | 13.5 ns | 12.5 ns |
| `standard_exponential` | 5.9 ns | 6.3 ns |
| `integers(0, 6)` | 4.1 ns | 2.7 ns |
| `integers(0, 10**12)` | 3.8 ns | 3.0 ns |
| `poisson(lam)`, `lam` from 0.5 to 1,000 | 22 to 49 ns | 13 to 53 ns |

Making a generator fills 12 KiB of tables, so make one and pass it on, not one for each draw.

## `Philox`

`random.Philox` is a counter-based generator: the numbers of stream `k` of a seed are a fixed
function of the seed, `k` and how many came before, so a run is reproducible and parallel streams
never share state.

- `Philox(seed, stream=0)` makes a generator. `seed` and `stream` are `int`s; a negative one
  panics.
- `generator.uniform()` draws the next `f64` in `[0, 1)`. It changes the generator, so
  `generator` must be a variable or an `InOut` parameter.
- `Philox` is also the generator's type, so a function takes one as
  `def walk(generator: InOut[Philox]) -> f64:`, or `random.Philox` after `import random`.

A `Philox` moves; it is not a copy type, so two values can never draw the same numbers by
accident. Give each `prange` chunk its own stream, as the
[Monte Carlo example](../examples/monte_carlo_pi.byn) does:

```python
from random import Philox


def mean_of_draws(seed: int, n: int) -> f64:
    generator = Philox(seed, stream=0)
    total = 0.0
    for _ in range(n):
        total += generator.uniform()
    return total / n
```

The numbers are NumPy's, bit for bit: `Philox(seed, stream=k)` draws what
`numpy.random.Generator(numpy.random.Philox(key=seed).jumped(k)).random()` draws. NumPy's
`Philox(seed)` without `key=` hashes the seed first, so it draws different numbers. `uniform()` is
its only method: scale it for another range.
