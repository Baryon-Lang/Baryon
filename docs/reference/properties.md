# Properties

A struct's computed attribute, read without parentheses, continuing
[Structs, enums and unions](structs.md). [What builds today](status.md#types) says which parts
the compiler builds into programs yet.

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
- **One per receiver type.** A generic struct may define a property once for each receiver
  type, `def iso(self: Time[f64]) -> str` beside `def iso(self: Time[Array[f64, 1]]) ->
  Array[str, 1]`, and a read finds the one for the value's type
  ([Definitions for one receiver type](overloads.md#definitions-for-one-receiver-type)).

Not built yet, each reported where the property is defined: a property whose `self` is `InOut`
or `Owned`, one that raises, and one with type parameters of its own.

A property of an [embedded struct](generics.md#embedded-structs) is read through the outer
struct as its fields and methods are: `outer.double` runs `Inner.double` with `outer.inner` as
`self` (roadmap 1.7.37, card 202). So a wide class can keep its properties in embedded structs,
one file each, with every name still read on the outer struct.
