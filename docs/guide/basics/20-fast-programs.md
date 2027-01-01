# 20. Making programs fast

Most programs are fast enough the moment they work. This chapter is for the others. It shows how to
find out what is slow, which three or four things make the greatest difference, and how to put all
the cores of your processor to work.

## First make it right, then measure

Two rules save more time than any trick:

1. **Do not make anything faster before it works.** A fast wrong answer is worthless.
2. **Do not guess what is slow. Measure.** Programmers of thirty years' experience guess wrong all
   the time.

This program adds up a hundred million terms of a famous series. Its sum is pi squared divided by 6:

File `series/main.byn`:

```python
def partial_sum(terms: int) -> f64:
    total = 0.0
    for i in range(terms, 0, -1):
        total += 1.0 / (f64(i) * f64(i))
    return total


def main():
    print(partial_sum(100000000))
```

```text
$ baryon run --release series
1.6449340568482265
```

To time a piece of a program, read the clock before and after:

File `timing/main.byn`:

```python
from time import perf_counter


def partial_sum(terms: int) -> f64:
    total = 0.0
    for i in range(terms, 0, -1):
        total += 1.0 / (f64(i) * f64(i))
    return total


def main():
    start = perf_counter()
    total = partial_sum(100000000)
    seconds = perf_counter() - start
    print(f"sum {total:.6f}")
    print("positive time:", seconds > 0.0)
```

```text
$ baryon run --release timing
sum 1.644934
positive time: True
```

(In your own copy, print `seconds` itself. It is different on every run, so a book cannot promise
it.)

## Turn on the optimizer

`baryon run` builds quickly, for trying things out, and keeps every check in place. With the word
`--release`, the compiler takes longer and makes the program as fast as it can:

```sh
baryon run --release series
baryon build --release series series/program
```

This is the easiest speed you will ever gain, so do it before anything else. On the computer that
this book was written on, the time for the hundred million terms was:

| How the program was made | Seconds |
| --- | --- |
| Python 3.13 | 5.6 |
| Baryon, `baryon build` | 0.71 |
| Baryon, `baryon build --release` | 0.09 |
| Rust, optimized | 0.13 |
| Baryon, `--release`, on four cores (see below) | 0.03 |

One check goes away in a release build. An integer that grows past the largest value (chapter 3) no
longer stops the program but starts again from the far negative end. Checks of list and array
indexes stay. So test your program without `--release`, and use `--release` for the long runs.

> **In Python**
>
> The same function in Python:
>
> ```python
> def partial_sum(terms):
>     total = 0.0
>     for i in range(terms, 0, -1):
>         total += 1.0 / (float(i) * float(i))
>     return total
>
>
> print(partial_sum(1000000))
> ```
>
> ```text
> 1.6449330668487263
> ```
>
> This one runs only a million terms, to be polite. In every round Python looks up what `float`
> means, checks the types of both numbers, makes new objects for the results and throws the old ones
> away. Baryon settled all that once, when it compiled. Python programmers avoid such loops by
> leaving them to NumPy. In Baryon you can write the loop.

## Choose a better way

The largest gains do not come from the compiler. They come from doing less. In chapter 6 you tested
for primes by trying every smaller number. For the number 999,983, which is prime, that is about a
million divisions. But if a number has a divisor, it has one that is not above its square root, so a
thousand divisions are enough:

File `primes/main.byn`:

```python
def steps_plain(n: int) -> int:
    steps = 0
    for divisor in range(2, n):
        steps += 1
        if n % divisor == 0:
            break
    return steps


def steps_smart(n: int) -> int:
    steps = 0
    divisor = 2
    while divisor * divisor <= n:
        steps += 1
        if n % divisor == 0:
            break
        divisor += 1
    return steps


def main():
    print(steps_plain(999983), steps_smart(999983))
```

```text
$ baryon run primes
999981 998
```

A thousand times less work, in any language. When a program is slow, ask how the work *grows*. If
twice the data take twice the time, you are fine. If twice the data take four times the time, there
is a loop in a loop, and that is where to look. Two common cures:

- **Look things up instead of searching for them.** Put what you search in a dictionary (chapter 9).
- **Sort first.** In a sorted list, equal things are neighbors, and the largest gap or the median
  are easy to find.

## Do not make what you do not need

Every new list or array has to be given memory and filled. Inside a loop that runs a million times,
that adds up. Make it once, before the loop, and reuse it. And walk through a table in the order in
which it is stored, row by row, so that the inner loop is over the columns:

