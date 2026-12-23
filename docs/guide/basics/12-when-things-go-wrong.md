# 12. When things go wrong

Files are missing, people type letters where numbers belong, and programmers make mistakes. This
chapter is about programs that cope with all of it.

## Two kinds of trouble

Baryon keeps two kinds of trouble apart:

- An **error** is something that can happen to a correct program. The file is not there. The text is
  not a number. The program should expect it and decide what to do.
- A **panic** is a mistake in the program itself. An index is past the end of the list. A key is not
  in the dictionary. There is nothing sensible to do but stop, say where, and let the programmer fix
  it.

You have seen panics. The rest of this chapter is mostly about errors.

## An error, and what to do about it

`float(text)` fails when the text is not a number. Put the call in a `try` block, and say in an
`except` block what to do if it fails:

File `attempt/main.byn`:

```python
def main():
    for text in ["2.75", "about three", "1e3"]:
        try:
            number = float(text)
            print("read", number)
        except ValueError as error:
            print("skipped:", error.message)
```

```text
$ baryon run attempt
read 2.75
skipped: could not convert string to float: 'about three'
read 1000.0
```

The program tries the steps under `try`. If one of them fails, the rest of the block is skipped and
the `except` block runs. If nothing fails, the `except` block is skipped. Either way the program
goes on.

`ValueError` is the kind of error, and `as error` gives you the error itself, whose `message` says
what was wrong.

## Handling is not optional

What if you forget the `try`?

File `careless/main.byn`:

```python
def main():
    number = float("about three")
    print(number)
```

```text
$ baryon check careless
error: `float` can fail with `ValueError`, which is not handled here
 --> main.byn:2:14
  |
2 |     number = float("about three")
  |              ^^^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
  = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, ValueError]`

checked 1 file(s): 1 error(s)
```

The compiler knows that `float` can fail, and that nobody is prepared. The note names your two
choices. Catch the error here, or pass it on: say in the first line of the function that it can
fail, and let the caller worry. That is what `Raises` does, and you have been copying it since
chapter 4.

File `passing/main.byn`:

```python
def parse_line(line: str) -> Raises[tuple[str, f64], ValueError]:
    """Reads a line such as `iron 7.87`."""
    parts = line.split()
    if len(parts) != 2:
        raise ValueError(f"expected a name and a number, found '{line}'")
    return parts[0].copy(), float(parts[1])


def main():
    for line in ["iron 7.87", "gold", "lead heavy"]:
        try:
            name, density = parse_line(line)
            print(f"{name}: {density}")
        except ValueError as error:
            print("bad line:", error.message)
```

```text
$ baryon run passing
iron: 7.87
bad line: expected a name and a number, found 'gold'
bad line: could not convert string to float: 'heavy'
```

`Raises[tuple[str, f64], ValueError]` reads: gives back a name and a float, or fails with a
`ValueError`. Inside, `raise` reports an error of your own, and the failure of `float` passes
through by itself, with no `try`. Whoever calls `parse_line` has to deal with both or pass them on
in turn.

At the end of the chain stands `main`. When `main` says `Raises`, an error that nobody caught ends
the program with a short message. For small programs, that is often all you need.

> **In Python**
>
> `try`, `except` and `raise` are the same words with the same meaning. The difference is that
> Python never tells you what can fail. The first program of this section starts happily there:
>
> ```python
> number = float("about three")
> print(number)
> ```
>
> ```text
> Traceback (most recent call last):
>   File "example.py", line 1, in <module>
>     number = float("about three")
> ValueError: could not convert string to float: 'about three'
> ```
>
> With a good value it works for a year, and then one morning it stops.

> **In Rust**
>
> Rust also puts failure into the type: `Result<f64, ParseFloatError>` is Baryon's
> `Raises[f64, ValueError]`. A Rust caller marks each call that may fail with a `?` to pass the
> error on. Baryon passes it on without a mark, as Python does, and keeps the check that somebody
> handles it.
>
> ```rust
> fn density(line: &str) -> Result<f64, std::num::ParseFloatError> {
>     let last = line.split(' ').last().unwrap_or("");
>     let value: f64 = last.parse()?;
>     Ok(value)
> }
>
> fn main() {
>     println!("{:?}", density("iron 7.87"));
>     println!("{:?}", density("lead heavy"));
> }
> ```
>
> ```text
> Ok(7.87)
> Err(ParseFloatError { kind: Invalid })
> ```

## Errors of your own

`ValueError` carries a message for people. If the program itself should react to the details, make a
type of error with fields for them:

File `funds/main.byn`:

```python
class NotEnough(Exception):
    """More was asked for than there is."""

    asked: int
    available: int


def withdraw(balance: int, amount: int) -> Raises[int, NotEnough]:
    if amount > balance:
        raise NotEnough(amount, balance)
    return balance - amount


def main():
    balance = 100
    for amount in [30, 90, 50]:
        try:
            balance = withdraw(balance, amount)
            print(f"took {amount}, {balance} left")
        except NotEnough as error:
            print(f"{error.asked} is {error.asked - error.available} too much")
