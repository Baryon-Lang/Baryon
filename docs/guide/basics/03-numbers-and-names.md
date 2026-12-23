# 3. Numbers and names

Programs earn their keep by calculating. This chapter covers the two kinds of number, the
arithmetic you can do with them, and how to give values names and change them.

## Arithmetic

File `arithmetic/main.byn`:

```python
def main():
    print(7 + 2)
    print(7 - 2)
    print(7 * 2)
    print(7 / 2)
    print(7 // 2)
    print(7 % 2)
    print(7 ** 2)
```

```text
$ baryon run arithmetic
9
5
14
3.5
3
1
49
```

The first four are the ones from school, with `*` for times and `/` for divided by. The others are
worth knowing:

| Sign | Name | What `7 ? 2` asks |
| --- | --- | --- |
| `//` | whole division | How many whole 2s fit in 7? Three. |
| `%` | remainder | What is left over after that? One. |
| `**` | power | What is `7 * 7`, two sevens multiplied? 49. |

Whole division and remainder belong together. 200 minutes is `200 // 60`, 3 hours, and `200 % 60`,
20 minutes.

When a line has several signs, multiplying and dividing come before adding and subtracting, as in
mathematics, and powers come before both. Round brackets change the order:

File `order/main.byn`:

```python
def main():
    print(2 + 3 * 4)
    print((2 + 3) * 4)
    print(2 * 3 ** 2)
```

```text
$ baryon run order
14
20
18
```

If you have to stop and think about the order, add brackets. They cost nothing, and the next reader
will not have to stop.

> **In Python**
>
> All seven signs mean the same in Python, and so does their order.

## Two kinds of number

Look again at the first program's output. `7 + 2` gave `9`, and `7 / 2` gave `3.5`. Computers keep
two kinds of number:

- An **integer** is a whole number: `7`, `0`, `-12`. Use integers to count things.
- A **float** is a number with a decimal point: `3.5`, `9.81`, `2.0`. Use floats to measure things.
  Very large and very small floats can be written with an
  `e`, which reads "times ten to the power": `1.5e11` is 150000000000.0, and `1e-3` is 0.001.

Dividing with `/` always gives a float, even when the answer is whole:

File `kinds/main.byn`:

```python
def main():
    print(6 / 2)
    print(6 // 2)
    print(3 + 0.5)
    print(1.5e11)
```

```text
$ baryon run kinds
3.0
3
3.5
150000000000.0
```

Mixing the two in one calculation gives a float, as `3 + 0.5` shows.

The kind of a value is called its *type*. Baryon calls the integer type `int` or `i64`, and the
float type `float` or `f64`. In each pair the two names mean the same; the second says how much
memory a number takes, 64 *bits*, which are 64 zeros and ones. Error messages use the names `i64`
and `f64`, so they are good to recognize.

## Names

You have seen `=` give a value a name. A named value is called a *variable*, because it can change
later. These are the rules for a name:

- It is made of letters, digits and underscores, and does not start with a digit.
- Capital and small letters are different: `Mass` and `mass` are two names.
- A few words are taken by the language, such as `def`, `if` and `for`.

Choose names that say what the value *is*. Compare:

File `names/main.byn`:

```python
def main():
    m = 68.0
    h = 1.75
    print(m / h ** 2)

    mass_in_kilograms = 68.0
    height_in_meters = 1.75
    body_mass_index = mass_in_kilograms / height_in_meters ** 2
    print(body_mass_index)
```

```text
$ baryon run names
22.20408163265306
22.20408163265306
```

Both halves calculate the same thing. Only one of them tells you what it is. Putting the unit in the
name, as in `height_in_meters`, prevents a whole family of mistakes.

## Changing a variable

A variable holds the last value you gave it. The right side of `=` is worked out first, and then the
result gets the name, so a variable may appear on both sides:

File `savings/main.byn`:

```python
def main():
    savings = 100.0
    print("start:", savings)
    savings = savings + 50.0
    print("after a gift:", savings)
    savings *= 1.03
    print("after a year at 3%:", savings)
```

```text
$ baryon run savings
start: 100.0
after a gift: 150.0
after a year at 3%: 154.5
```

`savings = savings + 50.0` would be nonsense as an equation. As an instruction it is fine: take the
old value, add 50, and call the result `savings` from now on. This is so common that it has a short
form. `savings *= 1.03` means `savings = savings * 1.03`, and `+=`, `-=` and `/=` work the same way.

