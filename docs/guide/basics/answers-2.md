# Answers to the exercises, part 2

## Chapter 8

**1.** The last two items are always at the end of the list:

File `ex8_1/main.byn`:

```python
def main():
    numbers = [1, 1]
    while len(numbers) < 15:
        numbers.append(numbers[-1] + numbers[-2])
    print(numbers)
```

```text
$ baryon run ex8_1
[1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610]
```

**2.** `//` gives the middle:

File `ex8_2/main.byn`:

```python
def median(values: list[f64]) -> f64:
    ordered = sorted(values)
    middle = len(ordered) // 2
    if len(ordered) % 2 == 1:
        return ordered[middle]
    return (ordered[middle - 1] + ordered[middle]) / 2.0


def main():
    print(median([5.0, 1.0, 3.0]), median([4.0, 1.0, 3.0, 2.0]))
```

```text
$ baryon run ex8_2
3.0 2.5
```

An empty list makes it panic. Chapter 15 does better.

**3.** One comprehension:

File `ex8_3/main.byn`:

```python
def main():
    words = ["a", "list", "of", "several", "words"]
    print([len(word) for word in words if len(word) > 3])
```

```text
$ baryon run ex8_3
[4, 7, 5]
```

**4.** The last index is one less than the length:

File `ex8_4/main.byn`:

```python
def reversed_copy(items: list[int]) -> list[int]:
    result: list[int] = []
    for i in range(len(items) - 1, -1, -1):
        result.append(items[i])
    return result


def main():
    print(reversed_copy([1, 2, 3]))
```

```text
$ baryon run ex8_4
[3, 2, 1]
```

## Chapter 9

**1.** The counting pattern with words in place of letters:

File `ex9_1/main.byn`:

```python
def main():
    counts: dict[str, int] = {}
    for word in "the cat and the dog and the bird".split():
        counts[word] = counts.get(word, 0) + 1
    print(counts)
```

```text
$ baryon run ex9_1
{'the': 3, 'cat': 1, 'and': 2, 'dog': 1, 'bird': 1}
```

**2.** `get` with something to fall back on:

File `ex9_2/main.byn`:

```python
def main() -> Raises[None, EOFError]:
    book = {"Ada": "555-0100", "Grace": "555-0199"}
    name = input("Name: ").strip()
    print(book.get(name, "unknown"))
```

Type `Grace` when the program asks:

```text
$ baryon run ex9_2
Name: Grace
555-0199
```

**3.** The value becomes the key. The text needs a copy, because the first dictionary owns it:

File `ex9_3/main.byn`:

```python
def main():
    numbers = {"one": 1, "two": 2}
    names: dict[int, str] = {}
    for name, number in numbers.items():
        names[number] = name.copy()
    print(names)
```

```text
$ baryon run ex9_3
{1: 'one', 2: 'two'}
```

If two keys had the same value, one of them would be lost.

**4.** The type of the result says that there may be none:

File `ex9_4/main.byn`:

```python
def find(names: list[str], wanted: str) -> int | None:
    for i, name in enumerate(names):
        if name == wanted:
            return i
    return None


def main():
    names = ["Ada", "Grace", "Emmy"]
    print(find(names, "Grace"), find(names, "Alan"))
```

```text
$ baryon run ex9_4
1 None
```

## Chapter 10

**1.** Keep the position of the longest so far:

File `ex10_1/main.byn`:

```python
class Book(Struct):
    title: str
    author: str
    pages: int


def main():
    books = [
        Book("Emma", "Jane Austen", 474),
        Book("Dune", "Frank Herbert", 612),
        Book("Momo", "Michael Ende", 304),
    ]
    longest = 0
    for i in range(len(books)):
        if books[i].pages > books[longest].pages:
            longest = i
    print(books[longest].title)
```

```text
$ baryon run ex10_1
Dune
```

**2.** Only `scale` changes the rectangle:

File `ex10_2/main.byn`:

