# 0108. A class's `__str__` and `__repr__` say how `print` writes it

Status: Accepted
Date: 2026-12-23
Roadmap: 4.2.18.22

## Context

A struct prints as a dataclass does, `Point(x=1.0, y=2.0)`, and its class cannot change that. A
class may define `__str__` and `__repr__` and call them by name, but `print`, `str` and f-strings do
not reach them. A library class then shows its private fields. Checked on 2026-12-23 against
AstroPy 8.0.3:

| Value | Baryon prints | AstroPy prints |
| --- | --- | --- |
| `Angle(10.5 * u.deg)` | `Angle(value=10.5, unit='deg')` | `10d30m00s` |
| `Time("2026-01-02 03:04:05")` | two parts of a Julian date and three codes | `2026-01-02 03:04:05.000` |
| `Distance(10.0 * u.kpc)` | `Distance(value=10.0, unit='kpc')` | `10.0 kpc` |
| a `SkyCoord` | about twenty private fields | `<SkyCoord (ICRS): (ra, dec) in deg`, then the two numbers |

[Decision 0105](0105-what-1-0-0-promises.md) keeps what 1.0.0 documents through every 1.x release,
so the rule has to be in place before 1.0.0.

## Decision

Python's rule, for a program's classes and the library's alike. The chief designer approved
additions of this kind, Python's own behaviour at no cost to programs that do not use it, without
a question for each.

1. **`print(x)`, `str(x)`, `f"{x}"` and the message of an `assert`** write what `x.__str__()`
   returns, or `x.__repr__()` when the class defines no `__str__`. A `T | None` or a union is
   written as the value it holds. In a class that defines `__format__`, `f"{x}"` writes what
   `x.__format__("")` returns, as in Python.
2. **Inside a tuple, a list, a dict or a field of another class** it is `__repr__`. A class with
   only `__str__` is written there as its fields.
3. **`f"{x!r}"` and `f"{x=}"`** write what `__repr__` returns. The report of an error that ends the
   program follows point 9.
4. **A class with neither** is written as its fields, exactly as before.
5. **Each takes only `self`, borrowed, and returns a `str`.** `__format__` takes the specification
   too, a `str`. None can raise: `print` would then raise, and so would every line that shows a
   value. The compiler refuses any other signature.
6. **`f"{x:.2f}"`** writes what `x.__format__(".2f")` returns, whatever the text after the colon.
   For a class without `__format__` it is a compile error, where Python raises `TypeError`.
7. **A method that shows its own value**, `f"{self}"` inside `__str__`, ends the program with a
   message after 1000 calls inside one another, which is where Python raises `RecursionError`.

8. **An error is written as its message**, `print(error)`, `str(error)` and `f"{error}"`, as in
   Python: `except ValueError as error: print(error)` prints `no such mass`. Of an error class of a
   program or a library, its `__str__` comes first, then a field `message: str`, then the fields
   as for any class; other fields beside a `message` are not shown. The built-in errors are written
   as Python 3.14 writes them, `KeyError` with its quotes and `OSError` with its number and path,
   and `f"{error!r}"` of one is `ValueError('no such mass')`.
9. **The report of an error that ends the program** is `error: ValueError: no such mass`, the class
   and the text, as the last line of Python's. An error whose class has more than a `message` and
   no `__str__` is reported with all its fields, `error: DeviceError(kind=..., message='...')`, so
   the report leaves nothing out.

The type of every value is known when the program is compiled, so the call is a direct one. It is
made in the backend, where a value is written, as the call of `__del__` is where one is dropped
([decision 0063](0063-drop-hooks.md)): a class inside a list, or in a generic function, is then
written the same way as one named in the `print` itself. A `__format__` is called where the
f-string stands, since only there is a specification.

## Consequences

- A library class prints as its Python original does once it defines the method.
- A program that already defines `__str__` or `__repr__` prints different text, and one whose method
  has another signature gets a compile error. Both were unused by `print` until now.
- Programs that print a caught error print other text than under 0.5.0, the text Python prints.
- A class with neither method costs nothing more. One with a method costs its call and the text it
  returns.
- A generic class can define one method for each type of itself, `self: Box[f64]`, as any other
  method.
- For now, an f-string in a generic function writes a type parameter's value, and one of a
  `T | None` or a union its value, by `__str__` even when the class defines `__format__`.
