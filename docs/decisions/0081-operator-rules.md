# 0081. How a struct's operators are found: reflected, in-place and comparison forms, and several operand types

Status: Accepted
Date: 2026-12-09
Roadmap: 3.34

## Context

[Decision 0058](0058-operators-are-dunder-methods.md) settled that a struct defines operators
with Python's dunder methods, so `a + b` on a struct calls `a.__add__(b)`. It left the detailed
rules to the record that comes with the work, row 3.34: which dunders exist, how reflected forms
such as `__radd__` and in-place forms such as `__iadd__` are found, and how operators meet number
mixing. This is that record.

Three users wait on it. `f64x2` ([decision 0051](0051-double-double-floats.md)) spells its
arithmetic `a.add(b).mul(c)` today. Physics code wants vectors, quaternions and intervals that
read as formulas. Generic code bounded by a user trait wants `+` on a type parameter.

Python finds an operator at run time: it calls `a.__add__(b)`, and if that returns
`NotImplemented` it calls `b.__radd__(a)`. One method often takes several kinds of operand and
tells them apart with `isinstance`, as a vector's `__mul__` does for a number and for another
vector. Baryon has no `NotImplemented`, unions do not hold numbers in version 0
([decision 0032](0032-sum-types-are-unions-of-structs.md)), and only the standard library may
give two functions one name ([decision 0067](0067-library-overloading.md)). So the compiler must
find the method before the program runs, and one question is open: how one operator on a struct
takes more than one kind of operand.

## The open question: several operand types

```python
class Vec3(Struct, Copy):
    x: f64
    y: f64
    z: f64

    def __add__(self, other: Vec3) -> Vec3: ...
    def __mul__(self, other: f64) -> Vec3: ...        # v * 2.0
    def __rmul__(self, other: f64) -> Vec3: ...       # 2.0 * v

    def __matmul__(self, other: Vec3) -> f64: ...     # v @ w, the dot product
```

That much needs no new rule: each dunder takes one type. The question is the next line, which
`f64x2` needs for `a + b` and `a + 1.0`, and a matrix type needs for `m * 2.0` and `m * n`:

```python
class f64x2(Struct, Copy):
    def __add__(self, other: f64x2) -> f64x2: ...
    def __add__(self, other: f64) -> f64x2: ...       # option 1 only
```

1. **One dunder per operand type (recommended).** A struct may define the same operator dunder
   more than once, each taking a different type for the other operand. The compiler picks the
   one whose parameter accepts the operand, by decision 0067's rules 2 to 4: the return type
   plays no part, a number literal goes to its nearest type, and a tie is a compile error where
   the struct defines them. Every choice is made at compile time, so the operator costs one
   direct call. It extends 0067's overloading to operator dunders of user structs and nothing
   else.
2. **One type per operator.** Each dunder is defined once. Another operand is converted first:
   `a + f64x2.of(1.0)`. No new rule, but `f64x2` and every Python port that mixes a number into
   a vector type reads worse, and some pairs, such as `m * 2.0` and `m * n` on a matrix, cannot
   both be `*`.
3. **One dunder that tests the operand's type, as Python does.** `def __add__(self, other:
   f64x2 | f64)` with `isinstance` in the body. It ports Python's code most directly, but needs
   two new language features, numbers in unions and `isinstance` narrowing, and a branch at run
   time on every operation unless the compiler removes it.

## Decision

The chief designer chose **option 1** for several operand types on 2026-12-09 (card 137, "One
method per operand type"). The card stated the rules below in full, so the answer accepts them.

1. **The operators.** A struct defines any of these, with Python's names:

   | Kind | Operators and dunders |
   | --- | --- |
   | Arithmetic | `+ __add__`, `- __sub__`, `* __mul__`, `/ __truediv__`, `// __floordiv__`, `% __mod__`, `** __pow__`, `@ __matmul__` |
   | Bitwise | `& __and__`, `\| __or__`, `^ __xor__`, `<< __lshift__`, `>> __rshift__` |
   | Reflected | `__radd__`, `__rsub__` and the rest: the same names with `r` |
   | In place | `__iadd__`, `__isub__` and the rest: the same names with `i` |
   | Unary | `-x __neg__`, `+x __pos__`, `~x __invert__`, `abs(x) __abs__` |
   | Comparison | `== __eq__`, `!= __ne__`, `< __lt__`, `<= __le__`, `> __gt__`, `>= __ge__` |

   Indexing (`__getitem__`, `__setitem__`), `__len__`, `__bool__`, `__contains__` and
   `__hash__` are not operators here; they come with their own rows.

2. **Finding a binary operator.** `a + b` calls `a.__add__(b)` when the type of `a` defines an
   `__add__` that accepts `b`. Otherwise it calls `b.__radd__(a)` when the type of `b` defines one
   that accepts `a`, so `2.0 * v` calls `v.__rmul__(2.0)`. Otherwise it is a compile error that
   names both types and both dunders it looked for. The left operand's method is tried first, as
   in Python, and the choice is made at compile time: no `NotImplemented`, no run-time test. A
   number literal operand takes the parameter's type, as an argument does.

3. **Comparisons.** `a < b` calls `a.__lt__(b)`, or else `b.__gt__(a)`, Python's reflection;
   likewise `<=` with `>=`, and `==` and `!=` with themselves. `a != b` with no `__ne__` on
   either side is `not (a == b)`, as in Python 3. No other comparison is derived: defining
   `__lt__` does not give `>=`. A comparison dunder may return any type, so an array type can
   compare element by element; a chain such as `a < b < c` is `a < b and b < c`, as in Python.
   A struct that defines no `__eq__` cannot be compared with `==`: Python would compare
   identity, which Baryon's values do not have.

4. **In place.** `a += b` calls `a.__iadd__(b)` when it is defined, with
   `self: InOut[Self]`: it changes `a` where it is and returns nothing, so `forces[i] += f` and
   `p.position += dv` work on any place. Python's `return self` is not written; writing it is a
   compile error with that hint. With no `__iadd__`, `a += b` is `a = a + b`.

5. **Modes.** An operand is passed in the mode the dunder declares, as an argument is
   ([decision 0006](0006-parameter-passing.md)): a read-only borrow by default, so `a + b`
   neither copies nor moves `a` or `b`.

6. **Several operand types: option 1.** As above.

7. **Traits.** A trait may list operator dunders, so a type parameter bounded by it, `[T: Ring]`,
   allows the operator, which calls each type's own method. Making a user struct satisfy the
   standard traits `Number` or `VectorSpace` is a later row.

8. **Cost.** Every operator on a struct is resolved by the checker to a direct method call,
   compiled and inlined like any other call: it costs what writing `a.__add__(b)` costs.

## Consequences

- `f64x2` gets `+`, `-`, `*`, `/` and comparisons, with an `f64` on either side, and physics
  types read as formulas.
- Python classes that define operators port with their dunders unchanged, except that a method
  that tests its operand's type becomes one method per type, and `__iadd__` drops `return self`.
- Nothing about numbers, arrays or the operators that exist today changes.
- Units ([decision 0078](0078-units-syntax.md)) are built into the compiler and do not use these
  rules, but share their resolution code.