```python
class Rectangle(Struct):
    width: f64
    height: f64

    def area(self) -> f64:
        return self.width * self.height

    def scale(self: InOut[Self], factor: f64):
        self.width *= factor
        self.height *= factor


def main():
    door = Rectangle(1.0, 2.0)
    door.scale(3.0)
    print(door.area())
```

```text
$ baryon run ex10_2
18.0
```

Three times as wide and three times as high makes nine times the area.

**3.** Four cases:

File `ex10_3/main.byn`:

```python
class Direction(Enum):
    NORTH = 1
    EAST = 2
    SOUTH = 3
    WEST = 4


def turn_right(facing: Direction) -> Direction:
    match facing:
        case Direction.NORTH:
            return Direction.EAST
        case Direction.EAST:
            return Direction.SOUTH
        case Direction.SOUTH:
            return Direction.WEST
        case Direction.WEST:
            return Direction.NORTH


def main():
    print(turn_right(turn_right(Direction.EAST)))
```

```text
$ baryon run ex10_3
Direction.WEST
```

**4.** Add the struct and its name in `Shape`, and the compiler leads you to the place that needs
work:

File `ex10_4/main.byn`:

```python
from math import pi


class Circle(Struct):
    radius: f64


class Rectangle(Struct):
    width: f64
    height: f64


class Triangle(Struct):
    base: f64
    height: f64


Shape = Circle | Rectangle | Triangle


def area(shape: Shape) -> f64:
    match shape:
        case Circle(radius):
            return pi * radius ** 2
        case Rectangle(width, height):
            return width * height


def main():
    print(area(Triangle(3.0, 4.0)))
```

```text
$ baryon check ex10_4
error: this `match` does not handle `Triangle()`
  --> main.byn:22:11
   |
22 |     match shape:
   |           ^^^^^ not every value is handled
   = note: add `case Triangle():`, or `case _:` for every value not matched yet; a `case` with an `if` guard may not match, so it does not count

error: `area` can reach its end without returning a value
  --> main.byn:21:5
   |
21 | def area(shape: Shape) -> f64:
   |     ^^^^ returns `f64`
   = note: add a `return` at the end, or make every branch end in `return` or `raise`

checked 1 file(s): 2 error(s)
```

The missing case is `case Triangle(base, height): return base * height / 2.0`.

## Chapter 11

**1.** Nothing is an error. `a` was given away, and then it got a new list:

File `ex11_1/main.byn`:

```python
def main():
    a = [1, 2]
    b = a
    print(b)
    a = [0]
    print(a)
```

```text
$ baryon run ex11_1
[1, 2]
[0]
```

**2.** `InOut` for the list; the number needs nothing:

File `ex11_2/main.byn`:

```python
def append_twice(items: InOut[list[int]], item: int):
    items.append(item)
    items.append(item)


def main():
    numbers = [1]
    append_twice(numbers, 7)
    print(numbers)
```

```text
$ baryon run ex11_2
[1, 7, 7]
```

**3.** It makes a new list and leaves the old one alone, so borrowing is enough:

File `ex11_3/main.byn`:

```python
def scaled(values: list[f64]) -> list[f64]:
    largest = max(values)
    return [value / largest for value in values]


def main():
    print(scaled([1.0, 4.0, 2.0]))
```

```text
$ baryon run ex11_3
[0.25, 1.0, 0.5]
```

**4.** `join` changes the team, so `self` is `InOut`. The name could be borrowed and copied. Taking
it with `Owned[str]`, as here, saves the copy:

File `ex11_4/main.byn`:

```python
class Team(Struct):
    name: str
    members: list[str]

    def join(self: InOut[Self], person: Owned[str]):
        self.members.append(person)


def main():
    team = Team("Blue", ["Ann"])
    team.join("Ben")
    print(team)
```

```text
$ baryon run ex11_4
Team(name='Blue', members=['Ann', 'Ben'])
```
