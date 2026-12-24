# 0066. Converting to a type parameter, and type arguments on a constructor

Status: Accepted
Date: 2026-11-19
Roadmap: 1.9.59, 1.9.61

## Context

Two rules in the [Generics](../reference/generics.md#generics) reference stop ordinary generic
code, and the pre-0.3.0 bug sweep found both. No decision record covered them:
[decision 0014](0014-number-conversions-are-calls.md) covers conversions of concrete numbers,
[decision 0026](0026-functions-as-arguments.md) generic functions and
[decision 0031](0031-traits-are-protocols.md) the traits that bound them.

- **A type parameter is not a conversion.** In
  `def mean[T: Float](xs: Array[T, 1]) -> T`, the line `return s / T(len(xs))` is an error, so a
  generic float cannot be divided by a count. The workaround is one function per element type.
- **A constructor takes no type arguments.** For `class Box[T](Struct)` with a field
  `items: list[T]`, `Box[f64]([])` is an error, and so is `c: Box[f64] = Box([])`, because the
  empty list fixes no `T`. The workaround is two lines: `e: list[f64] = []`, then `Box(e)`. A
  class function already takes them: `Bag[f64].empty()`.

The chief designer chose on 2026-11-19 at 02:12 UTC (card 50, "Accept all four"): allow `T(x)` from
any number when `T` is bounded by `Number` or `Float`, with decision 0014's panics on loss, and
allow `Box[f64]([])`. The same card accepted `.copy()` on any `T` (row 1.9.60), which this record
gains by amendment once its last detail is settled, and held narrowing a field of a borrowed
struct until after 0.3.0.

## Decision

1. **`T(x)` converts to a type parameter.** Inside a function or struct generic over `T`, where
   `T` is bounded by `Number` or `Float`, `T(x)` converts `x` to `T`. `x` may be any real number:
   an integer or float of any width, a number literal, or a value of type `T` itself. Each copy
   the compiler makes for a type argument converts exactly as the concrete conversion does
   ([Conversions](../reference/types.md#conversions)): `T(n)` with `T` an `f32` is `f32(n)`, and
   with `T` an `i8` it panics when `n` does not fit. A complex `x` is an error, since no
   conversion goes from a complex number to a real one; `T(x)` from a real `x` with `T` a
   `complex128` gives imaginary part `0.0`, as `complex(x)` does. Under any other bound, or none,
   `T(x)` stays an error.
2. **A constructor takes type arguments.** A generic struct's constructor may be written with its
   type arguments, `Box[f64]([])`, as a class function already is. They are the class's, and the
   arguments are checked against them: `Pair[f64](1, 2)` makes the literals `f64`, and
   `Pair[f64](x, y)` with `x: f32` is an error. Writing none keeps today's inference from the
   arguments. The type is not taken from an annotation: `c: Box[f64] = Box([])` stays an error.
   A written type argument is checked against its parameter's bound, as an inferred one is:
   `Pair[str]("a", "b")` is an error for `class Pair[T: Number]`, and so is `Pair[str]`
   written anywhere else, in an annotation or on a class function.

## Alternatives

- **One function per element type.** It works today, and it is what generics exist to avoid.
- **Converting under any bound.** `T(x)` with `T` a `VectorSpace` or a user trait has no
  meaning for most of the types that satisfy it.
- **Taking a constructor's type from its annotation.** `c: Box[f64] = Box([])` would read well,
  but inference in Baryon is local by design: an expression's type never depends on where its
  value goes. It is a bigger change, left for a later card.

## Consequences

- `mean`, `variance` and the like are one generic function each, as in NumPy's generic code.
- The sentence in the reference that `T(0)` is an error is replaced, and so is the one that
  `Pair[f64](1.5, 2.5)` is an error.
- `T(x)` costs what the concrete conversion costs: nothing at run time for a widening one, and a
  range check where one can panic.

## Amendment, 2026-11-26: `.copy()` on a type parameter

Card 50 accepted `.copy()` on any `T` and left one detail open: what happens when `T` is a type
with no copy. The chief designer settled it with card 51, and chose on 2026-11-26, with card 70
("Common types now, the rest later"), which types are built first (roadmap 1.9.60).

3. **`.copy()` on a type parameter.** Inside a function generic over `T`, under any bound or
   none, `x.copy()` on a value of type `T` makes a new value of type `T` that owns memory of
   its own. Each copy the compiler makes for a type argument copies as that type does: a copy
   type, such as a number, a `bool`, an enum or a `Copy` struct, is the value itself; a `str`, a
   list of copy types or `str`s, and an array of copy types are new ones with the same
   elements; a struct that defines its own `copy` method calls it. A call that fixes `T` to a
   type with no copy is an error at that call, naming the type: "`last` calls `.copy()` on
   `T`, and `tuple[list[f64], str]` has no copy". A type with a copy that is not built through
   a type parameter yet, a `dict`, a frame, a text array, an array with missing values, a
   `Path` or a list of lists, is an error at the call too, which says so; building those is
   roadmap idea I.76. Outside a generic function `.copy()` is unchanged: a number still has
   none.

Lowering writes one MIR operation for the copy, since it builds a generic body once, and the
stages that see each instance's own type write it: monomorphization calls a struct's own
`copy`, and the backend writes the rest. The checker finds a copy at a call by reading the
callee's text, as it finds a value shown through a type parameter (roadmap 1.9.67), so a
copy reached through a local variable is not seen there, and the backend reports its type
when it cannot copy it. Copying a tuple or a `T | None` part by part is a later card.

Since roadmap 1.9.428 the types listed as not built are built, and so is a struct without a
`copy` of its own, which outside a generic function the language always gave one: a type with a
`.copy()` is copied through a type parameter as it is outside one.

## Amendment, 2026-12-23: what a body may do with a `T`

Two questions were left to roadmap 1.7.32: a form that the bound does not promise, and a form that
some type of the bound lacks. Both were settled with card 279.

4. **The bound decides.** The compiler checks a generic body once against its bounds, called or
   not. A form that the bound does not promise, such as `min(a, b)` on an unbounded `T` or a loop
   over one, is an error in the function, which names the bound to write. `==`, `!=` and `in` are
   the exception, as `.copy()` is: they are allowed on any `T`. `/` needs `Float`, since the
   quotient of two whole numbers is an `f64` and no `T`.
5. **What a type lacks is an error at the call.** A call that makes `T` a type without a form the
   body uses, such as complex numbers for `<` or a struct with no `__eq__` for `==`, is an error at
   that call, which shows the form too. So `T: Number` still takes complex numbers, and a sum or a
   product of them works.

A body whose instructions depend on its types is checked and lowered again with the types of each
instance in place, and every other generic body once, as before. Nothing in the intermediate
representation changed, and an instance is compiled as the same function written for its type is.
