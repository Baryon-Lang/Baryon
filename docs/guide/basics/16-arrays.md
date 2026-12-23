# 16. Arrays

A list is good for a handful of things of any kind. For numbers in bulk, such as an hour of sound, a
picture, or a map of temperatures, there is something better. An *array* holds numbers only, and it
can calculate with all of them at once.

## Arithmetic on everything

File `fuel/main.byn`:

```python
def main():
    kilometers = Array([412.0, 388.0, 405.0, 220.0])
    liters = Array([28.1, 24.9, 27.0, 15.2])
    per_hundred = 100.0 * liters / kilometers
    print(per_hundred)
    print("average:", per_hundred.mean())
    print("worst:", per_hundred.max())
```

```text
$ baryon run fuel
[6.82038835 6.41752577 6.66666667 6.90909091]
average: 6.703417924617004
worst: 6.909090909090909
```

`Array([...])` makes an array from a list. `liters / kilometers` divides the first by the first, the
second by the second, and so on, and `100.0 *` multiplies each. No loop is written, and the line
reads like the formula.

> **In Python**
>
> Python's own lists cannot do this. Arrays come with a library, NumPy, that nearly every scientist
> who uses Python has installed. Baryon's arrays use NumPy's names and give NumPy's results:
>
> ```python
> import numpy as np
>
> kilometers = np.array([412.0, 388.0, 405.0, 220.0])
> liters = np.array([28.1, 24.9, 27.0, 15.2])
> print(100.0 * liters / kilometers)
> print([412.0, 388.0] * 2)
> ```
>
> ```text
> [6.82038835 6.41752577 6.66666667 6.90909091]
> [412.0, 388.0, 412.0, 388.0]
> ```
>
> The last line shows what a Python list makes of `* 2`: it repeats itself.

## Making arrays

File `making/main.byn`:

```python
def main():
    print(Array.zeros(4))
    print(Array.ones(3))
    print(Array.arange(0.0, 1.0, 0.25))
    print(Array.linspace(0.0, 1.0, 5))

    squares = Array.zeros(6)
    for i in range(len(squares)):
        squares[i] = f64(i * i)
    print(squares)
```

```text
$ baryon run making
[0. 0. 0. 0.]
[1. 1. 1.]
[0.   0.25 0.5  0.75]
[0.   0.25 0.5  0.75 1.  ]
[ 0.  1.  4.  9. 16. 25.]
```

`Array.zeros(n)` gives `n` zeros, to be filled in. `arange` counts up in steps and stops before the
end, like `range`. `linspace` gives you a number of points spread evenly, both ends included. An
array has a fixed length. It does not grow, and has no `append`. If you do not know the length in
advance, collect into a list, and turn it into an array at the end with `Array(values)`.

## Functions of whole arrays

The functions from `math` take arrays too, and arrays have methods that boil many numbers down to
one:

File `sound/main.byn`:

```python
from math import pi, sin, sqrt


def main():
    time = Array.linspace(0.0, 1.0, 1000)
    wave = 0.8 * sin(2.0 * pi * 5.0 * time)
    print(f"from {wave.min():.3f} to {wave.max():.3f}")
    print(f"mean {wave.mean():.3f}")
    print(f"loudness {sqrt((wave * wave).mean()):.3f}")
```

```text
$ baryon run sound
from -0.800 to 0.800
mean 0.000
loudness 0.565
```

One line made a thousand points of a wave that swings five times a second. The methods you will use
most are `sum`, `mean`, `min`, `max`, `std` (how far the values spread, chapter 17), `argmin` and
`argmax`, which give the *position* of the smallest and the largest.

## Picking out parts

Indexes and slices work as with lists. A comparison gives an array of `True` and `False`, and with
that you can pick out the values where it is `True`:

File `picking/main.byn`:

```python
def main():
    rain = Array([0.0, 4.2, 0.0, 11.5, 2.3, 0.0, 7.7])
    print(rain[1:4])
    print(rain > 2.0)
    print(rain[rain > 2.0])
    print("wet days:", (rain > 0.0).sum())
    rain[rain > 10.0] = 10.0
    print(rain)
```

```text
$ baryon run picking
[ 4.2  0.  11.5]
[False  True False  True  True False  True]
[ 4.2 11.5  2.3  7.7]
wet days: 4
[ 0.   4.2  0.  10.   2.3  0.   7.7]
```