File `rows/main.byn`:

```python
def total_brightness(picture: Array[f64, 2]) -> f64:
    rows, columns = picture.shape
    total = 0.0
    for row in range(rows):
        for column in range(columns):
            total += picture[row, column]
    return total


def main():
    print(total_brightness(Array.ones((1000, 2000))))
```

```text
$ baryon run rows
2000000.0
```

The processor fetches memory in small blocks. Going along a row, the next number has already
arrived. Going down a column, every number is in another block, and for a large picture the program
waits most of the time.

> **In Rust**
>
> Everything in this chapter applies to Rust as well, and the two run at about the same speed, since
> both hand the last step to the same tool, LLVM. The difference is in what you write. Rust shows
> you more of the machine. Baryon tries to keep the program close to the formula.

## Use all the cores

Your computer's processor has several *cores*, each able to run a program of its own. An ordinary
loop uses one. Write `prange` instead of `range`, and the rounds of the loop are shared out among
all of them:

File `parallel/main.byn`:

```python
def partial_sum(terms: int) -> f64:
    total = 0.0
    for i in prange(1, terms + 1):
        total += 1.0 / (f64(i) * f64(i))
    return total


def main():
    print(f"{partial_sum(100000000):.12f}")
```

```text
$ baryon run --release parallel
1.644934056848
```

One letter, and the work is done by four or eight cores at once. The compiler sees that `total` is a
sum. It lets every core add up its own share and then adds the shares together, in a fixed order, so
the answer is the same each time.

This works when the rounds do not depend on each other. If one needs the result of the one before,
they cannot run at the same time. In most languages it is up to you to notice, and programs that get
it wrong give answers that change from run to run. Baryon checks:

File `race/main.byn`:

```python
def main():
    n = 1000
    balance = Array.ones(n)
    for month in prange(1, n):
        balance[month] = 1.01 * balance[month - 1]
    print(balance[n - 1])
```

```text
$ baryon check race
error: an iteration of this parallel loop may read an element of `balance` that another iteration writes
 --> main.byn:5:33
  |
5 |         balance[month] = 1.01 * balance[month - 1]
  |                                 ^^^^^^^^^^^^^^^^^^ indexed by `month - 1`, not by the loop variable `month`
 ::: main.byn:4:18
  |
4 |     for month in prange(1, n):
  |                  ------------ iterations run in parallel
  = note: an array the loop writes may be read only at the loop variable's index; read a copy made before the loop instead

checked 1 file(s): 1 error(s)
```

Each month needs the month before, so this loop has to be done in order. Write `range`.

> **In Python**
>
> Python runs one step at a time even on a computer with many cores, unless you start several copies
> of the program or use special libraries. Newer versions can be built to run on all cores, and then
> it is up to you that two of them do not change the same thing at once.

> **In Rust**
>
> Rust is well known for refusing programs in which two cores could change the same value. Here two
> threads want to add to one total:
>
> ```rust
> fn main() {
>     let mut total = 0;
>     let mut first = || total += 1;
>     let mut second = || total += 2;
>     first();
>     second();
>     println!("{total}");
> }
> ```
>
> ```text
> error[E0499]: cannot borrow `total` as mutable more than once at a time
>  --> example.rs:4:22
>   |
> 3 |     let mut first = || total += 1;
>   |                     -- ----- first borrow occurs due to use of `total` in closure
>   |                     |
>   |                     first mutable borrow occurs here
> 4 |     let mut second = || total += 2;
>   |                      ^^ ----- second borrow occurs due to use of `total` in closure
>   |                      |
>   |                      second mutable borrow occurs here
> 5 |     first();
>   |     ----- first borrow later used here
>
> error: aborting due to 1 previous error
>
> For more information about this error, try `rustc --explain E0499`.
> ```
>
> Baryon follows the same principle. Its `prange` is simpler to use, because it covers the one
> pattern that calculations need most.

## How do I make a loop over a table parallel?

**Problem.** Every point of a picture takes a long calculation, and the points do not depend on each
other.

**Solution.** Use `prange` for the outer loop. This program draws the Mandelbrot set, for which each
point is followed through up to 100 steps:

File `mandelbrot/main.byn`:

