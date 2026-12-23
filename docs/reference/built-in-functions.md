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
