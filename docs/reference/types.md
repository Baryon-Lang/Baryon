# Types

[What works and what is coming](status.md#types) says which parts of this chapter the compiler
builds into programs yet.

Every value has a type the compiler knows before the program runs. Function signatures say their
types; inside a function body, the compiler works them out.

## Numbers

| Type | What it holds | Python spelling it matches |
| --- | --- | --- |
| `i8`, `i16`, `i32`, `i64` | Signed integers of 8 to 64 bits | `int` is `i64` |
| `u8`, `u16`, `u32`, `u64` | Unsigned integers of 8 to 64 bits | |
| `f32`, `f64` | IEEE 754 binary floating point, 32 and 64 bits | `float` is `f64` |
| `complex64`, `complex128` | A pair of `f32` or `f64`: real and imaginary parts | `complex` is `complex128` |
| `bool` | `True` or `False` | `bool` |

`int`, `float` and `complex` are other names for `i64`, `f64` and `complex128`, so code that uses
Python's names gets the fast, common widths. The sizes are fixed because fixed widths are what let
a number live in a register; Python's unbounded integers cannot.

Floating-point arithmetic follows IEEE 754 exactly, with no reordering, unless a future
`with fastmath:` block allows it. Dividing a float by zero gives an infinity or NaN, as in IEEE
754 and NumPy: `/` and `//` give an infinity with the sign of the quotient, or NaN when both sides
are zero, and `%` gives NaN. Dividing an integer by zero with `//` or `%` panics, for two numbers
and for arrays alike.

### Number literals

A number literal takes the type its context needs
([decision 0014](../decisions/0014-number-conversions-are-calls.md)): in `2 * x`, the `2` is an
`f32` if `x` is an `f32`. A literal with no context to decide takes a default: `int` for `7`,
`float` for `7.0` and `1e-3`, `complex` for `2j`. A literal that does not fit its type, such as
`300` where a `u8` is needed, is a compile error.

### Number mixing

These rules apply to `+ - * / // % **`, and they say which numbers can be compared.

1. If both operands have the same type, the result has that type, except that `/` on two integers
   gives an `f64`.
2. If one operand is an integer and the other a float, the integer converts to the float's type,
   and the result has the float's type.
3. If one operand is a float or integer and the other a complex number, the result is the complex
   type of matching width.
4. Any other mix is a compile error: two floats of different widths, two integers of different
   widths, or a signed integer with an unsigned one. The message suggests a conversion.

**An `f32` keeps about seven digits, and rule 2 keeps the `f32`**, for arrays as for single numbers.
NumPy gives an `f64` for an array of 32- or 64-bit integers with an array of `f32`. The difference
shows with whole numbers past 2²⁴ = 16777216, such as times in seconds: `t - start` with a `t: i32`
of 1700000001 and a `start: f32` of 1700000000.0 is `0.0` here and `1.0` from NumPy's arrays. Write
`f64(t) - f64(start)`, or `t.astype(f64)` for an array. `complex64` works the same way.

**A comparison does not round to `f32`.** A 32- or 64-bit integer is compared with an `f32` in
`f64`, and with a `complex64` in `complex128`, so 16777217 is not equal to an `f32` of 16777216.0
(roadmap 1.9.2217). An `f64` holds every whole number up to 2⁵³ = 9007199254740992. Past it, an
`i64` or a `u64` is rounded to the nearest `f64` before it is compared, for arrays and for single
numbers alike. That is what NumPy does; Python compares an `int` and a `float` exactly, so
`9007199254740993 == 9007199254740992.0` is `False` in Python and `True` here. A number literal
takes the type of the number beside it, as always. In a GPU loop such a comparison needs a processor
with `f64`; write `f32(n)` for one without.

`x in xs` and `x not in xs` on a list or an array are the exception: they compare by value, as
Python and NumPy do, so numbers of any two types may meet there. A number literal on the left takes
the elements' type when it fits, as with `==`, so `0.1 in ys` finds `f32(0.1)` in a `list[f32]`; a
whole number that does not fit, `300 in xs` for a `list[u8]`, is not found. A list of number
literals after `in` takes the type of a float on the left, so `f32(0.1) in [0.1, 0.2]` is `True`
(roadmap 1.9.2144), unless every literal is a whole number: `f32(16777216.0) in [16777217, 1]` is
`False`, though beside a `0.5` the `16777217` is an `f32` too and rounds to 16777216. Any other
value compares in a type that holds both: two floats in the wider one, an integer and a float as a
float, a `bool` as 0 or 1. A value that no element's type can hold is simply not found: `-1` is in
no `list[u64]` or `u8` array, and 2**64 - 1 in no `list[i64]`, with no overflow and no panic
(roadmap 1.9.435).

`//` rounds toward negative infinity and `%` takes the sign of the divisor, as in Python, so
`-7 // 2` is `-4` and `-7 % 2` is `1`. This costs one or two instructions over C's truncating
division, and keeps every Python formula correct when copied over. Integer `**` needs a
non-negative exponent; a negative one panics.

### Conversions

A conversion is a call to the target type: `f64(n)`, `i32(x)`, `u8(k)`
([decision 0014](../decisions/0014-number-conversions-are-calls.md)). It is the only way to change
a number's width or kind.

| Conversion | Result |
| --- | --- |
| Integer to wider integer, integer to float | Exact, or the nearest float for integers beyond 2⁵³ |
| Integer to narrower integer | Panics if the value does not fit |
| Float to integer | Rounds toward zero, as Python's `int()` does; panics on NaN, an infinity, or a value that does not fit |
| `f64` to `f32` | Rounds to the nearest `f32` |

A conversion that would lose a value panics rather than wraps, because a silently wrapped number in
a simulation is a wrong answer with no error.

**In loops.** The check costs little in a release build when a `for i in range(...)` loop only
computes, converts, reads and stores numbers, as this one does:

```python
def to_bytes(x: Array[f32, 1]) -> Array[u8, 1]:
    out = Array.zeros(len(x), u8)
    for i in range(len(x)):
        out[i] = u8(x[i])
    return out
```

Such a loop converts several elements at once and checks them all after its last one: 0.21
nanoseconds an element on one core of a 2.1 GHz Xeon, against 1.06 when each check may stop the
loop. A value that does not fit stops the program with the same message at the same line, that of
the first to fail where a loop converts several. [`astype`](array-ranges.md#converting-elements) is
always one of these loops. `u8(int(x[i] + 0.5))` takes no longer than `u8(x[i] + 0.5)`. Any of the
following makes a loop check each value at once instead:

- it uses the result as an index or in an `if`, prints, or calls a function that is not a
  mathematical one;
- it ends early, or `range` is given a number so small that it converts fewer than eight times in
  all, as `for c in range(3)` with one conversion does;
- it converts more than once each time round and reads an array it also stores into.

Elements that lie next to each other gain most: a loop that writes three `u8`s each time round to
three arrays takes 0.6 nanoseconds instead of 3.1. The colors of an image, shape `(height, width,
3)`, do as well as they can when the loop names each, `out[y, x, 0]`, `out[y, x, 1]` and
`out[y, x, 2]`: from `f32` to `u8` a pixel takes 1.5 nanoseconds instead of 3.1. A loop
`for c in range(3)` inside the one over the pixels takes 2.8.

### Rounding

`round(x)` is the nearest integer to `x`, an `int`, with a tie going to the even neighbour, as in
Python: `round(2.5)` is `2`. `round(x, digits)` keeps `x`'s type and gives the multiple of
`10 ** -digits` nearest `x`, also with ties to even; a negative `digits` rounds to tens, hundreds
and so on. A float rounds its exact binary value, as Python does, not the shorter text `print`
shows: `2.675` is stored a little below 2.675, so `round(2.675, 2)` is `2.67`, while `0.125` is
exact and rounds to the even `0.12`. An integer with zero or more digits is itself. Python's
keywords work too, `round(number=x, ndigits=2)` in either order (roadmap 1.9.1156); a keyword a
built-in has no parameter for, such as `float(x=1.0)`, whose argument Python takes only by
position, is an error.

```python
def main():
    print(round(2.675, 2), round(0.125, 2), round(1250.0, -2))   # 2.67 0.12 1200.0
    print(round(1350, -2), round(2.5))                         # 1400 2
```

### Integer overflow

Arithmetic whose exact result does not fit its integer type *overflows*. A debug build, the
default for `baryon build`, `run` and `test`, stops the program with a panic that names the
operator and the line; a release build, `--release`, wraps around in two's complement, as C and
Rust's release builds do ([decision 0030](../decisions/0030-integer-overflow.md)):

```python
def double(n: i64) -> i64:
    return n + n
```

`double(9223372036854775807)` panics with ``integer overflow in `+` `` in a debug build and returns
`-2` in a release build. `+`, `-`, `*`, `**`, their in-place forms `+=`, `-=`, `*=`, `**=`, `-x`,
`x // -1`, and `<<` and `<<=` on a signed integer are checked, wherever they appear: in a generic
function called with an integer type, element by element in whole-array arithmetic such as `a + b`
on integer arrays, and inside integer `a.sum()` and `v.dot(w)`. `abs` of the type's minimum,
`abs(-9223372036854775808)`, does not fit either and panics with ``integer overflow in `-` ``, as
`x // -1` of that minimum does with ``integer overflow in `//` ``, and as `-MIN` of a `Final`
`MIN` holding it does where it is computed. `x % -1` is `0` for every `x`, the minimum too, as in
Python, also as a constant (roadmap 1.9.1189). `-x` of an unsigned integer
overflows for every value but zero: `-b` of a `u8` holding 200 panics in a debug build and is 56 in
a release build. `x << n` of a signed integer overflows when it shifts set bits out of the type, as
the `x * 2 ** n` it equals would: `3 << 62` of an `i64`, or a count of the type's width or more on
anything but zero. `x << n` of an unsigned integer drops the bits shifted out, in both builds, as
in C, Rust, NumPy and Fortran: `u8(200) << 1` is 144, and the xorshift generator's
`s ^ (s << 13)` on a `u64` works as written. `x >> n` never overflows; a count of the width or
more gives `0`, or `-1` for a negative `x`, as in Python. A negative count is an error in Python,
and here a panic in both builds, ``negative shift count``, as a zero divisor is (roadmap 1.9.429
and 1.9.440). A result that differs between the two builds is an overflow the debug build would
have reported, so test in a debug build and time in a release build.

### Complex numbers

A complex number holds two floats: its *real part* and its *imaginary part*. `complex128`, also
spelled `complex`, has `f64` parts, the same as Python's `complex`; `complex64` has `f32` parts,
the same as `numpy.complex64`. Write one with an imaginary literal, a number followed by `j`, or
build one from its parts with `complex(re, im)`:

```python
def impedance(r: f64, l: f64, c: f64, omega: f64) -> complex:
    return complex(r, omega * l - 1 / (omega * c))


def main():
    z = impedance(50.0, 0.1, 1e-5, 2000.0)
    current = 10.0 / z
    print(z, abs(current), (10.0 * current.conjugate()).real / 2)
```

This prints `(50+150j) 0.0632455532033676 0.1`, as Python does: the impedance of a resistor, a
coil and a capacitor in series at angular frequency `omega`, the amplitude of the current a 10 V
source drives through it, and the power it draws.

| Operation | Result |
| --- | --- |
| `z + w`, `z - w`, `z * w`, `z / w`, `-z` | A complex number, computed as Python computes it, so the bits match |
| `z ** w` | A complex number: repeated multiplication for a whole exponent of at most 100 in size, polar form otherwise, as in Python |
| `z == w`, `z != w` | A `bool`: both parts equal, or either part different |
| `z.real`, `z.imag` | The part, a float of the parts' width: `f64` for a `complex128`; of [an array](array-functions.md#parts-of-a-complex-array), an array of the parts |
| `z.conjugate()` | The same number with its imaginary part negated; of an array, each number's |
| `abs(z)` | The modulus, `math.hypot(z.real, z.imag)`, a float; of [an array](array-functions.md#on-arrays), the modulus of each element |
| `complex(re, im)`, `complex64(re, im)` | A complex number of that type from two real numbers, each converted to the parts' type; Python's keywords work too, `complex(real=re, imag=im)` in either order, the parts computed in the order written (roadmap 1.9.1156) |
| `complex(x)` | `x` as a complex number with imaginary part `0.0`, as for any [conversion](#conversions) |

A real number mixes with a complex number by [rule 3](#number-mixing): `2 * z` converts `2` to
`2+0j` first, so `1.5 - 2j` is `(1.5-2j)` and an `f64` mixes with a `complex128`, an `f32` with a
`complex64`. `complex64` arithmetic works in `f32`, as NumPy's does.

The parts of a complex number are read, never assigned: it is a value, like a float, so
`z.real = 1.0` is an error, and so is passing `z.real` as `InOut`; write
`z = complex(1.0, z.imag)`. As in Python, there is no `<`, `<=`, `>` or `>=`, no `//` or `%`, no
`round`, `min` or `max`, and no conversion to a real number: `f64(z)` is an error that suggests
`z.real` or `abs(z)`.

Dividing by zero and raising zero to a negative or complex power follow the rule for floats:
they give IEEE 754 results, as NumPy does, where Python raises `ZeroDivisionError`. `z / 0`
divides each part by `+0.0`, so `(1+1j) / 0` is `inf+infj` and `1j / 0` is `nan+infj`, and
`0j ** -1` is `nan+nanj`. A result too large for the parts' type has infinite parts where
Python raises `OverflowError`.

`print(z)` writes what Python's `print` writes: each part as `print` writes a float, but
without the `.0` of a whole number, the imaginary part always with its sign, all in
parentheses, as `(1.5-2j)`;
a number whose real part is `+0.0` is written as its imaginary part alone, `2j`. `-2j` prints
`(-0-2j)`, as in Python, since negating `2j` negates its real part `0.0` too. A `complex64`
prints its parts' fewest `f32` digits, `(0.1+0.2j)`, each placed as an `f32` prints,
`(2.1474836e+09+1e-04j)`, as NumPy does.

In an f-string, `f"{z}"` writes what `print(z)` writes, and a format specification works as
Python's does for a complex number: a type letter formats each part with it and drops the
parentheses, so `f"{z:.2f}"` of `1.5-2j` is `1.50-2.00j`; a sign, `,` or `_` grouping and a
precision apply to each part, and a width, fill and alignment to the whole. The imaginary part
always has its sign, and `#` keeps a point in each part: `f"{z:#}"` of `1+2j` is `(1.+2.j)`. As
in Python, `%`, `0` padding and `=` alignment cannot format a complex number.

```python
def impedance(resistance: f64, reactance: f64) -> str:
    z = complex(resistance, reactance)
    return f"Z = {z:.1f} ohm, |Z| = {abs(z):.2f}"
```

`impedance(3.0, -4.0)` returns `Z = 3.0-4.0j ohm, |Z| = 5.00`.

## bool

`bool` is its own type, not a number: `True + 1` is an error. Conditions in `if`, `while`, `and`,
`or`, `not` and `assert` must be `bool`. Python lets any value stand in a condition (an empty list
counts as false); here, write the test out, such as `len(items) > 0`, so a condition never depends
on a rule the reader has to remember.

## Strings

`str` is immutable UTF-8 text. Version 0 supports string literals, f-strings, `+` to concatenate,
`*` to repeat, as in `"-" * 40`, which stops the program when memory cannot hold the result, `==` and `!=`, `in`, `len`, which counts characters as Python does,
and `print`. `<`, `<=`, `>` and `>=` order strings as Python does, character by character by code
point, with a string before any longer string it starts: `"Z" < "a"`, `"ab" < "abc"`. Comparing,
`in` and `len` each read the string, so they take time in proportion to its length.

```python
def is_noble(element: str) -> bool:
    return element in "He Ne Ar Kr Xe Rn" and len(element) == 2
```

### Indexing, slicing and methods

`text[i]` is the character at position `i`, as a one-character `str`, and `text[i:j:k]` is a new
`str` of the characters the range takes. Positions count characters, as in Python, so
`"Ångström"[5]` is `"r"`. The rules are a list's: a negative literal counts from the end,
`text[-1]` is the last character, and an index or a bound outside the text panics, where Python
would raise `IndexError` or cut the slice short
([differences from Python](differences-from-python.md)).

Because each is a new text, it can be kept as it is, with no `.copy()`: `c = text[i]`,
`kept.append(text[i])` and `return text[2:5]` all work. An element of a `list[str]` or of an array
of text is part of its owner, so keeping one still takes `words[i].copy()`.

In text that is ASCII alone, `text[i]`, `text[i:j]` and `len(text)` take the same time however long
the text is and wherever `i` is, and `text[i]` asks for no memory. UTF-8 stores any other character
in two to four bytes, so in a text that holds one, finding position `i` reads the text from its
start and costs time in proportion to the length: one `é` in a text of a million characters makes
`text[i]` near its end read a million bytes. Two ways stay fast for such a text. `for c in text`
visits every character and reads the text once. `letters = list(text)` makes a list of the
characters, and then `letters[i]` takes the same time anywhere.

These methods work as Python's do. Each reads the text and returns a new value; none changes it.

| Method | Gives |
| --- | --- |
| `text.split(sep)` | A `list[str]` of the pieces between each `sep`; two `sep`s together give an empty piece. An empty `sep` panics |
| `text.split()` | A `list[str]` of the words that runs of whitespace separate, with no empty word |
| `text.split(sep, maxsplit)`, `text.rsplit(sep, maxsplit)` | At most `maxsplit` splits, from the start or from the end; the rest of the text is one piece. `text.split(maxsplit=n)` and `text.split(None, n)` split at whitespace, and `rsplit` takes every form `split` does |
| `text.partition(sep)`, `text.rpartition(sep)` | A tuple of the text before the first `sep`, or the last, the `sep` itself, and the text after it. Without a `sep` in it, `partition` gives the whole text and two empty ones, and `rpartition` the whole text last. An empty `sep` panics |
| `text.strip()`, `lstrip()`, `rstrip()` | The text without whitespace at both ends, the start or the end |
| `text.strip(chars)`, `lstrip(chars)`, `rstrip(chars)` | The same, removing any of the characters of `chars` |
| `sep.join(pieces)` | The `str`s of the `list[str]` `pieces` with `sep` between each two |
| `text.removeprefix(prefix)`, `text.removesuffix(suffix)` | The text without `prefix` at its start or `suffix` at its end, if it is there |
| `text.startswith(prefix)`, `text.endswith(suffix)` | A `bool`. Either takes a tuple too, `name.endswith((".png", ".jpg"))`, and says whether one of its texts matches |
| `text.startswith(prefix, start, end)`, `text.endswith(suffix, start, end)` | The same for the part of the text between two positions, which follow the rules of `count`'s; `end` may be left out. The prefix is one text here, not a tuple |
| `text.find(sub)` | The position of the first `sub`, in characters, or -1 |
| `text.rfind(sub)` | The position of the last `sub`, or -1 |
| `text.index(sub)`, `text.rindex(sub)` | As `find` and `rfind`, but raises `ValueError` when there is no `sub`, so the call is in a `try`, or in a function that declares the error |
| `text.find(sub, start, end)`, and `rfind`, `index` and `rindex` | The same between two positions, which follow the rules of `count`'s |
| `text.count(sub)`, `text.count(sub, start, end)` | How many times `sub` occurs without overlapping, in the whole text or between two positions, which follow the rules of a Python slice: a negative one counts from the end, and one outside the text stops at its end |
| `text.replace(old, new)` | The text with every `old` replaced by `new` |
| `text.replace(old, new, count)` | The text with the first `count` of them replaced; a negative `count` is every one |
| `text.lower()`, `text.upper()` | The text in lower or upper case, by Unicode's full case mapping, so `"ß".upper()` is `"SS"` |
| `text.title()` | The text with a capital at the start of each word and small letters after it. A word starts after anything that is not a letter, so `"they're"` becomes `"They'Re"`, as in Python |
| `text.capitalize()` | The text with a capital as its first character and small letters after it |
| `text.swapcase()` | The text with large letters small and small ones large |
| `text.isalpha()`, `text.isalnum()` | A `bool`: whether the text has a character and every one is a letter of any script, or a letter or a number |
| `text.isdigit()` | A `bool`: whether the text has a character and every one is a digit of any script, so `"42"` and `"²"` are and `"-1"`, `"1.5"` and `""` are not |
| `text.isdecimal()`, `text.isnumeric()` | The same with fewer characters, only the digits that write numbers in base ten, or with more, `"½"` and `"五"` among them |
| `text.isspace()` | A `bool`: whether the text has a character and every one is whitespace |
| `text.islower()`, `text.isupper()` | A `bool`: whether the text has a letter in that case and none in another, so `"ab 1".islower()` is `True` |
| `text.istitle()` | A `bool`: whether the text has a capital and every word is a capital and then small letters, as `title` writes it |
| `text.isascii()`, `text.isprintable()` | A `bool`: whether every character is one of the 128 of ASCII, or one that `repr` shows as it is. Both are `True` for an empty text |
| `text.expandtabs()`, `text.expandtabs(tabsize)` | The text with each tab replaced by spaces up to the next column that `tabsize`, 8 when left out, divides |
| `text.translate(table)` | The text with each character whose `ord` is in the `dict[int, str]` `table` replaced by the text there |
| `str.maketrans(x, y)`, `str.maketrans(x, y, z)`, `str.maketrans(pairs)` | A table for `translate`: each character of `x` becomes the one of `y` in its place, and those of `z` go, so `text.translate(str.maketrans("", "", ".,!"))` takes punctuation out. `pairs` is a `dict[str, str]` from characters to texts. It raises `ValueError` when `x` and `y` differ in length. A character of `z` stands in the table as `""`, where Python has `None` |
| `text.splitlines()`, `text.splitlines(keepends)` | A `list[str]` of the lines, with their line ends when `keepends` is `True`. `"\r\n"` is one line end, and text that ends with one has no empty last line |
| `text.ljust(width)`, `rjust(width)`, `center(width)` | The text padded with spaces to `width` characters, after it, before it or on both sides; longer text is unchanged |
| `text.ljust(width, fill)`, `rjust(width, fill)`, `center(width, fill)` | The same, padded with the character `fill`; one that is not a single character panics |
| `text.zfill(width)` | The text with zeros before it to make it `width` characters long, after a `+` or `-` that starts it, so `"-42".zfill(5)` is `"-0042"` |
| `text.copy()` | A new `str` with the same text |

Whitespace is what Python's `str.isspace` accepts: spaces, tabs, line ends and the other Unicode
spaces. Every result is new text the value owns, never a view into the original, so it outlives
the string it came from; making it costs one pass over the text.

The tests from `isalpha` to `isdigit` answer as Python 3.13 does, from Unicode 15.1. Changing case,
`islower` and `isupper` know the few dozen letters Unicode has added since, too.

```python
def setting(line: str) -> tuple[str, str]:
    """`"exposure = 30.0  # seconds"` gives `("exposure", "30.0")`."""
    code, _, _ = line.partition("#")
    name, _, value = code.partition("=")
    return name.strip(), value.strip()


def pictures(names: list[str]) -> list[str]:
    """`["m31.fits", "m31.png"]` gives `["m31"]`."""
    return [name.removesuffix(".png") for name in names if name.endswith(".png")]
```

```python
def symbols(line: str) -> list[str]:
    """`" ar, he ,NE"` gives `['AR', 'HE', 'NE']`."""
    return [entry.strip().upper() for entry in line.split(",")]
```

```python
def table(names: list[str], masses: list[f64]) -> str:
    """`(["ar", "neon"], [39.95, 20.18])` gives two lines, `Ar......  39.95` and
    `Neon....  20.18`."""
    lines = [
        name.title().ljust(8, ".") + f"{mass}".rjust(7) for name, mass in zip(names, masses)
    ]
    return "\n".join(lines)
```

`ord(c)` is the code point of the one-character text `c`, the number Unicode gives it, and
`chr(i)` is the character of the code point `i`: `ord("A")` is 65 and `chr(8364)` is `"€"`. Text
of any other length panics in `ord`, where Python raises `TypeError`, and so does a number
outside 0 to 0x10ffff in `chr`, where Python raises `ValueError`. Python's `chr` also gives the
surrogates, 0xd800 to 0xdfff, halves of a character that UTF-8 text cannot hold; here they panic.

`int(text)` and `float(text)` read a number from text as Python's do: whitespace around it (but
not the separators `"\x1c"` to `"\x1f"`, which count as whitespace only in `strip` and `split`), a
sign, and underscores between digits, as in `" -1_024\n"`, and for `float` an exponent and `inf`,
`infinity` and `nan` in any case. Text that is not a number raises
[`ValueError`](errors.md#error-types-the-language-provides) with Python's message, such as
`invalid literal for int() with base 10: '12a'`, so a function that reads numbers handles it or
lists it in its `Raises` ([decision 0037](../decisions/0037-reading-numbers-from-text.md)). Only
`int` and `float` read text; `f32(text)` is an error.

A number written out as a literal cannot fail, so `float("nan")`, `float("-inf")` and `int("42")` need
no `try` and no `Raises`. The compiler reads the literal and stores the number, so it can be a
constant too, `BEST: Final = float("inf")`. It reads digits, a sign, a point, an exponent, and `inf`,
`infinity` and `nan` in any case; a literal with spaces, underscores or anything else, such as
`float("abc")`, is read as the program runs and needs a `try`.

```python
def total(line: str) -> Raises[float, ValueError]:
    """`"1.5, 2.5,3"` gives `7.0`; `"1.5,x"` raises `ValueError`."""
    result = 0.0
    for field in line.split(","):
        result += float(field)
    return result
```

`text.encode()` gives the text's UTF-8 bytes as a new `Array[u8, 1]`, and `data.decode()`, on
an `Array[u8, 1]`, gives them back as a `str`
([decision 0064](../decisions/0064-utf-8-text-from-bytes.md)). Bytes that are not UTF-8 raise
`ValueError` with Python's message, such as
`'utf-8' codec can't decode byte 0xff in position 0: invalid start byte`; Python raises
`UnicodeDecodeError`, which `except ValueError` also catches there. Both take `encoding="utf-8"`
and no other encoding, which is a compile error, and `decode` takes no `errors=`. Each costs one
pass over the bytes and one copy. They turn the output of
[`gzip.decompress`](compression.md#gzipdecompress) and the other codecs into text:

```python
def first_line(data: Array[u8, 1]) -> Raises[str, ValueError]:
    """The bytes of `"T = 293.15 K\nP = 1 bar\n"` give `"T = 293.15 K"`."""
    return data.decode().split("\n")[0].copy()
```

An f-string formats each value with a specification from Python's format mini-language, and
writes what Python writes:

```python
def report(step: i64, name: str, energy: f64) -> str:
    return f"step {step:4d}: {name} = {energy:10.4f} {{ok}}"
```

`report(7, "argon", -1.25)` returns `step    7: argon =    -1.2500 {ok}`.

- **What works as in Python:** fill, alignment, sign, `#`, `0`, width, `,` and `_` grouping,
  precision, and the type letters `d b o x X e E f F g G %` and `s`.
- **A value with no specification** is written as `print` writes it, whatever its type:
  `f"{xs}"` of a list is `[1, 2, 3]` and `f"{p}"` of a struct is `Point(x=1.5, y=2.0)`.
- **Checked when compiling:** each specification is checked against its value's type, so
  `{name:+}` on a `str` is a compile error rather than a run-time one.
- **Made from other values:** `f"{x:{width}.{digits}f}"` takes the width and the digits from
  variables, and `f"{name:{fill}^{width}}"` any part of the specification. When the values are
  whole numbers, the compiler checks the specification as it does one written out, and a width or
  precision from a variable costs no more time than one written out. A specification whose text
  only the running program knows panics when it does not fit the value, with the message the
  compiler gives; Python raises `ValueError`.
- **`{x=}`** writes the expression as you typed it, `=`, and the value as `repr` writes it, which
  is quick for looking at a variable: `f"{name=} {2 * n = }"` is `name='argon' 2 * n = 14`. With a
  specification, `{energy=:.2f}`, the value is written as that says.
- **`!r`** writes the value as Python's `repr` does, so a `str` has its quotes, and **`!s`** as
  `print` does. A specification after either is one for text: `f"{xs!r:>12}"`.
- **What `repr` writes** is what `print` writes inside a list. So an array is `[1. 2.]` where Python
  writes `array([1., 2.])`, an enum member is `Color.RED` where Python writes `<Color.RED: 1>`, and
  a quantity is `3.0 km`.
- **A class decides for itself**: `f"{x:.2f}"` calls its
  [`__format__`](structs.md#how-a-class-prints-__str__-and-__repr__), when it defines one.
- **Not built yet:** a specification on a value other than a number, `bool` or `str`, such as
  `{xs:>10}`, for which you write `{xs!s:>10}`; the `z` flag; the `n` and `c` type letters; `!a`;
  and `\N{name}` escapes.

```python
def table(names: list[str], masses: list[f64], width: i64):
    for name, mass in zip(names, masses):
        print(f"{name:<{width}}{mass:{width}.2f}")
```

A `str` is a pointer and a length. A literal points at the program's own copy of its text and is
never copied ([decision 0022](../decisions/0022-str-values.md)); an f-string, `+` and `s.copy()`
build new text, which the value owns and frees when it is dropped. `s += piece`, and
`s = s + piece` on a variable, add to the end of the text where it is: it keeps up to an eighth of
its length as spare room, so building a long text piece by piece in a loop takes time in proportion
to its length, as in CPython.

## Errors

A class with the base `Exception` is an error type: a struct that a fallible function can return
in place of its result. See [Errors and panics](errors.md).

## Type aliases

A module-level assignment whose right side is a type makes an alias. `Vec3` below is another name
for `Fixed[f64, (3,)]`, usable everywhere the full type is, including as a constructor:
`Vec3(1.0, 0.0, 0.0)`.

```python
Vec3 = Fixed[f64, (3,)]
```

An alias of a class is the class wherever it is written, also from another module: `P = Point`
makes `P(2.5, "a")` a `Point`, `Shade = Color` makes `Shade.RED` a member of `Color`, and
`Same = Big` can be raised, listed in `Raises` and caught with `except Same:`, as can a class
pattern `case P(x=x):`. An alias of a generic struct with its type arguments builds that type,
so `B = Box[f32]` then `B(2.5)` is a `Box[f32]`. The class may be named through its module,
`P = shapes.Point` after `import shapes` (roadmap 1.9.356). An alias of an alias is followed
however long the chain in one file, `A2 = A1` after `A1 = Point` (1.9.384).

## Type inference

- Every parameter has a type annotation. The return type is annotated too, except that a function
  that returns nothing may leave it out.
- A local variable takes the type of the first value assigned to it. An annotation, `x: f32 = 0`,
  fixes the type instead.
- A variable keeps one type for its whole scope. Assigning a value of another type is an error,
  where Python would allow it; one name meaning two things in one function is a common source of
  bugs in long numeric code.
- Inference is local to one function body. A function's signature is all its callers see, so
  changing a body never changes a caller's types, which keeps incremental compilation fast.

## Scope and definite assignment

Variables have function scope, as in Python: one assigned inside an `if` or a loop is visible after
it. The one exception is the name an `except ... as` binds, which belongs to its `except` block
(see [Errors](errors.md)), as Python deletes it when the block ends. A variable may be used only
where every path that reaches the use has assigned it; the compiler checks this and names the path
that does not.

```python
def classify(energy: f64) -> str:
    if energy < 0.0:
        label = "bound"
    elif energy > 0.0:
        label = "free"
    else:
        label = "critical"
    return label  # assigned on every path
```

After a `try` statement, a variable assigned in the `try` body is assigned only if every `except`
branch also assigns it or leaves the function. A loop body may run zero times, so a variable first
assigned inside a loop is not assigned after it. `while True:` is the exception, because it ends
only through a `break`: after it, a variable is assigned when every `break` is reached with it
assigned. A `match` that handles every value counts like an `if` with an `else`.

```python
def first_square_above(limit: int) -> int:
    n = 0
    while True:
        n += 1
        square = n * n
        if square > limit:
            break
    return square  # assigned before the only `break`


def main():
    print(first_square_above(50))  # 64
```

A function that returns a value must not reach its end: every path ends in `return` or `raise`.
`while True:` with no `break` counts as never ending, so a search loop that returns from inside
needs no `return` after it.

## Constants

```python
N: Final = 64
ALPHA: Final = 0.1
DT: Final[f32] = 0.005
METHOD: Final = "median"
VERBOSE: Final = False
```

A module-level name annotated `Final` is a constant. Its value is computed by the compiler, so it
must be built from literals, other constants, those of `math` such as `math.pi`, arithmetic,
`math.sqrt` and a number written as text, `float("inf")`. Its type is the literal's default (`int`, `float`) unless written as `Final[T]`.
Constants can be used where the compiler needs a compile-time value, such as the shape of a `Fixed`
array.

```python
from math import pi, sqrt

G: Final = 4.0 * pi * pi  # the gravitational constant in au, years and solar masses
HALF_WIDTH: Final = sqrt(2.0) / 2.0


def period(axis: float, mass: float) -> float:
    return 2.0 * pi * sqrt(axis**3 / (G * mass))


def main():
    print(period(5.2, 1.0))  # 11.857824421031035
```

A constant of text or of a truth value is one literal: `"median"`, `True` or `False`. It is read as
that literal would be, so a function that changes its text changes a copy. An argument that must be
written as a literal, such as `minimize`'s `method=`, does not take a constant, and the error says
so.

`Final` is Python's own `typing.Final`, so type checkers and editors already understand it.

## More on types

This chapter continues on these pages:

| Page | What it covers |
| --- | --- |
| [Tuples, lists, dictionaries, sets and optional values](collection-types.md) | `tuple`, `list`, `dict`, `set` and `T \| None` |
| [Structs, enums and unions](structs.md) | Structs, `__init__`, field layout, enums, unions of structs and `match` |
| [Functions as values](function-types.md) | Default parameter values, functions as arguments, overloaded library functions |
| [Generics and traits](generics.md) | Generic functions and structs, traits, embedded structs |
