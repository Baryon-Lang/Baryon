# Bytes, printing and functions of arrays

What else works on [arrays](arrays.md): their bytes as numbers, how `print` writes them, the
math functions, exact sums, interpolation and where random numbers are.
[What works and what is coming](status.md#arrays) says which parts the compiler builds into programs
yet.
## Bytes as numbers

A binary format, such as a record from an instrument or a block of a compressed file, arrives
as bytes: an `Array[u8, 1]`. `Array.frombuffer` reads those bytes as numbers in one step, and
`a.tobytes()` gives an array's numbers as bytes, with NumPy's names
([decision 0036](../decisions/0036-files-and-processes.md), as amended).

| Call | Result | What it does |
| --- | --- | --- |
| `Array.frombuffer(data, dtype)` | `Array[dtype, 1]` | reads every element in `data` |
| `Array.frombuffer(data, dtype, count=n, offset=k)` | `Array[dtype, 1]` | skips `k` bytes, then reads `n` elements |
| `Array.frombuffer(data, dtype, count=n, offset=k, stride=s)` | `Array[dtype, 1]` | reads `n` elements whose starts lie `s` bytes apart: one field of fixed-size records |
| `Array.frombuffer(data, dtype, byteorder=">")` | `Array[dtype, 1]` | reads big-endian numbers, turning each one's bytes around |
| `a.tobytes()` | `Array[u8, 1]` | gives every element of `a` as bytes |

```python
def main() -> None:
    readings = Array([1.5, -2.25, 1.0e300])
    raw = readings.tobytes()
    print(len(raw))                                       # 24
    print(Array.frombuffer(raw, f64))                     # [ 1.50e+000 -2.25e+000  1.00e+300]
    print(Array.frombuffer(raw, f64, count=1, offset=8))  # [-2.25]
    halves: Array[u32, 1] = Array.frombuffer(raw, count=2)
    print(halves)                                         # [         0 1073217536]
```

- **The bytes are the elements as they lie in memory**, lowest byte first on every platform
  Baryon supports, which is what `numpy.frombuffer` reads and `numpy.ndarray.tobytes` gives
  there, and what `a.tofile` writes. Each call costs one allocation and one copy of the bytes,
  with no work per element.
- **Both copy.** `numpy.frombuffer` gives a view that shares the buffer's memory. A Baryon
  array owns its memory, so `frombuffer` gives a new array: changing it leaves `data` as it
  was, and `data` may be dropped first. This is the one difference from NumPy.
- **The element type** is `dtype`; with none it is the type the context needs, as for `halves`
  above; otherwise `f64`, as in NumPy. It is a type every pattern of bytes is a value of: a
  number, a `bool`, a `Fixed` array of them or a `Copy` struct of them, as for
  [`Array.fromfile`](files-and-processes.md#array-files). In a generic
  function it may be a `T` bounded by `Number` or `Float`. A byte read as a `bool` is `True`
  unless it is 0. `tobytes` and `a.tofile` take an array of the same element types, of any
  rank. The padding of a struct, the bytes alignment leaves between its fields, is zero in an
  array a program builds, and keeps the bytes read in an array `frombuffer` or `fromfile`
  made, as in NumPy.
- **`offset` is in bytes and `count` in elements**, as in NumPy. With no `count` the call
  reads every element from the offset to the end of `data`.
- **A view gives and reads only its own elements.** `grid[:, 0].tobytes()` is one column's
  bytes, in row-major order, and `Array.frombuffer(data[::2], u16)` reads every other byte.
- **`stride` reads one field of fixed-size records** in one copy. A FITS table, a binary
  instrument log or a NumPy record array lays its rows end to end; the bytes from one row's
  start to the next are the stride, and the field's place in a row is the offset. NumPy
  writes this as `numpy.ndarray((n,), dtype, buffer=data, offset=k, strides=(s,))`. With no
  `count` the call reads every element that fits. A stride of 0, or none, packs the
  elements end to end, and a negative stride panics with
  `` `Array.frombuffer` stride out of range ``.
- **`byteorder` says how the bytes hold each number**: `"<"` or `"little"`, `">"` or `"big"`,
  and `"="` or `"native"`, NumPy's marks for the `dtype` `">f8"` and the names its
  `byteorder` arguments take. It is a string literal, so the compiler knows the order. Every
  platform Baryon supports is little-endian, so `">"` turns each element's bytes around as it
  copies it, and the array it gives holds the numbers in the machine's order, as
  `numpy.frombuffer(data, ">f8").astype("<f8")` does. Big-endian bytes are read into a whole
  number or a float type that is not complex; anything else is a compile error.

```python
def main() -> None:
    # Two records of 12 bytes: a 4-byte tag, then a big-endian f64.
    records = Array([0, 0, 0, 1, 63, 248, 0, 0, 0, 0, 0, 0,
                     0, 0, 0, 2, 192, 2, 0, 0, 0, 0, 0, 0]).astype(u8)
    print(Array.frombuffer(records, f64, offset=4, stride=12, byteorder=">"))  # [ 1.5  -2.25]
    print(Array.frombuffer(records, u32, stride=12, byteorder=">"))             # [1 2]
```

- **Out of range is a panic**, as for a slice: an `offset` below 0 or past the end of `data`
  panics with `` `Array.frombuffer` offset out of range ``, and a `count` of more elements
  than the bytes after the offset hold with `` `Array.frombuffer` count out of range ``. For
  now, bytes after the offset that are not a whole number of elements, with no `count`, panic
  too, where NumPy raises `ValueError`. Neither call has a `Raises`.

## Printing

`print` writes an `Array` or a `Fixed` array exactly as NumPy's `print` writes an `ndarray` with
its default options, so a script ported from NumPy prints the same lines
([decision 0033](../decisions/0033-printing-arrays.md)):

```python
def main():
    a = Array([1.0, 2.5, 0.1 + 0.2])
    print(a)
    grid = Array.zeros((2, 3))
    grid[1, 2] = -7.0
    print(grid)
    print(Array.fill(2000, 1.5))
```

prints

```text
[1.  2.5 0.3]
[[ 0.  0.  0.]
 [ 0.  0. -7.]]
[1.5 1.5 1.5 ... 1.5 1.5 1.5]
```

The rules are NumPy's:

- **One format per array.** All elements share one width, so columns line up. Floats show
  their fewest digits, at most 8 after the point, so `0.1 + 0.2` prints `0.3`; a whole number
  keeps its point, `1.`. Floats switch to scientific notation, `1.e-05`, when the largest
  magnitude reaches 10⁸ (10⁶ for `f32`), the smallest is below 10⁻⁴, or the largest is more
  than 1000 times the smallest. Integers print plain, `[1 2 3]`; `bool` as `[ True False]`; a
  complex number as `1.+2.j`.
- **Rows on their own lines.** Each row of a matrix starts a line, and a rank-3 array leaves a
  blank line between its blocks. A row too long for 75 characters wraps.
- **Huge arrays are summarized.** An array of more than 1000 elements shows only the first and
  last 3 positions along each dimension, with `...` between, however large it is.
- **An empty array** prints `[]`, whatever its shape.

Inside a tuple or a struct an array prints the same way, `Grid(cells=[1. 2. 3.])`, not as
NumPy's `repr` writes it. A `list` keeps Python's form, `[1.0, 2.5]`. A view prints the elements
it sees: `print(a[::-1])` writes them reversed. To see every digit of an element, print the
element itself: `print(a[2])` writes `0.30000000000000004`. Arrays of `bool`, integers, floats
and complex numbers print; an array of `str` or of structs does not build yet.

Cost: one call into the runtime, which reads and formats at most 1000 elements, however large
the array.

## Math functions

Mathematical functions from `math`, such as `sqrt` and `exp`, apply to numbers and, element by
element, to arrays ([On arrays](#on-arrays)). These are the functions of Python's `math` module
for real numbers, with Python's names:

| Kind | Functions |
| --- | --- |
| Powers and roots | `sqrt(x)`, `cbrt(x)`, `pow(x, y)`, [`hypot(x, y)`](#distances-and-sums-of-products) |
| Exponentials and logarithms | `exp(x)`, `exp2(x)`, `expm1(x)`, `log(x)`, `log(x, base)`, `log2(x)`, `log10(x)`, `log1p(x)` |
| Trigonometry, in radians | `sin(x)`, `cos(x)`, `tan(x)`, `asin(x)`, `acos(x)`, `atan(x)`, `atan2(y, x)`, `degrees(x)`, `radians(x)` |
| Hyperbolic functions | `sinh(x)`, `cosh(x)`, `tanh(x)`, `asinh(x)`, `acosh(x)`, `atanh(x)` |
| Special functions | `erf(x)`, `erfc(x)`, `gamma(x)`, `lgamma(x)` |
| Sign, remainder and fused multiply-add | `fabs(x)`, `copysign(x, y)`, `fmod(x, y)`, `fma(x, y, z)` |
| Rounding to an `int` | `floor(x)`, `ceil(x)`, `trunc(x)` |
| [Whole numbers](#whole-numbers) | `gcd(a, b)`, `lcm(a, b)`, `factorial(n)`, `comb(n, k)`, `perm(n, k)`, `isqrt(n)`, and `prod(values)` |
| [Parts of a float](#parts-of-a-float) | `frexp(x)`, `ldexp(m, e)`, `modf(x)`, `ulp(x)`, `nextafter(x, y)`, `remainder(x, y)` |
| [Points and lists](#distances-and-sums-of-products) | `hypot(x, y, z)`, `dist(p, q)`, `sumprod(p, q)` |
| Tests, giving a `bool` | `isnan(x)`, `isinf(x)`, `isfinite(x)`, [`isclose(a, b)`](#nearly-equal-numbers) |

`expm1(x)` and `log1p(x)` stay accurate when `x` is close to zero, where `exp(x) - 1` and
`log(1 + x)` lose every digit. `fma(x, y, z)` is `x * y + z` rounded once. `fmod(x, y)` keeps the
sign of `x`, as C's does, where `x % y` takes the sign of `y`, as Python's does: `fmod(-7.5, 2.0)`
is `-1.5` and `-7.5 % 2.0` is `0.5`. `lgamma` is safe to call from a `prange` loop.

### Whole numbers

`gcd` and `lcm` take two to four `int`s. `factorial(n)`, `comb(n, k)` (choices of `k` of `n` things)
and `perm(n, k)` (choices in order) count exactly, and `isqrt(n)` is the square root rounded down,
right where `int(sqrt(n))` may be one off (roadmap 1.7.122):

```python
import math


def main():
    print(math.gcd(1920, 1080), math.comb(52, 5), math.factorial(20))   # 120 2598960 2432902008176640000
    print(math.isqrt(10**16 - 1), math.prod([2, 3, 7]))                 # 99999999 42
```

An `int` has 64 bits, so a result past 9223372036854775807 panics, in a `--release` build too, where
Python's grows: 20 is the largest `n` whose factorial fits, and `gamma(n + 1.0)` is near it above
that. A negative argument panics where Python raises `ValueError`. `math.prod` takes a list of
`int`s or floats, with `start=`; an array has the method `a.prod()`.

### Parts of a float

A float is a number from 0.5 up to 1, its *mantissa*, times a power of two. These functions take it
apart, step from one float to the next, and give the same bits as Python's (roadmap 1.7.151):

| Call | Gives |
| --- | --- |
| `frexp(x)` | `(m, e)`, a float and an `int`, with `x == m * 2**e` |
| `ldexp(m, e)` | `m * 2**e`, rounded once; an infinity where Python raises `OverflowError` |
| `modf(x)` | The part of `x` after the point and the part before it, both floats with the sign of `x` |
| `ulp(x)` | The value of the last binary digit of `x`: the gap to the next larger float |
| `nextafter(x, y)`, `nextafter(x, y, steps=n)` | The next float from `x` on the way to `y`, or the one `n` floats on, never past `y` |
| `remainder(x, y)` | What is left of `x` after the nearest whole number of `y`s, so from `-y / 2` to `y / 2`; NaN where Python raises `ValueError` |

```python
from math import frexp, nextafter, remainder, ulp


def main():
    print(frexp(10.0), ulp(1.0))          # (0.625, 4) 2.220446049250313e-16
    print(nextafter(1.0, 2.0))            # 1.0000000000000002
    print(remainder(350.0, 360.0))        # -10.0
```

They take one `f64` at a time, not an array, and only a call uses them: they cannot be passed as
functions yet.

### Distances and sums of products

`hypot` takes two to four numbers, and `dist(p, q)` two points with any number of coordinates, each
a list or a tuple, all `int`s or all floats. Neither overflows on the way to a result that fits.
`sumprod(p, q)` adds the products of two lists of `int`s or of floats of one length. The floats' sum
is kept in three floats, as Python's is, so large products that cancel leave the small ones whole;
it takes about 4 ns an item. `a @ b` of two arrays is faster and adds plainly.

```python
from math import dist, hypot, sumprod


def main():
    print(hypot(1.0, 2.0, 2.0), dist((1.0, 1.0), (4.0, 5.0)))         # 3.0 5.0
    print(sumprod([3, 2, 5], [10, 20, 30]))                           # 220
    print(sumprod([1e16, 1.0, -1e16], [1.0, 1.0, 1.0]))               # 1.0
```

Points or lists of different lengths panic, where Python raises `ValueError`, and so does a sum of
`int`s past 64 bits, in a `--release` build too.

### Constants, precision and arrays

The constants `pi`, `e`, `tau`, `inf` and `nan` are each an `f64` with Python's value.

Most return a float. An `f32` or `f64` argument keeps its type, so `sqrt` of an `f32` is an
`f32`, as `numpy.sqrt` gives. An integer converts to `f64` first, so `sqrt(2)` is
`1.4142135623730951`, as in Python. `pow(x, y)` mixes its arguments as `x ** y` does, so
`pow(x, 0.5)` on an `f32` stays `f32`, and `pow` of an `f32` and an `f64` is an error that asks for
a conversion. `fma` and the other functions of two or three numbers mix the same way. `floor`,
`ceil` and `trunc` return an `int`, as in Python, and panic when the result does not fit in one,
as every conversion of a float to an integer does; `isnan`, `isinf` and `isfinite` return a
`bool`:

```python
from math import atan2, degrees, floor, sqrt


def rms(total: f64, n: int) -> f64:
    return sqrt(total / n)


def bearing(dx: f64, dy: f64) -> f64:
    return degrees(atan2(dy, dx))


def cell(x: f64, width: f64) -> int:
    return floor(x / width)
```

### On arrays

Each function of one number also takes an `Array` or a `Fixed` array of numbers, of any rank,
and gives an array of the same shape with the function applied to each element, as NumPy's
`np.sin` does ([decision 0073](../decisions/0073-elementwise-functions.md)). The built-in `abs`
does the same for arrays of numbers. Each function of two numbers, `pow`, `atan2`, `hypot`,
`copysign`, `fmod` and `log(x, base)`, takes numbers and arrays in any mix, and broadcasts its
array arguments as `a + b` does ([Broadcasting](array-arithmetic.md#broadcasting)):

```python
from math import exp, floor, hypot, sin


def wave(t: Array[f64, 1], period: f64) -> Array[f64, 1]:
    return 2.0 * sin(t / period) * exp(-t) + 1.0


def distances(x: Array[f64, 2], y: Array[f64, 1]) -> Array[f64, 2]:
    return hypot(x, y)


def cells(x: Array[f64, 1], width: f64) -> Array[int, 1]:
    return floor(x / width)
```

The result's element type is what the function gives for one element: `sin` of an `Array[f32, 1]` is
an `Array[f32, 1]`, `sqrt` of an `Array[int, 1]` an `Array[f64, 1]`, and `isnan` an array of
`bool`s. `floor`, `ceil` and `trunc` give an array of `int`s, whether they read floats or integers,
where NumPy keeps the type it reads. Integers of 8 and 16 bits give an `f64` too, where NumPy gives
a `float16` or a `float32` with fewer digits. `pow` and `fmod` of integers also give an `f64`, as
Python's `math` does, which rounds past 2⁵³; `a ** b` and `a % b` stay whole. The result is `Fixed`
when every array argument is `Fixed`. Shapes that do not broadcast panic when the line runs, or are
a compile error for `Fixed` arrays.

Cost: a call is part of the expression it is in, as `+` is, so `2.0 * sin(t / period) *
exp(-t) + 1.0` runs as one loop over `t` that writes only the result, with no array built for
`sin` or `exp`. On 10 million `f64`s, `2.0 * sin(a) + 1.0` takes 0.10 s, as long as the same
loop written by hand and as NumPy 2.5 (a `--release` build on one x86-64 core).

`abs` of an array of whole numbers gives an array of their type, as NumPy's does, and leaves
an unsigned type's elements as they are. The absolute value of a signed type's most negative
value, such as `-128` for `i8`, does not fit the type: it panics with
``integer overflow in `-` ``, as `abs` of that one number does, where NumPy gives the
negative value back. A `--release` build leaves the check out, as for every integer `-`, and
then gives NumPy's result (roadmap 1.14.17).

`abs` of an array of complex numbers is an array of their sizes, `hypot(z.real, z.imag)` for each:
`f64`s for `complex128` and `f32`s for `complex64`, as NumPy's is. So the strengths in a spectrum
are `abs(rfft(samples))`, and its power is `abs(spectrum) ** 2`
([example](linear-algebra.md#fft)). Four million take 45 ms on one core, where NumPy takes 14 ms.

### Parts of a complex array

An array of complex numbers has NumPy's attributes `real` and `imag`, arrays of floats of its shape,
and its methods `conjugate()`, or `conj()` for short, `sum()` and `mean()`:

```python
from fft import fft


def main():
    z = Array([3.0 + 4.0j, -2.0j, 1.0 + 0.5j])
    print(z.real, z.imag)            # [ 3. -0.  1.] [ 4.  -2.   0.5]
    print(z.conjugate())             # [ 3.-4.j  -0.+2.j   1.-0.5j]
    print((z * z.conjugate()).real)  # [25.    4.    1.25]
    print(z.sum(), z.mean())         # (4+2.5j) (1.3333333333333333+0.8333333333333333j)
    flow = Array([1.0, 0.0, -1.0, 0.0])
    print(fft(flow.astype(complex128)).real)  # [0. 2. 0. 2.]
```

- **`z.real` and `z.imag` are new arrays**, `f64`s for `complex128` and `f32`s for `complex64`. In
  NumPy each is a view, so `z.real[0] = 1.0` changes `z`; here `z.real = x`, `z.real[0] = 1.0`,
  `z.real.fill(0.0)` and passing `z.real` as `InOut` are compile errors, as the change would be
  lost. Change the numbers themselves: `z[i] = complex(x, z[i].imag)`, or `z = x + 1j * z.imag`.
- **Each is part of the expression it is in**, as `abs` is: `z.real ** 2 + z.imag ** 2` runs as one
  loop that writes only the result.
- **`z.sum()` has the bits of `numpy.sum`**, by the rule of
  [the order `sum` adds in](array-methods.md#the-order-sum-adds-in), with blocks of 64 numbers and 4
  running totals, as NumPy counts a complex number as two floats. `z.mean()` is that sum times
  `1 / n`, as NumPy computes it, and NaN in both parts for an empty array. Four million
  `complex128`s sum in 13 ms on one core, where NumPy takes 8 ms. The built-in `sum(z)` of a line
  gives what `z.sum()` does.
- **Along one axis**, `z.sum(axis=0)` and `z.mean(axis=-1)` of an array of rank 2 or 3 have NumPy's
  bits too, except along the last axis of a transpose, whose numbers NumPy adds in the order of the
  memory. Nine million `complex128`s in a square sum in 13 ms along axis 0 and 20 ms along axis 1, on
  one core, where NumPy takes 12 and 17 ms.
- **For now** `sum` and `mean` take an `Array` of rank 1 to 3, and one `axis` that is a constant.
  For several axes at once take each part: `z.real.sum(axis=(0, 1))`. A real array has no `real`
  or `imag`.

`fma` does not take arrays yet: that is a compile error that says so.

The standard library marks other functions of numbers the same way, with `@elementwise` before the
`def`, so they take arrays by the same rules: the [special-function
helpers](special-integrals-and-polynomials.md#everyday-helpers) `expit`, `xlogy` and the rest are
the first. The mark is the library's alone; a program's own function that writes it is a compile
error. A marked function takes numbers as plain parameters with no default, returns a number or a
`bool`, cannot raise, and is not a method or a generic function. An array of `int`s does not convert
to a marked function's `f64` parameter yet: write `a * 1.0` or `a.astype(f64)`.

They and float `**` follow IEEE 754, as NumPy does, never raising and never returning a complex
number. This is the rule [float division by zero](types.md#numbers) already
follows:

| Expression | Python | Here |
| --- | --- | --- |
| `sqrt(-1.0)` | `ValueError` | `nan` |
| `log(0.0)` | `ValueError` | `-inf` |
| `atanh(1.0)` | `ValueError` | `inf` |
| `fmod(1.0, 0.0)` | `ValueError` | `nan` |
| `log(-1.0)` | `ValueError` | `nan` |
| `(-8.0) ** (1 / 3)` | a complex number | `nan` |
| `(-8.0) ** 3.0` | `-512.0` | `-512.0` |
| `0.0 ** -1.0` | `ZeroDivisionError` | `inf` |

A negative base with a whole-number exponent gives a real result, as in Python. `x ** y` and
`pow(x, y)` on floats are the same function, and `a ** y` on an array gives each element what
`a[i] ** y` gives it. `**` with an exponent written as 2, 0.5 or -1 is computed as `x * x`, the
square root or `1 / x`: faster, and the same digits. `**` on integers needs a non-negative exponent;
a negative one panics.

### Correct rounding

The exact value of `sin(x)` almost never fits a float, so every library rounds it. These functions,
for `f64` and `f32`, always give the float nearest the exact value:

`sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `sinh`, `cosh`, `tanh`, `exp`, `log` (of one
argument), `log2`, `log10`, `cbrt`, `hypot`, `pow` and `**`. So does `sqrt`, here as everywhere.

There is only one nearest float, so a program prints the same digits on Linux and on macOS, on
every processor, and in a debug and a release build. The rarer functions, `exp2`, `expm1`, `log1p`,
`asinh`, `acosh`, `atanh`, `erf`, `erfc`, `gamma` and `lgamma`, are the system's C math library's,
whose last digit can differ between platforms (roadmap I.96). So is a power of floats in a `Final`
constant, `SCALE: Final = 2.5 ** 1.3`, which the compiler computes: about one in a thousand differs
in its last digit from the same power computed by the program (roadmap I.98).

**Python's last digit can differ.** Python calls the C math library, whose functions miss the
nearest float now and then. Of 4,001 random arguments, this many gave another last digit in Python
on Linux:

| Function | Differ from Python on Linux |
| --- | --- |
| `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `log`, `log2`, `pow`, `**` | under 0.4% |
| `log10`, `tanh` | 5 to 7% |
| `sinh`, `cosh` | 23 to 26% |
| `cbrt` | 46% |
| `hypot` | none: Python rounds it correctly too |

For example, `228.3 ** 3` is `11899199.187` here, which is exact, and `11899199.187000003` in
Python. NumPy uses functions of its own on many processors, which differ more often. To check a
program against Python to the last digit, compare it with Python
[running on these functions](../../crates/driver/tests/fixtures/rounded/README.md), as this
repository's own tests do.

**Cost.** On one 2.1 GHz x86-64 core a call takes 6 to 17 ns. That is between a third of and twice
the time of the C library's, which is fastest when arguments rise smoothly, as a time series does,
and slowest when they come in random order. A processor without fused multiply-add, an x86-64 one
from before about 2013, takes up to twice as long again. The algorithms and every measurement are in
the [study](../design/correctly-rounded-maths-study.md).

### In loops

A loop that takes `exp`, `log`, `log2`, `log10`, `sin`, `cos`, `asin`, `atan`, `atan2`, `hypot` or
a power (`x ** y` or `math.pow`) of an `f64`, and calls nothing but mathematical functions, runs
eight iterations at a time in a release build (`baryon build --release`), over `range` or `prange`.
So does an expression on whole arrays, such as `-2.5 * log10(flux) + 25.0`:

```python
import math


def gaussian(x: Array[f64, 1], center: f64, width: f64) -> Array[f64, 1]:
    y = Array.zeros(len(x), f64)
    for i in range(len(x)):
        z = (x[i] - center) / width
        y[i] = math.exp(-0.5 * z * z)
    return y
```

Nothing needs to be asked for, `simd` included, and no result shows it: the eight results have the
bits of eight calls, and a sum still adds in the order of the loop. On one core of a 2.3 GHz Xeon
an `exp` takes 1.5 nanoseconds in such a loop and 4.3 outside one, a logarithm 2.2 and 4.4, a `sin`
or a `cos` 1.8 and 5.0, both of one angle 3.2 and 7.8, a power 7.5 and 13 to 19, an `asin` 4.7 and
8 to 10, an `atan` 3.9 and 11, an `atan2` 4.2 and 13, and a `hypot` 1.8 and 5.9. A power whose
exponent is a whole number from 2 to 16 or from -16 to -2, the same in all eight, such as `x ** 3.0`
or `r ** -6.0`, takes 1.2 to 1.6 nanoseconds in a loop and about 9 outside one. On an x86-64
processor without AVX2 and fused multiply-add, those from before 2013, the loop takes as long as the
calls.

A loop that makes such a call only behind a test, `if r < cutoff: total += math.exp(-r)`, makes it
only for the elements that pass. It makes eight at a time where the loop calls nothing but
mathematical functions and every element read behind the test can be read for every pass:

- the test reads it too, as in `if x[i] < c: total += math.exp(-x[i])`; or
- it is an element of an array held in a variable, each index is a loop's variable or a value the
  loop does not change, and nothing is stored between the test and the read, as in
  `if u[i] < c: total += math.exp(-x[i])`. Its index checks are then made before the loop. Where one
  would fail, the loop makes its calls one at a time and stops only if an element whose test holds is
  missing.

It makes one at a time where the element is another, such as `x[i + 1]` or `x[order[i]]`; where the
test guards two stores or more; and with a `clang` older than 17. Eight at a time is two to three
times as fast where half the elements pass. Where one in ten or fewer does, it can take up to half a
nanosecond an element longer.

A sine and a cosine of the same angle, as a rotation or an orbit takes, are computed together, for
less than the two apart, in a loop or outside one. Write `math.sin(angle)` and `math.cos(angle)`
where you need them.

The mathematics may also sit in a function of your own that the loop calls each time round, such as
`bell(x[i], center, width)`, or in one that function calls. It has to be a small one, without a
loop, a check that can stop the program or a `raise`, that makes the call whichever way it runs and
does not call itself. It may be one passed in as an argument.

LLVM, the compiler behind Baryon, runs a loop that way when each iteration does not need the one
before it. One that ends early, with `break` or a `raise`, is run one iteration at a time. When only
the mathematics matters, move it to a loop of its own that writes to an array, and read the array
in the loop that ends early. The same holds for a check that an index is in bounds or a divisor is
not zero: `for i in range(...)` makes its index checks once, before the loop, and a `while` loop
makes them each time round, so write such a loop with `for`.

### Nearly equal numbers

`isclose(a, b)` says whether two numbers are nearly equal, as Python's `math.isclose` does. Rounding
makes `0.1 + 0.2 == 0.3` false, so results of a calculation are compared this way:

```python
from math import isclose


def main():
    print(0.1 + 0.2 == 0.3, isclose(0.1 + 0.2, 0.3))    # False True
    print(isclose(9.79, 9.81, rel_tol=0.01))            # True
    print(isclose(1e-12, 0.0))                          # False
    print(isclose(1e-12, 0.0, abs_tol=1e-9))            # True
```

The two are close when they differ by at most `rel_tol` times the larger of their sizes, or by at
most `abs_tol`. `rel_tol` is `1e-09` unless given, about nine digits, and `abs_tol` is `0.0`.
Nothing but zero is close to zero by `rel_tol` alone, so give an `abs_tol` for a comparison with
zero. Both are given by keyword.

`a` and `b` are integers or floats of any width, compared as `f64`s. An infinity is close only to
itself, and NaN to nothing. A negative tolerance panics, where Python raises `ValueError`. `isclose`
takes no arrays: compare their elements in a loop.

### Exact sums

`fsum(values)` adds a `list[f64]` or an `Array[f64, 1]` as if with infinite precision and rounds
the result once, to the nearest `f64`, as Python's `math.fsum` does (Shewchuk's algorithm). No
digit is lost to cancellation, however large the terms and in whatever order they come:

```python
from math import fsum


def total_energy(kinetic: list[f64], potential: list[f64]) -> f64:
    return fsum(kinetic) + fsum(potential)
```

| `a` | `a.sum()` | `fsum(a)` |
| --- | --- | --- |
| `Array([1e100, 1.0, -1e100])` | `0.0` | `1.0` |
| `Array([1.0, 1e-16, 1e-16, 1e-16])` | `1.0` | `1.0000000000000002` |

`sum` of the list `[1e100, 1.0, -1e100]` is `1.0` as well, since a list's float `sum` is
compensated as CPython 3.12's is. That compensation catches most cancellation, but only `fsum`
is exact for every input.

Use it where terms cancel: an energy summed over a long orbital integration, a residual, the
check of a result computed another way. `sum` is the fast default: it compensates a list's sum
and adds an array's [pairwise](array-methods.md#the-order-sum-adds-in),
which is accurate enough for most data but can still lose digits when large terms cancel.
`fsum` costs about twelve float operations per element for numbers of like size, which it adds
exactly as two floats, with no memory. Numbers too far apart for that are added a second time
as partial sums, about six float operations per element for each partial it keeps, a few for
typical data, in one small list. The result is the same bits either way.

It takes a generator too, `fsum(1.0 / n for n in counts)`, whose values it lists first.

A list display such as `fsum([1, 2.5])` reads its numbers as `f64`s, as Python converts them.
Other element types are an error that asks for a conversion: `f64(n)` of each `int`. A table,
`Array[f64, 2]`, is summed one row at a time.

Infinities and NaN give their IEEE 754 sum, as the [other `math` functions](#math-functions) do,
where Python raises:

| Expression | Python | Here |
| --- | --- | --- |
| `fsum([inf, 1.0])` | `inf` | `inf` |
| `fsum([inf, -inf])` | `ValueError` | `nan` |
| `fsum([1e308, 1e308, -1e308])` | `OverflowError` | `inf` |

The last row is a sum whose running total overflows although the exact sum, `1e308`, is an
`f64`; both languages give up on it.

### Double-double floats

`f64x2` holds a value as the unevaluated sum of two `f64`s, `hi + lo`, for about 32 significant
digits where an `f64` has 16 ([decision 0051](../decisions/0051-double-double-floats.md)). Use it
for the few lines that need the digits: the residual of an ill-conditioned solve, a long
accumulation, a check of an `f64` result. Each operation costs about 5 to 20 `f64` operations;
the range stays an `f64`'s.

```python
from math import f64x2


def residual(a: f64, x: f64, b: f64) -> f64:
    """`b - a * x` with the product kept exact, then rounded once."""
    product = f64x2.of(a) * x
    return (b - product).to_f64()
```

`f64x2.of(x)` makes one from an `f64`, exactly, as the constructor `f64x2(x, 0.0)` does. It
holds that `f64` and nothing more: `f64x2.of(0.1)` is the `f64` nearest 0.1, and
`f64x2.of(1.0) / 10` is 0.1 to 32 digits. The operators `+`, `-`, `*`, `/`, unary `-`, the
comparisons and `+=` and its kin work between two `f64x2`s and with an `f64` on either side,
which is taken exactly ([operators on structs](operators.md)): `a * b + 0.5` is an `f64x2`. Each
operator is also a method, which gives the same bits:

| Method | Gives |
| --- | --- |
| `a.add(b)`, `a.sub(b)`, `a.mul(b)`, `a.div(b)` | `a + b`, `a - b`, `a * b`, `a / b` |
| `a.sqrt()`, `a.neg()`, `a.abs()` | The square root, `-a`, `abs(a)` |
| `a.eq(b)`, `a.ne(b)`, `a.lt(b)`, `a.le(b)`, `a.gt(b)`, `a.ge(b)` | `==`, `!=`, `<`, `<=`, `>`, `>=` as a `bool` |
| `a.to_f64()` | The value rounded to an `f64` |
| `a.to_str()` | 31 significant digits: `f64x2.of(2.0).sqrt().to_str()` is `1.414213562373095048801688724210e+00` |

Each operation is accurate to a few units of 2**-104, about 1e-32 relative; the last digit of
`to_str` can be one off. An infinite or NaN result is the one an `f64` would give, and `sqrt` of
a negative value is NaN, as for the other `math` functions. `f64x2` is `Copy`. `print(a)` writes
its two fields; print `a.to_str()` for the decimal value. Keep `f64x2` code out of
`with fastmath:`, whose reordering silently removes the extra digits.

## Interpolation

`Array.interp(x, xp, fp)` is NumPy's `interp`: the piecewise linear interpolation of the points
`(xp[i], fp[i])` at each element of `x`, as a new `Array[f64, 1]`
([decision 0069](../decisions/0069-interpolate-api.md)). Each value has the bits
`numpy.interp` gives, so a test can compare with NumPy using `==`.

```python
def temperature_at(times: Array[f64, 1]) -> Array[f64, 1]:
    """Temperatures read every 6 hours, interpolated at `times`, in hours."""
    hours = Array([0.0, 6.0, 12.0, 18.0, 24.0])
    celsius = Array([4.1, 3.2, 11.8, 9.5, 4.4])
    return Array.interp(times, hours, celsius)
```

- `xp` must increase. That is not checked, as NumPy does not check it; points out of order give
  values that mean nothing.
- `x` may be one number, and the result is then one `f64`: `Array.interp(7.5, hours, celsius)`.
- Below `xp[0]` the result is `left`, by default `fp[0]`, and above the last point it is
  `right`, by default the last value: `Array.interp(x, xp, fp, left=0.0, right=0.0)`.
- With `period=`, `x` and `xp` are taken modulo the period, for angles or times of day, and `xp`
  need not be sorted. `left` and `right` are ignored then, as in NumPy.
- A NaN in `x` gives NaN.
- `xp` and `fp` of different lengths, an empty `xp`, or `period=0.0` panic with NumPy's message
  where NumPy raises `ValueError`, as [decision 0040](../decisions/0040-linear-algebra-and-fft.md)
  does for shapes that do not fit.

Difference from NumPy: complex `fp` is not built yet.

Cost: a bisection of `xp` for each element of `x`, so `O(len(x) * log(len(xp)))`, and one new
array as long as `x`. With `period=`, `xp` is also sorted into a copy.

## Fitting a polynomial

```python
def polyfit(x: Array[f64, 1], y: Array[f64, 1], deg: int, rcond: f64 | None = None, *, w: Array[f64, 1] | None = None) -> Raises[Array[f64, 1], LinAlgError]: ...
def polyval(p: Array[f64, 1], x: Array[f64, 1]) -> Array[f64, 1]: ...
def polyval(p: Array[f64, 1], x: f64) -> f64: ...
```

`Array.polyfit(x, y, deg)` is NumPy's `polyfit`: the coefficients, highest power first, of the
polynomial of degree `deg` nearest to the points `(x[i], y[i])` by least squares. With degree 1 it
fits a line and gives its slope and its value at 0. `Array.polyval(p, x)` gives the values of the
polynomial with the coefficients `p`, at each element of an array or at one number.

```python
from linalg import LinAlgError


def main() -> Raises[None, LinAlgError]:
    seconds = Array([0.0, 1.0, 2.0, 3.0, 4.0])
    metres = Array([1.0, 3.5, 5.5, 8.5, 10.0])
    line = Array.polyfit(seconds, metres, 1)
    print(line)
    print(round(Array.polyval(line, 5.0), 6))
    print(metres - Array.polyval(line, seconds))
```

prints

```text
[2.3 1.1]
12.6
[-0.1  0.1 -0.2  0.5 -0.3]
```

- `w` gives each point a weight that multiplies its miss: `w=1.0 / sigma` where `sigma` holds the
  standard error of each measurement.
- `rcond` says how small a singular value, against the largest, counts as 0; without it, the number
  of points times 2⁻⁵². Points that do not settle every coefficient, such as three points for degree
  5, give the coefficients of least size and the
  [warning](warnings.md) `RuntimeWarning: Polyfit may be poorly conditioned`.
- Raises `LinAlgError("SVD did not converge in Linear Least Squares")` when `x` or `w` holds an
  infinity or a NaN, or a power of `x` passes the largest `f64`. A NaN in `y` gives NaN coefficients.
- `x` and `y` of different lengths, no points, or a degree below 0 panic with NumPy's message where
  NumPy raises an exception.
- `Array.polyfit(x, y, deg, cov=True)` gives a pair, the coefficients and their covariance matrix,
  so `sqrt(Array.diag(cov))` holds the standard errors. As in NumPy it is scaled by how far the
  points lie from the curve, and it needs more points than coefficients.
- Whole numbers are converted first: `Array.polyfit(Array.arange(5).astype(f64), y, 1)`.

Differences from NumPy: `y` is one set of measured values, not a matrix of several, and there is no
`full`, so `w`, which follows it, is passed by name only. The warning is a `RuntimeWarning`, the
parent of NumPy's `RankWarning`. The coefficients agree with NumPy's to the accuracy of the
problem, not to the bit; `polyval` has NumPy's bits.

Cost: about `2 * len(x) * (deg + 2)**2` multiply-adds: a cubic through a million points takes 0.06 s
on one core, where NumPy takes 0.17 s.

## Random numbers

`from random import default_rng` makes NumPy's generator, `rng = default_rng(42)`, with
`rng.normal(0.0, 1.0, size=(512, 512))` and its other methods, and `random.Philox` gives each chunk
of a `prange` loop a stream of its own. [Random numbers](random-numbers.md) has both.
