# 6. Repeating things

Computers are patient. This chapter shows how to make one do something ten times, or a million
times, or until it is done.

## For: a known number of times

File `countdown/main.byn`:

```python
def main():
    for i in range(5):
        print("step", i)
    print("done")
```

```text
$ baryon run countdown
step 0
step 1
step 2
step 3
step 4
done
```

The indented lines under `for` are the *body* of the loop, and they run once for each number that
`range(5)` hands out. The variable `i` holds the current number. `range(5)` gives five numbers
starting from 0, so the last one is 4.

`range` can start elsewhere and take larger steps:

File `ranges/main.byn`:

```python
def main():
    for year in range(2020, 2025):
        print(year, end=" ")
    print()
    for hour in range(0, 24, 6):
        print(hour, end=" ")
    print()
    for i in range(3, 0, -1):
        print(i, end=" ")
    print("liftoff")
```

```text
$ baryon run ranges
2020 2021 2022 2023 2024 
0 6 12 18 
3 2 1 liftoff
```

`range(2020, 2025)` starts at the first number and stops *before* the second. The third number is
the step. `end=" "` tells `print` to finish with a space instead of a new line, so that several
`print`s share a line. `print()` with nothing in it only starts a new line.

> **In Python**
>
> Loops look the same. The difference is speed. Python translates each line again every time the
> loop comes round, while Baryon translated them once, before the program started. Adding up a
> hundred million numbers takes Python several seconds and Baryon a fraction of one. Chapter 20
> measures it.

## Adding up

The most useful loop pattern of all is a total. Start it at zero before the loop, and add to it
inside:

File `total/main.byn`:

```python
def main():
    total = 0
    for number in range(1, 101):
        total += number
    print("1 + 2 + ... + 100 =", total)
```

```text
$ baryon run total
1 + 2 + ... + 100 = 5050
```

The `print` stands outside the loop, so it happens once, at the end. Move it four spaces to the
right and it prints a hundred lines. Try it. The place of a line, inside or outside, is part of the
meaning.

The same pattern counts things. Here a decision sits inside a loop:

File `bases/main.byn`:

```python
def main():
    sequence = "ATGCGCTTAGCGGATTACAGCCGTA"
    count = 0
    for letter in sequence:
        if letter == "G" or letter == "C":
            count += 1
    print(f"{count} of {len(sequence)} letters are G or C")
```

```text
$ baryon run bases
13 of 25 letters are G or C
```

`for` works on anything that has parts. A string's parts are its characters, and chapter 8 loops
over lists.

## While: until something changes

Sometimes nobody knows how many rounds are needed. `while` repeats as long as its question is
`True`:

File `doubling/main.byn`:

```python
def main():
    bacteria = 1
    hours = 0
    while bacteria < 1000000:
        bacteria *= 2
        hours += 1
    print(f"More than a million after {hours} hours: {bacteria:,}")
```

```text
$ baryon run doubling
More than a million after 20 hours: 1,048,576
```

The question is asked before every round. Something in the body has to change the answer in the end.
If you forget `bacteria *= 2`, the answer is `True` forever, and the program never stops. It happens
to everyone. Hold the `Ctrl` key and press `C` to stop such a program from the terminal.

> **In Python**
>
> `while` is the same. Python's question may be any value; Baryon's must be `True` or `False`, as
> with `if`.

## Leaving early

`break` leaves the loop at once. `continue` skips the rest of this round and goes on with the next:

File `primes/main.byn`:

```python
def main():
    for n in range(2, 30):
        prime = True
        for divisor in range(2, n):
            if n % divisor == 0:
                prime = False
                break
        if not prime:
            continue
        print(n, end=" ")
    print()
```

```text
$ baryon run primes
2 3 5 7 11 13 17 19 23 29 
```

Here is one loop inside another. For each `n`, the inner loop tries every smaller number as a
divisor. As soon as one divides evenly, `n` is not a prime number and there is no point in looking
further, so `break` ends the inner loop. It ends only the loop it stands in. The outer one goes on.

## Following a loop by hand

When a loop surprises you, act it out. Write the variables on paper as columns and fill in a line
for each round. Or let the program write the table:

File `trace/main.byn`:

```python
def main():
    n = 6
    steps = 0
    while n != 1:
        print(f"round {steps}: n = {n}")
        if n % 2 == 0:
            n = n // 2
        else:
            n = 3 * n + 1
        steps += 1
    print(f"reached 1 after {steps} steps")
```

```text
$ baryon run trace
round 0: n = 6
round 1: n = 3
round 2: n = 10
round 3: n = 5
round 4: n = 16
round 5: n = 8
round 6: n = 4
round 7: n = 2
reached 1 after 8 steps
```

A `print` that is only there to show you what happens is the oldest tool for finding mistakes, and
still one of the best. Take it out when you are done.

