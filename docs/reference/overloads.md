# Overloaded library functions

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

- Only the standard library defines overloads. In a program's own module a name defined twice is
  an error, as before.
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
