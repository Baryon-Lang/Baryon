# Python's everyday modules

The modules of Python's standard library that short programs use most, with Python's names. Each
gives what Python gives, digit for digit, but where its section says otherwise. A name a module does
not have yet is a compile error that says so, never a different answer.

Python has chapters of their own for some:
[`collections`](collection-types.md#counting-with-counter),
[`csv`](csv-files.md#rows-as-text-the-csv-module), [`re`](regular-expressions.md), [`os` and
`sys`](files-and-processes.md), [`subprocess`](subprocess.md), [`time`](time.md),
[`argparse`](command-line-tools.md) and [`hashlib`](hashlib.md).

A program that imports none of these modules is compiled exactly as if they did not exist.

## `itertools`

Loops over choices, products and runs of values (roadmap 1.7.111):

```python
import itertools


def main():
    for a, b in itertools.combinations(["Vega", "Altair", "Deneb"], 2):
        print(a, b)                                       # Vega Altair, then two more
    print(list(itertools.product([0, 1], repeat=2)))      # [(0, 0), (0, 1), (1, 0), (1, 1)]
    print(list(itertools.pairwise([1, 4, 9])))            # [(1, 4), (4, 9)]
    print(itertools.accumulate([1, 2, 3]))                # [1, 3, 6]
    for parity, run in itertools.groupby([2, 4, 5, 8], key=lambda n: n % 2):
        print(parity, run)                                # 0 [2, 4], 1 [5], 0 [8]
```

| Function | What it gives |
| --- | --- |
| `combinations(xs, r)`, `combinations_with_replacement(xs, r)` | Every choice of `r` items in the order of `xs`, without and with an item chosen again |
| `permutations(xs, r=None)` | Every order of every `r` items, or of all of them |
| `product(xs, ys)`, `product(xs, ys, zs)`, `product(xs, repeat=r)` | Every pair, triple, or run of `r` items |
| `count(start=0, step=1)`, `cycle(xs)`, `repeat(x, times=None)` | Values without end, or `x` that many times |
| `chain(xs, ys, ...)` | The items of two, three or four lists, one list after another |
| `accumulate(xs)`, `accumulate(xs, f)`, with `initial=` | The running sums, or the running results of `f` |
| `pairwise(xs)`, `batched(xs, n)` | Each item with the next; lists of `n` items |
| `islice(xs, stop)`, `islice(xs, start, stop, step)` | A part of `xs`; of an open file, its next `stop` lines |
| `takewhile(f, xs)`, `dropwhile(f, xs)`, `filterfalse(f, xs)`, `compress(xs, flags)` | The items a test or a list of `bool`s keeps |
| `starmap(f, pairs)` | `f(a, b)` of each pair |
| `zip_longest(xs, ys)`, with `fillvalue=` | Pairs to the end of the longer list, with `None` or the fill value |
| `groupby(xs)`, `groupby(xs, key=f)` | Each run of equal items, or of equal keys, as a key and a list |

- **What they take.** A list, and whatever `list` makes one of: a `range`, a `str`, an array, a
  tuple, a `dict` and its views, `zip` and `enumerate`.
- **Tuples or lists.** A choice is a tuple, as in Python, when its length is written out as `1`,
  `2`, `3` or `4`, since a tuple's length is part of its type. For any other length, a variable
  included, it is a list with the same items.
- **Memory.** `product`, `combinations`, `combinations_with_replacement`, `permutations`, `count`,
  `cycle` and `repeat` make one value at a time, however many there are. The others give a new list
  at once, where Python's give an iterator: loops read the same, and a list has a length and
  prints as one.
- **Copies.** Each value given is a copy, so the lists stay usable.

### Differences from Python

| Python | Baryon | Why |
| --- | --- | --- |
| `product` of four or more iterables, `chain` of five or more, `zip_longest` of three or more | A compile error; nest two calls | Each needs a tuple type of its own |
| `chain.from_iterable(xss)` | `[x for xs in xss for x in xs]` | A function has no methods |
| `starmap` of longer tuples | Pairs only | As above |
| `islice(count(), 5)`, a slice of an endless iterator | `[start + i * step for i in range(5)]` | `islice` takes a list |
| `tee(xs)` | Not provided | A list can be read twice |

## `heapq`

A list kept so that its smallest item is always the first (roadmap 1.7.132): the waiting list of a
simulation of events or of a search for the shortest way.

```python
from heapq import heappop, heappush


def main():
    events: list[tuple[f64, str]] = []
    heappush(events, (4.5, "close the dome"))
    heappush(events, (0.5, "take a flat"))
    heappush(events, (2.0, "point at M 31"))
    while len(events) > 0:
        time, action = heappop(events)
        print(time, action)
```

| Function | What it does |
| --- | --- |
| `heappush(heap, item)`, `heappop(heap)` | Adds an item; takes out the smallest one |
| `heapify(xs)` | Puts a list in the order of a heap, where it lies |
| `heappushpop(heap, item)`, `heapreplace(heap, item)` | Adds one and takes one out in one step, in that order or the other |
| `nsmallest(n, xs)`, `nlargest(n, xs)`, with `key=` | The first `n` of the sorted list, or of the list sorted from the largest |

- **What it holds.** Any type that `<` orders: numbers, texts, tuples of them, or a struct with
  `__lt__`. A type without an order is a compile error at the call.
- **Cost.** Adding an item and taking one out each take about `log2(n)` steps. An item is moved in
  and out, never copied. A million numbers go in and come out in 0.15 s, where Python takes 1.3 s.
- **An empty heap** stops the program, where Python raises `IndexError`: test `len(heap) > 0`.
- `merge` is not provided: `sorted(xs + ys)` gives the same values as a list.

## `bisect`

Where a value belongs in a sorted list, found by halving (roadmap 1.7.132):

```python
from bisect import bisect, insort


def main():
    limits = [60, 70, 80, 90]
    for score in [33, 77, 90]:
        print("FDCBA"[bisect(limits, score)])       # F, C, A
    magnitudes = [0.03, 1.25]
    insort(magnitudes, 0.76)
    print(magnitudes)                               # [0.03, 0.76, 1.25]
```

| Function | What it gives |
| --- | --- |
| `bisect_left(xs, x)` | The first place for `x`, before any item equal to it |
| `bisect_right(xs, x)`, `bisect(xs, x)` | The last place for `x`, after any item equal to it |
| `insort_left(xs, x)`, `insort_right(xs, x)`, `insort(xs, x)` | Nothing; puts `x` in that place |

The first three take `lo` and `hi`, the part of the list to search, and all take `key=`, a function of
an item: `x` is then a key for `bisect`, and an item for `insort`, as in Python. `insort` takes no `lo`
and `hi`. The items are of any type that `<` orders, as for `heapq`.
