# Overloaded functions and methods

Some functions of the standard library have more than one *overload*: one name defined more than
once, for different argument types, as SciPy's `loggamma` takes a real or a complex number
([decision 0067](../decisions/0067-library-overloading.md)). A call runs the overload its
arguments fit, and each overload has its own return type:

```python
from special import loggamma


def main():
    print(loggamma(2.5))                    # 0.2846828704729192, an f64
    print(loggamma(complex(1.0, 2.0)))      # (-1.876078786430929+0.12964631630978873j)
```

The rules:

- Only the standard library defines overloaded functions. In a program's own module a top-level
  function defined twice is an error, as before; a struct's methods may be overloaded anywhere
  ([below](#methods-and-__init__-defined-more-than-once)).
- A number literal fits a wider number type too, and takes its nearest one: an int literal an
  integer type, then `f64`, then `complex128`; a float literal `f64`, then `complex128`. So
  `loggamma(3)` is the real `loggamma`. Any other call that fits two overloads equally well is an
  error naming both.
- A call no overload fits is an error that lists the overloads.
- An overloaded name used as a value, without calling it, must go where a `Callable` is expected,
  such as `apply(special.loggamma, z)` with `f: Callable[[complex128], complex128]`; it stands for
  the overload with that signature.
- An overload may be generic only when its bound excludes every other overload's argument types,
  as `[T: Float]` excludes `complex128`, so no call fits two. A name has at most one generic
  overload; a second is an error where it is defined, unless literals tell them apart (below).

Some overloads take an option written as a literal, such as `solve_ivp`'s `method="DOP853"`,
`quad`'s `weight="cos"` or `gzip.open`'s mode `"rt"`. Their parameter is typed
`Literal["RK45"]`, which lists the literals it takes
([decision 0067](../decisions/0067-library-overloading.md), amendment of 2026-12-05). Only the
standard library writes `Literal`; a program calls these functions as any other:

- A literal argument picks the overload that lists it, and a left-out argument the overload
  whose default it is. A listed literal is nearer than the plain `str`, so it wins over an
  overload that takes any `str`.
- A value held in a variable picks the overload that takes the plain type, when there is one,
  which then checks the value at run time, as `solve_ivp` with `method=name` does. Where there
  is none, as for `quad`'s `weight`, the argument must be a literal.
- A literal that no overload lists is an error that lists the values:

```text
error: `"RK54"` is not a `method` that `solve_ivp` takes
 --> main.byn:9:55
  |
9 |     result = solve_ivp(decay, (0.0, 1.0), 1.0, method="RK54")
  |                                                       ^^^^^^ not one of the listed values
  = note: `method` takes "RK45", "DOP853"
```

Generic overloads may also be told apart by a required keyword: a keyword-only parameter with no
default ([decision 0067](../decisions/0067-library-overloading.md), amendment of 2026-12-05 for
card 86). Two generic overloads may share a name when one has a required keyword the other
lacks. `optimize.newton` runs the secant method, Newton's method or Halley's method this way:
a call that names `fprime=` fits only Newton's overload, one that names `fprime=` and
`fprime2=` only Halley's, and one that names neither only the secant's.

## Methods and `__init__` defined more than once

A struct may define a method, or `__init__`, more than once, in a program's own code as in the
library, as long as each definition takes different parameter types
([decision 0086](../decisions/0086-method-overloads.md)). That is how a class keeps one name for
several ways of building it, as AstroPy's `Time` takes text or a number:

```python
class BadTime(Exception):
    pass


class Time(Struct):
    jd: f64

    def __init__(self, text: str) -> Raises[None, BadTime]:
        if text != "J2000":
            raise BadTime()
        self.jd = 2451545.0

    def __init__(self, jd: f64, offset: f64 = 0.0):
        self.jd = jd + offset

    def later(self, days: f64) -> Time:
        return Time(self.jd + days)

    def later(self, label: str) -> str:
        return label.copy()


def main():
    a = Time(2451545.5)                 # the f64 constructor
    b = Time(2451545, offset=0.5)       # the same, the int literal taken as an f64
    print(a.later(1.0).jd, a.later("tomorrow"), Time.later(b, 2.0).jd)
```

A call picks as for library functions: the definitions its arguments fit, defaults and keywords
included, the nearest for a number literal, and an error that lists them all when none fits or
two fit equally well. Beyond that:

- An argument of exactly a parameter's type picks that definition before one whose parameter
  only holds it, as `A | B` or `A | None` holds an `A`.
- A parameter whose type names a type parameter, the struct's or the method's own, takes what
  its bound takes, but only when no concrete definition fits, so `times(self, x: f64)` wins over
  `times[T: Number](self, x: T)` for an `f64` and the generic one takes an `i32`. On a
  `Box[i64]`, `put(self, x: i64)` likewise wins over `put(self, x: T)`.
- [Operators on structs](operators.md#several-operand-types) pick among their definitions by
  the same rules.
- Two definitions with the same parameter types are an error at the class:

  ```text
  error: `Time` defines `later` twice with the same parameter types
  ```

- Each `__init__` sets every field on its own paths and declares its own `Raises`.
- A [property](properties.md) is read without parentheses, so its name has one
  definition.
- A trait lists one signature for a name. A struct satisfies it with the definition that has
  that signature, wherever it stands among the others, and a call through a type parameter
  bounded by the trait runs that one.
- A method read as a value, without calling it, is not built yet for any method (decision 0026).