```python
import byplot as plt


def escape_steps(x: f64, y: f64) -> int:
    """How many steps the point takes to run away, or 100 if it stays."""
    a = 0.0
    b = 0.0
    for step in range(100):
        if a * a + b * b > 4.0:
            return step
        a, b = a * a - b * b + x, 2.0 * a * b + y
    return 100


def main() -> Raises[None, OSError | ValueError]:
    rows = 400
    columns = 600
    picture = Array.zeros((rows, columns))
    for row in prange(rows):
        for column in range(columns):
            x = -2.2 + 3.2 * column / columns
            y = -1.2 + 2.4 * row / rows
            picture[row, column] = float(escape_steps(x, y))
    print("points that stay:", (picture == 100.0).sum())
    ax = plt.axes()
    ax.imshow(picture, cmap="magma", origin="lower", extent=(-2.2, 1.0, -1.2, 1.2))
    ax.savefig("mandelbrot.png")
```

```text
$ baryon run --release mandelbrot
points that stay: 48404
```

![The Mandelbrot set, a pale heart-shaped figure with round buds, on a dark background](images/mandelbrot.png)

**Discussion.** Every core works on rows of its own. Parallelize the outer loop, not the inner one:
handing out work costs a little time, so the pieces should be large.

## How do I find the slow part?

**Problem.** The program takes a minute, and you do not know where.

**Solution.** Time the parts, beginning with the largest:

File `parts/main.byn`:

```python
from time import perf_counter


def prepare(n: int) -> Array[f64, 1]:
    return Array.linspace(0.0, 1.0, n)


def work(values: Array[f64, 1]) -> f64:
    total = 0.0
    for value in values:
        total += value ** 1.5
    return total


def main():
    start = perf_counter()
    values = prepare(1000000)
    prepared = perf_counter()
    result = work(values)
    done = perf_counter()
    print(f"{result:.3f}")
    slowest = "work" if done - prepared > prepared - start else "prepare"
    print("the slowest part is:", slowest)
```

```text
$ baryon run --release parts
400000.100
the slowest part is: work
```

**Discussion.** If one part takes 95% of the time, work on that part and leave the others alone.
Making the remaining 5% twice as fast would gain you next to nothing. Then measure again, because
the slowest part is now a different one.

## How do I see why a loop is slow?

**Problem.** You have found the slow part. It is one small loop, and you cannot see what is wrong
with it.

**Solution.** Ask the compiler. Add `--remarks` to `baryon build --release`, and it says how each
loop of your program runs:

File `average/main.byn`:

```python
def average(values: Array[f64, 1]) -> f64:
    total = 0.0
    for i in range(len(values)):
        total += values[i]
    return total / len(values)


def main():
    print(f"{average(Array.linspace(0.0, 1.0, 2001)):.6f}")
```

```text
$ baryon build --release --remarks average average/program
main.byn:3: this loop runs 2 elements at a time, but adds to `total` in order, one after another
  = note: `simd(range(...))` adds in eight sums side by side, up to four times as fast; the last digits may differ
built average/program from 1 file(s)
```

A processor can add two numbers to two others in one step. Here it reads the values in pairs, but
then adds them to `total` one after another, because you wrote them in that order and the last
digits of a sum depend on it. Most sums do not need that order. The word `simd` says so:

File `average/main.byn`:

```python
def average(values: Array[f64, 1]) -> f64:
    total = 0.0
    for i in simd(range(len(values))):
        total += values[i]
    return total / len(values)


def main():
    print(f"{average(Array.linspace(0.0, 1.0, 2001)):.6f}")
```

```text
$ baryon build --release --remarks average average/program
main.byn:3: this loop adds to `total` in eight sums side by side
built average/program from 1 file(s)
```

```text
$ ./average/program
0.500000
```

On the computer that this book was written on, the loop now takes 0.24 millionths of a second where
it took 1.0.

**Discussion.** Each line names a loop by the line it starts on. A reason after "because" is
certain: when the compiler does not know one, it gives none. Not every loop can be made faster, and
most need not be. So measure first, and read only the lines of the loop that takes the time.
[Why a loop is slow](../../reference/remarks.md) lists everything that the compiler may say, and
what helps.

## What you learned

- Make it right first. Then measure, and work on the slowest part only.
- `--release` turns the optimizer on.
- `--remarks` makes `baryon build --release` say how each loop runs, and why.
- A better method beats a faster computer.
- `prange` spreads a loop over all cores, and the compiler refuses loops for which that would go
  wrong.
