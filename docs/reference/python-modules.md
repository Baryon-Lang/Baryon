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

## `string`

Named sets of ASCII characters (roadmap 1.7.114): `ascii_letters`, `ascii_lowercase`,
`ascii_uppercase`, `digits`, `hexdigits`, `octdigits`, `punctuation`, `whitespace` and `printable`,
each a `str`. `capwords(s, sep=None)` gives each word a capital letter.

```python
import string


def main():
    text = "Hello, World!"
    words = "".join([c.copy() for c in text if c not in string.punctuation])
    print(words, string.capwords("the north star"))   # Hello World The North Star
```

`text.isalpha()` and `text.isdigit()` know the letters and digits of every script. A `Template` is
an f-string's work, `f"Dear {name}"`, and a `Formatter` is not provided.

## `functools`

`reduce(function, iterable, initial=None)` combines the values of a list two at a time (roadmap
1.7.116): `function` of the first two, then of that and the third, to the last.

```python
from functools import reduce


def main():
    digits = [1, 9, 6, 9]
    print(reduce(lambda total, digit: total * 10 + digit, digits))   # 1969
    print(reduce(lambda total, word: total + len(word), ["Sun", "Moon"], 0))   # 7
```

With `initial`, the result has its type, which may differ from the values'. Without it, an empty
list panics, where Python raises `TypeError`. `sum`, `max`, `any` and `itertools.accumulate` say
what they do, and are as fast; `reduce` is for the rest. It costs one direct call for each value.

| Python | Baryon | Why |
| --- | --- | --- |
| `@lru_cache`, `@cache` | Keep a `dict` and pass it to the function | A program has no variables that every call shares |
| `partial(f, 2)` | `lambda x: f(2, x)`, written in the call that takes it | A function value holds no arguments |
| `cmp_to_key(f)` | `key=` with a tuple | A key is compared as a value |

## `shutil`

Files and whole folders copied, moved and removed (roadmap 1.7.117):

```python
import shutil


def main() -> Raises[None, OSError]:
    shutil.copytree("runs/2026", "backup/2026")
    shutil.copy2("notes.txt", "backup")          # backup/notes.txt
    shutil.move("report.pdf", "backup/final.pdf")
    shutil.rmtree("runs/old")
```

| Function | What it does |
| --- | --- |
| `copyfile(src, dst)` | Copies the contents of a file to the file `dst` |
| `copy(src, dst)` | Copies a file and who may read, write and run it, to `dst`, or into it when it is a folder |
| `copy2(src, dst)` | As `copy`, and when the file was last read and changed |
| `copytree(src, dst, symlinks=False, dirs_exist_ok=False)` | Copies a folder with everything in it to a new folder `dst`, or adds to one that exists. A symbolic link gives a copy of what it names, or with `symlinks=True` a link to the same |
| `move(src, dst)` | Moves a file or a folder to `dst`, or into it when it is a folder; to another disk, copies, links as links, and then removes |
| `rmtree(path)` | Removes a folder and everything in it, for good. Of a link inside, only the link goes |

A path is a `str` or a [`Path`](files-and-processes.md#paths). Each that makes something gives its
path as a `str`. Each raises [`OSError`](files-and-processes.md#errors-oserror) when the system
refuses, with the `kind` that says why.

| Python | Baryon | Why |
| --- | --- | --- |
| `copytree` goes on past a file it cannot copy, then raises an error listing all | It stops at the first | One error, raised where it happened |
| `copytree(symlinks=True)` and `move` to another disk keep when a link was made | The new link has the time it was made | Few programs read it |
| `copyfile(a, a)` raises `SameFileError` | It raises `OSError`; the file stays as it was | `OSError` is the one error of files |
| `rmtree(path, ignore_errors=True)`, `copytree(ignore=...)` | Not built | Write the `try`, or a loop over `os.listdir` |
| `disk_usage`, `which`, `make_archive`, `unpack_archive`, `get_terminal_size` | Not built | Add them to the roadmap's ideas when a program needs one |

## `glob` and `fnmatch`

`glob` finds the files whose paths match a pattern, and `fnmatch` asks the same of any text
(roadmap 1.7.127):

```python
from fnmatch import fnmatch
from glob import glob


def main():
    for path in sorted(glob("data/*.fits")):            # data/m31.fits, data/m33.fits
        print(path)
    raw = glob("data/**/*.fits", recursive=True)        # in data and every folder below it
    print(len(raw), fnmatch("m31.fits", "m[0-9]?.*"))   # True for the name
```

| In a pattern | Stands for |
| --- | --- |
| `*` | Any characters, or none; in `glob`, within one name of the path |
| `?` | Any one character |
| `[abc]`, `[a-z]` | One of these characters |
| `[!abc]` | One character that is none of these |
| `**` as a whole part, with `recursive=True` | The folder it is in, and everything below it |

| Function | What it gives |
| --- | --- |
| `glob(pathname, recursive=False, include_hidden=False)` | The paths that match, as a `list[str]`; an empty list when none does |
| `iglob(pathname, recursive=False, include_hidden=False)` | The same list |
| `escape(pathname)` | The pattern that matches that very name, for a name with `*`, `?` or `[` in it |
| `fnmatch(name, pat)` | Whether all of `name` matches `pat` |
| `fnmatchcase(name, pat)` | The same |
| `filter(names, pat)` | Copies of those of `names` that match, in their order |

The paths come in the order the system gives, which differs from disk to disk, so write
`sorted(glob(...))` where the order matters. A name that starts with `.` is hidden: a pattern finds
it when it starts with `.` too, or with `include_hidden=True`. A folder that cannot be read counts
as empty, as in Python.

`glob` reads each folder that a pattern reaches once, and with `**` every folder below: a folder of
100,000 files takes about 0.07 s in a `--release` build. A pattern whose only mark is `*` is the
fastest. For the files of a [`Path`](files-and-processes.md#paths), `Path.glob` gives a list of
`Path`s.

| Python | Baryon | Why |
| --- | --- | --- |
| `iglob` gives an iterator | It gives the list | The list of names is made either way |
| `root_dir=`, `dir_fd=` | Not built | Join the folder to the pattern |
| `fnmatch` ignores the case of letters on Windows | It tells `A` from `a` | One answer on every system |
| `fnmatch.translate`, `fnmatch.filterfalse`, `glob.translate` | Not built | Write a [regular expression](regular-expressions.md), or a comprehension with `not fnmatch(...)` |