An array of `True` and `False` used this way is called a *mask*. Adding up a mask counts the
`True`s. The next to last line changes only the places where the mask is `True`.

To combine two masks, use `&` for and, `|` for or, with each comparison in brackets:
`rain[(rain > 1.0) & (rain < 5.0)]`.

## Tables of numbers

An array can have rows and columns:

File `grid/main.byn`:

```python
def main():
    scores = Array([[7.0, 9.0, 8.0], [6.0, 5.0, 10.0]])
    print(scores)
    print(scores.shape)
    print("second row, third column:", scores[1, 2])
    print("first row:", scores[0, :])
    print("average of each row:", scores.mean(axis=1))
    print("best of each column:", scores.max(axis=0))
```

```text
$ baryon run grid
[[ 7.  9.  8.]
 [ 6.  5. 10.]]
(2, 3)
second row, third column: 10.0
first row: [7. 9. 8.]
average of each row: [8. 7.]
best of each column: [ 7.  9. 10.]
```

`scores[1, 2]` takes the row first and then the column, both counted from 0. A lone `:` means "all
of them". `axis=1` works along the rows and leaves one number for each row, and `axis=0` works down
the columns.

The type of `scores` is `Array[f64, 2]`: numbers of type `f64`, in 2 directions. Three directions
work as well, for a stack of pictures or a block of air. The number of directions is called the
*rank*.

A picture is a table of brightness, and so arrays are what you use for pictures. Here is a very
small one, with a soft spot of light in the middle, drawn with letters:

File `spot/main.byn`:

```python
from math import exp


def main():
    picture = Array.zeros((9, 17))
    for row in range(9):
        for column in range(17):
            down = f64(row) - 4.0
            across = (f64(column) - 8.0) / 2.0
            picture[row, column] = exp(-(down * down + across * across) / 5.0)
    shades = " .:-=+*#%@"
    for row in range(9):
        line = ""
        for column in range(17):
            line += shades[int(9.0 * picture[row, column])]
        print(line)
```

```text
$ baryon run spot
                 
      .....      
   ..:--=--:..   
  .:-=*###*=-:.  
  .:=+#%@%#+=:.  
  .:-=*###*=-:.  
   ..:--=--:..   
      .....      
                 
```

## A shape for a shape

When two arrays meet in a calculation, their shapes have to fit:

File `misfit/main.byn`:

```python
def main():
    a = Array([1.0, 2.0, 3.0])
    b = Array([1.0, 2.0])
    print(a + b)
```

```text
$ baryon run misfit
panic: array lengths differ in dimension 0: 3 and 2
  --> main.byn:4:11
backtrace, most recent call last:
  ...
```

A single number fits everything. So does a row, if it is as long as the rows of the table: it is
used for each row in turn. That makes it easy to do something to every column:

File `columns/main.byn`:

```python
def main():
    scores = Array([[7.0, 9.0, 8.0], [6.0, 5.0, 10.0]])
    print(scores - scores.mean(axis=0))
    weights = Array([0.5, 0.25, 0.25])
    print(scores * weights)
    print(scores @ weights)
```

```text
$ baryon run columns
[[ 0.5  2.  -1. ]
 [-0.5 -2.   1. ]]
[[3.5  2.25 2.  ]
 [3.   1.25 2.5 ]]
[7.75 6.75]
```

This is called *broadcasting*. `@` multiplies each row by the weights and adds up, which gives one
weighted total per row. Mathematicians know it as the matrix product.

## Arrays and owners

Arrays follow the rules of chapter 11. `b = a` moves, `b = a.copy()` copies, a function borrows, and
`InOut` lets it make changes:

File `smooth/main.byn`:

```python
def smooth(values: InOut[Array[f64, 1]]):
    """Replaces each inner value by the average of itself and its neighbors."""
    before = values.copy()
    for i in range(1, len(values) - 1):
        values[i] = (before[i - 1] + before[i] + before[i + 1]) / 3.0


def main():
    signal = Array([0.0, 0.0, 9.0, 0.0, 0.0, 3.0, 0.0])
    smooth(signal)
    print(signal)
```

```text
$ baryon run smooth
[0. 3. 3. 3. 1. 1. 0.]
```

Why the copy? Without it, the loop would read neighbors that it has already changed. When you
calculate new values from old ones, keep the two apart.

