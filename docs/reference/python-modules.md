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

## `io`

`BytesIO` is a file that lies in memory. It serves where a file on disk would only be a way station,
such as for [a picture](images.md#opening-a-file) that goes over a network.

```python
from io import BytesIO


def main() -> Raises[None, ValueError]:
    memory = BytesIO()
    memory.write("Tycho ".encode())
    memory.write("Brahe".encode())
    print(len(memory.getvalue()))         # 11
    memory.seek(6)
    print(memory.read().decode())         # Brahe
```

| Call | What it does |
| --- | --- |
| `BytesIO()`, `BytesIO(initial_bytes)` | An empty file, or one that holds a copy of the bytes |
| `write(b)` | Puts bytes at the position, and gives how many |
| `read(size=-1)` | The next `size` bytes, or all the rest |
| `getvalue()` | A copy of all the bytes, wherever the position is |
| `seek(offset, whence=0)`, `tell()` | Moves the position, and gives it |
| `truncate(size=None)` | Cuts the file off after `size` bytes, or at the position |

Bytes are `Array[u8, 1]` where Python has `bytes`. A file in memory needs no `close`; the memory is
given back when it goes out of use, and `with BytesIO() as memory:` works too. A statement can change
the file once: `print(memory.tell(), memory.read())` is an error, so write two statements. Writing
costs a copy of the bytes, and now and then one of the whole file as it grows, about two copies of
each byte in all.

`getbuffer`, `readline` and `StringIO` are not here yet.
