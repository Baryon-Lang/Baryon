# Answers to the exercises, part 3

## Chapter 12

**1.** Ask before dividing:

File `ex12_1/main.byn`:

```python
def divide(a: f64, b: f64) -> Raises[f64, ValueError]:
    if b == 0.0:
        raise ValueError("cannot divide by zero")
    return a / b


def main():
    for b in [4.0, 0.0]:
        try:
            print(divide(10.0, b))
        except ValueError as error:
            print("no:", error.message)
```

```text
$ baryon run ex12_1
2.5
no: cannot divide by zero
```

**2.** Two things can be wrong with a line, and both arrive as a `ValueError`:

File `ex12_2/main.byn`:

```python
def parse(line: str) -> Raises[tuple[int, str], ValueError]:
    parts = line.split()
    if len(parts) != 2:
        raise ValueError(f"expected a number and a name: '{line}'")
    return int(parts[0]), parts[1].copy()


def main():
    for line in ["3 apples", "x pears", "7"]:
        try:
            count, name = parse(line)
            print(count, name)
        except ValueError as error:
            print("bad line:", error.message)
```

```text
$ baryon run ex12_2
3 apples
bad line: invalid literal for int() with base 10: 'x'
bad line: expected a number and a name: '7'
```

**3.** The error carries everything its reader may want:

File `ex12_3/main.byn`:

```python
class OutOfRange(Exception):
    value: f64
    low: f64
    high: f64


def check_percentage(value: f64) -> Raises[f64, OutOfRange]:
    if not 0.0 <= value <= 100.0:
        raise OutOfRange(value, 0.0, 100.0)
    return value


def main():
    try:
        print(check_percentage(42.0))
        print(check_percentage(120.0))
    except OutOfRange as error:
        print(f"{error.value} is not between {error.low} and {error.high}")
```

```text
$ baryon run ex12_3
42.0
120.0 is not between 0.0 and 100.0
```

## Chapter 13

**1.** Write, then read:

File `ex13_1/main.byn`:

```python
def main() -> Raises[None, OSError | ValueError]:
    with open("squares.txt", "w") as file:
        for i in range(1, 11):
            file.write(f"{i} {i * i}\n")
    total = 0
    with open("squares.txt") as file:
        for line in file:
            total += int(line.split()[1])
    print(total)
```

```text
$ baryon run ex13_1
385
```

**2.** The line keeps its own line end, so `print` must not add another:

File `verse.txt`:

```text
Tiger, tiger, burning bright
In the forests of the night
```

File `ex13_2/main.byn`:

```python
def main() -> Raises[None, OSError]:
    number = 1
    with open("verse.txt") as file:
        for line in file:
            print(f"{number:>3}  {line}", end="")
            number += 1
```

```text
$ baryon run ex13_2
  1  Tiger, tiger, burning bright
  2  In the forests of the night
```

**3.** Give `write_items` the list, and leave the reading as it was. Here the items are made in the
program, to keep the answer short:

File `ex13_3/main.byn`:

```python
class Item(Struct):
    name: str
    price: f64
    count: int


def write_items(path: str, items: list[Item]) -> Raises[None, OSError]:
    with open(path, "w") as file:
        file.write("item,price,count,total\n")
        for item in items:
            total = item.price * item.count
            file.write(f"{item.name},{item.price:.2f},{item.count},{total:.2f}\n")


def main() -> Raises[None, OSError]:
    write_items("clean.csv", [Item("bread", 2.4, 3), Item("milk", 1.15, 2)])
    with open("clean.csv") as file:
        print(file.read(), end="")
```

```text
$ baryon run ex13_3
item,price,count,total
bread,2.40,3,7.20
milk,1.15,2,2.30
```

## Chapter 14

**1.** Two files in one folder:

File `ex14_1/primes.byn`:

```python
"""Prime numbers."""


def is_prime(n: int) -> bool:
    """Whether `n` has no divisor but 1 and itself."""
    if n < 2:
        return False
    divisor = 2
    while divisor * divisor <= n:
        if n % divisor == 0:
            return False
        divisor += 1
    return True
```

File `ex14_1/main.byn`:

```python
from primes import is_prime


def main():
    print([n for n in range(50) if is_prime(n)])
```

```text
$ baryon run ex14_1
[2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47]
```

**2 and 3.** One struct describes both arguments:

File `ex14_3/main.byn`:

```python
import argparse


class Options(Struct, Fields):
    """Counts the lines and words of a file."""

    file: str
    """The file to read."""
    longest: bool = False
    """Also print the longest line."""


def main() -> Raises[None, OSError]:
    options = argparse.parse_args(Options)
    lines = 0
    words = 0
    longest = ""
    with open(options.file) as file:
        for line in file:
            lines += 1
            words += len(line.split())
            if len(line) > len(longest):
                longest = line.strip()
    print(lines, "lines,", words, "words")
    if options.longest:
        print(longest)
```

```text
$ baryon build ex14_3 count
built count from 1 file(s)
```

```text
$ ./count verse.txt --longest
2 lines, 10 words
Tiger, tiger, burning bright
```

## Chapter 15

**1.** 5 divides 0 without a remainder, so the answer for 0 and 5 is 5:

File `ex15_1/main.byn`:

```python
def greatest_common_divisor(a: int, b: int) -> int:
    if b == 0:
        return a
    return greatest_common_divisor(b, a % b)


@test
def test_known_answers():
    assert greatest_common_divisor(84, 36) == 12
    assert greatest_common_divisor(17, 5) == 1


@test
def test_order_does_not_matter():
    assert greatest_common_divisor(36, 84) == greatest_common_divisor(84, 36)


@test
def test_zero():
    assert greatest_common_divisor(0, 5) == 5
    assert greatest_common_divisor(5, 0) == 5
```

```text
$ baryon test ex15_1
running 3 tests
test main.test_known_answers ... ok
test main.test_order_does_not_matter ... ok
test main.test_zero ... ok

test result: ok. 3 passed; 0 failed
```

**2.** Writing the test first makes you decide that extra spaces do not count. `split()` then does
the work, since it treats any run of spaces as one:

File `ex15_2/main.byn`:

```python
def initials(name: str) -> str:
    return "".join([word[0].upper() + "." for word in name.split()])


@test
def test_initials():
    assert initials("Ada Lovelace") == "A.L."
    assert initials("ada  lovelace ") == "A.L."
    assert initials("") == ""
```

```text
$ baryon test ex15_2
running 1 test
test main.test_initials ... ok

test result: ok. 1 passed; 0 failed
```

**3.** `assert sign(0.0) == 0`. In Baryon you do not get as far as running it, because the compiler
had already found the missing path. In a language without that check, only the test would tell you.
