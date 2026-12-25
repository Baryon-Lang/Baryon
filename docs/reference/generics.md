# Generics and traits

Code written once for many types, continuing [Types](types.md): generic functions and
structs, the traits that bound them, and embedded structs.
[What works and what is coming](status.md#types) says which parts of this page the compiler builds
into programs yet.

## Generics

Functions and structs take type parameters with Python 3.12's syntax. A bound after `:` names the
trait the type must satisfy.

```python
def rk4_step[S: VectorSpace](derivative: Callable[[f64, S], S], t: f64, state: S, h: f64) -> S:
    k1 = derivative(t, state)
    k2 = derivative(t + h / 2, state + h / 2 * k1)
    k3 = derivative(t + h / 2, state + h / 2 * k2)
    k4 = derivative(t + h, state + h * k3)
    return state + h / 6 * (k1 + 2 * k2 + 2 * k3 + k4)
```

Generics are compiled once per set of type arguments used (monomorphized), as in Rust and C++, so
they cost nothing at run time. A generic function that calls itself with a larger type each time, as
`nested((x, k), k - 1)` does inside `nested[T: Copy](x: T, k: i64)`, would need a new instance for
ever, so the build stops with an error at the call: "`nested` is called with ever larger types".
The limit is a type argument nested more than 64 levels deep, or made of more than 16,384 types.

A type argument is never written at the call; the compiler infers it from the arguments:

- **The first argument that fixes a type parameter decides it**, reading left to right and number
  literals last, so `largest(x, 0)` with `x: f32` makes the `0` an `f32`. Every other argument
  must then have the same type: `largest(x, n)` with `x: f64` and `n: i64` is an error, as in
  non-generic code.
- **A generic struct is built the same way:** `Pair(1.5, 2.5)` is a `Pair[f64]`.
- **A struct's type arguments may also be written**, as on a class function, and the arguments
  are then checked against them: `Box[f64]([])` is a `Box` with an empty `list[f64]`, and
  `Pair[f64](1, 2)` makes its literals `f64`. A call with no arguments takes them from where the
  struct goes, as `[]` does: `counts: Counter[str] = Counter()`
  ([decision 0066](../decisions/0066-converting-to-and-naming-type-parameters.md)). The class
  with its arguments is not yet a value: `mk = Box[f64]` is an error; call it where the value is
  made, or name the type at module level, `FBox = Box[f64]`, and call `FBox(...)`.
- **A written type argument must satisfy its parameter's bound**, as an inferred one must,
  wherever it is written: `p: Pair[str]`, `Pair[str].both("a")` and `Pair[str]("a", "b")` are
  each an error for `class Pair[T: Number]`.
- **Type arguments are never taken from an annotation**, so `c: Box[f64] = Box([])` is an error.
- **A built-in constructor takes none written:** `Array[f64, 1]([1.0])` and
  `DataFrame[Trade]({...})` are errors, and the type goes on the variable instead,
  `a: Array[i64 | None, 1] = Array([10, None])`.
- **A type parameter no argument fixes is an error**, such as `make()` for
  `def make[T]() -> list[T]`.
- **A `None` passed for a `T | None` fixes `T` only when no other argument does:**
  `pick(None, 3)` with `def pick[T: Number](a: T | None, b: T | None)` takes `T` from the `3`.
  When only `None` fixes it, `T` is the type `None`, and `T | None` is then `None`, since a
  union's repeats do not matter: `show(None)` for `def show[T](x: T | None)` builds.
- **An `InOut[T]` argument has exactly the type `T` is fixed to**, as any `InOut` argument has
  its parameter's type ([Values and references](values-and-references.md)): for
  `def reset[T](value: Owned[T], target: InOut[T])`, `reset(pet, cat)` with `pet: Cat | Dog`
  fixes `T` to `Cat | Dog`, and a `Cat` variable cannot hold every value the call may store.
- **`T | None` with `T` an optional is that optional**, as Python's `Optional[Optional[int]]` is
  `Optional[int]`: there is one `None`. `some(n)` with `n: i64 | None`, for
  `def some[T](x: Owned[T]) -> T | None`, gives an `i64 | None`, and `some(n) is None` is true
  when `n` is `None`. A union with `None` among its members, `Wall | Side | None`, counts as an
  optional here. So a function that returns `None` for "nothing found" cannot tell a caller
  whether it found a `None`, as in Python.
- **A parameter written `x: T | None` takes the type inside as `T`:** `is_missing(n)` for
  `def is_missing[T](x: T | None) -> bool` has `T` an `i64`, and `unwrap_or(pet, Cat("a"))` with
  `pet: Cat | Dog | None`, for `def unwrap_or[T](x: Owned[T | None], d: Owned[T]) -> T`, has `T` a
  `Cat | Dog`.
- **`T | None` with `T` a union is the union with `None`.** The field `v: T | None` of a
  `Box[Cat | Dog]` is a `Cat | Dog | None`, and so is the result of
  `def opt[T](v: Owned[T]) -> T | None` called with a `Cat | Dog`. A union of 256 members is the
  exception: with `None` its tag would need a wider number, so it stays a type of its own, which
  messages show as `(A | B) | None`.

A generic function's body is compiled once for all its type arguments, so for now it cannot
show four kinds of value whose text the library writes: a frame, an array with missing values,
a text array and a `Path`. A call that gives `T` one of them, or a value that holds one, is an
error when the function prints its `T` or puts it in an f-string, `print(value)` or
`f"{value}"` for `value: T`; print the value outside the function instead. The compiler finds
such a use where the value printed starts at a parameter, `value`, `xs[0]` or `p.field`; one
copied into a local variable first, or passed to another generic function, is not seen and
prints the parts the compiler stores it in. Showing them through a type parameter is idea I.71.

A generic struct's method called through its class finds the class's type arguments the same
way, from all its arguments: `Pair.both(1.5)` is the `both` of `Pair[f64]`, and
`Pair.total(p)` takes them from `p`. The class's type parameters come first, then the method's
own. A method no argument tells the type argument of, such as `def empty() -> Bag[T]`, is an
error called that way; write the type arguments on the class instead, as an annotation does:
`Bag[f64].empty()`. Written there, they are the class's, and the arguments are checked against
them.

```python
class Pair[T: Number](Struct, Copy):
    a: T
    b: T

    def both(x: T) -> Pair[T]:
        return Pair(x, x)

    def total(self) -> T:
        return self.a + self.b


p = Pair.both(1.5)          # a Pair[f64]
q = Pair[i64].both(2)       # a Pair[i64]
print(Pair.total(p))        # 3.0, the same as p.total()
```

### Default type arguments

A generic class may name the type argument each of its type parameters takes where nothing
else says, with the class decorator `@default_types`, one type per parameter in order
([decision 0091](../decisions/0091-default-type-arguments.md)). Python 3.13 writes the same
default as `class Slot[V = f64]`; Baryon's source keeps to Python 3.12's syntax, so the
decorator says it.

```python
@default_types(f64)
class Slot[V](Struct, Copy):
    value: V

    def zero() -> Slot[f64]:
        return Slot(0.0)


def doubled(s: Slot) -> Slot:        # a bare Slot is a Slot[f64]
    return Slot(s.value * 2.0)


def main():
    one = Slot.zero()                # no argument says what V is: Slot[f64]
    many = Slot(Array([1.0, 2.0]))   # the argument says: Slot[Array[f64, 1]]
    twice = doubled(one)
    print(twice.value, many.value[1])  # 0.0 2.0
```

- **Where the default applies.** A bare class name in an annotation means the class with its
  defaults, and a function or constructor called through the class takes the default for each
  type parameter its arguments leave open. Arguments that fix a parameter decide it, as
  without a default, and must satisfy its bound: on `class Two[A: Copy, B]`, `Two(words)` with
  a `list[str]` is an error whatever `B` takes.
- **What a default may be.** Any type that names no type parameter: `f64`, `Array[f64, 1]`, a
  struct. The decorator stands outside the class, so the class's own parameters are undefined
  names there. It may not need its own class's default, as `Slot` or `list[Slot]` on `Slot`
  would. It must satisfy its parameter's bound: `@default_types(list[str])` on
  `class Z[A: Copy]` is an error on the class. A list of the wrong length is one too, and no
  default applies.
  A parameter that is a [unit](units.md#a-class-or-function-that-leaves-its-unit-open) takes a
  unit: `@default_types(f64, u.one)` on `class Position[V, U: Unit]`.
- **Written arguments.** A class written with arguments, `Slot[i64]`, takes exactly those. A
  partial list is an error, as for a class without defaults.

AstroBaryon's `SkyCoord`, `Time`, `TimeDelta`, `Angle`, `Longitude` and `Latitude` default to
one value, so `c: SkyCoord` and `SkyCoord.from_name("M31")` read as in AstroPy.

Inside a generic function, a type parameter is its own type: a `T` matches only `T`, and only the
operations its bound allows apply to it. [What a bound allows](#what-a-bound-allows) lists them.

- **Converting to `T`.** Under `Number` or `Float`, `T` converts one real number, an integer or
  a float of any width, as the number type it stands for would: `T(len(xs))` is `f32(len(xs))`
  in the `f32` copy, and `T(n)` panics in the `i8` copy where `i8(n)` would
  ([decision 0066](../decisions/0066-converting-to-and-naming-type-parameters.md)). Under any
  other bound `T(0)` is an error. The value converted may also be another type parameter's
  value when that one is bound by `Number` or `Float`; an unbounded `U` may be text or a list,
  so `T(y)` with `y: U` is an error.
- **Format specifications.** `f"{x:,}"` and kin on a `T` are checked against every number its
  bound allows. Under any other bound, or none, only fill, alignment and width apply, such as
  `f"{x:>6}"` or `f"{x:*^9}"`, which pad text and numbers alike. An instance that makes `T` a
  list, a tuple, a struct or `None` stops the build, where Python raises `TypeError`.
- **Converting from `T`.** A number conversion of a `T`'s value, such as `f64(x)`, is not built
  yet and is a compile error; convert the other value to `T` instead, as in `x * T(k)`.
- **Methods.** A type parameter has no methods but its trait's, with one exception: under any
  bound, `x.copy()` on a `T` makes a new value that owns memory of its own (the 0066 amendment).
- **`is None` on a `T`.** `x is None` and `x is not None` on a value of type `T` are decided by
  the type each call fixes: `x is None` is true for `None`, tests the value for an optional or a
  union with `None`, and is false for any other type. `x == None` and `case None:` on a `T` are
  compile errors.
- **What `copy` does.** Each copy for a type argument copies as that type does: a copy type is
  the value itself; a `str`, a list, an array, a `dict`, a frame and a struct are new ones, with a
  copy of each part ([What `.copy()` makes](copy-types.md#what-copy-makes)); and a struct that
  defines its own `copy` method calls it. That method has one shape,
  `def copy(self) -> Name`: `self` borrowed, nothing else, no `Raises`, and for a generic struct
  its own type arguments, `Box[U]` returning `Box[U]`. A `copy` of another shape is an error at
  the call that makes `T` the struct.
- **What cannot be copied.** A call that makes `T` a type with no copy, such as a tuple, a
  `T | None` or a struct that holds a file, is an error at that call.

```python
def last[T](xs: list[T]) -> T:
    return xs[len(xs) - 1].copy()


def main():
    print(last([1.5, 2.5]), last(["a", "b"]))  # 2.5 b
```

A number literal
takes the type `T` under `Float`; under `Number` only an integer literal does, since `T` may be an
integer type, so `x * 0.5` needs `[T: Float]`. An integer literal of type `T` is converted as
`T(300)` is, with the same check at each instance: `value + 300` at `u8` panics, "the value does
not fit in `u8`". Under `VectorSpace` a literal is an `f64`, which is what scales a vector.

Under `Float`, a value works as an `f32` or `f64` does: `/`, `//`, `%`, `**` and their in-place
forms, `divmod(x, y)`, `abs(x)`, `round(x)`, `round(x, 2)`, `min(x, 0.0)`, `max(x, y)` and the
`math` functions, and `sum`, `min`, `max`, `sorted` and `in` of a `list[T]` or, but for `sorted`,
an `Array[T, 1]`. `@` multiplies an `Array[T, 2]` by another or by an `Array[T, 1]`.
Each gives the bits the same code gives when it is written for `f32` or `f64`.
A start given to `sum` is a `T` too, `sum(xs, T(0))`.

```python
def spread[T: Float](xs: list[T], step: T) -> T:
    """The distance from the smallest value to the largest, down to a multiple of `step`."""
    return abs(max(xs) - min(xs)) // step * step


def main():
    print(spread([0.25, -3.5, 2.0], 0.5))  # 5.5
```

### What a bound allows

The bound says what the body may do with a `T`, and the compiler checks the body once against it,
called or not:

| On values of a `T` | No bound, or `Copy` | `Number` | `Float` |
| --- | --- | --- | --- |
| `==`, `!=`, `in`, `not in`, `xs.index(x)`, `xs.count(x)` | yes, judged at the call | yes | yes |
| `+`, `-`, `*`, `**`, `-x`, `sum(xs)` | no | yes | yes |
| `<`, `<=`, `>`, `>=`, `min`, `max`, `sorted`, `list.sort`, `//`, `%`, `divmod`, `abs` | no | yes, but not for complex numbers | yes |
| `/`, `round`, the `math` functions | no | no | yes |

A "no" is an error in the function, which names the bound to write. `/` needs `Float` because the
quotient of two whole numbers is an `f64`, not a `T`. For complex numbers, which `Float` leaves out,
name the type, `def ratio(a: complex, b: complex) -> complex:`, or multiply by the inverse under
`Number`, `a * b ** -1`, whose last digits can differ from those of `a / b`.

```text
error: `min` needs an order, which `T` does not promise
 --> main.byn:2:16
  |
2 |     return min(a, b)
  |                ^ not allowed by the bound
  = note: bound the type parameter by `Number` or `Float`: `[T: Number]`
```

A few types lack a form that their bound allows: a struct with no `__eq__` cannot be compared, and
complex numbers have no order. The error is then at the call that makes `T` that type, with the
form beside it, and through any generic functions in between:

```text
error: `largest` cannot take `complex128` as its `T`: `max` is not defined on complex numbers
 --> main.byn:6:11
  |
6 |     print(largest([1j, 2j]))
  |           ^^^^^^^^^^^^^^^^^ called here
  ::: main.byn:2:16
  |
2 |     return max(xs)
  |                -- complex numbers
  = note: complex numbers have no order; compare their moduli with `abs(z)`
```

So are `T(y)` where `y` is complex and `T` a real type, and a width, `f"{x:>6}"`, on a list or
another value that takes none.

Each form does what it does on the type a call gives: `//` on an `i64` panics for a zero divisor,
where on an `f64` it raises none, and `==` on two `str`s compares their text.

```python
def clamp[T: Number](x: T, low: T, high: T) -> T:
    return max(low, min(x, high))


def distinct[T](xs: list[T]) -> list[T]:
    kept: list[T] = []
    for x in xs:
        if x not in kept:
            kept.append(x.copy())
    return kept


def main():
    print(clamp(5, 0, 3), clamp(-1.5, 0.0, 1.0))  # 3 0.0
    print(distinct(["a", "b", "a"]), distinct([1, 1]))  # ['a', 'b'] [1]
```

Whole-array operations on an `Array[T, 1]`, such as `a + a` and `a.max()`, are allowed under any
bound and judged at the call. Under `Number` and `Float` the sum, difference and product of two
arrays of `T`, and `-a`, are arrays of `T` too, and so is `/` under `Float`. They can be given to
another generic function, which then knows its own type parameter:

```python
def largest[T: Float](a: Array[T, 1]) -> T:
    return a.max()


def widest[T: Float](low: Array[T, 1], high: Array[T, 1]) -> T:
    return largest(high - low)


def main():
    print(widest(Array([1.0, 2.0]), Array([4.0, 9.0])))  # 7.0
```

A `VectorSpace` state is also read by position. `len(y)` is its number of elements and `y[i]` reads
element `i` as an `f64`, with the bounds check an `Array` has. An `f64` state has length 1, and
`y[0]` is the number itself. Elements are only read: `y[i] = x` and passing `y[i]` as `InOut`
are errors, and a new state is built with `+`, `-` and `*` ([decision
0065](../decisions/0065-integrate-api.md#amendment-2026-11-20-reading-a-state-by-position)). This is
how an ODE solver's error norm weighs every element of any state:

```python
def norm[S: VectorSpace](y: S) -> f64:
    total = 0.0
    for i in range(len(y)):
        total += y[i] * y[i]
    return total
```

`norm(Vec3(1.0, 2.0, 2.0))`, `norm(Array([1.0, 2.0]))` and `norm(3.0)` are `9.0`, `5.0` and
`9.0`.

### A generic struct that holds itself

A struct may hold itself through an optional or a container, as [Structs that hold
themselves](structs.md#structs-that-hold-themselves) shows. A generic struct may hold itself
with its own type parameters, `next: Node[T] | None`, with concrete ones, `Node[i64]`, or with
its parameters in another order. It cannot hold itself with a type argument built from its
parameters, as `next: Node[list[T]] | None`: a `Node[i64]` would hold a `Node[list[i64]]`, which
holds a `Node[list[list[i64]]]`, a new type at every step that the compiler would lay out for
ever. The error is at the class, and through another struct too, however many structs it holds. A
struct that only holds such a `Node` gets no error of its own:

```text
error: `Node` holds itself with a larger type argument, which would make a new type at every step
 --> main.byn:1:7
  |
1 | class Node[T](Struct):
  |       ^^^^
  = note: through the field `next`; hold `Node[T]` there instead
```

### Traits

A trait names a set of operations a type supports. The language has five, and user code
declares its own ([decision 0031](../decisions/0031-traits-are-protocols.md)).

| Trait | A type satisfies it if it supports | Satisfied by |
| --- | --- | --- |
| `Number` | `+ - *`, comparison, and literals | Every number type |
| `Float` | `Number`, plus `/`, the `math` functions and `**`, which is `math.pow` | `f32`, `f64` |
| `VectorSpace` | `+` and `-` with itself, `*` by an `f64` on either side, and reading by position: `len(y)` and `y[i]`, an `f64` | `f64`, `Fixed[f64, ...]`, `Array[f64, ...]` |
| `Copy` | Copying on assignment | See [copy types](values-and-references.md#copy-types) |
| `Hashable` | Being the key of a `dict`, `dict[K, int]`, and `.copy()` | Integers, `bool`, `str`, enums and tuples of them: [the keys a `dict` takes](collection-types.md#dictionaries) |

A sixth bound, `Unit`, says that the parameter stands for a unit of measure and not for a type:
`class Position[V, U: Unit](Struct)` has fields of type `Quantity[V, U]`
([a class that leaves its unit open](units.md#a-class-or-function-that-leaves-its-unit-open)).

### Declaring a trait

A trait is a class whose last base is `Protocol`. It lists methods, each with the body `...`, and
nothing else: no fields and no type parameters. `Self` in a method stands for the type that
implements the trait.

```python
class Body(Protocol):
    """A point mass that knows its own energy."""

    def energy(self) -> f64: ...

    def mass(self) -> f64: ...


class Charged(Protocol):
    def charge(self) -> f64: ...


class ChargedBody(Body, Charged, Protocol):
    """Requires `Body` and `Charged`: a type that has it has all three methods."""
```

The traits before `Protocol` are the ones it *requires*. A trait cannot require itself, and two
traits it is made of cannot both list a method of the same name.

A trait is not a type: `x: Body` is an error. To accept any type that has a trait, bound a type
parameter by it. A value that may be one of several such types, `Dyn[Body]`, is reserved for
roadmap item 3.5 and is an error until then.

### Implementing a trait

A struct or error type implements a trait by naming it among its bases. This is not inheritance:
the trait adds no fields and no code. It is a promise, checked at the class, that the struct
defines every method the trait lists, and every method of the traits it requires, with the same
parameters, modes and return type, `Self` read as the struct.

```python
class Particle(Struct, Copy, Body):
    v: f64
    m: f64

    def energy(self) -> f64:
        return 0.5 * self.m * self.v * self.v

    def mass(self) -> f64:
        return self.m
```

A missing method, or one with another signature, is an error at the base that names the trait,
showing both signatures, and so is one that takes a parameter
[only by name or only by position](function-types.md#parameters-passed-only-by-position-or-only-by-name)
where the trait's does not. A struct that has the methods but does not name the trait does not have
it, unlike Python's `Protocol`. Naming a class that is not a trait is the inheritance error of
[decision 0015](../decisions/0015-no-class-inheritance.md). An enum cannot implement a trait in
version 0, since enums have no methods yet.

### Using a trait as a bound

A bound is written as for the standard traits, one per type parameter:

```python
def total_energy[T: Body](bodies: list[T]) -> f64:
    total = 0.0
    for body in bodies:
        total += body.energy()
    return total
```

Inside the function, a `T` has the methods its bound lists and those of the traits the bound
requires, and nothing else: `body.m` is an error even when every caller's type has a field `m`.
A call passes the bound when its type argument names the trait, or a trait that requires it.
The function is compiled once for each type it is called with, so `body.energy()` becomes a direct
call of `Particle.energy`, which the compiler can inline: no slower than writing the function for
`Particle` by hand.

A trait's method may give a parameter a default, `def energy(self, scale: f64 = 1.0) -> f64: ...`,
which says that a call through the trait may leave the argument out. As in Python, the call then
takes the default of the type that implements the trait, whatever the trait itself wrote. A type
whose method has no default there still implements the trait, and a call that leaves the argument
out and is compiled for that type stops `baryon build` with an error at the call. A class function
called through a type parameter, `T.make(more=3)`, cannot yet leave out an argument before one given
by name.

A trait may list `__call__`, and `body(x)` then calls the value as a function. One that takes
`self: InOut[Self]` changes the value it is called on, so the value is an `InOut` parameter or a
variable of the function, and a [parallel loop](parallel-loops.md) cannot share it.

A trait may list operator methods, such as `__add__`, and a `T` then answers those
[operators](operators.md#operators-on-a-type-parameter).

To ask for two traits, declare a trait that requires both and bound by it. `[T: (Body, Charged)]`
is an error, because in Python it means `T` is exactly `Body` or exactly `Charged`.

### Embedded structs

A field written `Embed[T]`, where `T` is a struct, is stored exactly like a field of type `T`. The
fields, methods and [properties](properties.md) of `T` can also be reached directly through the
outer struct:

```python
class Ion(Struct, Copy, ChargedBody):
    particle: Embed[Particle]
    q: f64

    def charge(self) -> f64:
        return self.q


ion = Ion(Particle(2.0, 39.9), 1.0)
ion.m           # ion.particle.m
ion.energy()    # ion.particle.energy()
```

- The layout is the same as a plain field: `ion.m` is the same offset as `ion.particle.m`, so
  embedding costs nothing at run time.
- `ion.m` and `ion.particle.m` are one place to every check: passing `ion.particle` as `InOut`
  next to `ion.m` is the same error as next to `ion.particle.m`, and a field reached through an
  embedded struct whose class has `__del__` cannot be moved out by either name.
- A name the outer struct defines itself hides an embedded one. A name two embedded structs
  provide at the same depth is an error at the class. An embedded struct's own embedded fields are
  reached too, one depth further.
- A promoted method satisfies a trait the outer struct names, as `energy` and `mass` do for `Ion`
  above. Embedding alone implements nothing: the trait must be named.
- A promoted method or property receives the embedded struct as `self`, not the outer one, so it
  cannot call a method the outer struct defines. A method that takes `self` as `Owned` must be
  called on the field by name, which moves the whole struct, and does not satisfy a trait for
  the outer struct.
- A struct cannot embed itself, directly or through another struct, and only structs can be
  embedded.
