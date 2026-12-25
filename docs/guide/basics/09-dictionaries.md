# 9. Dictionaries and missing values

In a list you find things by their number. Often you know something better: a name, a code, a word.
This chapter is about looking things up by name, and about what to do when there is nothing to find.

## Looking up by name

File `elements/main.byn`:

```python
def main():
    boiling = {"water": 100.0, "ethanol": 78.4, "mercury": 356.7}
    print(boiling["ethanol"])
    boiling["oxygen"] = -183.0
    boiling["water"] = 99.97
    print(len(boiling))
    print(boiling)
```

```text
$ baryon run elements
78.4
4
{'water': 99.97, 'ethanol': 78.4, 'mercury': 356.7, 'oxygen': -183.0}
```

A *dictionary* is made with curly brackets. Each entry has a *key*, a colon, and a *value*. You look
up a value by writing its key in square brackets, and you add or replace an entry the same way.

All keys have one type, and all values have one type. This one is a `dict[str, f64]`, text to float.
Keys are usually text or integers. Floats are not allowed as keys, because `0.1 + 0.2` would not
find the entry for `0.3`.

> **In Python**
>
> Dictionaries look and work the same, and both keep their entries in the order you added them.
> Python allows a mixture of types and allows float keys. Here is what comes of the latter:
>
> ```python
> names = {0.3: "three tenths"}
> print(0.1 + 0.2 in names)
> ```
>
> ```text
> False
> ```

## Is it there?

A key that is not in the dictionary is a mistake, and the program panics:

File `nokey/main.byn`:

```python
def main():
    boiling = {"water": 100.0, "ethanol": 78.4}
    print(boiling["helium"])
```

```text
$ baryon run nokey
panic: key 'helium' is not in the dict
  --> main.byn:3:11
backtrace, most recent call last:
  ...
note: this cannot be caught with `try`; ask first with `if key in d:`, or use `d.get(key)`, which gives `None` for a key that is not there
```

If you are not sure, ask first with `in`, or say with `get` what you want instead:

File `asking/main.byn`:

```python
def main():
    stock = {"apples": 12, "pears": 5}
    if "plums" in stock:
        print("we have plums")
    else:
        print("no plums today")
    print("plums:", stock.get("plums", 0))
    print("pears:", stock.get("pears", 0))
```

```text
$ baryon run asking
no plums today
plums: 0
pears: 5
```

`stock.get("plums", 0)` means "the entry for plums, or 0 if there is none".

## Going through a dictionary

A `for` loop over a dictionary gives you its keys. `items()` gives you keys and values together:

File `going/main.byn`:

```python
def main():
    moons = {"Earth": 1, "Mars": 2, "Jupiter": 97}
    for planet in moons:
        print(planet, end=" ")
    print()
    for planet, count in moons.items():
        print(f"{planet:<8}{count:>4}")
    total = 0
    for count in moons.values():
        total += count
    print("together", total)
```

```text
$ baryon run going
Earth Mars Jupiter 
Earth      1
Mars       2
Jupiter   97
together 100
```

## Counting with a dictionary

This is the job dictionaries are best at. For every letter, look up its count so far, add one, and
store it again:

File `letters/main.byn`:

```python
def main():
    counts: dict[str, int] = {}
    for letter in "ATGCGCTTAGCGGATTACAGCCGTA":
        counts[letter] = counts.get(letter, 0) + 1
    print(counts)
```

```text
$ baryon run letters
{'A': 6, 'T': 6, 'G': 7, 'C': 6}
```

`get(letter, 0)` takes care of the first time, when there is no count yet. An empty dictionary needs
its type written down, as an empty list does.

Counting is so common that there is a dictionary made for it, `Counter`. It counts whatever you give
it, and knows which values come up most often:

File `counter/main.byn`:

```python
from collections import Counter


def main():
    counts = Counter("ATGCGCTTAGCGGATTACAGCCGTA")
    print(counts["G"], counts["X"])
    print(counts.most_common(1))
```

```text
$ baryon run counter
7 0
[('G', 7)]
```

Finding a key takes about the same time in a dictionary of ten entries and one of ten million. In a
list you would have to look at every item. Whenever you catch yourself searching a list again and
again, think of a dictionary.

## Values that may be missing

`stock.get("plums")` without a second part has nothing to fall back on. Then the answer is `None`,
a special value that means "there is nothing here":

File `none/main.byn`:

```python
def main():
    stock = {"apples": 12, "pears": 5}
    apples = stock.get("apples")
    plums = stock.get("plums")
    print(apples, plums)
    print(apples + 1)
```

```text
$ baryon check none
error: `apples` may be `None`
 --> main.byn:6:11
  |
6 |     print(apples + 1)
  |           ^^^^^^ has type `i64 | None`
  = note: check it first: `if apples is not None:`

checked 1 file(s): 1 error(s)
```

The type of `apples` is `i64 | None`: an integer, or nothing. You know that there are apples; the
compiler knows only that `get` may come back with nothing, and it will not let you calculate with
nothing. Look first:

File `none/main.byn`:

```python
def main():
    stock = {"apples": 12, "pears": 5}
    apples = stock.get("apples")
    if apples is not None:
        print("one more makes", apples + 1)
    else:
        print("no apples")
```

```text
$ baryon run none
one more makes 13
```

Inside the `if`, the compiler knows that `apples` is an integer. This is worth more than it seems.
Forgotten "nothing" values are among the most common reasons for programs to crash, in every
language that does not check for them.

