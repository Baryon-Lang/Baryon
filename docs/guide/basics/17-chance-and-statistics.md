# 17. Chance and statistics

Computers are good at rolling dice, very many times and very fast. In this chapter you use that to
answer questions that are hard to calculate, and you learn to describe a heap of numbers with a few.

## Random numbers

File `dice/main.byn`:

```python
from random import Philox


def roll(generator: InOut[Philox]) -> int:
    """A die: a whole number from 1 to 6."""
    return 1 + int(6.0 * generator.uniform())


def main():
    generator = Philox(2026)
    for turn in range(10):
        print(roll(generator), end=" ")
    print()
```

```text
$ baryon run dice
3 3 1 6 4 5 1 3 5 2 
```

`Philox` is a *generator* of random numbers. Its method `uniform` gives a float from 0 up to 1, but
never quite 1, and every value in between is equally likely. Multiplying by 6 and cutting off the
decimals gives a whole number from 0 to 5.

The generator remembers where it is, and each number moves it along. That is a change, so the
function that rolls takes it as `InOut`.

The number `2026` is the *seed*, the place where the generator starts. Run the program again and you
get the same rolls. That sounds wrong for random numbers, and it is just what you want: a program
that gives a strange answer will give it again, and you can find out why. For different rolls, use a
different seed.

> **In Python**
>
> Python's own `random` module keeps one hidden generator for the whole program, and starts it
> somewhere new each time. NumPy makes you create one, as here, and the same generator gives the
> same numbers in both languages:
>
> ```python
> import numpy as np
>
> generator = np.random.Generator(np.random.Philox(key=2026))
> print([1 + int(6.0 * generator.random()) for turn in range(10)])
> ```
>
> ```text
> [3, 3, 1, 6, 4, 5, 1, 3, 5, 2]
> ```

## Answering a question by trying

What is the chance that two dice add up to 9 or more? You could count the cases on paper. Or you
could throw the dice a million times:

File `nine/main.byn`:

```python
from random import Philox


def roll(generator: InOut[Philox]) -> int:
    return 1 + int(6.0 * generator.uniform())


def main():
    generator = Philox(1)
    trials = 1000000
    hits = 0
    for trial in range(trials):
        first = roll(generator)
        second = roll(generator)
        if first + second >= 9:
            hits += 1
    print(f"about {hits / trials:.4f}")
    print(f"exactly {10 / 36:.4f}")
```

```text
$ baryon run nine
about 0.2778
exactly 0.2778
```

Here we know the exact answer, which is a good way to check the method. Then change the question to
one that nobody wants to work out on paper, such as five dice of which the best three count, and
only the middle of the loop changes.

This way of calculating is called the *Monte Carlo method*, after the casino. How good is the
answer? The error shrinks with the *square root* of the number of trials. A hundred times more
trials gives one more correct digit.

## The birthday question

How many people must be in a room before it is likely that two of them share a birthday?

File `birthdays/main.byn`:

```python
from random import Philox


def shared(people: int, generator: InOut[Philox]) -> bool:
    """Whether two of `people` random birthdays are the same."""
    taken = [False for day in range(365)]
    for person in range(people):
        day = int(365.0 * generator.uniform())
        if taken[day]:
            return True
        taken[day] = True
    return False


def main():
    generator = Philox(7)
    trials = 20000
    for people in [10, 20, 23, 30, 50]:
        hits = 0
        for trial in range(trials):
            if shared(people, generator):
                hits += 1
        print(f"{people} people: {100.0 * hits / trials:.0f}%")
```

```text
$ baryon run birthdays
10 people: 11%
20 people: 41%
23 people: 50%
30 people: 70%
50 people: 97%
```

Twenty-three people are enough for an even chance. Most people guess far too high. A simulation is a
good referee when your feeling and a formula disagree.

## Describing many numbers with a few

Suppose twenty people were asked how many minutes they travel to work:

File `commute/main.byn`:

```python
from stats import median, percentile


def main():
    minutes = Array([
        12.0, 15.0, 18.0, 20.0, 22.0, 22.0, 25.0, 25.0, 27.0, 30.0,
        30.0, 32.0, 35.0, 35.0, 38.0, 40.0, 45.0, 50.0, 65.0, 180.0,
    ])
    print(f"mean {minutes.mean():.1f}")
    print(f"median {median(minutes):.1f}")
    print(f"spread {minutes.std():.1f}")
    print(f"nine in ten need less than {percentile(minutes, 90.0):.1f}")
```

```text
$ baryon run commute
mean 38.3
median 30.0
spread 34.8
nine in ten need less than 51.5
```

- The **mean** is the sum divided by the count, the everyday "average".
- The **median** is the one in the middle after sorting. Half need less and half need more.
- The **standard deviation**, `std`, says how far a typical value is from the mean.
- A **percentile** is the value that a given share of them stay below.

