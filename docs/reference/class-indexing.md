# Indexing, length and loops on classes

A class of the program's own answers `x[i]`, `x[i] = v`, `del x[i]`, `v in x`, `len(x)` and a
`for` loop by defining Python's methods for them
([decision 0101](../decisions/0101-indexing-on-user-classes.md)). The compiler finds the method
when it checks the program and calls it directly, as it does for an [operator](operators.md).

```python
class LightCurve(Struct):
    times: Array[f64, 1]
    fluxes: Array[f64, 1]

    def __len__(self) -> int:
        return len(self.times)

    def __getitem__(self, night: int) -> f64:
        return self.fluxes[night]

    def __setitem__(self: InOut[Self], night: int, flux: f64):
        self.fluxes[night] = flux

    def __contains__(self, time: f64) -> bool:
        return time in self.times


def main():
    curve = LightCurve(Array.arange(0.0, 3.0, 1.0), Array([1.0, 0.5, 1.0]))
    curve[1] += 0.25
    print(curve[1], len(curve), 2.0 in curve)    # 0.75 3 True
    for flux in curve:
        print(flux)                              # 1.0, then 0.75, then 1.0
```

The [light curves example](../examples/light_curves.byn) uses all of this page.

## The methods

| Written | Calls | The method |
| --- | --- | --- |
| `x[i]` | `x.__getitem__(i)` | reads `self`, returns any type |
| `x[i] = v` | `x.__setitem__(i, v)` | takes `self: InOut[Self]`, returns nothing |
| `del x[i]` | `x.__delitem__(i)` | takes `self: InOut[Self]`, returns nothing |
| `x[i] += v` | `__getitem__`, then `+`, then `__setitem__` | `x` and `i` are computed once |
| `v in x`, `v not in x` | `x.__contains__(v)` | returns `bool` |
| `len(x)` | `x.__len__()` | returns `int`; a negative length panics |
| `float(x)`, `int(x)`, `bool(x)` | `x.__float__()`, `x.__int__()`, `x.__bool__()` | returns `float`, `int` or `bool` |

A method may raise: `x["name"]` whose `__getitem__` returns `Raises[f64, KeyError]` is handled as
any call that raises ([errors](errors.md)).

A method is looked for on the class itself. One that only an [`Embed`](structs.md) field's class
defines is not used. A class has no truth value: `if x:` is an error, and `if len(x) > 0:` or
`if bool(x):` says what is meant.

## The index

The index arrives as it is written. `x[-1]` passes -1, so a class that counts from the end does
it itself: `self.items[i if i >= 0 else len(self.items) + i]`. `x[i, j]` passes one
`tuple[int, int]`.

A class may define `__getitem__`, `__setitem__`, `__delitem__` and `__contains__` more than once,
each for another type of index or value. The index's type picks one, by the rules of
[overloaded methods](overloads.md):

```python
class Survey(Struct):
    curves: list[LightCurve]
    names: list[str]

    def __getitem__(self, star: int) -> str:                       # survey[0]
        return self.names[star].copy()

    def __getitem__(self, name: str) -> Raises[int, KeyError]:     # survey["vega"]
        for k in range(len(self.names)):
            if self.names[k] == name:
                return k
        raise KeyError(f"no star {name}")
```

## Slices

`x[1:3]` passes a `slice`, a copy type with the fields `start`, `stop` and `step`, each
`int | None`: `None` for a part left out. A `slice` indexes a list, a `str`, an array or
a frame too, so a class hands it on:

```python
class Track(Struct):
    names: list[str]
    values: Array[f64, 1]

    def __getitem__(self, rows: slice) -> Track:
        return Track(self.names[rows], self.values[rows].copy())
```

`x[1:3, 0]` passes a `tuple[slice, int]`, and `slice(1, 3)`, `slice(1, None, 2)` and `slice(3)`,
which is `:3`, write a value of the type.

In the brackets only a literal such as `-1`, or a `Final` constant, counts from the end, as in a
[range of an array](arrays.md). A computed bound that is negative, `x[n - 5:]` where `n` is 3,
panics there, before the method runs, so a method that reads a negative `rows.start` knows it was
written as one. A single index is unaffected. A class whose indices can be negative, such as one
read by lag, takes `x[slice(-k, k)]`.

A list, a `str` or an array takes from a `slice` value what it takes from the range written there,
and any negative `start` or `stop` in it counts back from the end. A bound outside then panics. An
array of `str`, an array with missing values and a `DataFrame` take one too, and stop a bound
outside at the end, as they do for a written range. A `slice` value is also a target:

```python
middle = slice(1, -1)
names = Array(["Vega", "Deneb", "Altair"])
names[middle] = "Mira"            # Vega, Mira, Altair
counts = [1, 2, 3, 4]
counts[middle] = [0]              # [1, 0, 4]
```

An item may be one of several targets, and a loop's target. Each store is a call of `__setitem__`,
made from left to right once the value is computed:

```python
curve[0], night = 0.9, 1          # curve.__setitem__(0, 0.9)
for curve[2] in [0.7, 0.8]:       # curve.__setitem__(2, ...) on each pass
    print(curve[2])
```

## In-place operators on an item

`x[i] += v` reads `x[i]`, lets the [operator](operators.md) work on it and stores the result with
`__setitem__`. `x` and `i` are computed once, before `v`. The item and `v` may be structs with
operators of their own:

```python
class Vec2(Struct, Copy):
    x: float
    y: float

    def __add__(self, other: Vec2) -> Vec2:
        return Vec2(self.x + other.x, self.y + other.y)


class Forces(Struct):
    items: list[Vec2]

    def __getitem__(self, i: int) -> Vec2:
        return self.items[i]

    def __setitem__(self: InOut[Self], i: int, force: Vec2):
        self.items[i] = force


def main():
    forces = Forces([Vec2(0.0, 0.0), Vec2(1.0, 0.0)])
    forces[1] += Vec2(0.5, 2.0)
    print(forces[1].x, forces[1].y)    # 1.5 2.0
```

An item whose class defines `__iadd__` is changed by it, and the changed item is stored. The
operator and `__setitem__` may each raise; the class keeps its old item when either does.

On an element handed out by `Borrow`, the next section's form, the element itself stays as it is
until `__setitem__` stores the new one. So a `str`, a list, a set, a dict or an array is copied
first, which costs what `x[i] = x[i] + v` does. Where one of those is large, change it in place
instead, `x[i].append(v)`. An element whose class defines `__iadd__` is an error, since the copy
would be one the program does not show.

## A new value, or the element itself

A `__getitem__` that returns `T` gives a new value on each `x[i]`. Changing that value would
change nothing else, so `x[i].name = "b"` and `x[i].append(v)` are errors.

A `__getitem__` that returns `Borrow[T]` hands out the element where it is stored, as a list
does. Nothing is copied, and where `x` can be changed, so can `x[i]`:

```python
class Node(Struct):
    text: str
    children: list[Node]

    def __getitem__(self, i: int) -> Borrow[Node]:
        return self.children[i]


def main():
    root = Node("root", [Node("leaf", [])])
    root[0].text = "changed"              # changes the tree
    print(root[0].text, root.children[0].text)
```

- Each `return` of the method names a part of `self`: a field, or an element of one, with any
  indices. Every `return` names the same fields; only the indices may differ.
- A part may be one that the class of a field hands out in turn: `return self.rows[i]` where the
  `__getitem__` of `rows` returns `Borrow[T]` too.
- `x[i]` can be read, passed to a function, passed as `InOut`, indexed again, and looped over.
- Keeping it, `child = root[0]`, is an error unless `T` is a copy type, as for a list's element.
  Keep a copy.
- Replacing the whole element, `root[0] = node`, still calls `__setitem__`.
- `Borrow` is written there and nowhere else. A parameter is borrowed without a word
  ([values and references](values-and-references.md)).
- With errors, the method returns `Raises[Borrow[T], KeyError]`.
- The element may be in a field that may be `None`, taken apart by `match self.parts:` with
  `case None:` first. `case parts:` then names the field's value, and the method may return
  `parts.items[i]`.

The bounds check is made inside the method, so an index out of range panics there.

Speed: reading a field of 50,000 elements through such a method takes the time of reading it
through the list itself; a method that returns a copy of each takes as long as the copies do
([decision 0101](../decisions/0101-indexing-on-user-classes.md) has the measurement).

Under both, the [exclusivity check](values-and-references.md#places-and-overlap) takes `x[i]` for
a part of `x`. `push(x, x[0])` is an error when `push` changes `x`: read the item into a variable
first. Which part a method reads is not known to its callers, so `x[i]` may overlap any field of
`x`.

## Loops

A class with `__len__` and a `__getitem__` that takes an `int` is looped over: `for v in x` visits
`x[0]` to `x[len(x) - 1]`, with the length asked once, before the first pass. Python counts up
until `IndexError` instead. A class that defines [`__iter__` or `__next__`](syntax.md#iterators)
is looped over by those. The loop's body cannot change `x`.

A comprehension goes over such a class too, and so do `enumerate`, `zip` and `reversed`:

```python
bright = [flux for flux in curve if flux > 0.8]
for night, flux in enumerate(curve):
    print(night, flux)
```

In a `for` statement or a comprehension, the variable owns each new value and may keep it. Inside
`enumerate`, `zip` and `reversed` it borrows the value for one pass, as it borrows a list's element
there, so keeping one that is not a copy type takes a `.copy()`.

## Through a trait

A trait may list these methods. A function with a type parameter bound by it uses `x[i]`,
`x[i] = v`, `del x[i]`, `len(x)` and `v in x`. It loops over `x` where the trait lists `__len__` and
a `__getitem__` that takes an `int`. Each instance calls the methods of its own class:

```python
class Series(Protocol):
    def __len__(self) -> int: ...

    def __getitem__(self, i: int) -> float: ...


def mean[S: Series](series: S) -> float:
    total = 0.0
    for value in series:
        total += value
    return total / float(len(series))
```

A class has the trait by naming it: `class LightCurve(Struct, Series)`.

## Coming

Each of these is a compile error that names it:

- `None` or `...` in a class's index.
- `x[i] += v` on an element handed out by `Borrow` whose class defines `__iadd__`: change a copy
  and store it.
- A loop that stores in an item what its elements lend, `for x[i] in words`: store a copy in the
  loop's body. New values and numbers work.
- `x[i]` and a loop through a trait whose `__getitem__` returns `Borrow[T]`.
- Calling a `Borrow` method by name, `x.__getitem__(0)`: write `x[0]`.
- `del xs[s]` of a list at a `slice` value: write the range.