> **In Python**
>
> Python has `None` as well. Nobody reminds you to check for it, and the program stops when it meets
> one:
>
> ```python
> stock = {"apples": 12, "pears": 5}
> plums = stock.get("plums")
> print(plums + 1)
> ```
>
> ```text
> Traceback (most recent call last):
>   File "example.py", line 3, in <module>
>     print(plums + 1)
>           ~~~~~~^~~
> TypeError: unsupported operand type(s) for +: 'NoneType' and 'int'
> ```

> **In Rust**
>
> Rust checks this as Baryon does. The type is called `Option<i64>`, and its two possible values are
> `Some(12)` and `None`. In both languages the check happens when the program is compiled, so there
> is no kind of "nothing" that can surprise a running program.
>
> ```rust
> use std::collections::HashMap;
>
> fn main() {
>     let stock = HashMap::from([("apples", 12), ("pears", 5)]);
>     let plums: i64 = stock.get("plums").copied();
>     println!("{plums}");
> }
> ```
>
> ```text
> error[E0308]: mismatched types
>  --> example.rs:5:22
>   |
> 5 |     let plums: i64 = stock.get("plums").copied();
>   |                ---   ^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `i64`, found `Option<{integer}>`
>   |                |
>   |                expected due to this
>   |
>   = note: expected type `i64`
>              found enum `Option<{integer}>`
> help: consider using `Option::expect` to unwrap the `Option<{integer}>` value, panicking if the value is an `Option::None`
>   |
> 5 |     let plums: i64 = stock.get("plums").copied().expect("REASON");
>   |                                                 +++++++++++++++++
>
> error: aborting due to 1 previous error
>
> For more information about this error, try `rustc --explain E0308`.
> ```

## Functions that may find nothing

Your own functions can return `None` too. The type in the first line says so:

File `search/main.byn`:

```python
def first_above(values: list[f64], limit: f64) -> int | None:
    """The index of the first value above `limit`, or `None` when all are below it."""
    for i, value in enumerate(values):
        if value > limit:
            return i
    return None


def main():
    pressure = [1.0, 1.2, 1.9, 3.4, 3.3]
    when = first_above(pressure, 3.0)
    if when is None:
        print("the pressure stayed low")
    else:
        print("the pressure passed 3 bar at minute", when)
```

```text
$ baryon run search
the pressure passed 3 bar at minute 3
```

This is better than returning a special number such as `-1`. Someone will forget what `-1` means and
calculate with it. Nobody can forget to check for `None`, because the program would not compile.

## How do I group things?

**Problem.** You have a list of cities with their countries and want the cities of each country.

**Solution.** Use a dictionary whose values are lists. A `defaultdict` makes the empty list by
itself the first time a country turns up:

File `grouping/main.byn`:

```python
from collections import defaultdict


def main():
    cities = [("Lyon", "France"), ("Oslo", "Norway"), ("Nice", "France"), ("Bergen", "Norway")]
    by_country: defaultdict[str, list[str]] = defaultdict(list)
    for city, country in cities:
        by_country[country].append(city.copy())
    for country, names in by_country.items():
        print(country, names)
```

```text
$ baryon run grouping
France ['Lyon', 'Nice']
Norway ['Oslo', 'Bergen']
```

**Discussion.** With an ordinary dictionary you would write `if country not in by_country:` and put
an empty list there yourself. `city.copy()` is there because the text belongs to the list `cities`,
and the new list needs text of its own. Chapter 11 explains this.

## How do I turn a dictionary around?

**Problem.** You have words and their numbers, and want to look up the word for a number.

**Solution.** Make a second dictionary, with key and value swapped. A comprehension can do that, in
curly brackets:

File `around/main.byn`:

```python
def main():
    numbers = {"one": 1, "two": 2}
    names = {number: name.copy() for name, number in numbers.items()}
    print(names)
```

```text
$ baryon run around
{1: 'one', 2: 'two'}
```

**Discussion.** If two words had the same number, only the later one would be left, because a key
can be there only once.

## How do I remove duplicates?

**Problem.** A list has repeated values, and you want each one once.

**Solution.** Make a *set* of it. A set is like a dictionary with only the keys, so it holds each
value once:

File `unique/main.byn`:

```python
def main():
    visits = ["ann", "ben", "ann", "cem", "ben", "ann"]
    seen = set(visits)
    print(sorted(seen), len(seen))
    print("ben" in seen, "dee" in seen)
```

```text
$ baryon run unique
['ann', 'ben', 'cem'] 3
True False
```

**Discussion.** A set has no order of its own, so sort it before you show it. Asking `name in seen`
is fast even with millions of names. To build a set bit by bit, start with
`seen: set[str] = set()` and use `seen.add(name)`. The reference has more under
[sets](../../reference/collection-types.md#sets), such as what two of them have in common.

> **In Python**
>
> `set`, `Counter` and `defaultdict` are Python's, and work the same.

## How do I print a dictionary in order?

**Problem.** You want the entries by alphabet.

**Solution.** `sorted` gives you a list of the keys, in order. Look up each one:

File `ordered/main.byn`:

```python
def main():
    ages = {"Mia": 9, "Ali": 12, "Zoe": 7}
    for name in sorted(ages):
        print(name, ages[name])
```

```text
$ baryon run ordered
Ali 12
Mia 9
Zoe 7
```

**Discussion.** A dictionary keeps the order in which its entries arrived. When you need another
order, a sorted list of keys gives it to you, and the dictionary stays as it is.

## What you learned

- A dictionary finds a value by its key. A missing key is a panic, so ask with `in` or use `get`.
- `items()` goes through keys and values together.
- `None` stands for "nothing", and the type `int | None` says that it is possible. The compiler
  makes you check before you use the value.
- `Counter` counts, `defaultdict` groups, and a `set` holds each value once.
