# 7. Functions

A *function* is a piece of program with a name. You have used some that came with Baryon, such as
`print`, `len` and `sqrt`. In this chapter you write your own.

## Naming a piece of work

File `spheres/main.byn`:

```python
from math import pi


def sphere_volume(radius: f64) -> f64:
    return 4.0 / 3.0 * pi * radius ** 3


def main():
    print(f"a marble: {sphere_volume(0.8):.1f} cubic centimeters")
    print(f"a football: {sphere_volume(11.0):.1f} cubic centimeters")
```

```text
$ baryon run spheres
a marble: 2.1 cubic centimeters
a football: 5575.3 cubic centimeters
```

The first line of a function says everything a user of it needs to know:

- `def` starts it, and `sphere_volume` is its name.
- `radius: f64` is what goes in, a *parameter*. It is called `radius` inside the function, and it is
  a float.
- `-> f64` is what comes out, also a float.

`return` ends the function and hands a value back to the place that asked. `sphere_volume(0.8)` in
`main` is called a *call*. The value `0.8` becomes `radius`, the body runs, and the result takes the
place of the call.

`main` is a function too. It takes nothing and returns nothing.

> **In Python**
>
> Python lets you write the types in the same places but ignores them when the program runs:
>
> ```python
> def double(x: float) -> float:
>     return x + x
>
>
> print(double("ha"))
> ```
>
> ```text
> haha
> ```
>
> Baryon requires the types and holds you to them. A call with the wrong kind of value is an error
> before the program starts.

## What the types buy you

File `wrongcalls/main.byn`:

```python
def travel_time(distance: f64, speed: f64) -> f64:
    return distance / speed


def main():
    print(travel_time(100.0))
    print(travel_time("100", 80.0))
```

```text
$ baryon check wrongcalls
error: `travel_time` is missing the argument `speed`
 --> main.byn:6:11
  |
6 |     print(travel_time(100.0))
  |           ^^^^^^^^^^^^^^^^^^ missing arguments

error: `distance` has type `f64`, found `str`
 --> main.byn:7:23
  |
7 |     print(travel_time("100", 80.0))
  |                       ^^^^^ type `str`

checked 1 file(s): 2 error(s)
```

One value is missing in the first call, and the second passes text. Each is caught at the place of
the mistake, even if the wrong line is one that hardly ever runs.

## Why bother

Functions do three things for you.

- **You write it once.** If the formula has a mistake, there is one place to fix it.
- **You can stop thinking about it.** When `sphere_volume` works, you need its name and no longer
  its insides. Large programs are possible only because of this.
- **The program explains itself.** A `main` made of well-named calls reads like a summary.

A good function does one thing, and its name says which. If you need the word "and" to describe it,
make two.

## Saying what a function does

The text in triple quotes at the top of a function is its *docstring*, a note to the person who will
use it:

File `wind/main.byn`:

```python
def wind_chill(celsius: f64, wind: f64) -> f64:
    """How cold it feels, in degrees Celsius, when the wind blows at `wind` km/h.

    Made for temperatures below 10 degrees and winds above 5 km/h.
    """
    push = wind ** 0.16
    return 13.12 + 0.6215 * celsius - 11.37 * push + 0.3965 * celsius * push


def main():
    for wind in range(10, 50, 10):
        print(f"{wind} km/h: feels like {wind_chill(-5.0, float(wind)):.1f}")
```

```text
$ baryon run wind
10 km/h: feels like -9.3
20 km/h: feels like -11.6
30 km/h: feels like -13.0
40 km/h: feels like -14.1
```

Say what goes in, in what units, what comes out, and when not to use it. An editor shows the note
when you point at a call.

## Several parameters, and names for them

You can give values by position or by name, and a parameter can have a value to use when you leave
it out, its *default*:

File `loan/main.byn`:

```python
def monthly_payment(amount: f64, years: int, rate: f64 = 0.04) -> f64:
    """What to pay each month for a loan at the yearly interest `rate`."""
    monthly = rate / 12.0
    months = years * 12
    return amount * monthly / (1.0 - (1.0 + monthly) ** -months)


def main():
    print(f"{monthly_payment(200000.0, 20):.2f}")
    print(f"{monthly_payment(200000.0, 20, 0.05):.2f}")
    print(f"{monthly_payment(amount=200000.0, years=30, rate=0.05):.2f}")
```

```text
$ baryon run loan
1211.96
1319.91
1073.64
```

Names make a call readable. In `monthly_payment(200000.0, 20, 0.05)`, a reader has to look up what
`0.05` is.

> **In Python**
>
> Defaults and names work the same way. Python has a famous trap with a default that can be changed,
> such as a list. It is made once and shared by every call:
>
> ```python
> def add_star(name, stars=[]):
>     stars.append(name)
>     return stars
>
>
> print(add_star("Vega"))
> print(add_star("Sirius"))
> ```
>
> ```text
> ['Vega']
> ['Vega', 'Sirius']
> ```
>
> Baryon makes the default afresh for every call, so the second list would hold one name.

## Two answers at once

A function can return several values, separated by commas. The caller gives each one a name:

File `polar/main.byn`:

```python
from math import atan2, degrees, sqrt


def to_polar(x: f64, y: f64) -> tuple[f64, f64]:
    """The distance from the origin and the angle in degrees."""
    return sqrt(x * x + y * y), degrees(atan2(y, x))


def main():
    distance, angle = to_polar(3.0, 4.0)
    print(f"{distance} away at {angle:.1f} degrees")
```

```text
$ baryon run polar
5.0 away at 53.1 degrees
```