> **In Python**
>
> A slice of a NumPy array is a *view*, a window onto the same numbers. Keep one under a name, and a
> change to it changes the original:
>
> ```python
> import numpy as np
>
> signal = np.array([1.0, 2.0, 3.0, 4.0])
> start = signal[:2]
> start[0] = 100.0
> print(signal)
> ```
>
> ```text
> [100.   2.   3.   4.]
> ```
>
> Baryon's slices are views too, because views are fast, but you cannot keep one under a name. The
> compiler tells you to write `signal[:2].copy()`, so the question of who sees the change does not
> come up.

> **In Rust**
>
> Rust allows a view to have a name, and then watches both names. While `start` may change the
> numbers, `signal` cannot be touched:
>
> ```rust
> fn main() {
>     let mut signal = vec![1.0, 2.0, 3.0, 4.0];
>     let start = &mut signal[..2];
>     println!("{signal:?}");
>     start[0] = 100.0;
> }
> ```
>
> ```text
> error[E0502]: cannot borrow `signal` as immutable because it is also borrowed as mutable
>  --> example.rs:4:16
>   |
> 3 |     let start = &mut signal[..2];
>   |                      ------ mutable borrow occurs here
> 4 |     println!("{signal:?}");
>   |                ^^^^^^ immutable borrow occurs here
> 5 |     start[0] = 100.0;
>   |     -------- mutable borrow later used here
>
> error: aborting due to 1 previous error
>
> For more information about this error, try `rustc --explain E0502`.
> ```

## How do I find where something happens?

**Problem.** You have a series of measurements and want the time of the largest.

**Solution.** `argmax` gives its position, which you use in the other array:

File `peak/main.byn`:

```python
from math import exp


def main():
    time = Array.linspace(0.0, 10.0, 101)
    dose = time * exp(-0.4 * time)
    top = dose.argmax()
    print(f"highest at {time[top]:.1f} hours: {dose[top]:.3f}")
```

```text
$ baryon run peak
highest at 2.5 hours: 0.920
```

**Discussion.** Mathematics says the top is at 2.5 hours, exactly 1 divided by 0.4. The answer from
the array can only be as fine as the steps of `time`.

## How do I add up as I go?

**Problem.** From the rain of each day you want the total so far.

**Solution.** `cumsum`, the *cumulative sum*:

File `sofar/main.byn`:

```python
def main():
    rain = Array([0.0, 4.2, 0.0, 11.5, 2.3])
    print(rain.cumsum())
    print((rain[1:] - rain[:-1]))
```

```text
$ baryon run sofar
[ 0.   4.2  4.2 15.7 18. ]
[ 4.2 -4.2 11.5 -9.2]
```

**Discussion.** The last line does the reverse kind of thing: the change from each day to the next.
It takes everything but the first, minus everything but the last. The trick of shifting an array
against itself is worth remembering.

## How do I solve several equations at once?

**Problem.** Two coffees and one cake cost 9.10, one coffee and three cakes cost 13.30. What does
each cost?

**Solution.** Write the numbers as a table and let `linalg.solve` do the rest:

File `coffee/main.byn`:

```python
import linalg
from linalg import LinAlgError


def main() -> Raises[None, LinAlgError]:
    amounts = Array([[2.0, 1.0], [1.0, 3.0]])
    totals = Array([9.10, 13.30])
    prices = linalg.solve(amounts, totals)
    print(f"coffee {prices[0]:.2f}, cake {prices[1]:.2f}")
```

```text
$ baryon run coffee
coffee 2.80, cake 3.50
```

**Discussion.** The same call solves a thousand equations for a thousand unknowns. It fails with a
`LinAlgError` if the equations do not settle the answer, for example if the second is just twice the
first.

## What you learned

- An array holds numbers of one type, in one or more directions, and does arithmetic on all of them
  at once.
- Masks pick out values. `sum`, `mean`, `max` and `argmax` boil them down, along an `axis` if you
  like.
- Shapes must fit; a mismatch is a panic.
- Arrays have owners, as lists do, and a slice has to be copied to be kept.

## Exercises

1. Make an array of the 24 hours and calculate a temperature for each,
   `15 + 7 * sin(pi * (hour - 9) / 12)`. When is it warmest?
2. Given a table of 3 students and 4 exams, print the average of each student and the hardest exam.
3. Count how many of the numbers `sin(1)`, `sin(2)`, ..., `sin(1000)` are above 0.5.
4. Write a function that scales an array so that its smallest value becomes 0 and its largest 1.

The answers are in [Answers to the exercises](answers-4.md).
