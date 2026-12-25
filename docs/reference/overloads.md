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
  `loggamma(3)` is the real `loggamma`. A literal inside a tuple or list written in the call does
  the same, so `CircularAperture((30, 40), 3.0)` takes `tuple[f64, f64]`, and whole numbers beside
  floats are floats, `percentile(x, [2, 50, 97.5])`. Where no overload takes the literal so, it
  also fits a parameter that holds such a number or `None`: `ax.imshow(z, vmin=-1)`
  for a `vmin: f64 | None`. Any other call that fits two overloads equally well is an error naming
  both.
- A [`lambda`](function-types.md#a-lambda) fits every overload that takes a function of as many
  values. Where that alone leaves several, the one whose function returns exactly what the lambda
  gives is chosen: with `change: Callable[[int], int]` in one overload and `Callable[[int], f64]`
  in the other, `lambda v: v * 20` runs the first and `lambda v: v * 1.5` the second.
- A quantity in another unit of the kind a parameter names fits it, after one in exactly that unit,
  and is converted, as for any other function: `search_around_sky(a, b, 10.0 * u.arcsec)` takes the
  overload with one limit in degrees.
- A call with an array that no overload takes goes to the overload its elements fit, when that one
  is marked `@elementwise`: `jv(0, x)` of an `Array[f64, 1]` is the real `jv` of each element
  ([decision 0073](../decisions/0073-elementwise-functions.md)).
- A call no overload fits is an error that lists the overloads.
- An overloaded name used as a value, without calling it, must go where a `Callable` is expected,
  such as `apply(special.loggamma, z)` with `f: Callable[[complex128], complex128]`; it stands for
  the overload with that signature. Where none has it, the overload whose further parameters all
  have defaults fits, as [a function without overloads
  does](function-types.md#a-function-with-defaulted-extra-parameters): `integrate.trapezoid`, which
  takes `x` and `dx` too, fits `Callable[[Array[f64, 1]], f64]`.
- An overload may be generic only when its bound excludes every other overload's argument types,
  as `[T: Float]` excludes `complex128`, so no call fits two. A name has at most one generic
  overload; a second is an error where it is defined, unless literals tell them apart (below) or each
  takes another kind of class, as `json.loads(text, Star)` and `json.loads(text, list[Star])` do.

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
  = note: `method` takes "RK45", "DOP853", "Radau", "BDF"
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

- A parameter after `*` is passed by name only, so a call with more arguments in order than a
  definition has before its `*` does not fit it. `SkyCoord(lon, lat)` and
  `SkyCoord(ra=..., dec=...)` are two definitions told apart that way. The error writes the call
  with the names put in, or, when the values do not fit those parameters in that order, lists the
  names that the function takes after its `*`.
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

- A function of the class, one without `self`, is told apart by its first parameter like any
  other, so `make(pixels: Array[u8, 3])` and `make(pixels: Array[u16, 3])` are two definitions
  of `Image.make(...)`. It may share a name with a method: `image.make(...)`, through a value,
  picks among the methods alone, and `Image.make(...)`, through the class, among them all.
- A method defined more than once in an [embedded](generics.md#embedded-structs) struct is
  one name to the struct that embeds it, and a call through the outer struct picks among the
  embedded struct's definitions by the same rules.
- Each `__init__` sets every field on its own paths and declares its own `Raises`.
- A [property](properties.md) is read without parentheses, so its name has one
  definition for each [receiver type](#definitions-for-one-receiver-type).
- A trait lists one signature for a name. A struct satisfies it with the definition that has
  that signature, wherever it stands among the others, and a call through a type parameter
  bounded by the trait runs that one.
- A method read as a value, without calling it, is not built yet for any method (decision 0026).

## Definitions for one receiver type

A generic struct's `__init__`, method or property may write its receiver with type arguments,
`self: Moment[f64]`. The definition then exists only for that type
([decision 0087](../decisions/0087-methods-for-one-receiver-type.md)). That is how one struct
holds one value or many, as AstroBaryon's `Time` does
([decision 0084](../decisions/0084-one-time-or-many.md)), and still reads as AstroPy does for
both:

```python
class Moment[V](Struct):
    jd: V

    def __init__(self: Moment[f64], text: str):
        self.jd = 2451545.0

    def __init__(self: Moment[list[f64]], texts: list[str]):
        self.jd = [2451545.0 + float(len(text)) for text in texts]

    @property
    def iso(self: Moment[f64]) -> str:
        return f"one {self.jd}"

    @property
    def iso(self: Moment[list[f64]]) -> list[str]:
        return [f"many {jd}" for jd in self.jd]

    def label(self) -> str:
        return "moment"


def main():
    one = Moment("J2000")               # a Moment[f64]: its __init__ says so
    many = Moment(["a", "bb"])          # a Moment[list[f64]]
    print(one.iso, many.iso)            # one 2451545.0 ['many 2451546.0', 'many 2451547.0']
    print(one.label(), many.label())    # moment moment
```

- **An `__init__` written for one type decides the type arguments.** `Moment("J2000")` runs the
  `__init__` that takes a `str`, which is written for `Moment[f64]`, so the call gives a
  `Moment[f64]` with nothing found from the arguments. Written at the call,
  `Moment[f64]("J2000")` runs only the `__init__`s that exist for `Moment[f64]`, and a type no
  `__init__` exists for is an error:

  ```text
  error: no `__init__` builds a `Moment[i64]`
  ```

- **Found only on its own type.** `one.iso` finds the definition written for `Moment[f64]` and
  never the other. A definition with `self` alone exists for every type, beside them. Among the
  definitions that exist for a value's type, a call picks by its arguments as above.
- **One per receiver type.** Two definitions clash when they exist for one type, counting one
  with `self` alone for every type, and take the same parameter types or are properties.
- **Generic code waits for the type.** A function over `Moment[V]` cannot read `m.iso`, because
  no definition can be chosen until `V` is known:

  ```text
  error: `Moment[V]` has no field or method `iso`
    = note: `iso` is defined only for `Moment[f64]` and `Moment[list[f64]]`, which cannot be chosen until the type arguments are known (decision 0087)
  ```

- **Not for traits.** A definition for one receiver type does not meet a trait's method, which
  every type that names the trait must have.
- **A mode is kept.** `self: InOut[Moment[list[f64]]]` changes the value in place.

A receiver may leave some of the class's type parameters open
([decision 0124](../decisions/0124-a-class-may-leave-its-unit-open.md)): a definition with
`self: Pair[f64, B]` exists for a `Pair` whose first type is `f64`, whatever its second is, and an
`__init__` written that way finds `B` from its arguments. Each place holds a type or the class's own
parameter of that place, so `self: Pair[B, A]` and `self: Pair[f64, list[B]]` are errors. Definitions
for `Pair[f64, B]` and `Pair[A, str]` both exist for a `Pair[f64, str]`, so two of one name must
differ in their parameters.
