# Tuples, lists, dictionaries, sets and optional values

The types that hold other values, continuing [Types](types.md): tuples, lists, dictionaries,
sets and `T | None`, a value that may be missing.
[What works and what is coming](status.md#types) says which parts of this page the compiler builds
into programs yet.

## Tuples

`(a, b, c)` is a tuple: a fixed number of values, each with its own type, written `tuple[int, f64]`.
Tuples unpack in assignments and `for` loops: `x, y, z = position`.
A constant index counts from the end when it is negative, as in Python: `position[-1]` is `z`. One
past either end, such as `position[3]`, is a compile error, `tuple index out of range`, where Python
raises `IndexError` when it runs. See [below](#positions-and-slices) for an index in a variable and
for slices. A `for` loop over a tuple needs items of one type; inside a generic function, `for v in (x, 1)` with `x: T` is an
error too, since `T` may be another type in each instance.

A tuple never changes, as in Python
([decision 0118](../decisions/0118-tuples-never-change.md)): `position[0] = 1.0` and
`position[0] += 1.0` are compile errors. Give the variable a new tuple, which costs no more, or use
a [struct](structs.md), whose fields can change:

```python
def main():
    pair = (1, 2)
    pair = (8, pair[1])           # numbers are copied out of the old tuple
    named = ("sun", [1.0, 2.0])
    name, masses = named          # text and lists move out, by unpacking it
    named = ("moon", masses)
    named[1].append(3.0)          # what an item holds may still change
    print(pair, named)            # (8, 2) ('moon', [1.0, 2.0, 3.0])
```

An `InOut` parameter takes a list, dict, array or struct from a tuple, `grow(named[1])`, and changes
what is in it. It takes no number, `bool`, text, enum member or tuple from one, since the function
could only put another in its place.

Where the tuple's type is written, in an annotation, a return type or a parameter, an item may
be `None` or a plain value where that type has a `T | None`, and a member where it has a union,
as in Python:

```python
def root(x: f64) -> tuple[f64, f64 | None]:
    if x < 0.0:
        return (x, None)
    return (x, x ** 0.5)
```

With no type written, a tuple or dict whose part is only ever `None`, such as
`print((1.5, None))` or `{"a": None}`, is a compile error for now: the compiler does not yet
store the type `None` on its own inside another value. Write the type
with room for a value, `t: tuple[f64, f64 | None] = (1.5, None)`.

`+` joins two tuples and `*` repeats one, as in Python: `(2, 3) + (4,)` is `(2, 3, 4)`, for a shape
with one more axis, and `(0,) * 3` is `(0, 0, 0)`. The number of items is part of a tuple's type, so
`*` takes a number written out, for 256 items at most; a list repeats any number of times,
`[0] * n`. The new tuple holds a copy of each item, so the items are numbers, `str`s, other
[`Copy` types](copy-types.md) or tuples of these. For an item that copies only when asked, such as a
list, unpack the tuples and write the new one out.

### Comparing tuples and lists

Two tuples, or two lists, compare item by item, as in Python:

```python
if image.shape == model.shape and pixel != (255, 0, 0):
    print((1, 2) < (1, 3), (1, 2) < (1, 2, 0), [3, 1] >= [2, 9])  # True True True
```

- **`==`** is `True` when the lengths are the same and every pair of items is equal. It stops at
  the first pair that is not, so two long lists that differ early compare fast.
- **`<`, `<=`, `>` and `>=`** order the two by their first unequal pair, or by their lengths when
  one is the start of the other. Every item needs an order: a `bool`, an enum member, a complex
  number or a `T | None` among them is a compile error, as it is on its own.
- **`x in t`** is `True` when an item of `t` equals `x`. Items of other types are passed over, so
  `1 in (1, "a")` is `True`, and a value that could equal none of them is a compile error.
  `None in t` asks whether an item is `None`.
- **`min(t)` and `max(t)`** of a tuple of numbers are those of its items written as arguments,
  `max(t[0], t[1])`: a value of the type they mix to.

A pair of items follows the rules of the two on their own. An `i64` beside a `str`, or a variable
`u8` beside an `i64`, is a compile error, and number literals take the type of the item across from
them, so `pixel == (255, 0, 0)` works for a tuple of `u8`s. Items may be tuples, lists and
`T | None` themselves. Two structs of one type are compared by the
[`__eq__`](operators.md) their class defines for them, `def __eq__(self, other: Star) -> bool`, so
`star in stars` and `stars.count(star)` call it for each star until they have the answer. A struct
without one, one inside an ordering such as `<`, and dicts and arrays inside a tuple or a list are a
compile error.

A NaN equals nothing, itself included, and so a tuple or a list that holds one is not equal to
itself. Python first asks whether the two items are the same object, so its answer there depends on
where each NaN came from.

### Positions and slices

`names[i]` takes a position that only the running program knows, and `shape[1:]` a part of the tuple
as a new tuple:

```python
def main():
    names = ("red", "green", "blue")
    for i in range(4):
        print(names[i % 3], end=" ")  # red green blue red
    grid = Array.zeros((2, 3, 4))
    print(grid.shape[1:], names[::-1])  # (3, 4) ('blue', 'green', 'red')
```

- **A position in a variable** needs a tuple whose items share one type, since the type of
  `names[i]` must be known. One outside the tuple panics, as for a list, and a negative one counts
  from the end only when it is written as a constant.
- **A slice** takes constants, `t[1:]`, `t[:-1]` or `t[::2]`, since the number of items is part of a
  tuple's type; a list takes any numbers. One past either end is a compile error.
- **Both copy** the items they read, so the items are numbers, `str`s, other
  [`Copy` types](copy-types.md) or tuples of these. Keep a list or an array in a list, where
  `xs[i]` reads it in place.

## Lists

`list[T]` is a growable sequence of values of one type `T`, stored contiguously on the heap: Rust's
`Vec`, C++'s `std::vector`. It supports `append`, `insert`, `extend`, `pop`, `remove`, `clear`,
`copy`, `sort`, `reverse`, `index`, `count`, `len`, indexing, slicing, `+` and `*`, `in`,
[comparisons](#comparing-tuples-and-lists), iteration and list comprehensions. A list is for
building up data of unknown length; convert it to an `Array` with `Array(values)` for numeric work.

- **`copy`** makes a new list holding a copy of each element, which is how to keep a list and
  also pass it on, since a list moves ([values and references](values-and-references.md#moves)).
- **`+`** joins two lists of one type into a new one, and **`*`** repeats a list, so `[0.0] * n` is
  a list of `n` zeros. A count of 0 or below gives an empty list, and one that gives more than
  memory holds stops the program, where Python raises `MemoryError`. As `+` on text does, both leave
  their lists as they were and copy the elements: numbers, `bool`s, enums, `str`s and other types
  that copy.
- **Structs, arrays, lists and other elements that own memory are copied only where you say so.** A
  slice, `+` or `*` of a list of them is a compile error, which shows the copies to write:
  `[stars[i].copy() for i in range(1, len(stars))]` for `stars[1:]`, and `a.copy() + b.copy()` for
  `a + b`. Python's new list would hold the same objects, which Baryon does not have, and copying
  a list of images unasked could take gigabytes. To read part of a list, loop over the positions,
  `for i in range(1, len(stars))`, which copies nothing. A list that no variable holds gives its
  elements up, so `rows += [[1, 2]]` needs no copy, and a grid is
  `[[0] * width for _ in range(height)]`, as it should be in Python too. A struct whose fields are
  all numbers, or other types that copy, can say that its copies need no asking:
  `class Pixel(Struct, Copy)` ([copy types](copy-types.md)), and a list of them is sliced as a list
  of numbers is. The error says so where it applies. A `Path` is copied as the text it is.
- **`values += more`** and **`values.extend(more)`** add the elements of the list `more` to the
  end of `values`, where it is, and `values *= n` repeats it. Only a list can be added: for a
  range, write `[i for i in range(n)]`. A list written out takes the type of the one it joins, so
  `[1.5] + [2]` is `[1.5, 2.0]`.
- **A slice**, `values[1:n]`, is a new list too, as in Python, unlike an array slice, which is a
  view. Its bounds follow the rules of [array slicing](arrays.md#slicing), so a bound past the
  end panics. A slice of structs, arrays or lists needs its copies written, as above.
- **`x in values`** compares `x` with each element in the type both convert to, as `==` does:
  `2.5 in [1, 2, 3]` is `False`, and `300 in` a `list[u8]` is `False`. A value that can never
  equal an element, such as a `str` in a `list[int]`, is a compile error. A list written out there,
  `code in [1, 2, 5]` or `unit in ["deg", "rad"]`, costs only the comparisons: no list is made,
  unless it holds text that is computed, such as an f-string.
- **`pop`** takes the last element out and gives it, and `values.pop(i)` the one at `i`, moving
  those after it down. The index follows the rules of `values[i]`: `values.pop(-2)` counts from the
  end, and one that is out of range, or negative when the line runs, panics.
- **`insert`**, `values.insert(i, x)`, puts `x` before the element at `i`, moving that one and those
  after it up. As in Python, any negative `i` counts from the end, and an `i` past either end puts
  `x` there with no error: `values.insert(100, x)` appends to a short list.
- **`clear`** takes every element out and frees the list's memory.
- **`del values[i]`** takes the element at `i` out and drops it, and `del values[i:j]` those of a
  range, as in Python: `del values[:2]` the first two, `del values[:]` every one. The position and
  the range follow the rules of [reading them](#lists), so one past the end panics. The elements
  after it move forward, in one pass however many leave. A range with a step, `del values[::2]`, is
  not built yet.
- **`insert` and `pop` at the front** move every element, as in Python: about 17 µs for 100,000
  numbers. To take from the front of a long list many times, step an index through it instead.
- **`index`**, `values.index(x)`, gives the position of the first element equal to `x`, and
  **`remove`**, `values.remove(x)`, takes that element out and moves those after it down. They
  compare as `x in values` does. `values.index(x, start, stop)` looks only at the elements a slice
  `values[start:stop]` takes in Python, where a bound past either end becomes that end. A value that
  is not there panics, where Python raises a `ValueError`: `'flux' is not in the list`. Ask
  `if x in values:` first when it may be missing.
- **Assigning to a slice**, `values[i:j] = more`, replaces the elements in the range with copies
  of those of the list `more`, which may be longer or shorter, so the list grows or shrinks as
  in Python. `values[i:i] = more` inserts at `i`, and `more` stays as it was. It rebuilds the
  list, one pass over both. A slice with a step, `values[::2] = more`, writes over the elements
  it takes, in place, so `more` must have as many: any other length panics, where Python raises a
  `ValueError`, `attempt to assign sequence of size 3 to extended slice of size 2`.
  `values[::-1] = values` turns a list round. The elements must be of a type that `+` copies too:
  for a list of lists or of structs that move, assign them one by one.
- **Unpacking**, `y, x = position`, gives each name an element, in assignments and as the target
  of a loop, `for y, x in positions`. The list's length is checked when it runs, and a list of
  another length panics with both counts: `too many values to unpack (expected 2, got 3)`. A
  list of numbers is only read, so it stays usable. One whose elements own memory, such as a
  `list[str]`, moves into the names, as a tuple does; `a, b = names.copy()` keeps it.
  Brackets around the names, `[y, x] = position`, change nothing. One name may have a star, see
  [star targets](#star-targets).
- **`sort`** puts the list itself in order, in the order [`sorted`](#lists) gives, and
  `values.sort(reverse=True)` from the largest. It makes no copy and gives `None`, as in Python.
  It takes numbers, `bool`s, `str`s and tuples of those, and with
  [`key=`](#sorting-by-a-key) a list of any type, sorted by what a function gives.
- **`reverse`** turns the list itself round, whatever its elements are, in one pass.
- **`count`** is how many elements equal a value, compared as `x in values` compares them, so
  `[1, 2, 1].count(1.0)` is 2 and a value that could equal none is a compile error.
- **An empty list** needs its type written: `columns: list[i64] = []`.

A list display of numbers or `bool`s written out, such as a table of 100,000 measured values,
compiles to one constant table that is copied into each new list it makes, so its build time
grows only with its length: 100,000 floats take about 0.1 s of machine code with `--release`. A
display that its function only reads is not copied at all: a table of coefficients inside a
function, `table = [0.5, 1.5, 2.5]` then `table[i]`, `len(table)`, a loop over it or a call that
borrows it, costs nothing to make however long it is, so it need not be passed in from outside.
Appending to the list, assigning to an element, returning it or moving it into something else
makes the copy. A
long display of other values, such as 10,000 short lists, still builds slowly with `--release`,
49 s for that one ([roadmap](../../ROADMAP.md) idea I.75).

A list's items share one type, so `[1, "a"]` is a compile error. `None` is the one exception:
items of one type `T` and `None` make a `list[T | None]`, a list of
[optional values](#optional-values), with no annotation. `[1.5, None, 2.5]` is a
`list[f64 | None]`, wherever it is written and whichever item comes first. Two types other
than `None` stay an error, with or without a `None` beside them, and so does a `None` in a list
whose written type has no room for one, such as `values: list[f64] = [1.5, None]`.

```python
def main():
    levels = [1, 2, 3, 4, 5]
    levels[1:3] = [9, 8, 7]
    levels[0:0] = [0]
    print(levels)  # [0, 1, 9, 8, 7, 4, 5]
```

`sum(values)`, `min(values)` and `max(values)` reduce a list, or a rank-1 array, of numbers, and so
they do whatever else a `for` loop goes over: `max(masses.values())`, `sum(range(10))`,
`max(zip(xs, ys))`, a tuple of one type, a set, the keys of a `dict` or an
[iterator](syntax.md#iterators) class. The items of a tuple are read where they are, so
`sum((x, y, z))` costs its additions alone. The values of the others are put in a list first, 8
bytes for each number: `sum(range(n))` for 200 million takes 1.6 GB, and the generator
`sum(i for i in range(n))` takes none.
`sum` of `bool`s counts the `True`s, and `sum` also takes a
[generator](built-in-functions.md#generators), `sum(x * x for x in xs)`.
[`min` and `max`](#the-smallest-and-largest-element) also take a list of `bool`s, `str`s or tuples,
and Python's `key=` and `default=`.
`sum(values, start)`, or `sum(values, start=...)`, starts from `start`, and its type is the common
type of the elements and the start, as `+` mixes them. A list sums as CPython 3.12 sums it, bit
for bit: integers exactly, each `+` checked for overflow; floats with Neumaier's compensation,
which keeps the rounding error of each addition and adds it back once at the end, so
`sum([1e16, 1.0, -1e16])` is `1.0` and ten `0.1`s sum to `1.0` (the one exception is a running total
of exactly the largest `f64`, which may lose the kept errors); and complex numbers, or any numbers
with a complex start, as CPython 3.14 sums them, with that compensation in the real and in the
imaginary part, where CPython 3.13 adds them one plain `+` at a time. An array sums as
[`a.sum()`](array-methods.md#the-order-sum-adds-in) does, in NumPy's pairwise order, so array code
matches NumPy, and `sum(a, start)` is `start + a.sum()`, as `numpy.sum(a, initial=start)` is; an
array of complex numbers is not summed yet. `min` and `max` of an empty list panic, and a NaN anywhere makes
them NaN, as for an [array](array-methods.md#methods).

`list(values)` is a new list of whatever a `for` loop over `values` goes over: the keys of a
`dict`, `d.values()` and `d.items()`, `range`, `enumerate`, `zip` and `reversed`, the characters of
a `str`, a tuple whose items have one type, a rank-1 array, an [iterator](syntax.md#iterators)
class, or another list. Its elements are
copies, as `values.copy()` makes them, so changing one leaves `values` as it was.

`sorted(values)` is a new list of the same elements from the smallest, and
`sorted(values, reverse=True)` from the largest; `values` itself does not change. Numbers sort by
value and `str`s by code point, as Python orders them, and tuples by their first item, then by the
second where the first are equal. The sort is stable: equal elements keep
their order, from the largest too. Every float NaN goes last, either way, as `numpy.sort` puts it.
It copies the list, then takes O(n log n) comparisons.

More than 64 `f64`s in no order are sorted with the processor's vector instructions where it has
AVX2 or AVX-512, and from 300,000 on by every core, with the same result. On a 2.3 GHz Xeon a
million take 8 ms on one core and 4 on four, where CPython takes 240. Elsewhere, and for `f32`,
4,096 floats or more are sorted by their bits, in at most seven passes.

```python
def main():
    energies = [0.1, 0.2, 0.3]
    print(sum(energies), sum([1, 2, 3], 10))   # 0.6 16
    print(min(energies), max([3, 1, 2]))       # 0.1 3
    print(sorted(["neon", "argon"]))             # ['argon', 'neon']
    masses = {"neon": 20.18, "argon": 39.95}
    print(sorted(masses), list(masses.values()))  # ['argon', 'neon'] [20.18, 39.95]
    print(sorted([(2, "b"), (1, "z"), (2, "a")]))  # [(1, 'z'), (2, 'a'), (2, 'b')]
    print(list(range(4)), list("abc"))           # [0, 1, 2, 3] ['a', 'b', 'c']
```

### Sorting by a key

`sorted(values, key=f)` and `values.sort(key=f)` sort by what the function `f` gives for each
element, as in Python: smallest first, or largest first with `reverse=True`, and elements with
equal keys keep their order either way. `f` is called once for each element.

```python
class Star(Struct):
    name: str
    magnitude: float


def magnitude(star: Star) -> float:
    return star.magnitude


def brightest_first(star: Star) -> tuple[int, str]:
    return (int(star.magnitude), star.name.copy())


def main():
    words = ["pear", "Fig", "apple", "kiwi"]
    print(sorted(words, key=len))        # ['Fig', 'pear', 'kiwi', 'apple']
    print(sorted(words, key=str.lower))  # ['apple', 'Fig', 'kiwi', 'pear']
    print(sorted([3, -1, -2], key=abs))  # [-1, -2, 3]
    stars = [Star("Vega", 0.03), Star("Sirius", -1.46), Star("Altair", 0.76)]
    stars.sort(key=magnitude)
    print([star.name.copy() for star in stars])  # ['Sirius', 'Vega', 'Altair']
    stars.sort(key=brightest_first)
    print([star.name.copy() for star in stars])  # ['Sirius', 'Altair', 'Vega']
```

- **The key** is a function of one element, which it reads and does not change: one you write with
  `def` or as a [`lambda`](function-types.md#a-lambda), `key=lambda star: star.magnitude`, or `len`,
  `abs`, `str.lower` or `str.upper`. It gives a number, a `bool`, a `str`, or a tuple of those,
  which sorts by its first item, then by its second where the first are equal. A NaN goes last,
  either way. Any other key is a compile error that says why.
- **A key that can fail** passes its error on through the sort, as a call of it would, and leaves
  the list as it was.
- **`values.sort(key=f)`** takes a list of any type and copies nothing. `sorted(values, key=f)`
  copies the elements into a new list, so they need a [copy](copy-types.md#what-copy-makes).
- **Cost:** one call of `f` for each element, O(n log n) comparisons, and memory for the keys and
  a few integers for each element. A million structs sort by an `f64` in about 0.09 s with
  `--release`, where CPython takes 0.3 s. A sort of 200,000 pairs of a text and a number, by the
  pair or by its text, takes about 0.05 s; CPython takes 0.1 s by the pair and 0.05 s by the text.
- **A list in order already**, or that falls all the way, takes one pass, and new elements at the
  end of a sorted list are put in their places without sorting the others again: 200,000 pairs in
  7 to 12 ms, as in CPython. So appending to a sorted list and sorting it again is a good way to
  keep it sorted.

### The smallest and largest element

`min(values)` and `max(values)` give an element of a list, compared as `sorted` compares keys:
numbers, `bool`s, `str`s, or tuples of those. With `key=f` they compare what `f` gives for each
element, of any type, and give the element itself, the first one where several are equal, as in
Python.

```python
class Reading(Struct, Copy):
    time: float
    flux: float


def flux(reading: Reading) -> float:
    return reading.flux


def main():
    names = ["Vega", "Sirius", "Altair"]
    print(min(names), max(names, key=len))   # Altair Sirius
    print(max([(2, 0.5), (3, 0.1)]))         # (3, 0.1)
    readings = [Reading(0.0, 4.0), Reading(1.0, 9.0), Reading(2.0, 6.0)]
    print(max(readings, key=flux).time)      # 1.0
    late = [r for r in readings if r.time > 5.0]
    peak = max(late, key=flux, default=None)
    if peak is None:
        print("no reading")                  # no reading
    empty: list[float] = []
    print(max(empty, default=0.0))           # 0.0
```

- **An empty list** stops the program, unless `default=` says what to give. `default=` is a value
  of the elements' type, or `None`, which makes the result a `T | None` to check before use. It
  takes a rank-1 array of numbers too.
- **`key=`** takes the functions a [sort](#sorting-by-a-key) takes, and an error from one passes on.
- **The result is a new value**, so the elements are numbers and other [`Copy` types](copy-types.md)
  or `str`s, as for `sorted`. For a list of anything else, sort it where it is,
  `values.sort(key=f)`, and use its first element.
- **A NaN** among the numbers or keys is the result of both `min` and `max`, and ends the search,
  so `f` is not called for the elements after it. Inside a tuple a NaN compares as in Python,
  neither smaller nor larger than any number.
- **A `dict`** gives its smallest or largest key, `max(counts, key=lambda word: counts[word])`, a
  `set` its elements, a `str` its characters, and `max(counts.items(), key=lambda pair: pair[1])`
  the pair with the most. These, `range`, `zip` and the like are put in a list first, which is freed
  at the end of the call.
- **Two or more values**, `max(a, b)`, take no keyword: write `max([a, b], key=f)`.
- **Cost:** one pass, with one call of `f` for each element and no memory: what a loop written by
  hand costs. Only the result is copied.

### Star targets

A star takes the items that the other names of an assignment leave, as a new list, as in Python.
It may stand first, last or between the others, and the list is empty when nothing is left:

```python
def main():
    name, *columns = "vega 0.03 0.03 7.68".split()
    print(name, columns)  # vega ['0.03', '0.03', '7.68']
    first, *middle, last = [1, 2, 3, 4]
    print(first, middle, last)  # 1 [2, 3] 4
    *folders, file = "data/2026/m31.fits".split("/")
    print(folders, file)  # ['data', '2026'] m31.fits
    x, *others = Array([1.5, 2.5, 3.5])
    print(x, others)  # 1.5 [2.5, 3.5]
```

- **The value** is a list, an array of rank 1 or a tuple, and the star's name is a `list` in every
  case. The items a star takes from a tuple must share one type and be at least one, since the
  type of an empty list could not be known: `label, *numbers = ("a", 1, 2)`.
- **Too few items** for the names without a star panic when the line runs:
  `not enough values to unpack (expected 2, got 1)`. Python's message says `at least 2`.
- **Moves** are those of any [unpacking](#lists). Numbers are copied, so the value stays usable.
  Items that own memory, such as `str`, move out of the list, which becomes the star's name's:
  nothing is copied, and `first, *rest = names.copy()` keeps `names`.
- **`*_`** drops the items: `first, *_ = line.split()`. Of numbers it makes no list.
- **Where:** in the outer names of an assignment, one star in each. In a `for` loop, or inside
  other names, `a, (b, *c) = e`, a star is a compile error for now: name the item, and unpack it on
  a line of its own.
- **Cost:** one pass over the items under the star. For items that own memory, one pass over the
  list for each name before the star, which moves the others down.

## Dictionaries

`dict[K, V]` maps keys of type `K` to values of type `V`, as Python's `dict` does: a hash table
that keeps its entries in the order they were first added
([decision 0035](../decisions/0035-dict.md)). A key is an integer, `bool`, `str`, enum or a tuple
of them. A float cannot be a key, because floats are not compared exactly (`0.1 + 0.2` is not
`0.3`), so `{0.3: "x"}[0.1 + 0.2]` would miss; bin the value to an integer first. A struct cannot
be a key either; use a tuple of its fields.

`dict(pairs)` makes one of a list of pairs, `dict(zip(names, masses))`, `dict(enumerate(names))` or
any loop that gives pairs, the last value winning where a key comes twice, and `dict(other)` is a
copy. As with `list(values)`, the keys and values are copies.

```python
def main():
    masses = {"Ar": 39.948, "He": 4.0026}  # dict[str, f64], from the first entry
    masses["Ne"] = 20.180                  # a new key goes last
    masses["He"] = 4.003                   # an existing key keeps its place
    print(len(masses), masses["Ne"], "Xe" in masses)  # 3 20.18 False
    print(masses.get("Kr", 83.798))        # 83.798: the default, the dict is unchanged
    print(masses.pop("Ar"))                # 39.948, and the entry is gone
    for name, mass in masses.items():      # He 4.003, then Ne 20.18
        print(name, mass)

    counts: dict[int, int] = {}            # an empty dict needs its type written
    for i in range(10):
        k = i % 3
        if k in counts:
            counts[k] += 1                 # updates the entry in place
        else:
            counts[k] = 1

    squares = {i: i * i for i in range(5) if i != 2}  # {0: 0, 1: 1, 3: 9, 4: 16}
    lengths = {name: len(name) for name in ["Ar", "Ne"]}
    seen: dict[str, int] = {}
    for word in ["a", "b", "a"]:
        count = seen.setdefault(word, 0)   # 0 the first time, and an entry for the word
        seen[word] = count + 1
    seen.update(lengths)                   # sets "Ar" and "Ne", keeps "a" and "b"
    del seen["a"]                          # removes the entry; a missing key panics
    seen.clear()                           # empty, and still a dict[str, int]
```

| Operation | Meaning |
| --- | --- |
| `{k: v, ...}`, `{}` | A display. The types come from the annotation or the first entry |
| `d[k]` | The value for `k`, read, written or updated in place. A missing key panics: `key 'Xe' is not in the dict` |
| `d[k] = v` | Sets the value, adding the key last when it is missing |
| `k in d`, `k not in d` | Whether the key is there |
| `len(d)` | The number of entries |
| `d.get(k)`, `d.get(k, default)` | A copy of the value, or `None` or the default when the key is missing. Values must copy, a `T \| None` of a type that copies included, or be `str`, or tuples of them; a `list` or an array would be a hidden large copy, so ask with `in` and read `d[k]`. The default is computed first, as in Python, and is passed with the key as one call's arguments: on a variable `n` narrowed from `None`, `d.get(n.tag, n.name)` is an error, since moving `n.name` takes all of `n`, the key's too |
| `d.pop(k)`, `d.pop(k, default)` | Takes the entry out and gives its value; a missing key panics, or gives the default. The default is computed first, as in Python, with the key, as for `get` |
| `d.setdefault(k, default)` | A copy of the value for `k`, after adding `k` with `default` when it is missing. Values must copy or be `str`, as for `get`; to group into lists, use a [`defaultdict`](#grouping-with-defaultdict) |
| `d.update(other)` | Sets each entry of `other`, a dict of the same type, in `other`'s order. `other` keeps its entries: `d` takes a copy of each, lists included, so the keys and values must have one |
| `a \| b`, `a \|= b` | A new dict with the entries of `a`, then those of `b` as `a.update(b)` sets them; `\|=` changes `a` itself. Both are dicts of one type, whose values are copied unasked: numbers, `str`s, other `Copy` types and tuples of these. For lists or structs, write `both = a.copy()` and `both.update(b)` |
| `{**a, k: v}` | A new dict with the entries of `a` among those written out, a later one taking the place of an earlier one with its key. The values are those `\|` takes |
| `d.clear()` | Removes every entry |
| `del d[k]` | Removes the entry; a missing key panics |
| `d.copy()` | A new dict with a copy of each key and value ([What `.copy()` makes](copy-types.md#what-copy-makes)) |
| `{k: v for x in e if c}` | A dict comprehension: one entry per pass, a repeated key keeping its first place and its last value |
| `for k in d`, `d.keys()`, `d.values()`, `d.items()` | The keys, values or `(key, value)` pairs, in insertion order; with a count, `for i, k in enumerate(d)` |

A loop borrows the dict, so its body cannot add, set or pop entries of the same dict; loop over a
copy, `for k in d.copy():`, to change the original. `keys()`, `values()` and `items()` are only for
`for` loops. A loop variable borrows a key or value that does not copy, such as a `list` value,
so keep a copy to store it elsewhere: `out.append(v.copy())`. A key is copied in by `d[k] = v`,
`setdefault` and a comprehension, so the variable it came from stays usable, as in Python. A dict
moves like a list ([values and references](values-and-references.md#moves)). Lookups hash with a
fixed seed, so a program behaves the same on every run. `popitem` and `fromkeys`
are not in the language yet.

### Counting with `Counter`

`collections.Counter` counts equal values, with Python's names (roadmap 1.7.94 and 1.7.108). It is a
struct that holds a `dict[K, int]`, and a value never seen has the count 0:

```python
from collections import Counter


def main():
    counts = Counter("the cat and the dog and the bird".split())
    print(counts)  # Counter({'the': 3, 'and': 2, 'cat': 1, 'dog': 1, 'bird': 1})
    print(counts["the"], counts["fish"])  # 3 0
    print(counts.most_common(2))          # [('the', 3), ('and', 2)]
    for word, n in counts.items():        # in the order first seen
        print(word, n)

    lengths: Counter[int] = Counter()     # an empty one needs its type written
    for word in ["cat", "bird", "dog"]:
        lengths[len(word)] += 1
    print(lengths[3], lengths.total())    # 2 3
```

| Operation | Meaning |
| --- | --- |
| `Counter(xs)`, `Counter(text)` | The counts of a list's elements, or of the characters of a `str` |
| `Counter(d)` | The counts a `dict` gives, copied |
| `Counter()`, `Counter[str]()` | No counts yet, with the type from where it is stored, or written |
| `c[x]`, `c[x] = n`, `c[x] += n`, `del c[x]` | The count of `x`, read, written, updated, forgotten. A missing `x` reads as 0 and is not added, and `del` of one does nothing |
| `x in c`, `len(c)`, `for x in c` | Whether `x` has a count, how many values have one, and each value in the order first seen |
| `c.keys()`, `c.values()`, `c.items()` | New lists of the values, the counts and the pairs, so `sorted(c.keys())` and `sum(c.values())` work |
| `c.get(x)`, `c.get(x, default)` | The count, or `None` or the default when `x` has none |
| `c.most_common(n)`, `c.most_common()` | The `n` largest counts, or all, each as `(value, count)`, the largest first; equal counts keep the order first seen |
| `c.update(xs)`, `c.subtract(xs)` | Counts the elements of a list, or adds another `Counter`'s counts; `subtract` takes them away, below 0 too |
| `c.total()`, `c.elements()` | The sum of the counts, and a list with each value as many times as its count |
| `a + b`, `a - b`, `a == b` | The counts added or taken away, keeping those above 0; whether every count is equal, one not there being 0 |
| `a & b`, `a \| b` | The smaller or the larger of the two counts of each value, keeping those above 0 |
| `print(c)`, `str(c)` | Python's text, the largest counts first |

Values are what a `dict` key may be. Counting costs what the loop
`counts[x] = counts.get(x, 0) + 1` costs over a `dict`. Differences from Python: `elements()`,
`keys()`, `values()` and `items()` are lists, and keyword counts, `Counter(cats=4)`, are not built.
`c.counts` is the `dict` itself, for what only a `dict` does.

### Grouping with `defaultdict`

`collections.defaultdict` is a `dict` that makes the value of a key it does not have when the key is
asked for (roadmap 1.7.112), so grouping needs no `if`:

```python
from collections import defaultdict


def main():
    stars = [("Vega", "A"), ("Sirius", "A"), ("Sun", "G")]
    groups: defaultdict[str, list[str]] = defaultdict(list)
    for name, kind in stars:
        groups[kind].append(name.copy())
    for kind, names in groups.items():
        print(kind, names)                         # A ['Vega', 'Sirius'], then G ['Sun']
    lengths: defaultdict[str, int] = defaultdict(int)
    for name, kind in stars:
        lengths[kind] += len(name)
    print(dict(lengths), max(lengths.values()))    # {'A': 10, 'G': 3} 10
```

- **Its type is written**, on the variable or in the call, `defaultdict[str, list[str]](list)`,
  since `defaultdict(list)` alone does not say what the keys are or what the lists hold.
- **What makes a value** is `list`, `dict`, `set`, `int`, `float`, `str` or `bool`, for an empty one
  of the values' type, or a function or `lambda` with no parameters: `defaultdict(lambda: 5)`. It is
  called once, when the `defaultdict` is made, and each new key gets a copy of what it gave. Python
  calls it for each key, which differs only for a function that gives something new each time. So the
  values must have a copy: a struct with `__del__`, or a list of them, is an error unless the struct
  has a `copy` method.
- **`groups[key]` changes `groups`** when the key is new, though it reads as if it only looked. So a
  parameter that is only read, `groups: defaultdict[str, list[str]]`, cannot be indexed: take
  `InOut[...]`, or ask `key in groups` and `groups.get(key)`, which add nothing. A
  [parallel loop](parallel-loops.md) refuses `groups[i]` for the same reason, as its iterations
  would change one table at once.
- It has the `dict`'s `in`, `len`, `del`, `get`, `keys()`, `values()`, `items()`, `clear()` and
  loops, and `dict(groups)` is a plain `dict` with copies of its entries.
- **`print(groups)`** shows the entries, `defaultdict({'A': ['Vega']})`; Python names the factory
  too.
- **Cost:** two lookups for a key that is there, where a `dict` takes one.

### A queue with `deque`

`collections.deque` is a list that grows and shrinks at both ends at the same small cost, where
`xs.pop(0)` moves every item. Use it for a queue, or with `maxlen` for the last values of a stream:

```python
from collections import deque


def main():
    waiting = deque([3, 4, 5])
    waiting.append(6)
    first = waiting.popleft()
    last = waiting.pop()
    print(first, last, len(waiting))                        # 3 6 2
    recent: deque[float] = deque(maxlen=3)
    for flux in [1.0, 2.0, 6.0, 4.0]:
        recent.append(flux)
    print(list(recent), sum(recent) / len(recent))          # [2.0, 6.0, 4.0] 4.0
```

`append`, `appendleft`, `pop`, `popleft`, `extend`, `extendleft`, `rotate`, `reverse`, `clear`,
`len(d)`, `d[i]`, `d[i] = x`, `print(d)`, loops and `maxlen` work as in Python. `d[i]` gives a copy.
An index past either end, and `pop` of an empty one, panic as a list's do. Not built: `insert`,
`remove`, `index`, `count`, `x in d` and `==`; put the items in a list, `list(d)`, for those.

## Sets

`set[T]` holds each value once, as Python's `set` does. An element is what a `dict` key can be: an
integer, `bool`, `str`, enum or a tuple of them. A set is built on the same hash table as a
[`dict`](#dictionaries) and follows the same rules, so its elements stay **in the order they were
first added**, where a Python set keeps no order and may loop differently on each run.

```python
def main():
    primes = {2, 3, 5, 3}                  # set[int] of three elements
    odd = {n for n in range(8) if n % 2 == 1}
    print(primes | odd)                    # {2, 3, 5, 1, 7}
    print(primes & odd, primes - odd)      # {3, 5} {2}
    print(primes ^ odd, {3} <= primes)     # {2, 1, 7} True

    seen: set[str] = set()                 # an empty set needs its type written
    for star in ["Vega", "Rigel", "Vega"]:
        if star in seen:
            print("again:", star)
        seen.add(star)                     # `star` stays usable
    seen.discard("Deneb")                  # not there: nothing happens
    seen.remove("Rigel")                   # a missing element panics
    seen |= {"Altair"}
    print(seen, len(seen), sorted(seen))   # {'Vega', 'Altair'} 2 ['Altair', 'Vega']
```

| Operation | Meaning |
| --- | --- |
| `{a, b, ...}`, `set()` | A display, and the empty set. `{}` is an empty `dict`, as in Python |
| `set(xs)` | The different elements of what a `for` loop goes over: a list, a `dict` or its views, a `range`, a `str`, an array, another set |
| `{f(x) for x in e if c}` | A set comprehension |
| `x in s`, `x not in s`, `len(s)` | Whether the element is there, and how many there are |
| `s.add(x)` | Adds `x` last, or leaves the set as it is when `x` is there |
| `s.remove(x)`, `s.discard(x)` | Takes `x` out. When it is missing, `remove` panics, `'Xe' is not in the set`, and `discard` does nothing |
| `s.pop()` | Takes the newest element out and gives it. An empty set panics, `pop from an empty set` |
| `s.update(other)`, `s.clear()`, `s.copy()` | Adds the elements of another set, removes every element, and gives a new set |
| `a \| b`, `a & b`, `a - b`, `a ^ b` | In both or either, in both, in `a` only, in one but not both: a new set, the elements of `a` first |
| `a \|= b`, `a &= b`, `a -= b`, `a ^= b` | The same, changing `a` in place |
| `a <= b`, `a < b`, `a >= b`, `a > b` | Whether `a` is a subset of `b`, a smaller one, or the other way round |
| `a == b`, `a != b` | Whether they hold the same elements, in any order |
| `a.union(b)`, `a.intersection(b)`, `a.difference(b)`, `a.symmetric_difference(b)` | `a \| b`, `a & b`, `a - b` and `a ^ b` by name |
| `a.intersection_update(b)`, `a.difference_update(b)`, `a.symmetric_difference_update(b)` | `a &= b`, `a -= b` and `a ^= b` by name, as `a.update(b)` is `a \|= b` |
| `a.issubset(b)`, `a.issuperset(b)`, `a.isdisjoint(b)` | `a <= b`, `a >= b`, and whether no element is in both |
| `for x in s`, `list(s)`, `sorted(s)` | The elements in the order they were added, or sorted; with a count, `for i, x in enumerate(s)` |

- **An empty set prints as `set()`**, and any other as Python writes it, `{2, 3}`.
- **Both sides of an operator are sets of one type,** and so is what a method takes. For a list,
  write `a | set(xs)` or `a.union(set(xs))`; Python's methods take any collection, and several at
  once.
- **`pop` takes the element added last**, at the same cost at any size. Python promises no order
  there, so a program that must give one answer in both uses `sorted(s)[0]`.
- **`frozenset` is not in the language;** a tuple serves instead.
- **A set changed by the call cannot be its argument**: `s |= s` and `s.update(s)` are errors, and
  so is changing a set in a loop over it. Use `s.copy()`.
- **A set is not an element of a set**, nor a `dict` key, since it can change.
- **What is copied:** `add`, `set(xs)` and a comprehension copy an element they read from a variable
  or a list, and only when it is new; a display moves its elements in. A set moves like a list
  ([values and references](values-and-references.md#moves)).
- **Cost:** adding and looking up cost what they do in a `dict` with no value to store, and an
  operator does one lookup for each element of `a`, or of both for `|` and `^`.

## Optional values

`T | None` holds either a `T` or `None`. Before using the `T`, the program must check, and the
check narrows the type:

```python
def describe(distance: f64 | None) -> str:
    if distance is None:
        return "unknown"
    return f"{distance:.2f} m"
```

Using a `T | None` as a `T` without the check is a compile error: arithmetic, `<`, a method, an
index, `len`, `min`, `abs`, a number conversion such as `float(x)`, a `for` loop, the container
of `in` and a format specification such as `{x:5d}` all need the value. There is no null
pointer and no sentinel value: `None` on a value type costs a flag, not an allocation.

Four things take a `T | None` as it is. `print(x)` and `f"{x}"` show `None` when it is missing.
`x == y` and `x != y` mean what they mean in Python: equal when both hold equal values, or when
both are `None`, so `if code == 0:` needs no check and is `False` for a missing `code`. And
`x in c` and `x not in c` look for `x` in a list, dict or array as Python does: a missing `x`
is in none of them, so `code in [0, 1]` is `False` when `code` is `None`. In text, where Python
raises, `x` still needs the check.

A `T` or `None` goes wherever a `T | None` is expected. For a union, `T` is the whole union
without `None`: a `Cat | Dog` goes where a `Cat | Dog | None` is expected, but not where a
`Cat | Dog | Bird | None` is, since a union is not accepted where a [wider
union](structs.md#unions-of-structs) is expected yet. A list, dict or tuple written there is
typed as a `T`, so `t: tuple[i64, f64] | None = (1, 2)` holds `(1, 2.0)` and
`tags: list[str] | None = []` needs no other annotation. So does a conditional expression whose
branches are one of each: `best: f64 | None = None if empty else total / count`, or the same as a
return value or an argument. Without an expected type, the branches of a conditional must have one
type, so `None if empty else total` on its own is an error; annotate the variable. Either branch
may come first, and so may `None` in a list comprehension's value, as in
`ys: list[f64 | None] = [None if j == k else 2.5 for j in range(2)]`. A conditional of
two members of a [union](structs.md#unions-of-structs) works the same way.

The compiler follows the program's branches to know where a variable has been checked:

- Inside `if x is not None:`, and after `if x is None:` whose body ends in `return`, `raise`,
  `break` or `continue`, `x` is a `T`. `x != None` and `x == None` narrow as `is not` and `is`
  do, and `None` may stand on either side: `if None is not x:`. Once `x` is a `T`, `x is None`
  still works, but `x == None` is a compile error, as on any value that cannot hold `None`, and
  so is `case None:` in a `match` on it.
- A list comprehension's filter checks the value it guards:
  `[x + 1.0 for x in xs if x is not None]`.
- After an `if`, `x` is a `T` when every branch that carries on leaves it one, so
  `if x is None: x = 0.0` checks it too.
- `and` and `or` check their right side with what the left side tells:
  `x is not None and x > 0.0`. So does a conditional expression: `x if x is not None else 0.0`.
- `assert x is not None` checks `x` for the rest of the block.
- Assigning a `T` makes `x` a `T` until it is assigned `None` or another `T | None`. Assigning
  a variable that a check has narrowed, `x = y`, narrows `x` the same way.
- A narrowed `x` cannot be an `InOut` argument whose parameter takes `T | None`: the function
  may store `None` in it. Pass it where it is not narrowed, and check it after the call. Passed
  where the parameter takes the narrowed `T`, it stays a `T`, since the function can store only
  a `T`: `if c is not None: c.bump()` keeps `c` a `T`.
- Moving a field out of a narrowed `x`, `x.a`, takes the whole value out of `x`, so one call
  cannot move one field and also be passed another, or a value computed from it after the
  move: `take_two(x.a, x.b)` and `take_two(x.a, x.b + "!")` are errors, while
  `take_two(p.a, p.b)` on a plain struct is not, and `take_two(x.b + "!", x.a)` computes its
  value before the move (roadmap 1.9.1176). The same holds for a later key, index or view
  argument that reads `x`, `take_two(x.a, d[x.b])` (roadmap 1.9.1180), and for a field moved
  into a display beside another use of `x` in the statement, `show(x.b, [x.a, "y"][1])`, since
  the display takes the whole value where it stands (roadmap 1.9.1183), and for a read-only
  argument that takes `x` whole, `d.get(x.a, x.b)`, `d.setdefault(x.a, x.b)`,
  `x.d.get("k", x.b)`, `os.getenv(x.a, x.b)`, `df.assign(p=x.n, q=x.b)` or
  `df.fillna({"a": x.a, "b": [x.b][0]})` (roadmap 1.9.1181, 1.9.1182, 1.9.1187, 1.9.1191). Nor can a
  statement that moves `x.b` store into `x.a`, change it or use it at all: `x.a = take(x.b)`,
  `x.xs.append(x.a)`, `push(x.xs, x.a)` and `take_two(x.a, take(x.b))` are errors. To keep
  `x`, move a copy: `x.a = take(x.b.copy())`. A field narrowed inside one expression is the
  same: `Pair(x.a if x is not None else "", x.b if x is not None else "")` is an error too
  (roadmap 1.9.1188).
- Moving a narrowed `x`, or a field of it, frees what `x` held, so a statement that moves it
  reads its target's keys and indices first when the statement holds no call: `d[x.name] = x`
  works. A statement with a call computes its value first, as Python does, so
  `d[x.name.upper()] = x` is an error; read the key in a statement of its own first.
- In a `match`, the cases after `case None:` see a `T`, and so does the subject variable: a
  capture `case w:` is a `T`, and `case _:` may use `x` as one. A class pattern matches the `T`
  of a `Cat | None` before `case None:` too, as `case Cat() as c:`.
- A loop body may run many times, so a variable assigned anywhere in a loop is unchecked again
  at the start of the loop and after it.
