# Operators on structs

A struct answers `+`, `*`, `==` and the other operators by defining Python's methods for them,
`__add__`, `__mul__`, `__eq__` and the rest
([decision 0058](../decisions/0058-operators-are-dunder-methods.md),
[decision 0081](../decisions/0081-operator-rules.md)). The compiler finds the method when it
checks the program and calls it directly, so an operator costs what the method call costs: the
[Kepler orbit example](../examples/kepler_orbit.byn) runs as fast written with a `Vec2` struct
as with every component written out as an `f64`.

```python
class Vec2(Struct, Copy):
    x: f64
    y: f64

    def __add__(self, other: Vec2) -> Vec2:
        return Vec2(self.x + other.x, self.y + other.y)

    def __mul__(self, scale: f64) -> Vec2:
        return Vec2(self.x * scale, self.y * scale)

    def __rmul__(self, scale: f64) -> Vec2:
        return Vec2(scale * self.x, scale * self.y)

    def __neg__(self) -> Vec2:
        return Vec2(-self.x, -self.y)

    def __iadd__(self: InOut[Self], other: Vec2):
        self.x += other.x
        self.y += other.y

    def __eq__(self, other: Vec2) -> bool:
        return self.x == other.x and self.y == other.y


def main():
    velocity = Vec2(3.0, 4.0)
    position = Vec2(0.0, 0.0)
    position += 0.5 * velocity + -velocity * 0.25     # __rmul__, __neg__, __mul__, __add__
    print(position.x, position.y)                     # 0.75 1.0
    print(position == Vec2(0.75, 1.0), position != velocity)    # True True
```

## The methods

| Kind | Operators and their methods |
| --- | --- |
| Arithmetic | `+` `__add__`, `-` `__sub__`, `*` `__mul__`, `/` `__truediv__`, `//` `__floordiv__`, `%` `__mod__`, `**` `__pow__`, `@` `__matmul__` |
| Bitwise | `&` `__and__`, `\|` `__or__`, `^` `__xor__`, `<<` `__lshift__`, `>>` `__rshift__` |
| Reflected | The same names with `r`: `__radd__`, `__rsub__`, `__rmul__` and the rest |
| In place | The same names with `i`: `__iadd__` for `+=`, `__isub__` for `-=` and the rest |
| Unary | `-x` `__neg__`, `+x` `__pos__`, `~x` `__invert__` |
| Comparison | `==` `__eq__`, `!=` `__ne__`, `<` `__lt__`, `<=` `__le__`, `>` `__gt__`, `>=` `__ge__` |

A binary method takes `self` and one other operand, and a unary method takes `self` alone. Both
operands are read, as any parameter is by default
([values and references](values-and-references.md)), so `a + b` neither moves nor copies `a` or
`b`, and a struct that owns a list or an array works as a `Copy` struct does. The method returns
any type: `__matmul__` of two polynomials may return an `Array`.

An operator method may raise. `a / b` whose `__truediv__` returns `Raises[Series, DivisionError]`
is used as a call that raises is: inside `try`, or in a function that returns `Raises` itself
([errors](errors.md)).

## How an operator finds its method

1. `a + b` calls `a.__add__(b)` when the class of `a` defines an `__add__` whose parameter takes
   the type of `b`.
2. Otherwise it calls `b.__radd__(a)`, the *reflected* method, when the class of `b` defines one
   that takes the type of `a`. That is how a number on the left reaches a struct:
   `2.0 * v` calls `v.__rmul__(2.0)`.
3. Otherwise the program does not compile, and the error names the methods that were looked for:

```text
error: `+` cannot combine `f64` and `Vec2`
 --> main.byn:9:9
  |
9 |     g = 1.0 + a
  |         ^^^^^^^ no such operation
  = note: `Vec2` defines no `__radd__` that takes `f64`
```

The left operand's method comes first, as in Python. The choice is made when the program is
compiled, from the operands' types: there is no `NotImplemented` and no test at run time. The
operands are still computed left to right, also when the reflected method is the one called.

A number literal fits a wider number parameter, as it does in a call: `v * 2` calls
`__mul__(self, scale: f64)`.

