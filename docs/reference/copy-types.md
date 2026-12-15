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
`list`, a `str`, and a struct, whose `copy` copies each field unless the struct defines its own.
`Fixed` arrays are copy types because they are small by design; the compiler warns when one has
more than 64 elements ([decision 0007](../decisions/0007-array-types.md)).