A variable can change its value but not its type. Once a name holds a number, it cannot be given
text:

File `types/main.byn`:

```python
def main():
    age = 41
    print("age:", age)
    age = "forty-two"
    print("age:", age)
```

```text
$ baryon check types
error: `age` has type `i64`, so it cannot hold `str`
 --> main.byn:4:11
  |
4 |     age = "forty-two"
  |           ^^^^^^^^^^^ type `str`
  = note: a variable keeps one type for its whole scope; give this value a new name

checked 1 file(s): 1 error(s)
```

The note tells you what to do: use a second name. The rule catches a real kind of mistake, where one
name is used for two purposes in a long program and the two get mixed up.

> **In Python**
>
> Python lets a name change from a number to text. The mix-up then shows only when the program tries
> to calculate with it:
>
> ```python
> age = 41
> age = "forty-two"
> print(age + 1)
> ```
>
> ```text
> Traceback (most recent call last):
>   File "example.py", line 3, in <module>
>     print(age + 1)
>           ~~~~^~~
> TypeError: can only concatenate str (not "int") to str
> ```

## Names for things that never change

The speed of light will not change while your program runs. Such a value can go at the top of the
file, above `main`, marked with the word `Final`. By habit, its name is written in capitals:

File `constants/main.byn`:

```python
SPEED_OF_LIGHT: Final = 299792.458  # kilometers per second


def main():
    to_the_moon = 384400.0 / SPEED_OF_LIGHT
    to_the_sun = 149600000.0 / SPEED_OF_LIGHT
    print("Moon:", to_the_moon, "seconds")
    print("Sun:", to_the_sun / 60.0, "minutes")
```

```text
$ baryon run constants
Moon: 1.2822203819416966 seconds
Sun: 8.316864773607259 minutes
```

If any line tries to change it, the compiler refuses. Ordinary variables, without `Final`, live
inside `main` and the other functions you will write in chapter 7.

> **In Python**
>
> Python can only ask you nicely. A name in capitals is a hint to other people, and nothing stops
> the next line from changing it:
>
> ```python
> SPEED_OF_LIGHT = 299792.458
> SPEED_OF_LIGHT = 3
> print(SPEED_OF_LIGHT)
> ```
>
> ```text
> 3
> ```

## More mathematics

Square roots, sines and logarithms are in a *module*, a collection of ready-made pieces that you ask
for by name. The line `from math import ...` at the top of the file asks:

File `circle/main.byn`:

```python
from math import pi, sqrt


def main():
    radius = 2.5
    print("area:", pi * radius ** 2)
    print("diagonal of a square of side 1:", sqrt(2.0))
    print("the larger of 3 and 8:", max(3, 8))
    print("without its sign:", abs(-4.2))
```

```text
$ baryon run circle
area: 19.634954084936208
diagonal of a square of side 1: 1.4142135623730951
the larger of 3 and 8: 8
without its sign: 4.2
```

`max`, `min`, `abs` and `round` are always there. The rest of `math` has `sin`, `cos`, `exp`, `log`,
`floor`, `ceil` and many more.

> **In Python**
>
> The line and the names are the same: `from math import pi, sqrt`. The two differ at the edges.
> The square root of a negative number does not exist, and Python stops the program:
>
> ```python
> from math import sqrt
>
> print(sqrt(-1.0))
> ```
>
> ```text
> Traceback (most recent call last):
>   File "example.py", line 3, in <module>
>     print(sqrt(-1.0))
>           ~~~~^^^^^^
> ValueError: math domain error
> ```
>
> Baryon answers with a special float called NaN, "not a number", and carries on, as scientific
> software does.

## Floats are not exact

This is the one surprise everybody meets:

File `tenths/main.byn`:

```python
def main():
    print(0.1 + 0.2)
    print(1.0 / 3.0)
```

```text
$ baryon run tenths
0.30000000000000004
0.3333333333333333
```

Neither the program nor your computer is broken. A float keeps about 16 digits, which is plenty to
measure anything, but not all the digits of a number that never ends. One third never ends in our
ten digits, 0.333..., and one tenth never ends in the zeros and ones that a computer uses. The last
digit is rounded.

Two habits follow. Do not print more digits than you mean; the recipe below shows how. And do not
ask whether two calculated floats are exactly equal; ask whether they are close, as chapter 5 does.

> **In Python**
>
> Python prints the same `0.30000000000000004`. The processor does the rounding, not the language.

## Integers have a largest value

