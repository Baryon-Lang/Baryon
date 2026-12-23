# 5. Making decisions

So far each program did the same steps every time. In this chapter programs look at a value and
choose what to do.

## True and false

A comparison is a question with two possible answers, `True` and `False`:

File `questions/main.byn`:

```python
def main():
    temperature = 38.4
    print(temperature > 37.5)
    print(temperature < 35.0)
    print(temperature == 38.4)
    print(temperature != 38.4)
```

```text
$ baryon run questions
True
False
True
False
```

| Sign | Asks whether the left side is |
| --- | --- |
| `==` | equal to the right side |
| `!=` | different from it |
| `<`, `>` | less than it, greater than it |
| `<=`, `>=` | less than or equal to it, greater than or equal to it |

`True` and `False` are values like any other, and their type is `bool`, after George Boole, who
worked out the arithmetic of true and false in 1847. You can give one a name:
`fever = temperature > 37.5`.

## If

`if` does something only when the answer is `True`:

File `fever/main.byn`:

```python
def main():
    temperature = 38.4
    if temperature > 37.5:
        print("That is a fever.")
        print("Rest and drink water.")
    print("Measure again tomorrow.")
```

```text
$ baryon run fever
That is a fever.
Rest and drink water.
Measure again tomorrow.
```

The two indented lines belong to the `if`. The last line does not, so it runs either way. The colon
and the indentation always come as a pair: a line that ends in a colon is followed by lines that are
moved four more spaces to the right.

Change the temperature to `36.8` and run it again. Only the last line is printed.

## Otherwise

`else` holds the steps for `False`, and `elif`, short for "else if", asks another question when the
ones before it were `False`:

File `advice/main.byn`:

```python
def main():
    temperature = 36.2
    if temperature > 39.5:
        print("Call a doctor.")
    elif temperature > 37.5:
        print("That is a fever.")
    elif temperature < 35.0:
        print("That is too cold.")
    else:
        print("All is well.")
```

```text
$ baryon run advice
All is well.
```

Baryon goes down the list and takes the first branch whose answer is `True`. Then it is done, and
looks at none of the rest. The order therefore matters. If the fever question came first, nobody
would ever be told to call a doctor, since 40 is also more than 37.5.

> **In Python**
>
> `if`, `elif` and `else` are the same. Baryon is stricter about what a question is. Python accepts
> any value after `if`, and has rules about which values count as true: 0 is false, and so is empty
> text, but the text `"0"` is true.
>
> ```python
> answer = "0"
> if answer:
>     print("Python says yes")
> ```
>
> ```text
> Python says yes
> ```
>
> In Baryon the question has to be a real one, `if answer != "0":` or `if len(answer) > 0:`, and
> anything else is refused before the program runs.

## And, or, not

Questions can be combined:

File `launch/main.byn`:

```python
def main():
    wind = 22.0
    rain = False
    crew_ready = True
    if wind < 30.0 and not rain:
        print("The weather is good.")
    if crew_ready and (wind < 30.0 or wind == 35.0):
        print("Go for launch.")
    if 10.0 <= wind < 25.0:
        print("There is a breeze.")
```

```text
$ baryon run launch
The weather is good.
Go for launch.
There is a breeze.
```

- `and` is `True` when both sides are.
- `or` is `True` when at least one side is.
- `not` turns the answer around.

The last question is a short form that reads as mathematics does: `10.0 <= wind < 25.0` means
`10.0 <= wind and wind < 25.0`.

`and` and `or` stop as soon as the answer is known. In `length > 0 and total / length > 5.0`, the
division never happens when `length` is 0. That is a safe way to protect a calculation.

A slip that everybody makes once is to write `if color == "red" or "blue":`. In English that is
fine. For a computer, `or` joins two questions, and `"blue"` is not a question:

File `colors/main.byn`:

```python
def main():
    color = "green"
    if color == "red" or "blue":
        print("a primary color")
```

```text
$ baryon check colors
error: `or` needs `bool` operands, found `str`
 --> main.byn:3:26
  |
3 |     if color == "red" or "blue":
  |                          ^^^^^^ not a `bool`
  = note: compare explicitly, such as `n != 0` or `x is not None`

checked 1 file(s): 1 error(s)
```

Write both questions in full: `color == "red" or color == "blue"`.

> **In Python**
>
> Python accepts the line above and always says yes, because text that is not empty counts as true:
>
> ```python
> color = "green"
> if color == "red" or "blue":
>     print("a primary color")
> ```
>
> ```text
> a primary color
> ```

## A variable that might have no value

What should this program print when the score is 40?

File `grade/main.byn`:

```python
def main():
    score = 40
    if score >= 50:
        result = "passed"
    print(result)
```

```text
$ baryon check grade
error: `result` may not be assigned here
 --> main.byn:5:11
  |
5 |     print(result)
  |           ^^^^^^ read here
 ::: main.byn:3:8
  |
3 |     if score >= 50:
  |        ----------- not assigned when this is false
  = note: give it a value before the branch or loop, or assign it on every path that reaches this read

checked 1 file(s): 1 error(s)
```