```

```text
$ baryon run funds
took 30, 70 left
90 is 20 too much
took 50, 20 left
```

A class with the base `Exception` is made like a struct, with fields. A function that can fail in
several ways lists them with `|`, as in `Raises[int, NotEnough | ValueError]`, and a `try` may have
an `except` for each.

## Panics are for bugs

A panic cannot be caught. That may seem harsh. But think about what a caught panic would mean: the
program found itself in a state that its author believed impossible, and it would go on calculating
from there. For a program whose answers somebody relies on, stopping is kinder.

You can add checks of your own with `assert`. It says what you believe to be true at that point:

File `believing/main.byn`:

```python
def normalize(weights: InOut[list[f64]]):
    """Scales the weights so that they add up to 1."""
    total = sum(weights)
    assert total > 0.0, "the weights must not add up to zero"
    for i in range(len(weights)):
        weights[i] /= total


def main():
    weights = [2.0, 3.0, 5.0]
    normalize(weights)
    print(weights)
    empty = [0.0, 0.0]
    normalize(empty)
```

```text
$ baryon run believing
[0.2, 0.3, 0.5]
panic: assertion failed: total > 0.0, "the weights must not add up to zero"
  --> main.byn:4:5
backtrace, most recent call last:
  ...
```

The lines under `backtrace` tell the story of how the program got there, which function called
which. In this book they are shortened to three dots. On your screen you see the names and line
numbers, with the place of the panic last.

Which of the two should you use? Ask who is to blame. If the world may be at fault, `raise` an
error. If only the programmer can be, `assert`.

> **In Python**
>
> Python makes no such distinction. An index out of range is an exception like any other, so a wide
> net can catch a bug and hide it:
>
> ```python
> readings = [1.0, 2.0]
> try:
>     print(readings[2])
> except Exception:
>     print("no data today")
> ```
>
> ```text
> no data today
> ```
>
> The reader is told that there is no data. In truth there is a bug.

## Tracking down a wrong answer

The worst bug makes no noise: the program runs and prints the wrong number. This order of steps
finds nearly all of them:

1. **Make it small.** Find the smallest input that gives a wrong answer, one you can work out by
   hand.
2. **Print the middle.** Show the values halfway through. Are they right there? If so, the bug is in
   the second half; if not, in the first. Halve again.
3. **Say what you believe.** Write an `assert` for each thing you take for granted. The one that
   fails is the one that you were sure about.
4. **Fix the cause, then keep the small input as a test**, so that the bug cannot come back. That is
   chapter 15.

## How do I ask again until I get a number?

**Problem.** People mistype, and one slip should not end the program.

**Solution.** A loop around a `try`, which returns as soon as the number is good:

File `asknumber/main.byn`:

```python
def ask_number(question: str) -> Raises[f64, EOFError]:
    while True:
        answer = input(question)
        try:
            return float(answer)
        except ValueError:
            print(f"'{answer}' is not a number, try again")


def main() -> Raises[None, EOFError]:
    width = ask_number("Width in meters: ")
    height = ask_number("Height in meters: ")
    print(f"{width * height:.1f} square meters")
```

Type `4,5`, then `4.5`, then `2`:

```text
$ baryon run asknumber
Width in meters: 4,5
'4,5' is not a number, try again
Width in meters: 4.5
Height in meters: 2
9.0 square meters
```

**Discussion.** The `ValueError` is dealt with inside the function, so its first line does not
mention it. The `EOFError` stays, because if nobody is typing any more, asking again would not help.

## How do I give a default when something fails?

**Problem.** If the text is not a number, use 0 and go on.

**Solution.** Put the decision into a small function:

File `fallback/main.byn`:

```python
def float_or(text: str, default: f64) -> f64:
    try:
        return float(text)
    except ValueError:
        return default


def main():
    cells = ["1.5", "", "2.5", "n/a"]
    print([float_or(cell, 0.0) for cell in cells])
```

```text
$ baryon run fallback
[1.5, 0.0, 2.5, 0.0]
```

**Discussion.** Think twice before you do this with measurements. A missing value that turned into 0
will pull down your average, and nobody will see why. `None` from chapter 9 is more honest, and
arrays and tables have ways to handle it.

## What you learned

- Errors happen to correct programs. `try` and `except` handle them, `raise` reports them, and
  `Raises` in a function's first line announces them.
- The compiler makes sure that every error is handled or announced.
- Panics are bugs. They stop the program and cannot be caught. `assert` adds checks of your own.

## Exercises

1. Write `divide(a: f64, b: f64) -> Raises[f64, ValueError]` that refuses to divide by zero, and
   call it with a good and a bad pair.
2. Read the lines `["3 apples", "x pears", "7"]` into pairs of a number and a name. Report each bad
   line and go on.
3. Make an error type `OutOfRange` with the value and the limits, and a function that checks a
   percentage.

The answers are in [Answers to the exercises](answers-3.md).
