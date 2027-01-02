# Python's everyday modules

The modules of Python's standard library that short programs use most, with Python's names. Each
gives what Python gives, digit for digit, but where its section says otherwise. A name a module does
not have yet is a compile error that says so, never a different answer.

Python has chapters of their own for some:
[`collections`](collection-types.md#counting-with-counter),
[`csv`](csv-files.md#rows-as-text-the-csv-module), [`json`](json.md), [`re`](regular-expressions.md), [`os` and
`sys`](files-and-processes.md), [`subprocess`](subprocess.md), [`time`](time.md),
[`datetime`](datetime.md), [`argparse`](command-line-tools.md) and [`hashlib`](hashlib.md).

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

## `statistics`

The averages and spread of a list, rounded once at the end as Python rounds them (roadmap 1.7.113):

```python
from statistics import mean, median, quantiles, stdev


def main():
    seconds = [9.8, 10.1, 9.9, 14.2, 10.0]
    print(mean(seconds), median(seconds))   # 10.8 10.0
    print(round(stdev(seconds), 3))         # 1.904
    print(quantiles(seconds, n=4))          # [9.850000000000001, 10.0, 12.149999999999999]
```

| Function | What it gives |
| --- | --- |
| `mean(xs)`, `fmean(xs, weights=None)` | The mean: exactly added and rounded once, or faster and rounded twice, with weights if given |
| `geometric_mean(xs)`, `harmonic_mean(xs, weights=None)` | The means of growth rates and of speeds |
| `median(xs)`, `median_low(xs)`, `median_high(xs)`, `median_grouped(xs, interval=1.0)` | The middle value: the mean of the two middle ones, the lower, the higher, or estimated inside its group |
| `mode(xs)`, `multimode(xs)` | The value there most often, or every such value |
| `stdev(xs, xbar=None)`, `variance(xs, xbar=None)` | The spread of the population a sample is from: `ddof=1` in NumPy |
| `pstdev(xs, mu=None)`, `pvariance(xs, mu=None)` | The spread of a whole population: `ddof=0` in NumPy |
| `quantiles(xs, n=4, method="exclusive")` | The `n - 1` values that cut the data into `n` equal parts |
| `covariance(x, y)`, `correlation(x, y, *, method="linear")` | How two lists vary together; `method="ranked"` for Spearman's |
| `linear_regression(x, y, *, proportional=False)` | The `slope` and `intercept` of the line of least squares |
| `NormalDist(mu=0.0, sigma=1.0)` | [The normal distribution as a value](#normaldist) |

They take a list, or whatever `list` makes one of, such as a `range`, an array or `d.values()`.

**Which to use.** For an array of measurements, [`a.mean()` and
`a.std()`](array-methods.md#means-and-variances) and [the `stats` module](statistics.md) round as
NumPy does and are far faster. This module is for a list, or where the last digit must be the
nearest one. `a.std()` divides by `n`, as `pstdev` does; `stdev` divides by `n - 1`.

**Cost.** Of 1,000,000 floats, `mean` takes 0.020 s where Python takes 0.255 s, `stdev` 0.053 s
against 0.400 s, `fmean` 0.009 s against 0.014 s, and `median` 0.075 s against 0.052 s, since it
sorts a list whose order Python's sort takes advantage of.

### `NormalDist`

A quantity with a normal spread, to compute with as with a number (roadmap 1.7.153):

```python
from statistics import NormalDist


def main():
    seeing = NormalDist(1.8, 0.25)                    # arcseconds: mean and standard deviation
    print(round(seeing.cdf(1.5), 4))                  # 0.1151, the share of nights below 1.5
    print(round(seeing.inv_cdf(0.9), 3))              # 2.12, better than this on 9 nights of 10
    optics = NormalDist(0.3, 0.05)
    print(round((seeing + optics).stdev, 4))          # 0.255, of the sum of the two
```

| Form | What it gives |
| --- | --- |
| `NormalDist(mu, sigma)`, `NormalDist.from_samples(xs)` | The distribution, or the one with the mean and `stdev` of a list |
| `d.mean`, `d.median`, `d.mode`, `d.stdev`, `d.variance` | Its numbers |
| `d.pdf(x)`, `d.cdf(x)`, `d.inv_cdf(p)` | The density at `x`, the share of values up to `x`, and the value that a share `p` lies below |
| `d.zscore(x)`, `d.quantiles(n=4)`, `d.overlap(other)` | How many `stdev`s `x` lies above the mean; the `n - 1` cuts into equal shares; the area two densities share |
| `d + 1.0`, `d - 1.0`, `d * 2.0`, `d / 2.0`, `-d` | The distribution moved or scaled |
| `d1 + d2`, `d1 - d2` | That of the sum or the difference of two independent values |
| `d.samples(n, seed=42)` | `n` values, the same for the same seed |

`inv_cdf` is within 3 units of the last digit of the true quantile before `mu` and `sigma` are
applied, so its last digits, and those of `quantiles` and `samples`, can differ from Python's. A
`sigma` below 0, or a `p` outside 0 to 1, panics with Python's message.

### Differences from Python

| Python | Baryon | Why |
| --- | --- | --- |
| `variance` past the largest float raises `OverflowError` | It is `inf`, as for a sum of floats that large | An infinity in a result shows |
| `mean([1, 2, 3])` is the `int` `2` | It is `2.0`, and so are `median` and `variance` | A function's result has one type |
| `StatisticsError` for a list too short | A panic with the same message | As `max([])` panics |
| `mean` of `Fraction`s or `Decimal`s | Numbers only | Baryon has neither type |
| `geometric_mean([54, 24, 36])` | The last digit may differ, by one | Baryon's `exp` and `log` round correctly, which the C library's do not always |
| `stdev` of a list with a NaN or an infinity raises `ValueError` | It is NaN | A NaN in the data shows in the result |
| `kde`, `kde_random` | Not built | SciPy's `gaussian_kde` is not here either |
| `NormalDist(0, 1).samples(n)` without a seed | `samples(n, seed=42)` | A run that can be repeated is the rule here; `random.default_rng()` draws without one |

## `cmath`

The functions of `math` for [complex numbers](types.md#complex-numbers), with Python's names
(roadmap 1.7.152):

```python
import cmath


def roots(a: float, b: float, c: float) -> tuple[complex, complex]:
    side = cmath.sqrt(b * b - 4 * a * c)
    return ((-b + side) / (2 * a), (-b - side) / (2 * a))


def main():
    print(roots(1.0, 2.0, 5.0))              # ((-1+2j), (-1-2j))
    print(cmath.sqrt(-1), cmath.phase(1j))   # 1j 1.5707963267948966
    r, phi = cmath.polar(3 + 4j)
    print(r, round(cmath.rect(r, phi).real, 9))   # 5.0 3.0
    print(abs(cmath.exp(1j * cmath.pi) + 1) < 1e-15)   # True
```

| Function | What it gives |
| --- | --- |
| `phase(z)`, `polar(z)`, `rect(r, phi)` | The angle of `z` in radians, its size and angle, and the number with that size and angle |
| `exp(z)`, `log(z)`, `log(z, base)`, `log10(z)`, `sqrt(z)` | The power of e, the logarithms, and the square root whose real part is not negative |
| `cos`, `sin`, `tan`, `acos`, `asin`, `atan` | The trigonometric functions and their inverses |
| `cosh`, `sinh`, `tanh`, `acosh`, `asinh`, `atanh` | The hyperbolic functions and their inverses |
| `isfinite(z)`, `isinf(z)`, `isnan(z)` | Whether both parts are finite, or either is an infinity or NaN |
| `isclose(a, b, *, rel_tol=1e-9, abs_tol=0.0)` | Whether two numbers are nearly equal, by the size of their difference |
| `pi`, `e`, `tau`, `inf`, `nan` | The constants of `math` |

A `float` works too: `cmath.sqrt(-2.5)`; an `int` in a variable is written `cmath.sqrt(float(n))`.
Results are `complex128`s and agree with Python's to the last digits, 7 units in the last place at
worst among 10,000 random inputs. Where a function jumps, along the negative real axis for `log` and
`sqrt`, the sign of a zero says which side a number is on: `cmath.sqrt(complex(-1.0, -0.0))` is
`-1j`.

Every function but `polar` and `isclose` takes an array too, as NumPy's do, and gives the array of
its results (roadmap 1.14.82). The call joins the expression it stands in, with no array built for
it:

```python
from cmath import exp


def main():
    x = Array.linspace(0.0, 1.0, 3)
    k = 2.0
    wave = exp(1j * k * x)      # a plane wave at three places
    print(wave.real)            # [ 1.          0.54030231 -0.41614684]
    print(abs(wave) ** 2)       # [1. 1. 1.]
```

An array of real numbers gives complex ones, `cmath.sqrt(Array([-4.0]))` is `[0.+2.j]`, and a
`complex64` array is converted first: `z.astype(complex128)`. On one core the `exp` of 100,000
numbers takes 16 ns for each and `sin` 33, where NumPy takes 28 and 56.

Differences from Python:

- Where Python raises `ValueError` or `OverflowError`, these give an infinity or NaN, as `math` does:
  `cmath.log(0)` is `(-inf+0j)`.
- `infj` and `nanj` are not here: write `complex(0.0, cmath.inf)`.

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

## `textwrap`

Paragraphs broken into lines, and indentation added or taken off (roadmap 1.7.115):

```python
from textwrap import dedent, fill, indent, shorten


def main():
    note = "The comet brightened by two magnitudes overnight, so tonight's exposures are shorter."
    print(fill(note, width=40, initial_indent="* ", subsequent_indent="  "))
    print(shorten(note, width=40))    # The comet brightened by two [...]
    print(indent("a\nb", "> "))
```

```text
* The comet brightened by two magnitudes
  overnight, so tonight's exposures are
  shorter.
The comet brightened by two [...]
> a
> b
```

| Function | What it gives |
| --- | --- |
| `wrap(text, width=70)` | The lines of the paragraph `text`, each at most `width` characters, as a list |
| `fill(text, width=70)` | The same lines joined with line ends |
| `shorten(text, width, *, placeholder=" [...]")` | One line, cut after the last word that fits |
| `dedent(text)` | `text` without the spaces every line starts with, for a text written inside indented code |
| `indent(text, prefix, predicate=None)` | `prefix` before every line that is not blank, or that `predicate` picks |
| `TextWrapper(width=70, ...)` | The settings of `wrap`, kept for many paragraphs: `wrapper.fill(text)` |

`wrap`, `fill` and `TextWrapper` take Python's options by name: `initial_indent`,
`subsequent_indent`, `expand_tabs`, `tabsize`, `replace_whitespace`, `fix_sentence_endings`,
`break_long_words`, `drop_whitespace`, `break_on_hyphens`, `max_lines` and `placeholder`. Lines
break where Python breaks them, at hyphens and dashes too. A width counts characters, so a line of
Chinese, whose characters are twice as wide, looks longer. A `width` of 0 or below, and a
placeholder that does not fit after the indent of the last line, panic where Python raises
`ValueError`.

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
| `copytree(src, dst, symlinks=False, ignore=..., *, dirs_exist_ok=False)` | Copies a folder with everything in it to a new folder `dst`, or adds to one that exists. A symbolic link gives a copy of what it names, or with `symlinks=True` a link to the same. `ignore` is called with each folder and the names in it, and gives those to leave out |
| `move(src, dst)` | Moves a file or a folder to `dst`, or into it when it is a folder; to another disk, copies, links as links, and then removes. A link to a file at `dst` is replaced, not followed |
| `rmtree(path, ignore_errors=False)` | Removes a folder and everything in it, for good. Of a link inside, only the link goes, and a `path` that is itself a link is refused. With `ignore_errors=True` it raises nothing, for a folder that may not be there |

To copy a folder without some of its files, name them by a pattern of [`fnmatch`](#glob-and-fnmatch):

```python
import shutil
from fnmatch import filter


def main() -> Raises[None, OSError]:
    shutil.copytree("runs", "backup", ignore=lambda folder, names: set(filter(names, "*.tmp")))
```

A path is a `str` or a [`Path`](files-and-processes.md#paths-and-directories). Each that makes something gives its
path as a `str`. Each raises [`OSError`](files-and-processes.md#errors-oserror) when the system
refuses, with the `kind` that says why.

| Python | Baryon | Why |
| --- | --- | --- |
| `copytree` goes on past a file it cannot copy, then raises an error listing all | It stops at the first | One error, raised where it happened |
| `copytree(symlinks=True)` and `move` to another disk keep when a link was made | The new link has the time it was made | Few programs read it |
| `copyfile(a, a)` raises `SameFileError` | It raises `OSError`; the file stays as it was | `OSError` is the one error of files |
| `rmtree("link/")` and `rmtree("link/.")` empty the folder the link names, then raise, and `rmtree(".")` empties the folder the program runs in | It raises and removes nothing | What a link names may be anywhere |
| `move` of a file to another disk, onto a link to a file, writes to what the link names | It replaces the link | So does a move on one disk, in Python too |
| `rmtree(path, ignore_errors=True)` goes on past what it cannot remove | It ends there, and raises nothing | |
| `ignore_patterns("*.tmp")` | Not built | It gives a function that holds data; write the `lambda` above |
| `disk_usage`, `which`, `make_archive`, `unpack_archive`, `get_terminal_size` | Not built | Add them to the roadmap's ideas when a program needs one |

## `tempfile`

A folder for files that are needed for a while (roadmap 1.7.157):

```python
import os
import shutil
import tempfile


def main() -> Raises[None, OSError]:
    folder = tempfile.mkdtemp(prefix="stack-")   # /tmp/stack-k3v_9ab2
    try:
        path = os.path.join(folder, "frame.txt")
        with open(path, "w") as out:
            out.write("12.5\n")
        print(os.path.getsize(path))             # 5
    finally:
        shutil.rmtree(folder)
```

| Function | What it does |
| --- | --- |
| `mkdtemp(suffix=None, prefix=None, dir=None)` | Makes a new, empty folder in `dir`, a `str` or a `Path`, or in `gettempdir()`, and gives its full path. The name is `prefix` or `tmp`, eight random characters and `suffix` |
| `gettempdir()` | The first folder in which a new one can be made: what the environment variables `TMPDIR`, `TEMP` and `TMP` name, `/tmp`, `/var/tmp`, `/usr/tmp`, then the folder the program runs in |
| `gettempprefix()` | `"tmp"` |

**Safe where others write too.** `/tmp` is open to every user of a computer. The folder is made for
its owner alone from its first moment, so no other user can read, write or enter it, and a name that
is taken, by a link too, is never used. The random characters come from the operating system. A
name made up by the program, such as `/tmp/work`, has none of this.

**The program removes the folder.** Nothing else does: `finally` runs on every way out but a panic.

Both raise [`OSError`](files-and-processes.md#errors-oserror) when the system refuses.

| Python | Baryon | Why |
| --- | --- | --- |
| `gettempdir()` looks once and remembers | It looks at each call, which makes and removes a folder | No value lives outside the program's variables |
| `TemporaryDirectory()` | Not built | `with` gives the name after `as` to the object itself, and Python gives it the folder's path ([decision 0053](../decisions/0053-with-and-for-on-user-classes.md)). Write `mkdtemp`, `try` and `finally` |
| `NamedTemporaryFile`, `TemporaryFile`, `mkstemp` | Not built | A file in a folder of `mkdtemp` is as private |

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
| `glob(pathname, *, root_dir=None, recursive=False, include_hidden=False)` | The paths that match, as a `list[str]`; an empty list when none does. With `root_dir` they are looked for in that folder and start there |
| `iglob(pathname, *, root_dir=None, recursive=False, include_hidden=False)` | The same list |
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
fastest. For the files of a [`Path`](files-and-processes.md#paths-and-directories), `Path.glob` gives a list of
`Path`s.

| Python | Baryon | Why |
| --- | --- | --- |
| `iglob` gives an iterator | It gives the list | The list of names is made either way |
| `dir_fd=` | Not built | `root_dir=` names the folder |
| `fnmatch` ignores the case of letters on Windows | It tells `A` from `a` | One answer on every system |
| `fnmatch.translate`, `fnmatch.filterfalse`, `glob.translate` | Not built | Write a [regular expression](regular-expressions.md), or a comprehension with `not fnmatch(...)` |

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

## `io`

`BytesIO` is a file of bytes that lies in memory. It serves where a file on disk would only be a way station,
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

`StringIO` is a text file in memory (roadmap 1.7.163), for text that is put together piece by piece or
that a program reads as if from a file:

```python
from io import StringIO


def main() -> Raises[None, ValueError]:
    report = StringIO()
    for name, magnitude in [("Vega", 0.03), ("Deneb", 1.25)]:
        report.write(f"{name:8}{magnitude:5.2f}\n")
    print(report.getvalue(), end="")
    report.seek(0)
    for line in report:
        print(line.split()[0])            # Vega, then Deneb
```

| Call | What it does |
| --- | --- |
| `StringIO()`, `StringIO(initial_value)` | An empty file, or one that holds a text, at its beginning |
| `write(s)` | Puts text at the position, and gives how many characters |
| `read(size=-1)` | The next `size` characters, or all the rest |
| `readline()`, `readlines()` | The rest of the line with its `\n`, or a list of all the lines left |
| `for line in memory:` | Goes over the lines that are left |
| `getvalue()` | All the text, wherever the position is |
| `seek(offset, whence=0)`, `tell()` | Moves the position, and gives it, in characters |
| `truncate(pos=None)` | Cuts the text off after `pos` characters, or at the position |

As in Python, a write to `StringIO("text")` begins at the beginning, over what is there: `seek(0, 2)`
goes to the end first. Writing and reading a million short lines takes as long as in Python. `tell`,
`seek(offset)` and `truncate` count characters from the beginning, so their time grows with the text.

Differences from Python: a `seek` from the position or the end by other than 0 raises `ValueError`
where Python raises `OSError`; `newline=`, a size for `readline` and `print(..., file=memory)` are not
built, nor are `getbuffer` and `readline` of `BytesIO`.

## `shlex`

A command split into words as a shell splits it, and words made safe for a shell (roadmap 1.7.161).
[`subprocess.run`](subprocess.md) takes such a list:

```python
import shlex


def main() -> Raises[None, ValueError]:
    words = shlex.split("cp 'my notes.txt' backup")
    print(words)                                      # ['cp', 'my notes.txt', 'backup']
    print(shlex.quote("my notes.txt"))                # 'my notes.txt', with its quotes
    print(shlex.join(["echo", "it's", "$HOME"]))      # echo 'it'"'"'s' '$HOME'
```

| Function | What it gives |
| --- | --- |
| `split(s, comments=False)` | The words of `s`, without their quotes and backslashes. With `comments=True`, a `#` starts a comment to the end of its line. Raises `ValueError` when a quote is not closed or a backslash ends the text |
| `quote(s)` | `s` as one word: itself when it is plain, otherwise between single quotes |
| `join(split_command)` | The words quoted where they need it, with spaces between; `split` gives them back |

`posix=False` and the class `shlex.shlex` are not here. Quoting is for the shells of Linux and
macOS, not for Windows, as in Python.

## `calendar`

The days and weeks of a month, and a month or a year as a calendar to print (roadmap 1.7.161):

```python
import calendar


def main() -> Raises[None, ValueError]:
    calendar.prmonth(2026, 12)
    first, days = calendar.monthrange(2026, 2)
    print(first, days, calendar.isleap(2028))     # 6 28 True
```

```text
   December 2026
Mo Tu We Th Fr Sa Su
    1  2  3  4  5  6
 7  8  9 10 11 12 13
14 15 16 17 18 19 20
21 22 23 24 25 26 27
28 29 30 31
6 28 True
```

| Name | What it gives |
| --- | --- |
| `isleap(year)`, `leapdays(y1, y2)` | Whether a year has a February 29; how many do from `y1` up to, and without, `y2` |
| `weekday(year, month, day)` | The day of the week, 0 for Monday |
| `monthrange(year, month)` | The weekday of the first, and how many days the month has |
| `monthcalendar(year, month)` | The days in weeks from Monday, 0 where a day belongs to another month |
| `month(theyear, themonth, w=0, l=0)`, `prmonth(...)` | The month as text, or printed: `w` characters for a day, `l` lines for a week |
| `calendar(theyear, w=2, l=1, c=6, m=3)`, `prcal(...)` | The year as text, or printed: `m` months beside each other, `c` spaces between them |
| `TextCalendar(firstweekday=0)` | The same with weeks that start on another day, `TextCalendar(calendar.SUNDAY)`: `formatmonth`, `formatyear`, `prmonth`, `pryear`, `monthdayscalendar`, `formatweek`, `formatweekheader` and `formatmonthname` |
| `MONDAY` to `SUNDAY`, `JANUARY` to `DECEMBER` | 0 to 6, and 1 to 12 |

A month outside 1 to 12, and a day the month does not have, raise `ValueError`.

| Python | Baryon | Why |
| --- | --- | --- |
| `month_name[3]`, `day_name[0]` | `date(2026, 3, 1).strftime("%B")`, and `"%A"` for the day | A module holds no lists |
| `setfirstweekday(6)` | `TextCalendar(firstweekday=6)` | A program has no setting that every call shares |
| `monthrange(2026, 2)` prints `(calendar.SUNDAY, 28)` | It prints `(6, 28)` | The names stand for plain numbers |
| `HTMLCalendar`, `LocaleTextCalendar`, `itermonthdates`, `timegm` | Not built | Names of days and months are English |

## `html`

`html.escape(s, quote=True)` makes text safe to stand in a page of HTML (roadmap 1.7.161): `&`, `<`
and `>` become `&amp;`, `&lt;` and `&gt;`, and with `quote`, `"` and `'` become `&quot;` and
`&#x27;`, for the value of an attribute.

```python
from html import escape


def main():
    print(f"<td>{escape('R < 5 & V > 3')}</td>")     # <td>R &lt; 5 &amp; V &gt; 3</td>
```

`unescape` is not here yet.

## `secrets`

Random numbers for passwords, keys and the addresses of private pages (roadmap 1.7.177). Each comes
straight from the operating system, which makes them so that nobody can work out the next from
those before. The numbers of [`random`](random-numbers.md) can be worked out so, after a few
hundred of them, and are for simulations and games.

```python
import secrets
import string


def main():
    letters = string.ascii_letters + string.digits
    print("".join(secrets.choice(letters) for _ in range(12)))    # such as uVx4GbK0qTzP
    print(secrets.token_hex(8))                                   # such as 9f1c52d0e37ab846
```

| Function | What it gives |
| --- | --- |
| `choice(seq)` | A copy of one value of a list, or one character of a text |
| `randbelow(exclusive_upper_bound)`, `randbits(k)` | An `int` from 0 up to but not the bound, or of `k` bits, 0 to 63 |
| `token_bytes(nbytes=None)`, `token_hex(nbytes=None)`, `token_urlsafe(nbytes=None)` | `nbytes` random bytes, by default `DEFAULT_ENTROPY`, 32: as an `Array[u8, 1]`, as two digits for each, and as letters, digits, `-` and `_` |
| `compare_digest(a, b)` | Whether two keys are the same, both texts or both arrays of bytes, in a time that does not tell where they differ |

An empty list, a bound of 0 and a negative length stop the program, where Python raises, and so does
an operating system that gives no random numbers. `SystemRandom` is not here. A number takes about
2 microseconds, some 300 times as long as one of `random`.

## `getpass`

`getpass.getpass(prompt="Password: ")` asks for a password at the terminal, which does not show what
is typed (roadmap 1.7.178). `getpass.getuser()` is the name of the user.

```python
import getpass


def main() -> Raises[None, EOFError | OSError]:
    word = getpass.getpass(f"Password of {getpass.getuser()}: ")
    print(len(word), "characters")
```

Without a terminal, as in a pipe, the line is read from the input with the warning `Can not control
echo on the terminal.`, as in Python. The end of the input raises `EOFError`, and `getuser` raises
`OSError` where neither the environment nor the system has a name. The `stream=` and `echo_char=` of
Python are not here. The system's `sh` and `stty`, which every Linux and Mac has, switch the echo
off, and on again after Ctrl-C too.

## `colorsys`

Colours between red, green and blue and three other sets of coordinates (roadmap 1.7.161):

```python
import colorsys


def main():
    print(colorsys.hsv_to_rgb(2 / 3, 1.0, 0.5))      # (0.0, 0.0, 0.5), a dark blue
    print(colorsys.rgb_to_hsv(1.0, 0.5, 0.0)[0])     # 0.08333333333333333, orange's hue
```

| Functions | The other coordinates |
| --- | --- |
| `rgb_to_hsv`, `hsv_to_rgb` | Hue, saturation and value |
| `rgb_to_hls`, `hls_to_rgb` | Hue, lightness and saturation, in that order |
| `rgb_to_yiq`, `yiq_to_rgb` | Brightness and two numbers of colour, as American television sent them |

Each takes three floats and gives a tuple of three, all from 0 to 1 but for `i` and `q`, which can
be below 0. A hue is the part of a full turn: 0 is red, 1/3 green and 2/3 blue. The answers are
Python's, digit for digit. For a whole picture, use the [image library](images.md).

## `urllib.parse`

Text written into a web address and read out of one (roadmap 1.7.162), such as the question that an
archive of telescope data is asked:

```python
from urllib.parse import parse_qs, quote, unquote, urlencode


def main() -> Raises[None, ValueError]:
    cone = urlencode({"RA": 10.6847, "DEC": 41.2688, "SR": 0.1})
    print(f"https://archive.example.org/cone?{cone}")
    print(quote("maps/M 31.fits"), unquote("M%2031"))     # maps/M%2031.fits M 31
    print(parse_qs("name=M+31&band=g&band=r"))    # {'name': ['M 31'], 'band': ['g', 'r']}
```

The first line it prints is `https://archive.example.org/cone?RA=10.6847&DEC=41.2688&SR=0.1`.
`import urllib.parse` works too, and `urllib.parse.quote(text)` is then the name in full.

| Function | What it gives |
| --- | --- |
| `quote(string, safe="/")` | `string` with `%` and two digits for each byte that an address cannot hold as it is: all but the letters and digits of ASCII, `_.-~` and the characters of `safe` |
| `unquote(string)` | The text again. Bytes that are no UTF-8 become `�`, as in Python |
| `quote_plus(string, safe="")`, `unquote_plus(string)` | The same with a `+` for a space, as forms send their fields |
| `urlencode(query, *, safe="")` | The query of an address, `name=value&...`, from a dict of `str`, `int` or `float` values, or from a list of pairs of texts |
| `parse_qsl(qs, keep_blank_values=False, strict_parsing=False, *, separator="&")` | The names and values of a query, as a list of pairs |
| `parse_qs(qs, ...)` | The same as a dict with a list of values for each name |

With `strict_parsing=True`, a field without `=` raises `ValueError`. `urlencode`'s `doseq=`,
`quote_from_bytes` and the functions that take an address apart, `urlparse`, `urlsplit` and
`urljoin`, are not here yet. Nor is `urllib.request`: to fetch an address, run `curl` with
[`subprocess.run`](subprocess.md).