If the score is below 50, `result` never gets a value. The compiler follows every path through the
program and finds the one where something is missing. Add an `else` with a value, or give `result` a
value before the `if`.

> **In Python**
>
> Python starts the program and stops only when it takes the bad path. A test with a score of 80
> would find nothing wrong.
>
> ```python
> score = 40
> if score >= 50:
>     result = "passed"
> print(result)
> ```
>
> ```text
> Traceback (most recent call last):
>   File "example.py", line 4, in <module>
>     print(result)
>           ^^^^^^
> NameError: name 'result' is not defined
> ```

## Choosing from a list of cases

When one number decides between many possibilities, `match` is easier to read than a tall stack of
`elif`:

File `days/main.byn`:

```python
def main():
    month = 4
    match month:
        case 2:
            days = 28
        case 4 | 6 | 9 | 11:
            days = 30
        case _:
            days = 31
    print(f"month {month} has {days} days")
```

```text
$ baryon run days
month 4 has 30 days
```

Each `case` names a value, or several with `|` between them. `case _` catches everything else, and
the compiler insists that every possible value is covered, one way or another.

> **In Python**
>
> Python has had `match` since version 3.10, written the same way. There it also works on text,
> which Baryon does not build yet. Python does not check that the cases cover everything. A value
> that no case mentions passes through in silence.

## Choosing a value

An `if` can also sit in the middle of a line, to choose between two values:

File `plural/main.byn`:

```python
def main():
    count = 1
    word = "star" if count == 1 else "stars"
    print(f"{count} {word}")
```

```text
$ baryon run plural
1 star
```

Read it aloud: "the word is star if the count is 1, else stars". It is good for short choices. For
anything longer, use a full `if`.

## How do I tell whether two floats are equal?

**Problem.** `0.1 + 0.2 == 0.3` is `False`, because of the rounding you saw in chapter 3.

**Solution.** Ask whether they are close:

File `close/main.byn`:

```python
def main():
    total = 0.1 + 0.2
    print(total == 0.3)
    print(abs(total - 0.3) < 0.000001)
```

```text
$ baryon run close
False
True
```

**Discussion.** `abs(total - 0.3)` is the distance between the two numbers, without its sign. You
choose the limit, and it depends on what you measure. For lengths in meters, a millionth is thinner
than a hair. For distances between stars in kilometers, a million would be close.

> **In Python**
>
> Python has a ready-made function for this, `math.isclose`. The line with `abs` works there too.

## How do I check what a person typed?

**Problem.** The program offers a few choices, and people type all sorts of things.

**Solution.** Clean the answer, then ask whether it is `in` a list of the answers you accept. Let
the last `else` catch everything you did not expect:

File `menu/main.byn`:

```python
def main() -> Raises[None, EOFError]:
    answer = input("Save, load or quit? ").strip().lower()
    if answer in ["save", "s"]:
        print("Saving.")
    elif answer in ["load", "l"]:
        print("Loading.")
    elif answer in ["quit", "q"]:
        print("Goodbye.")
    else:
        print(f"I do not know how to '{answer}'.")
```

Type `S` when the program asks:

```text
$ baryon run menu
Save, load or quit? S
Saving.
```

Type `dance` when the program asks:

```text
$ baryon run menu
Save, load or quit? dance
I do not know how to 'dance'.
```

**Discussion.** `answer in ["save", "s"]` is a shorter way to write
`answer == "save" or answer == "s"`. Square brackets make a list, the subject of chapter 8.
Repeating what was typed, in quotes, helps the reader see their own slip. When the answer should be
a number, turning it into one can fail, and chapter 12 shows how to catch that and ask again.

## How do I find out whether a year is a leap year?

**Problem.** Every fourth year is a leap year, except the full centuries, except every fourth
century.

**Solution.** The remainder sign turns "every fourth" into a question:

File `leap/main.byn`:

```python
def main():
    year = 1900
    leap = year % 4 == 0 and (year % 100 != 0 or year % 400 == 0)
    print(year, "is a leap year:", leap)
```

```text
$ baryon run leap
1900 is a leap year: False
```

**Discussion.** `year % 4 == 0` asks whether nothing is left over after dividing by 4. The same
question with 2 tells even numbers from odd ones.

## What you learned

- Comparisons give `True` or `False`, and `and`, `or` and `not` combine them.
- `if`, `elif` and `else` choose steps. Indentation says which steps belong to which choice.
- `match` chooses between cases and must cover them all.
- The compiler makes sure that a variable has a value on every path that reads it.

## Exercises

1. Ask for a number and say whether it is even or odd.
2. Ask for a person's age and print the price of a ticket: free below 6, 5 euros below 18, 12 euros
   otherwise, and 8 euros from 65 on.
3. Three lengths make a triangle only if each is shorter than the other two together. Test it for 3,
   4, 5 and for 1, 2, 4.
4. With `match`, turn a number from 1 to 7 into the name of a day, and anything else into `no such
   day`.

The answers are in [Answers to the exercises](answers-1.md).
