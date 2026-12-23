# Answers to the exercises, part 4

## Chapter 16

**1.** `argmax` gives the position, and here the position is the hour:

File `ex16_1/main.byn`:

```python
from math import pi, sin


def main():
    hours = Array.arange(0.0, 24.0, 1.0)
    celsius = 15.0 + 7.0 * sin(pi * (hours - 9.0) / 12.0)
    print("warmest at", celsius.argmax(), "o'clock:", celsius.max())
```

```text
$ baryon run ex16_1
warmest at 15 o'clock: 22.0
```

**2.** Students are rows, and exams are columns. The hardest exam has the lowest average:

File `ex16_2/main.byn`:

```python
def main():
    scores = Array([[7.0, 9.0, 5.0, 8.0], [6.0, 7.0, 4.0, 9.0], [8.0, 8.0, 6.0, 7.0]])
    print("students:", scores.mean(axis=1))
    print("hardest exam: number", scores.mean(axis=0).argmin() + 1)
```

```text
$ baryon run ex16_2
students: [7.25 6.5  7.25]
hardest exam: number 3
```

**3.** Add up a mask:

File `ex16_3/main.byn`:

```python
from math import sin


def main():
    numbers = Array.arange(1.0, 1001.0, 1.0)
    print((sin(numbers) > 0.5).sum())
```

```text
$ baryon run ex16_3
332
```

A third of 1000 is no accident: a sine is above one half for a third of its turn.

**4.** Move the smallest to 0, and then divide by the size of the range:

File `ex16_4/main.byn`:

```python
def rescaled(values: Array[f64, 1]) -> Array[f64, 1]:
    low = values.min()
    return (values - low) / (values.max() - low)


def main():
    print(rescaled(Array([10.0, 15.0, 30.0])))
```

```text
$ baryon run ex16_4
[0.   0.25 1.  ]
```

If all values are equal, this divides zero by zero, and every result is NaN. Whether that is what
you want is worth a line in the docstring.

## Chapter 17

**1.** Four times the share that lands inside:

File `ex17_1/main.byn`:

```python
from random import Philox


def main():
    generator = Philox(11)
    trials = 1000000
    inside = 0
    for trial in range(trials):
        x = generator.uniform()
        y = generator.uniform()
        if x * x + y * y < 1.0:
            inside += 1
    print(f"{4.0 * inside / trials:.3f}")
```

```text
$ baryon run ex17_1
3.141
```

**2.** One walk in a loop, many walks in another:

File `ex17_2/main.byn`:

```python
from random import Philox


def main():
    generator = Philox(12)
    walks = 20000
    total = 0
    for walk in range(walks):
        place = 0
        for step in range(100):
            place += 1 if generator.uniform() < 0.5 else -1
        total += abs(place)
    print(f"{total / walks:.1f} steps away")
```

```text
$ baryon run ex17_2
8.0 steps away
```

A hundred steps bring you only about eight away. Four times as many steps would take you twice as
far.

**3.** Keep opening boxes while a toy is missing:

File `ex17_3/main.byn`:

```python
from random import Philox


def main():
    generator = Philox(13)
    trials = 20000
    boxes = 0
    for trial in range(trials):
        have = [False for toy in range(6)]
        missing = 6
        while missing > 0:
            boxes += 1
            toy = int(6.0 * generator.uniform())
            if not have[toy]:
                have[toy] = True
                missing -= 1
    print(f"{boxes / trials:.1f} boxes")
```

```text
$ baryon run ex17_3
14.7 boxes
```

**4.** A mask leaves out the largest:

File `ex17_4/main.byn`:

```python
from stats import median


def main():
    minutes = Array([
        12.0, 15.0, 18.0, 20.0, 22.0, 22.0, 25.0, 25.0, 27.0, 30.0,
        30.0, 32.0, 35.0, 35.0, 38.0, 40.0, 45.0, 50.0, 65.0, 180.0,
    ])
    rest = minutes[minutes < minutes.max()]
    print(f"mean {minutes.mean():.1f}, then {rest.mean():.1f}")
    print(f"median {median(minutes):.1f}, then {median(rest):.1f}")
```

```text
$ baryon run ex17_4
mean 38.3, then 30.8
median 30.0, then 30.0
```

One person out of twenty moves the mean by more than seven minutes and leaves the median where it
was.

## Chapter 18

**1.** Two calls of `plot` on the same axes:

File `ex18_1/main.byn`:

```python
from math import cos, pi, sin
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    angle = Array.linspace(0.0, 2.0 * pi, 200)
    ax = plt.axes()
    ax.plot(angle, sin(angle), label="sine")
    ax.plot(angle, cos(angle), label="cosine")
    ax.set_xlabel("angle (radians)")
    ax.legend()
    ax.savefig("waves.svg")
```

```text
$ baryon run ex18_1
```

**2.** `ax.hist(minutes, bins=6)`, with the array from chapter 17. The traveler of three hours
stands alone at the far right.

**3.** The ball lands when `20 * t` equals `4.9 * t * t`, after `20 / 4.9` seconds:

File `ex18_3/main.byn`:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    time = Array.linspace(0.0, 20.0 / 4.9, 100)
    height = 20.0 * time - 4.9 * time * time
    ax = plt.axes()
    ax.plot(time, height)
    ax.set_xlabel("time (s)")
    ax.set_ylabel("height (m)")
    ax.savefig("ball.svg")
    print(f"highest point: {height.max():.1f} m")
```

```text
$ baryon run ex18_3
highest point: 20.4 m
```

**4.** The shape is a saddle, or a mountain pass:

File `ex18_4/main.byn`:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    z = Array.zeros((101, 101))
    for row in range(101):
        for column in range(101):
            x = -1.0 + 0.02 * column
            y = -1.0 + 0.02 * row
            z[row, column] = x * x - y * y
    ax = plt.axes()
    ax.imshow(z, origin="lower", extent=(-1.0, 1.0, -1.0, 1.0))
    ax.colorbar(label="height")
    ax.savefig("saddle.png")
    print(z[50, 50], z[50, 100], z[100, 50])
```

```text
$ baryon run ex18_4
0.0 1.0 -1.0
```

## Chapter 19

**1 and 2.** One table answers both:

File `ex19_1/main.byn`:

```python
class City(Struct):
    name: str
    country: str
    people: int


def main():
    cities: DataFrame[City] = DataFrame({
        "name": Array(["Lyon", "Paris", "Oslo", "Milan", "Rome"]),
        "country": Array(["France", "France", "Norway", "Italy", "Italy"]),
        "people": Array([520000, 2100000, 710000, 1370000, 2750000]),
    })
    print(cities[cities.people > 1000000].sort_values("people", ascending=False))
    print(cities.groupby("country").agg(people=("people", "sum")))
```

```text
$ baryon run ex19_1
    name country   people
0   Rome   Italy  2750000
1  Paris  France  2100000
2  Milan   Italy  1370000
  country   people
0  France  2620000
1   Italy  4120000
2  Norway   710000
```

**3 and 4.** Dividing a column with gaps leaves the gaps alone:

File `loans.csv`:

```text
name,group,book,days
Mia,5a,Matilda,12
Ali,5b,Momo,21
Zoe,5a,Holes,9
Ben,6a,Matilda,30
Lea,6a,Momo,
Tom,5b,Holes,14
Eva,6a,Holes,7
```

File `ex19_3/main.byn`:

```python
class Loan(Struct):
    name: str
    group: str
    book: str
    days: f64 | None


def main() -> Raises[None, OSError | ValueError]:
    loans: DataFrame[Loan] = DataFrame.read_csv("loans.csv")
    by_class = loans.groupby("group").agg(average=("days", "mean"))
    print(by_class.sort_values("average", ascending=False))
    with_weeks = loans.assign(weeks=loans.days / 7.0)
    with_weeks.to_csv("weeks.csv")
    with open("weeks.csv") as file:
        for line in file:
            print(line, end="")
```

```text
$ baryon run ex19_3
  group  average
0    6a     18.5
1    5b     17.5
2    5a     10.5
name,group,book,days,weeks
Mia,5a,Matilda,12.0,1.7142857142857142
Ali,5b,Momo,21.0,3.0
Zoe,5a,Holes,9.0,1.2857142857142858
Ben,6a,Matilda,30.0,4.285714285714286
Lea,6a,Momo,,
Tom,5b,Holes,14.0,2.0
Eva,6a,Holes,7.0,1.0
```

## Chapter 20

**1.** Put `perf_counter()` before and after the loop, as the chapter shows. Expect the release
build to be several times faster.

**2.** Each number is tested by itself, so the outer loop can be a `prange`, with the count as its
sum:

File `ex20_2/main.byn`:

```python
def is_prime(n: int) -> bool:
    if n < 2:
        return False
    divisor = 2
    while divisor * divisor <= n:
        if n % divisor == 0:
            return False
        divisor += 1
    return True


def main():
    count = 0
    for n in prange(200000):
        if is_prime(n):
            count += 1
    print(count)
```

```text
$ baryon run --release ex20_2
17984
```

**3.** With `n` people there are `n * (n - 1) / 2` pairs. Twice as many people make about four times
as many pairs. The version with a list of taken days looks at each person once, so twice the people
take twice the time.

## Chapter 21

**1.** Take the line with Jupiter out of the file and run the program again. The Earth's year stays
the same to three digits. Jupiter weighs a thousandth of the Sun and is far away.

**2.** At 4 the Earth is too slow to stay outside. It falls toward the Sun, passes it closely, and
climbs out again, on a long narrow path. A whole turn now takes less than half a year: the table
shows 0.482. With `--steps 10000`, ten times as many, it shows 0.481, so the answer holds. When more
steps change the answer a lot, the first answer was wrong.

**3.** Add a field to `Options`, `without: str = ""`, give it a note, and skip that name in
`read_bodies`: `if table.name[i] == without: continue`. Pass `options.without` to the function as a
second argument.

**4.** Inside the loop over the steps, when `now % 100 == 0`, print `now * dt` and
`(bodies[4].position - bodies[3].position).length()`. All planets start on the same side of the Sun,
so the two are close at the start, and then again after a little more than two years, when the Earth
has caught up with Mars.
