# Coming from Python

This page is for a Python programmer writing a first Baryon program. It follows the order of
[Python's official tutorial](https://docs.python.org/3/tutorial/), chapters 3 to 10, with examples
of its own: each section shows a small Python program, the Baryon program that does the same, and
what had to change. Every Baryon program here is built and run in CI, and each prints exactly what
its Python version prints.

Most lines carry over as they are. Four rules explain nearly all of the rest:

1. **A program is functions and classes, and it starts at `main`.** Code that Python runs at the
   top of a file goes into `def main():`.
2. **Every parameter has a type**, and so does what a function returns. Variables need none: each
   keeps the type of its first value.
3. **Every value has one owner.** `b = a` moves a list from `a` to `b`, where Python gives one list
   two names. Write `a.copy()` to have two.
4. **A function that can fail says so**, and its caller handles the error or passes it on.

What Baryon refuses, it refuses before the program runs, with a note that shows what to write.
[Section 9](#9-the-ten-errors-you-will-meet-first) shows the ten such errors you will meet first.
[How strict the compiler is](compiler-checks.md) lists those errors, and
[Differences from Python](../reference/differences-from-python.md) is the full list to look things
up in.

## 1. Numbers, text and lists

Chapter 3 uses Python as a calculator. In Python:

```python
width = 20
height = 5 * 9
print(width * height, 17 / 3, 17 // 3, 17 % 3, 2**7)

word = "Saturn"
print(word[0], word[-1], word[2:5], word[:2] + "lt")
print(len(word), word.upper(), f"{word} has {len(word)} letters")

moons = ["Rhea", "Dione"]
moons.append("Titan")
moons[0] = "Mimas"
print(moons, moons[1:], moons + ["Hyperion"])

a, b = 0, 1
while a < 30:
    print(a, end=",")
    a, b = b, a + b
print()
```

In Baryon, the same lines go inside `main`:

File `calculator/main.byn`:

```python
def main():
    width = 20
    height = 5 * 9
    print(width * height, 17 / 3, 17 // 3, 17 % 3, 2**7)

    word = "Saturn"
    print(word[0], word[-1], word[2:5], word[:2] + "lt")
    print(len(word), word.upper(), f"{word} has {len(word)} letters")

    moons = ["Rhea", "Dione"]
    moons.append("Titan")
    moons[0] = "Mimas"
    print(moons, moons[1:], moons + ["Hyperion"])

    a, b = 0, 1
    while a < 30:
        print(a, end=",")
        a, b = b, a + b
    print()
```

```text
$ baryon run calculator
900 5.666666666666667 5 2 128
S n tur Salt
6 SATURN Saturn has 6 letters
['Mimas', 'Dione', 'Titan'] ['Dione', 'Titan'] ['Mimas', 'Dione', 'Titan', 'Hyperion']
0,1,1,2,3,5,8,13,21,
```

| Python | Baryon |
| --- | --- |
| `int` grows without limit | `int` has 64 bits, and a result that does not fit stops the program |
| `x = 1`, later `x = "one"` | a compile error: `x` keeps its type |
| `[1, "two", 3.0]` | a list holds one type; use a tuple or a class |
| `word[0:100]` stops at the end of the text | a slice past the end stops the program: `word[:min(100, len(word))]` |
| `b = a`, then both name one list | `b = a.copy()`, or go on with `b` alone |
| `first = line.split(",")[0]`, `path = sys.argv[1]` | a text kept from a list is copied: `line.split(",")[0].copy()`, `sys.argv[1].copy()`. One that is only read, `print(sys.argv[1])`, needs no copy |

## 2. Conditions, loops and functions

Chapter 4 covers control flow and defining functions. In Python:

```python
def grade(mass):
    if mass < 0.5:
        return "small"
    elif mass < 5:
        return "middling"
    return "large"


def label(name, mass=1.0, *, unit="kg"):
    """One line about a rock."""
    return f"{name}: {mass} {unit}, {grade(mass)}"


def command(line):
    match line.split():
        case []:
            return "nothing to do"
        case ["go", where]:
            return f"going {where}"
        case ["take", *things]:
            return f"taking {len(things)}"
        case _:
            return "what?"


for i, name in enumerate(["basalt", "chalk"]):
    print(i, label(name, 2.5 * i))
print(label("slate", unit="t"))

for n in range(2, 9):
    for x in range(2, n):
        if n % x == 0:
            break
    else:
        print(n, end=" ")
print()

for line in ["", "go north", "take rope lamp", "sing"]:
    print(command(line))
```

In Baryon:

File `flow/main.byn`:

```python
def grade(mass: float) -> str:
    if mass < 0.5:
        return "small"
    elif mass < 5:
        return "middling"
    return "large"


def label(name: str, mass: float = 1.0, *, unit: str = "kg") -> str:
    """One line about a rock."""
    return f"{name}: {mass} {unit}, {grade(mass)}"


def command(line: str) -> str:
    match line.split():
        case []:
            return "nothing to do"
        case ["go", where]:
            return f"going {where}"
        case ["take", *things]:
            return f"taking {len(things)}"
        case _:
            return "what?"


def main():
    for i, name in enumerate(["basalt", "chalk"]):
        print(i, label(name, 2.5 * i))
    print(label("slate", unit="t"))

    for n in range(2, 9):
        for x in range(2, n):
            if n % x == 0:
                break
        else:
            print(n, end=" ")
    print()

    for line in ["", "go north", "take rope lamp", "sing"]:
        print(command(line))
```

```text
$ baryon run flow
0 basalt: 0.0 kg, small
1 chalk: 2.5 kg, middling
slate: 1.0 t, middling
2 3 5 7 
nothing to do
going north
taking 2
what?
```

Only the function headers changed. A type after `->` is needed when the function returns something,
and with the types written, a call with a wrong argument is an error before anything runs.

| Python | Baryon |
| --- | --- |
| `if names:` | a condition is a `bool`: `if len(names) > 0:` |
| `def f(a, L=[]):` shares one list between calls | each call gets a new one |
| `def f(*args):`, `def f(**kwargs):` | take a list, `f(args: list[int])`, or a class |
| `sorted(pairs, key=lambda pair: pair[1])` | the same; when `pair[1]` is text, `pair[1].copy()` |
| `f = lambda x: x + 1`, a function inside a function | a `def` at the top level of the file |
| a `match` that handles nothing falls through | every value needs a case, so end with `case _:` |

A parameter only lends the function a value. One that the function changes says so in its type,
`InOut[...]`:

File `lend/main.byn`:

```python
def total(masses: list[float]) -> float:
    return sum(masses)


def add_dust(masses: InOut[list[float]]):
    masses.append(0.1)


def main():
    masses = [1.5, 2.5]
    add_dust(masses)
    print(total(masses), masses)
```

```text
$ baryon run lend
4.1 [1.5, 2.5, 0.1]
```

In Python any function may change a list it is given, and only reading its body tells. Without the
`InOut`, `masses.append(0.1)` is a compile error here.

## 3. Lists, tuples, sets and dictionaries

Chapter 5 is about data structures. In Python:

```python
heights = [3, 1, 2]
heights.extend([5, 4])
heights.insert(0, 9)
heights.remove(5)
print(heights, heights.index(2), heights.count(1))
heights.sort()
del heights[0]
print(heights, sorted(heights, reverse=True))

squares = [x**2 for x in range(6) if x % 2 == 0]
grid = [[1, 2, 3], [4, 5, 6]]
print(squares, [[row[i] for row in grid] for i in range(3)])

point = (3, 4)
x, y = point
print(point, x + y, len(point))

seen = {"iron", "zinc", "iron"}
seen.add("lead")
print("zinc" in seen, len(seen), sorted(seen))

ages = {"Ada": 36, "Alan": 41}
ages["Grace"] = 85
del ages["Alan"]
for name, age in ages.items():
    print(name, age)
print("Alan" in ages, ages.get("Alan", 0), {n: n**3 for n in (2, 3)})

for name, mass in zip(["Io", "Europa"], [8.9, 4.8]):
    print(f"{name:<8}{mass:>5.1f}")
```

In Baryon this program needs nothing but `def main():` around it:

File `collections/main.byn`:

```python
def main():
    heights = [3, 1, 2]
    heights.extend([5, 4])
    heights.insert(0, 9)
    heights.remove(5)
    print(heights, heights.index(2), heights.count(1))
    heights.sort()
    del heights[0]
    print(heights, sorted(heights, reverse=True))

    squares = [x**2 for x in range(6) if x % 2 == 0]
    grid = [[1, 2, 3], [4, 5, 6]]
    print(squares, [[row[i] for row in grid] for i in range(3)])

    point = (3, 4)
    x, y = point
    print(point, x + y, len(point))

    seen = {"iron", "zinc", "iron"}
    seen.add("lead")
    print("zinc" in seen, len(seen), sorted(seen))

    ages = {"Ada": 36, "Alan": 41}
    ages["Grace"] = 85
    del ages["Alan"]
    for name, age in ages.items():
        print(name, age)
    print("Alan" in ages, ages.get("Alan", 0), {n: n**3 for n in (2, 3)})

    for name, mass in zip(["Io", "Europa"], [8.9, 4.8]):
        print(f"{name:<8}{mass:>5.1f}")
```

```text
$ baryon run collections
[9, 3, 1, 2, 4] 3 1
[2, 3, 4, 9] [9, 4, 3, 2]
[0, 4, 16] [[1, 4], [2, 5], [3, 6]]
(3, 4) 7 2
True 3 ['iron', 'lead', 'zinc']
Ada 36
Grace 85
False 0 {2: 8, 3: 27}
Io        8.9
Europa    4.8
```

| Python | Baryon |
| --- | --- |
| `basket = []` | an empty list says what it will hold: `basket: list[str] = []` |
| `first = names[0]` gives text a second name | `first = names[0].copy()`; numbers are copied by themselves |
| `ages["Bob"]` raises `KeyError` | the program stops, naming the key; use `ages.get("Bob", 0)` or `in` |
| `print(xs, xs.pop())` shows `xs` after the change | a line cannot both read and change one value: `last = xs.pop()` first |
| `point[0] = 5` raises `TypeError` | a compile error: a tuple never changes |
| `zip(*grid)` | the comprehension above, or `Array(grid).T` for numbers |
| a set prints in any order | a set keeps the order its elements came in |

## 4. Modules

Chapter 6 splits a program into files. A Baryon program is a folder, and `import` works by the
file's name, as in Python. In Python, two files:

```python
# orbit.py
"""Circular orbits around the Sun."""

SECONDS_PER_YEAR = 3.156e7


def years(radius):
    """The period, in years, of an orbit of `radius` astronomical units."""
    return radius**1.5


if __name__ == "__main__":
    print(years(1.0))
```

```python
# main.py
import orbit
from orbit import SECONDS_PER_YEAR, years as period

print(orbit.years(4.0), period(1.0) * SECONDS_PER_YEAR)
```

In Baryon:

File `modules/orbit.byn`:

```python
"""Circular orbits around the Sun."""

SECONDS_PER_YEAR: Final = 3.156e7


def years(radius: float) -> float:
    """The period, in years, of an orbit of `radius` astronomical units."""
    return radius**1.5
```

File `modules/main.byn`:

```python
import orbit
from orbit import SECONDS_PER_YEAR, years as period


def main():
    print(orbit.years(4.0), period(1.0) * SECONDS_PER_YEAR)


if __name__ == "__main__":
    main()
```

```text
$ baryon run modules
8.0 31560000.0
```

A name at the top of a file is a constant, marked `Final`: a number, a `bool` or a text. A list or a
`dict` there becomes a function that gives it, `def words() -> list[str]:` with
`return ["galaxy", "comet"]`, and `words()` where the name was used. There are no global variables,
and importing a file runs nothing. The program starts at `main` whatever the last two lines say. They
are accepted, in exactly this form and in `main.byn`, so that a file runs in both languages. The
self-test that Python keeps under them belongs in a function marked `@test`, which `baryon test`
runs ([the first page of this guide](README.md#6-tests) shows one).

## 5. Printing and files

Chapter 7 formats output and reads and writes files. In Python:

```python
yes, no = 42_572_654, 43_132_495
share = yes / (yes + no)
print("{} yes votes".format(yes), f"{yes:>12,} {share:7.2%}")
print(repr("two\nlines"), str(0.1), "7".rjust(4), "-3.14".zfill(7))

with open("notes.txt", "w", encoding="utf-8") as f:
    f.write("first line\n")
    f.write("second line\n")

with open("notes.txt", encoding="utf-8") as f:
    for line in f:
        print(line, end="")

with open("notes.txt", encoding="utf-8") as f:
    print(len(f.read()))
```

In Baryon, opening a file may fail, so the function that does it says so with `Raises`:

File `notes/main.byn`:

```python
def write_and_read(path: str) -> Raises[None, OSError]:
    with open(path, "w", encoding="utf-8") as f:
        f.write("first line\n")
        f.write("second line\n")

    with open(path, encoding="utf-8") as f:
        for line in f:
            print(line, end="")

    with open(path, encoding="utf-8") as f:
        print(len(f.read()))


def main():
    yes, no = 42_572_654, 43_132_495
    share = yes / (yes + no)
    print(f"{yes} yes votes", f"{yes:>12,} {share:7.2%}")
    print(repr("two\nlines"), str(0.1), "7".rjust(4), "-3.14".zfill(7))
    try:
        write_and_read("notes.txt")
    except OSError as error:
        print("cannot use the file:", error)
```

```text
$ baryon run notes
42572654 yes votes   42,572,654  49.67%
'two\nlines' 0.1    7 -003.14
first line
second line
23
```

| Python | Baryon |
| --- | --- |
| `"{} and {}".format(a, b)`, `"%d" % n` | an f-string: `f"{a} and {b}"` |
| an unhandled error ends the program with a traceback | `Raises[...]` on `main` does the same: `def main() -> Raises[None, OSError]:`. A program built with `--release` prints only the error |

## 6. Errors

Chapter 8 handles exceptions. In Python:

```python
class TooHot(Exception):
    def __init__(self, degrees):
        self.degrees = degrees


def read(text):
    value = float(text)
    if value > 100:
        raise TooHot(value)
    return value


for text in ["21.5", "warm", "300"]:
    try:
        value = read(text)
    except ValueError:
        print(text, "is not a number")
    except TooHot as error:
        print("too hot:", error.degrees)
    else:
        print("fine:", value)
    finally:
        print("read", text)
```

In Baryon, `read` names the errors it may raise, those of `float` among them:

File `errors/main.byn`:

```python
class TooHot(Exception):
    degrees: float


def read(text: str) -> Raises[float, ValueError | TooHot]:
    value = float(text)
    if value > 100:
        raise TooHot(value)
    return value


def main():
    for text in ["21.5", "warm", "300"]:
        try:
            value = read(text)
        except ValueError:
            print(text, "is not a number")
        except TooHot as error:
            print("too hot:", error.degrees)
        else:
            print("fine:", value)
        finally:
            print("read", text)
```

```text
$ baryon run errors
fine: 21.5
read 21.5
warm is not a number
read warm
too hot: 300.0
read 300
```

Leave out `TooHot` in either place and the compiler names the call that can raise it. So nobody has
to guess which errors to expect, and no error passes unnoticed.

| Python | Baryon |
| --- | --- |
| `except:`, `except Exception:` | name the errors: `except (ValueError, OSError):` |
| an error class with a parent, `class TooHot(SensorError)` | each error class stands alone |
| `raise A from b` | keep the cause in a field |
| `xs[99]`, `1 // 0` and `d["missing"]` raise | they are mistakes in the program, so it stops there and says where; no `except` catches them |

## 7. Classes

Chapter 9 introduces classes. In Python:

```python
class Account:
    bank = "First Baryon"

    def __init__(self, owner, balance=0.0):
        self.owner = owner
        self.balance = balance
        self.history = []

    def deposit(self, amount):
        self.balance += amount
        self.history.append(amount)

    def __repr__(self):
        return f"Account({self.owner!r}, {self.balance})"


account = Account("Ada")
account.deposit(50.0)
account.deposit(25.0)
print(account, account.history, Account.bank)
```

In Baryon, a class lists its fields and their types. Its base says what kind of class it is:
`Struct` for values with fields.

File `classes/main.byn`:

```python
BANK: Final = "First Baryon"


class Account(Struct):
    owner: str
    balance: float = 0.0
    history: list[float] = []

    def deposit(self: InOut[Self], amount: float):
        self.balance += amount
        self.history.append(amount)

    def __repr__(self) -> str:
        return f"Account({self.owner!r}, {self.balance})"


def main():
    account = Account("Ada")
    account.deposit(50.0)
    account.deposit(25.0)
    print(account, account.history, BANK)
```

```text
$ baryon run classes
Account('Ada', 75.0) [50.0, 25.0] First Baryon
```

The fields give the class its `__init__` for free, as `@dataclass` does. A method that changes
`self` says so with `InOut[Self]`, as a function does for a parameter.

Python's next step is inheritance, which Baryon does not have. Where a base class exists so that
several classes can be used alike, write a *trait*, a list of methods a class promises. In Python:

```python
class Shape:
    def area(self):
        raise NotImplementedError


class Square(Shape):
    def __init__(self, side):
        self.side = side

    def area(self):
        return self.side**2


class Frame(Shape):
    def __init__(self, width, height, border):
        self.width = width
        self.height = height
        self.border = border

    def area(self):
        hole = (self.width - 2 * self.border) * (self.height - 2 * self.border)
        return self.width * self.height - hole


def paint(shape, coats):
    """The litres of paint a shape takes, at 10 square metres to the litre."""
    return coats * shape.area() / 10


print(paint(Square(2.0), 3), paint(Frame(4.0, 3.0, 0.5), 1))
```

File `traits/main.byn`:

```python
class Shape(Protocol):
    def area(self) -> float: ...


class Square(Struct, Shape):
    side: float

    def area(self) -> float:
        return self.side**2


class Frame(Struct, Shape):
    width: float
    height: float
    border: float

    def area(self) -> float:
        hole = (self.width - 2 * self.border) * (self.height - 2 * self.border)
        return self.width * self.height - hole


def paint[S: Shape](shape: S, coats: int) -> float:
    """The litres of paint a shape takes, at 10 square metres to the litre."""
    return coats * shape.area() / 10


def main():
    print(paint(Square(2.0), 3), paint(Frame(4.0, 3.0, 0.5), 1))
```

`Shape` lists what a shape can do and holds no code. `paint[S: Shape]` takes a value of any class
that names `Shape`, and calls its `area` directly, so it costs no more than a function for one
class.

```text
$ baryon run traits
1.2 0.6
```

[Structs, enums and unions](../reference/structs.md) has the rest: `__init__` written by hand,
operators such as `__add__`, properties, and a union, `Square | Frame`, for a list that mixes both.

Python's tutorial ends the chapter with iterators and generators. A class with `__next__` works in
a `for` loop here too ([Iterators](../reference/syntax.md#iterators)), and a generator expression
inside a call, `sum(x * y for x, y in zip(a, b))`, is the same. There is no `yield`: return a list,
or write the class.

## 8. The standard library

Chapter 10 tours the standard library. A module that Python has keeps its name here, and so do the
functions inside it. In Python:

```python
import math
import re
import statistics
import sys
from datetime import date
from pathlib import Path
from random import Random

print(math.hypot(3.0, 4.0), math.log2(1024.0), f"{math.pi:.4f}")
print(re.findall(r"\bf[a-z]*", "which foot or hand fell fastest"))
print(re.sub(r"(\d+) km", r"\1 kilometres", "10 km and 3 km"))
print(Path("data") / "night1.csv", len(sys.argv) - 1)

rng = Random(42)
print(rng.randint(1, 6), rng.choice(["red", "green"]), statistics.median([3, 1, 2, 5]))
landing = date(1969, 7, 20)
print(landing.strftime("%A %d %B"), (date(1969, 7, 24) - landing).days)
```

In Baryon, making a date may fail, as `date(1969, 2, 30)` does, so `main` says so:

File `library/main.byn`:

```python
import math
import re
import statistics
import sys
from datetime import date
from pathlib import Path
from random import Random


def main() -> Raises[None, ValueError]:
    print(math.hypot(3.0, 4.0), math.log2(1024.0), f"{math.pi:.4f}")
    print(re.findall(r"\bf[a-z]*", "which foot or hand fell fastest"))
    print(re.sub(r"(\d+) km", r"\1 kilometres", "10 km and 3 km"))
    print(Path("data") / "night1.csv", len(sys.argv) - 1)

    rng = Random(42)
    print(rng.randint(1, 6), rng.choice(["red", "green"]), statistics.median([3, 1, 2, 5]))
    landing = date(1969, 7, 20)
    print(landing.strftime("%A %d %B"), (date(1969, 7, 24) - landing).days)
```

```text
$ baryon run library
5.0 10.0 3.1416
['foot', 'fell', 'fastest']
10 kilometres and 3 kilometres
data/night1.csv 0
6 red 2.5
Sunday 20 July 4
```

What the tutorial's tour covers, with the modules beside it that a first program meets, and where
it is here:

| The tour | In Baryon |
| --- | --- |
| `os`, `sys`, `shutil`, `tempfile`, `glob`, `argparse` | [Files and processes](../reference/files-and-processes.md), [folders of files](../reference/python-modules.md#shutil), [command-line tools](../reference/command-line-tools.md) |
| `re` | [Regular expressions](../reference/regular-expressions.md) |
| `math`, `cmath`, `statistics` | [`math`](../reference/array-functions.md#math-functions), [`cmath`](../reference/python-modules.md#cmath), [`statistics`](../reference/python-modules.md#statistics) for a list, [`stats`](../reference/statistics.md) for an array |
| `random` | [`Random(seed)`](../reference/random-numbers.md#random) with Python's own numbers. `random.random()` with no generator is an error: a program names its generator, so a run can be repeated |
| `datetime` | [`datetime`](../reference/datetime.md) |
| `collections`, `itertools`, `functools` | [`Counter`, `defaultdict` and `deque`](../reference/collection-types.md), [`itertools`](../reference/python-modules.md#itertools), [`reduce`](../reference/python-modules.md#functools) |
| `string`, `textwrap` | [`string`](../reference/python-modules.md#string), [`textwrap`](../reference/python-modules.md#textwrap) |
| `urllib.request`, `requests` | [`urllib.request`](../reference/fetching-pages.md): `urlopen(url).read().decode()` |
| `secrets`, `getpass` | [`secrets`](../reference/python-modules.md#secrets), [`getpass`](../reference/python-modules.md#getpass) |
| `calendar`, `shlex`, `html`, `colorsys` | [`calendar`](../reference/python-modules.md#calendar), [`shlex`](../reference/python-modules.md#shlex), [`html.escape`](../reference/python-modules.md#html), [`colorsys`](../reference/python-modules.md#colorsys) |
| `zlib`, `gzip`, `bz2`, `lzma` | [Compression](../reference/compression.md) |
| `timeit`, `perf_counter` | [`time.perf_counter()`](../reference/time.md), and `baryon run --release` for the speed that counts |
| `doctest`, `unittest` | functions marked `@test`, run by [`baryon test`](../reference/tests.md) |
| `csv`, `xml` | [`csv`](../reference/csv-files.md#rows-as-text-the-csv-module) row by row, [`DataFrame.read_csv`](../reference/csv-files.md) for a whole table, [XML](../reference/xml.md) |
| `json` | [JSON](../reference/json.md): `json.loads(text)` gives a value to read as in Python, `float(data["mag"])`, or a struct of your own |
| `urllib.parse` | [`quote`, `urlencode` and `parse_qs`](../reference/python-modules.md#urllibparse), as in Python: `import urllib.parse`, then `urllib.parse.quote(text)`, or `from urllib.parse import quote` |
| `pickle` | [JSON](../reference/json.md): `json.dump` keeps a value in a file, a struct that names `json.Record` too |
| `decimal` | whole cents in an `int`, written as `f"{cents / 100:.2f}"` |
| `tkinter` | [`gui`](../reference/gui.md) |
| `urllib.request`, `smtplib`, `sqlite3`, `logging`, `threading` | not here yet; a loop over many cores is [`prange`](../reference/parallel-loops.md) |

## 9. The ten errors you will meet first

Most errors of the first hour come from two habits: giving one value two names, and letting a
variable or a list hold values of several types. This program has ten of them. Each line would be
fine in Python, or wrong only once it runs:

File `survey/main.byn`:

```python
def note(log: list[str], line: str):
    log.append(line)


def place(names: list[str], wanted: str) -> int | None:
    for i, name in enumerate(names):
        if name == wanted:
            return i
    return None


def main():
    names = ["Altair", "Deneb", "Rigel"]
    tonight = names
    note(tonight, "Vega")
    print(len(names), len(tonight))

    stars = ["Altair", "Deneb", "Rigel"]
    first = stars[0]
    for star in stars:
        if star == "Deneb":
            stars.remove(star)
    print(first, place(stars, "Rigel") + 1)

    counts = Array([3.0, 1.0, 2.0])
    start = counts[:2]
    total = 0
    for count in counts:
        total += count
    print(start, total, ["Rigel", 0.13])

    squares: list[int] = []
    for i in prange(4):
        squares.append(i * i)
```

`baryon check` reports them all at once. Each says where it is and why, and most end with your own
line corrected, ready to paste:

```text
$ baryon check survey
error: `line` is borrowed from the caller, so it cannot be moved
 --> main.byn:2:16
  |
2 |     log.append(line)
  |                ^^^^ moved here
  = note: a call only lends its values, so the function cannot store or return one; move a copy instead: `log.append(line.copy())`, or take it over with `line: Owned[str]`

error: `log` is a read-only parameter, so it cannot be changed
 --> main.byn:2:5
  |
2 |     log.append(line)
  |     ^^^ changed here
  = note: to change the caller's value, declare `log: InOut[list[str]]`; to change a copy, start with `work = log.copy()`

error: `names` was moved
  --> main.byn:16:15
   |
16 |     print(len(names), len(tonight))
   |               ^^^^^ read after the move
  ::: main.byn:14:15
   |
14 |     tonight = names
   |               ----- `names` moved here
   = note: a value has one owner, so once it is moved `names` no longer holds it; to keep both, move a copy: `tonight = names.copy()`

error: `stars[0]` belongs to `stars`, so it cannot be moved out
  --> main.byn:19:13
   |
19 |     first = stars[0]
   |             ^^^^^^^^ moved out of an element
   = note: move a copy instead: `first = stars[0].copy()`

error: `stars` cannot be changed while a loop goes over it
  --> main.byn:22:13
   |
22 |             stars.remove(star)
   |             ^^^^^ changed here
  ::: main.byn:20:17
   |
20 |     for star in stars:
   |                 ----- the loop goes over `stars` here
   = note: loop over a copy instead: `for star in stars.copy():`

error: this value may be `None`
  --> main.byn:23:18
   |
23 |     print(first, place(stars, "Rigel") + 1)
   |                  ^^^^^^^^^^^^^^^^^^^^^ has type `i64 | None`
   = note: give it a name and check it first: `if value is not None:`

error: a slice of an array cannot be kept
  --> main.byn:26:13
   |
26 |     start = counts[:2]
   |             ^^^^^^^^^^ a view of the array's memory
   = note: a slice shows part of an array and holds no numbers of its own; to keep it, copy it: `start = counts[:2].copy()`

error: `+=` gives `f64`, but the target has type `i64`
  --> main.byn:29:9
   |
29 |         total += count
   |         ^^^^^^^^^^^^^^ would change the target's type
   = note: `total` started as a whole number; start it as a float: `total = 0.0`

error: list items must share one type, found `str` and `f64`
  --> main.byn:30:35
   |
30 |     print(start, total, ["Rigel", 0.13])
   |                                   ^^^^ a different type
   = note: a list holds values of one type; a tuple, `(1, "a")`, or a `Struct` holds different ones

error: iterations of this parallel loop all write `squares`
  --> main.byn:34:9
   |
34 |         squares.append(i * i)
   |         ^^^^^^^ not a reduction
  ::: main.byn:33:14
   |
33 |     for i in prange(4):
   |              --------- iterations run in parallel
   = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
   = note: to keep a value for one iteration, assign a new variable inside the loop

checked 1 file(s): 10 error(s)
```

| The error | What it means |
| --- | --- |
| `line` is borrowed from the caller | A call lends the function its values. Keeping one takes a copy, or a parameter that takes the value over, `Owned[str]` |
| `log` is a read-only parameter | A function that changes what it is given says so: `InOut[...]` |
| `names` was moved | `tonight = names` gave the list its new name and took the old one away, since a value has one owner |
| `stars[0]` belongs to `stars` | Taking the text out would leave a hole in the list. Numbers are copied by themselves, so `xs[0]` of a list of numbers is fine |
| `stars` cannot be changed while a loop goes over it | Python lets you, and skips the element after each one removed |
| this value may be `None` | The function returns `None` when it finds nothing. After `if at is not None:`, `at` is a plain number |
| a slice of an array cannot be kept | As in NumPy, a slice shows the array's own memory, so a kept one would change with the array, or outlive it |
| `+=` gives `f64`, but the target has type `i64` | `total = 0` is a whole number and stays one. `i64` and `f64` are the full names of `int` and `float` |
| list items must share one type | Things that belong together, such as a name and a brightness, make a class |
| iterations of this parallel loop all write `squares` | Two cores would append at the same moment. Give each pass its own element of an array |

Two more come with the first program that cleans up words or keeps things in a file:

| You write | What to write |
| --- | --- |
| `for word in words:` and in it `word = word.strip()` | a name of its own, `clean = word.strip()`: the loop lends `word`, and does not give it away |
| `return []` or `return {}` in a function that declares nothing | the return type after the parameters, `-> list[str]` or `-> dict[str, int]` |

With each corrected, the program runs. `Star` replaces the mixed list, and `f64(...)` makes the
whole numbers fit an array of floats:

File `corrected/main.byn`:

```python
class Star(Struct):
    name: str
    magnitude: float


def note(log: InOut[list[str]], line: str):
    log.append(line.copy())


def place(names: list[str], wanted: str) -> int | None:
    for i, name in enumerate(names):
        if name == wanted:
            return i
    return None


def main():
    names = ["Altair", "Deneb", "Rigel"]
    tonight = names.copy()
    note(tonight, "Vega")
    print(len(names), len(tonight))

    stars = ["Altair", "Deneb", "Rigel"]
    first = stars[0].copy()
    for star in stars.copy():
        if star == "Deneb":
            stars.remove(star)
    at = place(stars, "Rigel")
    if at is not None:
        print(first, at + 1)

    counts = Array([3.0, 1.0, 2.0])
    start = counts[:2].copy()
    total = 0.0
    for count in counts:
        total += count
    print(start, total, [Star("Rigel", 0.13)])

    squares = Array.zeros(4)
    for i in prange(4):
        squares[i] = f64(i * i)
    print(squares)
```

```text
$ baryon run corrected
3 4
Altair 2
[3. 1.] 6.0 [Star(name='Rigel', magnitude=0.13)]
[0. 1. 4. 9.]
```

[Ownership errors and how to fix them](ownership-rules.md) goes through the rest of the first kind,
one by one.

## 10. Where to go next

- [Ownership errors and how to fix them](ownership-rules.md): rule 3 above is the one with no
  Python counterpart, and this page has each of its errors with the fix.
- [Coming from NumPy](numpy.md) and [a worked analysis with DataFrame](dataframes.md) do for NumPy
  and pandas what this page does for Python.
- [What works and what is coming](../reference/status.md) says what the compiler builds today.