## Several operand types

A class may define one operator method more than once, each time for a different type of the
other operand, where a Python method would test the operand's type with `isinstance`:

```python
class Series(Struct):
    terms: list[f64]

    def __add__(self, other: Series) -> Series:      # series + series
        ...

    def __add__(self, other: f64) -> Series:         # series + number
        ...
```

The operator picks a definition as a call of an [overloaded method](overloads.md) does,
whichever is written first:

- An operand of exactly a parameter's type picks that definition, before one whose parameter
  only holds it: `A` picks `other: A` over `other: A | B`, and `3.0` picks `scale: f64` over
  `scale: f64 | None`.
- A number literal takes the nearest number type: an integer type first for an integer literal,
  then `f64`, then another float, then a complex number. A literal too large for a type, such as
  `300` for a `u8`, goes to the next.
- A parameter written with the struct's type parameter, `other: T`, comes after every concrete
  definition, so on a `V[f64]` an `f64` operand picks `other: f64`.
- Two definitions that fit equally well, as `A` fits both `A | B` and `A | C`, are an error at
  the operand that lists both:

  ```text
  error: this operand fits more than one `__add__` of `S`
  ```

Two definitions for the same operand type are an error at the class.

## Comparisons

`a < b` calls `a.__lt__(b)`, or else `b.__gt__(a)`: a comparison's reflected form is its mirror
image, `<` with `>`, `<=` with `>=`, and `==` and `!=` with themselves. So `300 > price` calls
`price.__lt__(300)`.

`a != b` calls `__ne__` when either class defines one, and is `not (a == b)` when neither does,
as in Python 3. Nothing else is derived: a class that defines `__lt__` alone does not get `>=`.

A comparison method may give anything, not only a `bool`. A class that holds many values gives one
`bool` for each, as an array does, and the result chooses among them:

```python
class Fluxes(Struct):
    values: Array[f64, 1]

    def __gt__(self, other: f64) -> Array[bool, 1]:
        return self.values > other


def main():
    fluxes = Fluxes(Array([1.5, 4.0, 2.5]))
    bright = fluxes > 2.0
    print(bright, bright.sum())  # [False  True  True] 2
```

Such a class defines its own `__ne__` if it wants `!=`: `not (a == b)` needs a `bool`.

A struct that defines no `__eq__` cannot be compared with `==`. Python would ask whether the two
are the same object, which a Baryon value, having no identity, cannot answer.

## In-place operators

`a += b` calls `a.__iadd__(b)` when the class defines one that takes `b`. The method takes
`self: InOut[Self]`, changes `self` where it is and returns nothing, so the target can be any
place that can be changed: a variable, a field, `p.position += step`, or an element,
`forces[i] += f`. Python's `return self` is left out, and writing it is an error that says so.

Without an `__iadd__`, `a += b` is `a = a + b`: the operator's result replaces the target, and
the target's old value is dropped once.

The target follows the rules of any value a call changes
([the exclusivity check](values-and-references.md#places-and-overlap)): a read-only parameter
cannot be a target, and the target cannot also be the other operand, as in `a += a`, when the
method changes it in place.

## What is not built yet

Each of these is reported where it is written (roadmap 3.34.1):

- An operator on a type parameter, through a trait that lists the operator's method.
- A chain of comparisons with a struct in it, `a < b < c`: write `a < b and b < c`.
- A chain with `in`, `not in`, `is` or `is not` whose operand shared by two links is computed,
  `0 < f(s) in xs`: compute it into a variable first. A variable, a field or a constant is fine.
- `abs(x)` through `__abs__`.
- An operator method whose operand is `Owned` or `InOut`, or that has type parameters of its
  own. A method of a generic struct, using the struct's type parameters, is built.
- `a += b` without an in-place method where the target's index is computed, as in
  `items[next()] += b`: name the index first.
- Calling by name a method the class defines more than once, `a.__add__(b)`: write the operator.

Indexing, `len`, `in` and loops have [a page of their own](class-indexing.md). Truth and hashing
on a struct are not built. [`__call__`](structs.md#structs) is described with structs.
