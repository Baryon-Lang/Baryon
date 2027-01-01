# Everyday built-in functions

Python's small built-in functions that have no chapter of their own. They need no import, and they
give what Python gives, but where this page says otherwise. The rest are described with what they
work on: `sum`, `min`, `max` and `sorted` with [lists](collection-types.md#lists), `round` with
[numbers](types.md#rounding), `enumerate`, `zip` and `reversed` with
[loops](syntax.md#enumerate-zip-and-reversed), and `open` and `input` with
[files](files-and-processes.md).

## `str`

`str(x)` is the text of `x`, the same text that `print(x)` writes:

```python
def main():
    price = 1.5
    print("It costs " + str(price) + " euros")  # It costs 1.5 euros
    print(len(str(2026)))                       # 4
    print(", ".join([str(n) for n in [1, 2]]))  # 1, 2
```

`x` may be any value `print` writes: a number, a `bool`, `None`, text, a list, a tuple, a `dict`,
an array, a struct, an enum member, a quantity with its unit, a `Path` or a frame.
[What `print` writes for each value](syntax.md#what-print-writes-for-each-value) lists them. `x` is
only read, so it stays usable. An f-string, `f"It costs {price} euros"`, says the same with fewer
quotes, and can choose the number of digits.

`str(f)` of an open file is a compile error that says to write `f.read()`, and so is `str` of a
function. `str()` with nothing in the brackets is an error too: write `""`.

## `repr`

`repr(x)` is the text of `x` as a program writes it, so text keeps its quotes and shows a line end as
`\n`. It shows what is in a value that looks odd when printed:

```python
def main():
    name = "Sirius \n"
    print(repr(name))                  # 'Sirius \n'
    print(name.strip(), repr(1.5))     # Sirius 1.5
    print(len("ab"), len(repr("ab")))  # 2 4
```

It is always the same text as [`f"{x!r}"`](types.md#indexing-slicing-and-methods), takes any value
`str` takes, and only reads it. For most values it is what `str(x)` gives; text and a `Path`,
`PosixPath('a/b')`, differ, and so does a class that
[says how it is written](structs.md#how-a-class-prints-__str__-and-__repr__), whose `__repr__` it
calls.

## `len` of a tuple

A tuple's type says how many items it has, so `len(t)` costs nothing: the compiler writes the
number. `len` of [a list](collection-types.md#lists), a dict, text or an array counts as the program
runs. A tuple that holds `*Ts`, whose number of items each call decides, has no `len` yet.

## `any` and `all`

`any(values)` is `True` when at least one of the values is `True`, and `all(values)` when every one
is. Give them a list or a rank-1 array of `bool`s, `flags.values()` or anything else a `for` loop
goes over, or a generator, the test written once with a loop beside it:

```python
def main():
    masses = [0.8, 1.4, 21.0]
    print(any(mass > 8.0 for mass in masses))  # True
    print(all(mass > 1.0 for mass in masses))  # False
    print(any([False, False]), all([True]))    # False True
```

- **They stop early.** `any` stops at the first `True` and `all` at the first `False`, as in Python,
  so the tests after it do not run. A whole array is read to its end, several elements at a time.
- **With no values,** `any` is `False` and `all` is `True`.
- **The values must be `bool`s.** Python also counts a number that is not zero, and text that is not
  empty, as true. Here you write the test that you mean, `any(n != 0 for n in counts)`, as in an
  `if`.
- An array of rank 2 or more has the methods [`a.any()` and `a.all()`](array-methods.md#methods).

## Generators

A generator is a list comprehension without the square brackets. A call that goes over its values
once takes one as its first argument. `sum`, `any`, `all` and `next` use each value as the loop makes
it. No list is built, so the sum of a billion terms needs no memory:

```python
def main():
    xs = [3.0, 4.0]
    print(sum(x * x for x in xs))                          # 25.0
    print(sum(1 for x in xs if x > 3.5))                   # 1
    print(sum(x > 3.5 for x in xs))                        # 1
    print(sum(i * j for i in range(4) for j in range(i)))  # 11
    print(sum((x for x in xs), 10.0))                      # 17.0
    print(next((x for x in xs if x > 3.5), None))          # 4.0
```

- **The loops** are those of a [list comprehension](collection-types.md#lists): any number of `for`
  clauses and `if` conditions, over what a comprehension loops over.
- **`sum` adds** as it adds a [list's elements](collection-types.md#lists), so
  `sum(f(x) for x in xs)` and `sum([f(x) for x in xs])` are equal bit for bit, and equal to
  CPython's. Of `bool`s it counts the `True`s.
- **A start** follows the generator, which then needs brackets of its own, as in Python. The start
  may not call a function: compute it on the line before.
- **`next` gives the first value** and ends the loops there. It needs a default, in case nothing
  passes, and so the generator has brackets of its own. In Python the rest of the values could be
  taken later; here they cannot, since the generator is no value.
- **Anywhere else** a generator is a compile error, so it cannot be stored in a variable or given to
  another function. Write a list comprehension there.

`list`, `sorted`, `set`, `dict`, `min`, `max`, `Counter`, `math.fsum` and the `join` of a `str`
take a generator too. They need every value at hand, so the list of them is built first, and the
call costs what it costs with the square brackets written:

```python
def main():
    counts = [3, 1, 2]
    print(", ".join(str(n) for n in counts))        # 3, 1, 2
    print(sorted(n * n for n in counts))            # [1, 4, 9]
    print(max(len(w) for w in ["star", "planet"]))  # 6
    print(dict((n, n * n) for n in counts))         # {3: 9, 1: 1, 2: 4}
```

The `extend` of a list does not take one. Python adds each value before it makes the next, so
`seen.extend(x for x in xs if x not in seen)` drops the repeats, and a list built first would not.
Write a loop with `append`.

To take the largest or smallest of many values with no list, keep the best so far in a loop of your
own.

## `hex`, `bin` and `oct`

`hex(n)`, `bin(n)` and `oct(n)` write an integer of any type in base 16, 2 or 8, with Python's
prefix, and `int(text, base)` reads such text back (roadmap 1.7.154):

```python
def main() -> Raises[None, ValueError]:
    print(hex(255), bin(10), oct(8), hex(-255))     # 0xff 0b1010 0o10 -0xff
    print(int("ff", 16), int("0xff", 16))           # 255 255
    print(int("0b1010", 0), int("zz", 36))          # 10 1295
    print(bin(37).count("1"), f"{255:x} {5:08b}")   # 3 ff 00000101
```

- **`base`** is 2 to 36, by position or as `base=16`. The text may have spaces around it, a sign, the
  prefix of its base and single underscores between digits. Base 0 reads what a program would
  write: `0x1f`, `0b11` or `31`.
- **Text that is no such number** raises `ValueError`, so the call is
  [handled or passed on](errors.md) as `int(text)` is. So does a number past 64 bits, which
  Python's unbounded `int` would hold.
- **A format specification** writes the digits without the prefix, `f"{n:x}"`, or to a width with
  zeros, `f"{n:08b}"`.

## `divmod`

`divmod(a, b)` is the whole quotient and what is left over, the tuple `(a // b, a % b)`:

```python
def main():
    hours, minutes = divmod(135, 60)
    print(hours, minutes)      # 2 15
    print(divmod(-7, 2))       # (-4, 1)
    print(divmod(1.0, 0.1))    # (9.0, 0.09999999999999995)
```

`a` and `b` mix as [`//` and `%`](types.md#number-mixing) mix them, and the call
costs one division. Dividing an integer by zero panics; a float divided by zero gives an infinity
or NaN, where Python raises. For arrays write `a // b` and `a % b`.

## `pow`

`pow(a, b)` is `a ** b`. With a third number, `pow(a, b, m)` is `a ** b % m` of whole numbers, exact
even where `a ** b` is far too large for an `int`:

```python
def main():
    print(pow(2, 10))            # 1024
    print(pow(3, 200, 1000007))  # 959082
    print(pow(3, -1, 7))         # 5, since 3 * 5 leaves 1 when divided by 7
```

- **The cost** of `pow(a, b, m)` is about two products for each binary digit of `b`.
- **A negative `b`** with an `m` gives the power of the inverse of `a`, as in Python. The call
  panics when there is no inverse, and when `m` is 0, where Python raises `ValueError`.
- **Python's names**, `base`, `exp` and `mod`, work as keywords.
- **Without an `m`** the result has the type `a ** b` has, so an integer raised to a negative
  integer panics. Write `pow(2.0, -1)`. For arrays write `a ** b`.
- `math.pow(a, b)` always gives a float ([Math functions](array-functions.md#math-functions)).