This little program has a story. Halve even numbers, and triple odd ones and add 1. Every number
ever tried reaches 1 in the end. Nobody has been able to prove that every number does.

## The variable after the loop

Suppose you want to know, after a loop, where it stopped:

File `last/main.byn`:

```python
def main():
    for day in range(1, 8):
        if day * day > 20:
            break
    print("stopped at day", day)
```

```text
$ baryon check last
error: `day` may not be assigned here
 --> main.byn:5:29
  |
5 |     print("stopped at day", day)
  |                             ^^^ read here
 ::: main.byn:2:16
  |
2 |     for day in range(1, 8):
  |                ----------- not assigned if the loop runs zero times
  = note: give it a value before the branch or loop, or assign it on every path that reaches this read

checked 1 file(s): 1 error(s)
```

The compiler points out that a loop may run zero times, and then `day` never got a value. It does
not work out that this range has seven numbers in it. Give the variable that you want to keep a
value before the loop, and the question of what it means when nothing was found is answered as well:

File `kept/main.byn`:

```python
def main():
    found = 0
    for day in range(1, 8):
        if day * day > 20:
            found = day
            break
    print("stopped at day", found)
```

```text
$ baryon run kept
stopped at day 5
```

> **In Python**
>
> Python runs the first version, and for this range it works. With an empty range it stops at the
> last line with a `NameError`.

## How do I keep the largest value so far?

**Problem.** Of many values, you want the largest and where it was.

**Solution.** Keep the best one you have seen. Replace it when something better comes along:

File `highest/main.byn`:

```python
from math import sin


def main():
    best_hour = 0
    best_height = -1000.0
    for hour in range(24):
        height = 2.0 * sin(0.506 * hour) + 0.5 * sin(0.262 * hour)
        if height > best_height:
            best_height = height
            best_hour = hour
    print(f"high tide at {best_hour}:00, {best_height:.2f} m")
```

```text
$ baryon run highest
high tide at 3:00, 2.35 m
```

**Discussion.** The starting value has to lose against the first real one, so it is far below any
tide. This is a better habit than starting from 0. If every height were negative, 0 would win, and
it was never one of the values.

## How do I ask until the answer makes sense?

**Problem.** The program needs a yes or a no, and will not take anything else.

**Solution.** Loop forever with `while True`, and `break` out when the answer is good:

File `insist/main.byn`:

```python
def main() -> Raises[None, EOFError]:
    answer = ""
    while True:
        answer = input("Start the pump? ").strip().lower()
        if answer in ["yes", "no"]:
            break
        print("Please answer yes or no.")
    print(f"You said {answer}.")
```

Type `perhaps`, and then `yes`:

```text
$ baryon run insist
Start the pump? perhaps
Please answer yes or no.
Start the pump? yes
You said yes.
```

**Discussion.** `while True` looks like a mistake, a loop that never ends. The way out is in the
middle, because that is where the program knows whether to go on. `answer = ""` comes first
because the compiler wants a variable that is read after a loop to have a value before it.

## How do I add up a series until it stops changing?

**Problem.** Mathematics gives you an endless sum, such as `1 + 1/2 + 1/4 + 1/8 + ...`, and you want
its value.

**Solution.** Add terms until they are too small to matter:

File `series/main.byn`:

```python
def main():
    total = 0.0
    term = 1.0
    count = 0
    while term > 1e-12:
        total += term
        term /= 2.0
        count += 1
    print(f"{total:.10f} after {count} terms")
```

```text
$ baryon run series
2.0000000000 after 40 terms
```

**Discussion.** This works when the terms shrink quickly. Some sums shrink so slowly that the small
terms still add up to a lot; `1 + 1/2 + 1/3 + 1/4 + ...` grows without end, although its terms go to
zero. When you use such a loop, print the count too. A count that is far higher than expected is a
warning.

## What you learned

- `for` runs its body once for each item: numbers from `range`, or characters of a string.
- `while` runs its body as long as a question is `True`, and something in the body must change that.
- `break` leaves a loop, and `continue` goes to its next round.
- Totals, counts and "best so far" all start before the loop and change inside it.

## Exercises

1. Print the multiplication table of 7, from `1 x 7 = 7` to `10 x 7 = 70`.
2. You save 200 euros a month and get 0.3% interest each month on what is there. After how many
   months do you have 10000 euros?
3. Print a triangle: one star on the first line, two on the second, up to five. You need a loop in a
   loop.
4. In the prime program, trying divisors up to `n` is wasteful. It is enough to go on while
   `divisor * divisor <= n`. Change the inner loop to a `while` and check that the output is the
   same.
5. For which starting number below 1000 does the halve-or-triple rule take the most steps?

The answers are in [Answers to the exercises](answers-1.md).