An `int` can count to 9223372036854775807, a little over nine billion billion. Going past that is a
mistake, and the program stops at once and says where:

File `toolarge/main.byn`:

```python
def main():
    grains = 9223372036854775807
    print("grains of sand:", grains)
    grains += 1
    print("and one more:", grains)
```

```text
$ baryon run toolarge
grains of sand: 9223372036854775807
panic: integer overflow in `+`
  --> main.byn:4:5
backtrace, most recent call last:
  ...
```

A program that stops this way has *panicked*. A panic means "there is a mistake in this program, and
going on would give wrong answers". For numbers that large, use floats, which reach 1e308.

> **In Python**
>
> Python's integers grow as large as your memory allows, so this never happens:
>
> ```python
> grains = 9223372036854775807
> print(grains + 1)
> ```
>
> ```text
> 9223372036854775808
> ```
>
> The price is speed. Python checks the size of every integer at every step, and stores each one as
> a small object of its own.

> **In Rust**
>
> Rust makes the same choice as Baryon. Its everyday integers have a fixed size, and a program built
> for testing stops when one overflows:
>
> ```rust
> fn main() {
>     let mut grains: i64 = std::hint::black_box(9223372036854775807);
>     grains += 1;
>     println!("{grains}");
> }
> ```
>
> ```text
>
> thread 'main' panicked at example.rs:3:5:
> attempt to add with overflow
> note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
> ```

## How do I round a number?

**Problem.** Your program prints `14.285714285714286` and you want `14.29`.

**Solution.** To *show* fewer digits, put the value in an f-string, which is text with an `f` before
the opening quote. After the name, `:.2f` asks for two digits after the point:

File `rounding/main.byn`:

```python
def main():
    price = 100.0 / 7.0
    print(f"each person pays {price:.2f} euros")
    print(f"or about {price:.0f} euros")
    print(round(price))
```

```text
$ baryon run rounding
each person pays 14.29 euros
or about 14 euros
14
```

**Discussion.** The f-string changes only what is printed. `price` keeps all its digits, which is
what you want, because rounding in the middle of a calculation makes the end less accurate.
`round(price)` is different: it gives you a new number, the nearest integer. The next chapter says
more about f-strings.

## How do I turn seconds into hours, minutes and seconds?

**Problem.** A recording is 7384 seconds long. How long is that in hours?

**Solution.** Take out the whole hours, then the whole minutes from what is left:

File `duration/main.byn`:

```python
def main():
    total = 7384
    hours = total // 3600
    minutes = total % 3600 // 60
    seconds = total % 60
    print(f"{hours}:{minutes:02}:{seconds:02}")
```

```text
$ baryon run duration
2:03:04
```

**Discussion.** `total % 3600` is what remains after the hours are taken out. The `:02` in the
f-string asks for at least two digits with a zero in front, so that four seconds is `04`. The same
pattern gives change in coins, or weeks and days.

## How do I turn a float into an integer?

**Problem.** You have `2.9` and need a whole number.

**Solution.** Decide which whole number you want:

File `whole/main.byn`:

```python
from math import ceil, floor


def main():
    length = 2.9
    print("cut off the decimals:", int(length))
    print("nearest:", round(length))
    print("down:", floor(length))
    print("up:", ceil(length))
```

```text
$ baryon run whole
cut off the decimals: 2
nearest: 3
down: 2
up: 3
```

**Discussion.** `int` cuts off what is after the point, and people often use it where they meant
`round`. To buy enough boards for a floor you want `ceil`, since nine tenths of a board is still a
board you must buy. In the other direction, `float(3)` is `3.0`.

## What you learned

- Integers count, floats measure. `/` always gives a float; `//` and `%` give whole division and
  the remainder.
- A variable keeps its type and may change its value. A `Final` value never changes.
- `from math import sqrt` brings in more mathematics.
- Floats keep about 16 digits. Integers panic when they grow past their largest value.

## Exercises

1. A marathon is 42.195 kilometers. Someone runs it in 3 hours, 25 minutes and 10 seconds. Print
   their speed in kilometers per hour with one digit after the point.
2. Write a program that turns a temperature in degrees Fahrenheit into Celsius: subtract 32, then
   multiply by 5/9. Check it with 212, which is 100 degrees Celsius.
3. How many weeks and days are 1000 days?
4. Before you run it, say what `print(2 + 10 / 5 * 3)` prints, and which kind of number it is.

The answers are in [Answers to the exercises](answers-1.md).