The pair is called a *tuple*, and its type lists the types of its parts.

## What happens inside stays inside

A variable made in a function belongs to that function. Other functions can have variables with the
same name, and they do not disturb each other:

File `inside/main.byn`:

```python
def square(x: f64) -> f64:
    result = x * x
    return result


def main():
    result = 10.0
    print(square(3.0))
    print(result)
```

```text
$ baryon run inside
9.0
10.0
```

A parameter is the function's own too. It starts with the value from the call, and changing it does
not reach back to the caller:

File `birthday/main.byn`:

```python
def birthday(age: int):
    age += 1
    print("next year you are", age)


def main():
    age = 41
    birthday(age)
    print("this year you are", age)
```

```text
$ baryon run birthday
next year you are 42
this year you are 41
```

When you call a function in Baryon, you can be sure that your values are the same afterward, unless
the function's first line says otherwise. Chapter 11 is about how it says so.

> **In Python**
>
> With a number, Python does the same. With a list it is different: the function can change the
> caller's list, and nothing in its first line warns you. You will see an example in chapter 8.

## Every path returns

If a function promises a value, it has to keep the promise on every path:

File `sign/main.byn`:

```python
def sign(x: f64) -> int:
    if x > 0.0:
        return 1
    elif x < 0.0:
        return -1


def main():
    print(sign(-2.5))
```

```text
$ baryon check sign
error: `sign` can reach its end without returning a value
 --> main.byn:1:5
  |
1 | def sign(x: f64) -> int:
  |     ^^^^ returns `i64`
  = note: add a `return` at the end, or make every branch end in `return` or `raise`

checked 1 file(s): 1 error(s)
```

What about 0? The writer forgot it, and the compiler did not. The fix is a last line, `return 0`.

> **In Python**
>
> A Python function that falls off its end returns `None`, "nothing", and says nothing about it:
>
> ```python
> def sign(x):
>     if x > 0.0:
>         return 1
>     elif x < 0.0:
>         return -1
>
>
> print(sign(0.0))
> ```
>
> ```text
> None
> ```

## A function that calls itself

A function may call itself, as long as the problem gets smaller each time. The number of ways to put
`n` books in a row is `n` times the number of ways for `n - 1` books:

File `books/main.byn`:

```python
def arrangements(books: int) -> int:
    if books <= 1:
        return 1
    return books * arrangements(books - 1)


def main():
    print(arrangements(3))
    print(arrangements(10))
```

```text
$ baryon run books
6
3628800
```

This is called *recursion*. The `if` is the important part. Without a case that stops, the function
would call itself forever. Often a loop is simpler, but for things that are made of smaller copies
of themselves, such as a folder with folders in it, recursion is the natural way.

## How do I give a function to a function?

**Problem.** You want to find where a curve crosses zero, and you want one function that works for
any curve.

**Solution.** A parameter can be a function. Its type is `Callable`, with what goes in and what
comes out:

File `crossing/main.byn`:

```python
from math import cos


def crossing(curve: Callable[[f64], f64], low: f64, high: f64) -> f64:
    """Where `curve` crosses zero between `low` and `high`, found by halving."""
    left = low
    right = high
    while right - left > 1e-10:
        middle = (left + right) / 2.0
        if curve(left) * curve(middle) <= 0.0:
            right = middle
        else:
            left = middle
    return left


def cubic(x: f64) -> f64:
    return x ** 3 - x - 2.0


def wave(x: f64) -> f64:
    return cos(2.0 * x)


def main():
    print(f"{crossing(cubic, 1.0, 2.0):.6f}")
    print(f"{crossing(wave, 0.0, 1.0):.6f}")
```

```text
$ baryon run crossing
1.521380
0.785398
```

**Discussion.** `cubic` is written without round brackets where it is passed on, because you mean
the function itself and not its result. If the curve is on opposite sides of zero at two points, it
crosses somewhere between, and halving the gap 34 times pins the place down to ten digits.

## How do I write one function for integers and floats?

**Problem.** `larger(2, 7)` and `larger(2.5, 0.1)` need the same steps, and you do not want to write
them twice.

**Solution.** Let the type itself be a blank, filled in at each call:

File `generic/main.byn`:

```python
def larger[T: Number](a: T, b: T) -> T:
    """The larger of two numbers of the same kind."""
    if a > b:
        return a
    return b


def main():
    print(larger(2, 7))
    print(larger(2.5, 0.1))
```

```text
$ baryon run generic
7
2.5
```

**Discussion.** `[T: Number]` says "for any kind of number, call it `T`". The compiler makes one
version for integers and one for floats, each as fast as if you had written it by hand. You will not
need this often at first. You will meet it when you read other people's code.

## What you learned

- `def name(parameter: type) -> type:` makes a function, and `return` hands back its result.
- The compiler checks every call: how many values, and of what type.
- Variables and parameters belong to their function. Changing them does not reach the caller.
- Parameters may have defaults, results may come in pairs, and a function can be passed to another.

## Exercises

1. Write `celsius(fahrenheit: f64) -> f64` and print a table from 0 to 100 degrees Fahrenheit in
   steps of 20.
2. Write `is_prime(n: int) -> bool` from the program in chapter 6, and use it to count the prime
   numbers below 1000.
3. Write `greatest_common_divisor(a: int, b: int) -> int` with this rule: if `b` is 0 the answer is
   `a`, otherwise it is the answer for `b` and `a % b`.
4. Write a function that returns both the smallest and the largest of three floats.

The answers are in [Answers to the exercises](answers-1.md).
