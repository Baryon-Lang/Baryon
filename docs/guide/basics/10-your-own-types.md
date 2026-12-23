# 10. Your own types

A star has a name, a brightness and a distance. You could keep three lists and hope that they stay
in step. It is better to tell Baryon what a star *is*, and then to have stars.

## A struct

File `stars/main.byn`:

```python
class Star(Struct):
    """A star as seen from the Earth."""

    name: str
    magnitude: f64
    distance: f64


def main():
    vega = Star("Vega", 0.03, 25.0)
    print(vega.name, "is", vega.distance, "light-years away")
    print(vega)
```

```text
$ baryon run stars
Vega is 25.0 light-years away
Star(name='Vega', magnitude=0.03, distance=25.0)
```

`class Star(Struct)` declares a new type, a *struct*: a group of values with names. The lines under
it are its *fields*, each with a type. `Star("Vega", 0.03, 25.0)` makes one star, with the values in
the order of the fields. A point and a field name read a part of it.

The declaration stands above `main` and makes no star by itself. It is the blank form; every call of
`Star(...)` fills one in.

Now a list of stars holds together what belongs together:

File `catalog/main.byn`:

```python
class Star(Struct):
    name: str
    magnitude: f64
    distance: f64


def main():
    stars = [
        Star("Vega", 0.03, 25.0),
        Star("Sirius", -1.46, 8.6),
        Star(name="Rigel", magnitude=0.13, distance=863.0),
    ]
    near = 0
    for star in stars:
        if star.distance < 100.0:
            print(star.name)
            near += 1
    print(near, "of", len(stars), "are near")
```

```text
$ baryon run catalog
Vega
Sirius
2 of 3 are near
```

As with functions, you may name the values when you make one. If you misspell a field, or forget
one, the compiler says so.

> **In Python**
>
> The nearest thing is a *dataclass*:
>
> ```python
> from dataclasses import dataclass
>
>
> @dataclass
> class Star:
>     name: str
>     magnitude: float
>     distance: float
>
>
> vega = Star("Vega", 0.03, 25.0)
> vega.distence = 26.0
> print(vega)
> ```
>
> ```text
> Star(name='Vega', magnitude=0.03, distance=25.0)
> ```
>
> Look at the misspelled `distence`. Python made a new field on the spot, and the real distance did
> not change. In Baryon a struct has the fields it was declared with, and the slip is an error
> before the program runs.

## Changing a field

File `drift/main.byn`:

```python
class Boat(Struct):
    x: f64
    y: f64
    speed: f64 = 2.0


def main():
    boat = Boat(0.0, 0.0)
    for minute in range(3):
        boat.x += boat.speed
        boat.y += 0.5
    print(boat)
```

```text
$ baryon run drift
Boat(x=6.0, y=1.5, speed=2.0)
```

A field can have a default, like a parameter. `Boat(0.0, 0.0)` leaves the speed at 2.0.

## Methods

A function that belongs to a type is a *method*. You used methods of strings and lists already, such
as `title.strip()`. You write your own by putting functions inside the class:

File `account/main.byn`:

```python
class Account(Struct):
    """Money in a bank account, in cents."""

    owner: str
    cents: int

    def show(self) -> str:
        """The balance the way people write it."""
        return f"{self.owner}: {self.cents // 100}.{self.cents % 100:02} euros"

    def deposit(self: InOut[Self], cents: int):
        """Adds money."""
        self.cents += cents


def main():
    account = Account("Ada", 1250)
    print(account.show())
    account.deposit(775)
    print(account.show())
```

```text
$ baryon run account
Ada: 12.50 euros
Ada: 20.25 euros
```

The first parameter of a method is `self`, the value the method was called on. In `account.show()`,
`self` is `account`.

The two methods write `self` differently, and the difference matters. `show` only reads. `deposit`
changes the account, and its first line says so: `self: InOut[Self]` means that the account goes in
and comes out again changed. If you leave that out, the compiler stops you:

File `forgot/main.byn`:

```python
class Account(Struct):
    owner: str
    cents: int

    def deposit(self, cents: int):
        self.cents += cents


def main():
    account = Account("Ada", 1250)
    account.deposit(775)
    print(account.cents)
```

```text
$ baryon check forgot
error: `self` is a read-only parameter, so it cannot be changed
 --> main.byn:6:9
  |
6 |         self.cents += cents
  |         ^^^^^^^^^^ changed here
  = note: to change the struct, declare the method's first parameter `self: InOut[Self]`

checked 1 file(s): 1 error(s)
```

So you can read the first line of any method and know whether it can change your value.

(Why cents, and not a float? Because 0.10 has no exact float, as chapter 3 showed, and a bank wants
to be exact.)

> **In Python**
>
> `self` is the same, but nothing marks a method that changes the object. `list.sort` changes the
> list and `sorted` does not, and you have to remember which is which.

> **In Rust**
>
> Rust makes the same distinction. Its method writes `&self` if it only reads and `&mut self` if it
> changes the value. The caller needs a variable that was declared changeable, `let mut account`.

## A fixed set of choices

A traffic light is red, yellow or green. You could write that as text, but then `"gren"` is a color
too. An *enum* is a type with a fixed list of values:

File `lights/main.byn`:

```python
class Light(Enum):
    RED = 1
    YELLOW = 2
    GREEN = 3


def next_light(light: Light) -> Light:
    match light:
        case Light.RED:
            return Light.GREEN
        case Light.GREEN:
            return Light.YELLOW
        case Light.YELLOW:
            return Light.RED


def main():
    light = Light.RED
    for change in range(4):
        print(light)
        light = next_light(light)
```

```text
$ baryon run lights
Light.RED
Light.GREEN
Light.YELLOW
Light.RED
```

`match` was made for this. If you add a fourth color, or leave one out, the compiler finds every
`match` that does not know what to do with it:

File `missing/main.byn`:

```python
class Light(Enum):
    RED = 1
    YELLOW = 2
    GREEN = 3


def may_drive(light: Light) -> bool:
    match light:
        case Light.RED:
            return False
        case Light.GREEN:
            return True


def main():
    print(may_drive(Light.YELLOW))
```

```text
$ baryon check missing
error: this `match` does not handle `Light.YELLOW`
 --> main.byn:8:11
  |
8 |     match light:
  |           ^^^^^ not every value is handled
  = note: add `case Light.YELLOW:`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count

error: `may_drive` can reach its end without returning a value
 --> main.byn:7:5
  |
7 | def may_drive(light: Light) -> bool:
  |     ^^^^^^^^^ returns `bool`
  = note: add a `return` at the end, or make every branch end in `return` or `raise`

checked 1 file(s): 2 error(s)
```

> **In Python**
>
> Python has enums, `from enum import Enum`, written the same way. It does not check that a `match`
> covers all of them; the function would return `None` for yellow.

## One of several kinds

Sometimes a value is one of several kinds of thing, each with its own fields. A shape is a circle,
with a radius, or a rectangle, with a width and a height:

File `shapes/main.byn`:

```python
from math import pi


class Circle(Struct):
    radius: f64


class Rectangle(Struct):
    width: f64
    height: f64


Shape = Circle | Rectangle


def area(shape: Shape) -> f64:
    match shape:
        case Circle(radius):
            return pi * radius ** 2
        case Rectangle(width, height):
            return width * height


def main():
    shapes: list[Shape] = [Circle(1.0), Rectangle(2.0, 3.0), Circle(0.5)]
    for shape in shapes:
        print(f"{area(shape):.3f}")
```

```text
$ baryon run shapes
3.142
6.000
0.785
```

`Shape = Circle | Rectangle` gives a name to "a circle or a rectangle". You have seen the `|` in
`int | None`. `case Circle(radius):` asks whether the shape is a circle, and if so takes out its
radius under that name.

## How do I add two of my own values with `+`?

**Problem.** You have a type for a point in the plane and would like to write `a + b`.

**Solution.** Write a method with the special name `__add__`, two underscores on each side:

File `vectors/main.byn`:

```python
class Vector(Struct, Copy):
    x: f64
    y: f64

    def __add__(self, other: Vector) -> Vector:
        return Vector(self.x + other.x, self.y + other.y)

    def __mul__(self, factor: f64) -> Vector:
        return Vector(self.x * factor, self.y * factor)


def main():
    position = Vector(1.0, 2.0)
    velocity = Vector(0.5, -0.25)
    for second in range(4):
        position = position + velocity * 1.0
    print(position)
```

```text
$ baryon run vectors
Vector(x=3.0, y=1.0)
```

**Discussion.** `a + b` calls `a.__add__(b)`. Each sign has its method: `__sub__`, `__mul__`,
`__truediv__`, `__eq__` for `==`, and so on. The word `Copy` in the first line says that a vector is
copied when it is given a second name, as a number is. That is right for small values made of
numbers, and chapter 11 says why it is not automatic.

> **In Python**
>
> The method names are Python's. If you know them, you know these.

## How do I make a value in more than one way?

**Problem.** You want to make a temperature from Celsius or from Fahrenheit.

**Solution.** Write a function inside the class without `self`, and call it on the type:

File `temperature/main.byn`:

```python
class Temperature(Struct, Copy):
    kelvin: f64

    def from_celsius(degrees: f64) -> Temperature:
        return Temperature(degrees + 273.15)

    def from_fahrenheit(degrees: f64) -> Temperature:
        return Temperature.from_celsius((degrees - 32.0) * 5.0 / 9.0)


def main():
    print(Temperature.from_celsius(20.0))
    print(f"{Temperature.from_fahrenheit(212.0).kelvin:.2f}")
```

```text
$ baryon run temperature
Temperature(kelvin=293.15)
373.15
```

**Discussion.** The field keeps one unit, and its name says which. The unit of every number is
settled at the door, where it comes in.

## How do I write a function for any type that can do something?

**Problem.** A sensor may measure temperature or pressure. You want one function that reports on
every kind.

**Solution.** Describe what the function needs in a `Protocol`, and let each type sign up to it:

File `sensors/main.byn`:

```python
class Sensor(Protocol):
    def reading(self) -> f64: ...

    def unit(self) -> str: ...


class Thermometer(Struct, Sensor):
    celsius: f64

    def reading(self) -> f64:
        return self.celsius

    def unit(self) -> str:
        return "C"


class Barometer(Struct, Sensor):
    pascals: f64

    def reading(self) -> f64:
        return self.pascals / 100.0

    def unit(self) -> str:
        return "hPa"


def report[S: Sensor](sensor: S):
    print(f"{sensor.reading():.1f} {sensor.unit()}")


def main():
    report(Thermometer(21.5))
    report(Barometer(101325.0))
```

```text
$ baryon run sensors
21.5 C
1013.2 hPa
```

**Discussion.** The `Protocol` lists methods without bodies. `class Thermometer(Struct, Sensor)` is
a promise to have them, and the compiler checks it. `report[S: Sensor]` works for every type that
made the promise, including types you write next year.

> **In Python**
>
> Python programs often share code through *inheritance*: a class takes over everything another
> class has, and changes some of it. Baryon has no inheritance. A type can hold another as a field
> and can promise a protocol, and between them those cover what inheritance is used for.

## What you learned

- A struct groups named values into a new type. Methods are functions that belong to it.
- A method that changes its value says `self: InOut[Self]`.
- An enum is a fixed set of choices. A union, `A | B`, is one of several types. `match` handles both
  and must cover every case.
- `__add__` and its relatives give your types the usual signs.

## Exercises

1. Write a struct `Book` with a title, an author and a number of pages. Make a list of three books
   and print the longest one's title.
2. Give a struct `Rectangle` the methods `area` and `scale(factor)`. Which of them needs `InOut`?
3. Write an enum for the four directions and a function that turns right.
4. Add `Triangle`, with a base and a height, to the shapes program. What does the compiler say
   before you change `area`?

The answers are in [Answers to the exercises](answers-2.md).