Look at the mean and the median. They differ because one person travels for three hours. That one
value pulls the mean up and does nothing to the median. When the two are far apart, look at the
data: there is either a mistake in it or a story.

> **In Python**
>
> The names are NumPy's, and so are the results, to the last digit: `minutes.mean()`,
> `np.median(minutes)`.

## Counting into bins

To see how values are spread out, count how many fall into each of a row of equal ranges. The result
is a *histogram*:

File `spread/main.byn`:

```python
from random import Philox
from stats import histogram


def main():
    generator = Philox(3)
    totals = Array.zeros(2000)
    for i in range(len(totals)):
        for throw in range(12):
            totals[i] += generator.uniform()
    counts, edges = histogram(totals, 12)
    for k in range(len(counts)):
        bar = ""
        for mark in range(counts[k] // 10):
            bar += "#"
        print(f"{edges[k]:5.2f} {bar}")
    print(f"mean {totals.mean():.3f}, std {totals.std():.3f}")
```

```text
$ baryon run spread
 2.51 
 3.12 #
 3.73 ######
 4.34 ####################
 4.95 ####################################
 5.56 ###############################################
 6.17 ############################################
 6.78 ############################
 7.39 ##########
 8.00 ####
 8.61 
 9.22 
mean 6.017, std 0.977
```

Each of the 2000 numbers is the sum of twelve random ones. Although every number from 0 to 1 is
equally likely, their sums crowd in the middle, in the shape of a bell. It is called the *normal
distribution*, and it turns up wherever many small chances add up: the heights of people, the errors
of measurements, the noise in a photograph.

## How sure is an average?

You measured something ten times and took the mean. How far may it be from the truth? The usual
answer divides the standard deviation by the square root of the number of measurements:

File `error/main.byn`:

```python
from math import sqrt


def main():
    g = Array([9.79, 9.83, 9.81, 9.80, 9.84, 9.78, 9.82, 9.81, 9.79, 9.83])
    n = f64(len(g))
    mean = g.mean()
    spread = sqrt(((g - mean) ** 2).sum() / (n - 1.0))
    print(f"g = {mean:.3f} +- {spread / sqrt(n):.3f} m/s2")
```

```text
$ baryon run error
g = 9.810 +- 0.006 m/s2
```

Always give an uncertainty with a measured result. "9.81" and "9.81, give or take 0.5" are different
pieces of news. The division by `n - 1` instead of `n` makes up for the fact that the mean was
calculated from the same ten numbers.

## How do I shuffle a list?

**Problem.** Put cards, or test subjects, into random order.

**Solution.** Go through the list from the end, and swap each item with a random one that is not
behind it:

File `shuffle/main.byn`:

```python
from random import Philox


def shuffle(items: InOut[list[str]], generator: InOut[Philox]):
    for i in range(len(items) - 1, 0, -1):
        j = int(f64(i + 1) * generator.uniform())
        items[i], items[j] = items[j].copy(), items[i].copy()


def main():
    generator = Philox(5)
    cards = "ace king queen jack ten nine".split()
    shuffle(cards, generator)
    print(cards)
```

```text
$ baryon run shuffle
['nine', 'jack', 'king', 'ace', 'queen', 'ten']
```

**Discussion.** This recipe is known as the Fisher-Yates shuffle. Every order comes out equally
often. More obvious ways, such as swapping random pairs for a while, do not have that property.

## How do I find out whether two things go together?

**Problem.** Do taller people have larger feet? You have both numbers for a group.

**Solution.** The *correlation coefficient* is 1 when they rise together perfectly, 0 when they have
nothing to do with each other, and -1 when one falls as the other rises:

File `feet/main.byn`:

```python
from stats import corrcoef


def main():
    height = Array([158.0, 163.0, 167.0, 171.0, 175.0, 180.0, 186.0])
    foot = Array([23.1, 24.0, 24.2, 25.5, 25.9, 27.3, 28.0])
    together = corrcoef(height, foot)
    print(f"{together[0, 1]:.3f}")
```

```text
$ baryon run feet
0.991
```

**Discussion.** `corrcoef` gives a small table, in which `[0, 1]` is the first against the second.
Draw the points as well, as the next chapter shows; one number can hide a lot. And remember that two
things can go together without one causing the other. Ice cream and sunburn do.

## What you learned

- A generator with a seed gives random numbers that you can repeat.
- To estimate a chance, simulate it many times and count.
- Mean, median, standard deviation and percentiles describe a heap of numbers.
- Give your averages an uncertainty.

## Exercises

1. Throw darts at a square: two random numbers `x` and `y`. The share with `x * x + y * y < 1` is a
   quarter of pi. Estimate pi.
2. A walker takes 100 steps, each left or right at random. How far from the start does the walker
   end up on average?
3. You open boxes of cereal, each with one of six toys. How many boxes until you have all six, on
   average?
4. Remove the largest value from the commute times and compare the mean and the median again.

The answers are in [Answers to the exercises](answers-4.md).
