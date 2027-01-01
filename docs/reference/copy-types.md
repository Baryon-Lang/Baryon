# Copy types

Most values in Baryon move: assigning one or passing it on hands it over, and the original holds
nothing ([Values and references](values-and-references.md#moves)). The types on this page copy
instead.

The copy types: every number type, `bool`, `None`, enums without data, `Fixed` arrays, tuples and
optionals (`i64 | None`) of copy types, and `Copy` structs whose fields are all copy types (another
field is an error). Each meets a `Copy` bound: `dup((1, 2.5))` calls `def dup[T: Copy](x: T)`. A
type parameter is a copy type only when bounded by `Copy`, `Number` or `Float`, as an unbounded `T`
may stand for a `str` ([decision 0006](../decisions/0006-parameter-passing.md), card 100).

```python
class Vec2(Struct, Copy):
    x: f64
    y: f64
```

A generic struct declared `Copy` is a copy type for the type arguments that make all its fields
copy types, and moves for the rest ([decision 0090](../decisions/0090-generic-copy-structs.md),
card 177). One AstroBaryon `SkyCoord` copies as one position does in AstroPy, while an array of
them moves:

```python
class Slot[V](Struct, Copy):
    value: V
    weight: f64


def main():
    a = Slot(1.0, 2.0)
    b = a                       # a copy: `a` is still usable
    print(a.value, b.value)     # 1.0 1.0
    s = Slot("text", 1.0)
    t = s                       # a move: `s` holds nothing now
    print(t.value)              # text
```

A field that no type argument makes a copy type, such as `list[V]`, is still an error. Inside a
function generic over `V`, `Slot[V]` copies when `V` is bounded by `Copy`, `Number` or `Float`.

**Current limit**: a type parameter passed to another generic struct in a field counts even if
that struct ignores it, so the outer struct moves for a non-copy argument there, where the rule
would let it copy. This may be relaxed later.

Structs are not copy types by default because a copy of a large struct costs time that the source
should show. That copy is written `.copy()`, which every value that moves has: an `Array`, a
`list`, a `dict`, a `str`, a tuple, a union, a `T | None`, and a struct, whose `copy` copies each
field unless the struct defines its own. `Fixed` arrays are copy types because they are small by design; the compiler warns when one has
more than 64 elements ([decision 0007](../decisions/0007-array-types.md)).

## What `.copy()` makes

A copy owns every part of its own: each element of a list, each key and value of a `dict` and
each field of a struct is copied too, so changing the copy never changes the original. Python's
`xs.copy()` shares the elements; `copy.deepcopy(xs)` is the call that does what Baryon's
`xs.copy()` does.

```python
class Star(Struct):
    name: str
    fluxes: list[f64]


class Catalog(Struct):
    stars: list[Star]
    notes: dict[str, str]


def main():
    catalog = Catalog([Star("Vega", [1.0, 2.0])], {"filter": "R"})
    trial = catalog.copy()
    trial.stars[0].fluxes.append(9.0)
    trial.notes["filter"] = "V"
    print(catalog.stars[0].fluxes, catalog.notes)     # [1.0, 2.0] {'filter': 'R'}
    print(trial.stars[0].fluxes, trial.notes)         # [1.0, 2.0, 9.0] {'filter': 'V'}
```

It costs one pass over the bytes, and one allocation for each `str`, list and array in the value
(two for a `dict`). Numbers in a list are copied all at once. A long linked list or a tree is
copied without using the stack for each link.

A struct may say itself what a copy of it is, with a method `def copy(self) -> Name`. It is
called for `value.copy()`, and wherever a copied value holds the struct:

```python
class Sample(Struct):
    value: f64
    uses: i64

    def copy(self) -> Sample:
        return Sample(self.value, 0)


def main():
    samples = [Sample(1.5, 7)]
    fresh = samples.copy()
    print(samples[0].uses, fresh[0].uses)     # 7 0
```

Some values have no copy, and neither does a value that holds one:

- a file, an open HDF5 file, a random generator, whose copy would repeat its numbers, and an
  array on a GPU inside another value (`d.copy()` alone copies one);
- a struct whose class has `__del__` and no `copy`: `__del__` would run once for each copy;
- a struct that holds one whose `copy` has another shape, such as one that raises.

```text
error: `Owner` has no copy
  --> main.byn:17:9
   |
17 |     a = owner.copy()
   |         ^^^^^^^^^^^^ copied here
   = note: `Handle` has a `__del__`, which would run once for each copy; give `Handle` a method `def copy(self) -> Handle` that says what a copy is
```

A tuple, a [union](structs.md#unions-of-structs) and a `T | None` that own memory are copied as a
whole. A copy of a union holds the same class as the original, and a copy of `None` is `None`, so
a value that may be `None` needs no check first:

```python
class Cow(Struct):
    names: list[str]


class Pig(Struct):
    names: list[str]


def twin(animal: Cow | Pig) -> Cow | Pig:
    return animal.copy()


def main():
    first = Cow(["Berta"])
    print(twin(first))                 # Cow(names=['Berta'])
    note: str | None = None
    print(note.copy())                 # None
    pair = ("rain", [1.0, 2.0])
    other = pair.copy()
    print(other[1])                    # [1.0, 2.0]
```

Python has no `copy` method on a tuple or on `None`; `copy.deepcopy(value)` does this there. A
tuple or a `T | None` of numbers is a copy type, which `b = a` copies, and has no `.copy()`.
