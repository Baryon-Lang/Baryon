# Properties

A struct's computed attribute, read without parentheses, continuing
[Structs, enums and unions](structs.md). [What works and what is coming](status.md#types) says which
parts the compiler builds into programs yet.

A method decorated `@property` is read as an attribute, without parentheses, as in Python
([decision 0083](../decisions/0083-read-only-properties.md)). It takes `self` and nothing else,
and declares the type it gives:

```python
class Time(Struct, Copy):
    jd1: f64
    jd2: f64

    @property
    def jd(self) -> f64:
        return self.jd1 + self.jd2

    @property
    def mjd(self) -> f64:
        return self.jd - 2400000.5


def main():
    t = Time(2460000.0, 0.5)
    print(t.jd, t.mjd)      # 2460000.5 60000.0
```

- **Computed on every read.** `t.jd` calls the method each time and stores nothing, so it is
  never out of date, and it costs what the call `t.jd()` would cost as a plain method.
- **A new value each time.** A property that gives a `str`, a list or a struct gives a new one
  on each read. Keeping it, `name = person.full_name`, moves nothing out of the struct, and
  changing the kept value does not change the struct.
- **A change to it would be lost.** `person.names[0] = "Ada"`, `person.names.append("Ada")` and a
  call that takes `person.names` as `InOut` would change a value that nothing keeps, so each is
  an error. Name the value first, `names = person.names`, and change `names`; Python changes the
  value and drops it without a word. For a property that only copies a field, `return
  self.kept.copy()`, the error names the field to change, `person.kept`.
- **Read-only.** `t.jd = 2.0` and `t.jd += 1.0` are errors: assign the fields the property is
  computed from. Python's setters, `@jd.setter`, are an error too.
- **Not a call.** `t.jd()` is an error that says to drop the parentheses, and so is `u.jd()` on
  a union whose members have the property. `Time.jd(t)`, through the class, is an error that
  says to read it from a value: `t.jd`.
- **A use of the whole struct.** The method reads all of `self`, so the ownership rules count
  `b.key` as a use of `b`, as they count `b.method()`: a statement that also moves or changes a
  field of `b`, `d[b.key] = take(b.s)`, is an error, and so is a read in a `prange` body that
  writes elements of one of `b`'s fields.
- **Any struct.** A plain struct, a `Copy` struct, a generic struct and an error type may all
  define properties, and one property may read another.
- **May raise.** A property that declares `Raises[T, E]` is read under a call's rules: see
  [Properties that raise](#properties-that-raise).
- **One per receiver type.** A generic struct may define a property once for each receiver
  type, `def iso(self: Time[f64]) -> str` beside `def iso(self: Time[Array[f64, 1]]) ->
  Array[str, 1]`, and a read finds the one for the value's type
  ([Definitions for one receiver type](overloads.md#definitions-for-one-receiver-type)).

Not built yet, each reported where the property is defined: a property whose `self` is `InOut`
or `Owned`, and one with type parameters of its own.

A property of an [embedded struct](generics.md#embedded-structs) is read through the outer
struct as its fields and methods are: `outer.double` runs `Inner.double` with `outer.inner` as
`self` (roadmap 1.7.37, card 202). So a wide class can keep its properties in embedded structs,
one file each, with every name still read on the outer struct.

## Properties that raise

A property may declare the errors it can fail with, as any method may
([decision 0098](../decisions/0098-properties-that-raise.md)). Reading it then follows the rules
of [a call that can fail](errors.md#calling-a-function-that-can-fail): the function that reads it
catches the error, or declares it in its own `Raises`.

```python
class Star(Struct):
    name: str
    parallax: f64  # milliarcseconds

    @property
    def distance(self) -> Raises[f64, ValueError]:
        """The distance in parsecs."""
        if self.parallax <= 0.0:
            raise ValueError(f"{self.name} has no usable parallax")
        return 1000.0 / self.parallax


def nearest(stars: list[Star]) -> Raises[f64, ValueError]:
    return min([star.distance for star in stars])


def main():
    stars = [Star("Vega", 130.23), Star("Sirius", 379.21), Star("far", -0.2)]
    for star in stars:
        try:
            print(f"{star.name} {star.distance:.2f} pc")
        except ValueError as error:
            print(error.message)
    try:
        print(nearest(stars))
    except ValueError:
        print("one star has no distance")
```

It prints:

```text
Vega 7.68 pc
Sirius 2.64 pc
far has no usable parallax
one star has no distance
```

The same class in Python, whose `distance` raises the same way:

```text
# Python                                       # Baryon
@property                                      @property
def distance(self):                            def distance(self) -> Raises[f64, ValueError]:
    if self.parallax <= 0.0:                       if self.parallax <= 0.0:
        raise ValueError(...)                          raise ValueError(...)
    return 1000.0 / self.parallax                  return 1000.0 / self.parallax

try:                                           try:
    d = star.distance                              d = star.distance
except ValueError:                             except ValueError:
    d = math.nan                                   d = math.nan
```

- **Nothing marks the read.** `star.distance` looks like a field, so the compiler says when it is
  not handled: "reading `distance` can fail with `ValueError`, which is not handled here".
- **Anywhere a call may stand.** In an f-string, an argument, a list, a comprehension, a
  condition or an `assert`, a read that fails leaves the statement there, and what the statement
  had built is dropped.
- **In a `prange` body** the error must be caught inside the body, as a call's must.
- **Order.** Reads run in Python's order. In `xs[a.index] = b.value` the value's property runs
  first, so if both fail, its error is the one raised. With no call or property in the value,
  `nodes[n.label] = n`, the key is read first, before the value moves; what differs from Python is
  only that a panic in the value, such as `ys[9]`, comes after what the key's property prints.

## Properties that keep their first value

A method decorated `@cached_property` is computed the first time it is read, or never, and the
struct keeps the value, as in Python
([decision 0125](../decisions/0125-properties-that-keep-their-first-value.md)):

```python
from functools import cached_property


class Spectrum(Struct):
    flux: Array[f64, 1]

    @cached_property
    def cleaned(self) -> Array[f64, 1]:
        print("cleaning")
        return self.flux - self.flux.mean()


def main():
    s = Spectrum(Array([1.0, 2.0, 6.0]))
    print(s.cleaned[0], s.cleaned[2])   # cleaning, then -2.0 3.0
    s.flux[0] = 4.0
    print(s.cleaned[0])                 # cleaning, then 0.0
```

- **Never out of date.** Changing any field of the struct, or part of one, drops what it keeps, and
  the next read computes it again. In Python the old value stays.
- **Lent, not given.** A read is a part of the struct, as a field is. It copies nothing, cannot be
  changed, and is kept elsewhere with `.copy()`. A call or a loop that uses it cannot also change a
  field of the struct.
- **In a `prange` loop** any number of threads may read it. Those that read first at the same time
  may each compute it; one value is kept and the others are dropped. No thread waits for another.
- **`copy()`** gives a struct that keeps nothing yet. `print` and the constructor leave kept values
  out.
- **One that raises** is read as [any property that raises](#properties-that-raise). The error is not
  kept: the next read tries again.
- **What it costs.** A read tests one number, about half a nanosecond. A write to a field tests it
  too, about 2 nanoseconds, so a loop that fills an array is quicker on a variable that then becomes the
  field. Each kept property adds 24 bytes to the struct and a small allocation when it is made.

A `Copy` struct cannot have one, since its copies would share the value. Not built yet: one that
gives a data frame, an array of text or an array with gaps.
