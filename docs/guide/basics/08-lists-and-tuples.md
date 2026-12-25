# 8. Lists and tuples

So far every value had a name of its own. That does not work for a year of temperatures. A *list*
holds many values under one name.

## Making a list

File `week/main.byn`:

```python
def main():
    temperatures = [11.5, 13.0, 12.2, 9.8, 10.4]
    print(temperatures)
    print("days:", len(temperatures))
    print("first:", temperatures[0])
    print("last:", temperatures[-1])
    print("warmest:", max(temperatures))
    print(f"average: {sum(temperatures) / len(temperatures):.2f}")
```

```text
$ baryon run week
[11.5, 13.0, 12.2, 9.8, 10.4]
days: 5
first: 11.5
last: 10.4
warmest: 13.0
average: 11.38
```

Square brackets make a list, with commas between its *items*. The items are numbered from 0, as the
characters of a string are, and the number of an item is its *index*.

All items of a list have the same type. `[1.5, "two"]` is refused. The type of a list says what is
in it: `temperatures` is a `list[f64]`, and a list of names is a `list[str]`.

> **In Python**
>
> A Python list may hold a mixture. That is sometimes handy, and it costs memory and time: each item
> is an object somewhere in memory, and the list holds only its address. Baryon's list keeps the
> numbers themselves, side by side.
>
> ```python
> import sys
>
> numbers = [float(i) for i in range(1000)]
> size = sys.getsizeof(numbers) + sum(sys.getsizeof(n) for n in numbers)
> print(size, "bytes for 1000 numbers of 8 bytes each")
> ```
>
> ```text
> 32856 bytes for 1000 numbers of 8 bytes each
> ```

## Going through a list

`for` takes the items one after another:

File `words/main.byn`:

```python
def main():
    metals = ["iron", "nickel", "cobalt"]
    for metal in metals:
        print(metal.upper())
    for number, metal in enumerate(metals):
        print(number, metal)
```

```text
$ baryon run words
IRON
NICKEL
COBALT
0 iron
1 nickel
2 cobalt
```

When you need the position as well, `enumerate` gives you both. When you have two lists that belong
together, `zip` walks along them side by side:

File `pairs/main.byn`:

```python
def main():
    metals = ["iron", "nickel", "cobalt"]
    densities = [7.87, 8.91, 8.86]
    for metal, density in zip(metals, densities):
        print(f"{metal:<8}{density:>6.2f} g/cm3")
```

```text
$ baryon run pairs
iron      7.87 g/cm3
nickel    8.91 g/cm3
cobalt    8.86 g/cm3
```

## Changing a list

You can replace an item, and a list can grow and shrink:

File `changing/main.byn`:

```python
def main():
    queue = ["Ann", "Ben", "Cem"]
    queue[1] = "Bea"
    queue.append("Dee")
    print(queue)
    last = queue.pop()
    print(last, "left, still here:", queue)
```

```text
$ baryon run changing
['Ann', 'Bea', 'Cem', 'Dee']
Dee left, still here: ['Ann', 'Bea', 'Cem']
```

`append` adds an item, and `pop` takes the last one out and gives it to you. The usual way to build
a list is to start with an empty one and append to it. An empty list has no items to tell its type
from, so you write the type down:

File `collecting/main.byn`:

```python
def main():
    squares: list[int] = []
    number = 1
    while number * number < 60:
        squares.append(number * number)
        number += 1
    print(squares)
```

```text
$ baryon run collecting
[1, 4, 9, 16, 25, 36, 49]
```

`squares: list[int] = []` reads "squares is a list of integers, empty so far".

A list has more methods for the times when its end is not the right place:

File `line/main.byn`:

```python
def main():
    line = ["Ann", "Bea", "Cem"]
    line.insert(1, "Dee")
    line.extend(["Eli", "Fay"])
    line.remove("Bea")
    print(line)
    served = line.pop(0)
    print(served, "is served")
    print(line.index("Eli"), "people stand before Eli")
```

```text
$ baryon run line
['Ann', 'Dee', 'Cem', 'Eli', 'Fay']
Ann is served
2 people stand before Eli
```

`insert` puts an item in front of the one with that index, `extend` appends a whole list, `remove`
takes out the first item that is equal to what you name, and `pop(0)` takes the first item instead
of the last. `remove` and `index` panic when the item is not in the list, so if you are not sure,
ask first with `in`. Adding or taking out at the front of a long list is slow, because every item
behind has to move.

## An index that is not there

A list of three items has the indexes 0, 1 and 2. Ask for number 3 and the program panics:

File `outside/main.byn`:

```python
def main():
    metals = ["iron", "nickel", "cobalt"]
    for i in range(len(metals) + 1):
        print(metals[i])
```

```text
$ baryon run outside
iron
nickel
cobalt
panic: index 3 is out of range for dimension 0 of length 3
  --> main.byn:4:22
backtrace, most recent call last:
  ...
note: the indices go from 0 to 2
```

The message says which index was asked for, how long the list is, and where in the program it
happened. The mistake here is called *off by one*, and it is among the most common there are. Loop
over the items, `for metal in metals:`, and it cannot happen.

> **In Python**
>
> Python stops too, with `IndexError: list index out of range`. One case differs. An index worked
> out as `-1` quietly gives a Python program the *last* item, which is seldom what a calculation
> meant. Baryon reads `metals[-1]`, written out, as the last item, and panics if a calculation
> arrives at a negative index.

> **In Rust**
>
> Rust checks every index as well, for the same reason: reading past the end of a list would read
> whatever happens to be in the memory behind it.
>
> ```rust
> fn main() {
>     let metals = vec!["iron", "nickel", "cobalt"];
>     for i in 0..=metals.len() {
>         println!("{}", metals[i]);
>     }
> }
> ```
>
> ```text
> iron
> nickel
> cobalt
>
> thread 'main' panicked at example.rs:4:30:
> index out of bounds: the len is 3 but the index is 3
> note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
> ```

## Slices

A slice takes a part of a list, as it does with text. The result is a new list:

File `slices/main.byn`:

```python
def main():
    days = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
    print(days[0:5])
    print(days[5:])
    print(days[::-1])
```

```text
$ baryon run slices
['Mon', 'Tue', 'Wed', 'Thu', 'Fri']
['Sat', 'Sun']
['Sun', 'Sat', 'Fri', 'Thu', 'Wed', 'Tue', 'Mon']
```

## Making one list from another

Very often a program goes through a list and makes a new one from it. There is a short form, called
a *list comprehension*:

File `converting/main.byn`:

```python
def main():
    fahrenheit = [14.0, 68.0, 86.0, 104.0]
    celsius = [(f - 32.0) * 5.0 / 9.0 for f in fahrenheit]
    print(celsius)
    warm = [c for c in celsius if c > 15.0]
    print(warm, len(warm))
```

```text
$ baryon run converting
[-10.0, 20.0, 30.0, 40.0]
[20.0, 30.0, 40.0] 3
```

Read the first as "`(f - 32.0) * 5.0 / 9.0`, for each `f` in `fahrenheit`". An `if` at the end keeps
only some of the items. If you find a comprehension hard to read, write it as a loop with `append`.
They do the same.

> **In Python**
>
> `enumerate`, `zip`, `append`, `pop`, slices and comprehensions all work the same in Python.

## Tuples

A *tuple* is a small group of values that belong together, in round brackets. Unlike the items of a
list, its parts may have different types:

File `tuples/main.byn`:

```python
def main():
    peak = ("Kilimanjaro", 5895)
    name, height = peak
    print(name, "is", height, "meters high")

    peaks = [("Denali", 6190), ("Mont Blanc", 4806), ("Aconcagua", 6961)]
    for name, height in peaks:
        if height > 6000:
            print(name)
```

```text
$ baryon run tuples
Kilimanjaro is 5895 meters high
Denali
Aconcagua
```

`name, height = peak` takes the tuple apart. A tuple cannot grow or change, and it is the natural
shape for a function that returns two answers, as in chapter 7. When a group has more than two or
three parts, or you find yourself wondering what the second part was, give the parts names. Chapter
10 shows how.

## A list has one name

Here is the first real difference from most other languages. What happens when you give a list a
second name?

File `second/main.byn`:

```python
def main():
    monday = ["bread", "milk"]
    tuesday = monday
    tuesday.append("eggs")
    print(monday)
```

```text
$ baryon check second
error: `monday` was moved
 --> main.byn:5:11
  |
5 |     print(monday)
  |           ^^^^^^ read after the move
 ::: main.byn:3:15
  |
3 |     tuesday = monday
  |               ------ `monday` moved here
  = note: a value has one owner, so once it is moved `monday` no longer holds it; to keep both, move a copy: `tuesday = monday.copy()`

checked 1 file(s): 1 error(s)
```

`tuesday = monday` did not make a second list, and it did not give the list two names either. It
*moved* the list: `tuesday` has it now, and `monday` is empty-handed. The compiler tells you what to
do if you wanted two lists: make a copy.

File `second/main.byn`:

```python
def main():
    monday = ["bread", "milk"]
    tuesday = monday.copy()
    tuesday.append("eggs")
    print(monday)
    print(tuesday)
```

```text
$ baryon run second
['bread', 'milk']
['bread', 'milk', 'eggs']
```

This rule is the subject of chapter 11. For now, remember two things. A list has one owner. If you
want to keep the original, write `.copy()`.

> **In Python**
>
> In Python, `tuesday = monday` makes two names for one list. The eggs you add on Tuesday turn up on
> Monday:
>
> ```python
> monday = ["bread", "milk"]
> tuesday = monday
> tuesday.append("eggs")
> print(monday)
> ```
>
> ```text
> ['bread', 'milk', 'eggs']
> ```
>
> Nearly every Python programmer has lost an afternoon to this. Python's cure is the same,
> `monday.copy()`, but you have to know that you need it.

> **In Rust**
>
> Rust has the same rule as Baryon and invented much of the thinking behind it:
>
> ```rust
> fn main() {
>     let monday = vec!["bread", "milk"];
>     let mut tuesday = monday;
>     tuesday.push("eggs");
>     println!("{monday:?}");
> }
> ```
>
> ```text
> error[E0382]: borrow of moved value: `monday`
>  --> example.rs:5:16
>   |
> 2 |     let monday = vec!["bread", "milk"];
>   |         ------ move occurs because `monday` has type `Vec<&str>`, which does not implement the `Copy` trait
> 3 |     let mut tuesday = monday;
>   |                       ------ value moved here
> 4 |     tuesday.push("eggs");
> 5 |     println!("{monday:?}");
>   |                ^^^^^^ value borrowed here after move
>   |
> help: consider cloning the value if the performance cost is acceptable
>   |
> 3 |     let mut tuesday = monday.clone();
>   |                             ++++++++
>
> error: aborting due to 1 previous error
>
> For more information about this error, try `rustc --explain E0382`.
> ```

## How do I sort a list?

**Problem.** You want the values in order.

**Solution.** `sorted` makes a sorted copy:

File `sorting/main.byn`:

```python
def main():
    times = [12.8, 11.9, 13.4, 12.1]
    print(sorted(times))
    print(sorted(times, reverse=True))
    print(times)
    print(sorted(["pear", "Fig", "apple"]))
```

```text
$ baryon run sorting
[11.9, 12.1, 12.8, 13.4]
[13.4, 12.8, 12.1, 11.9]
[12.8, 11.9, 13.4, 12.1]
['Fig', 'apple', 'pear']
```

**Discussion.** `times` itself stays as it was. Text is sorted by the numbers computers use for
letters, in which all capitals come before all small letters, so `Fig` is first. The next recipe
has a way around that.

## How do I sort by a rule of my own?

**Problem.** You have mountains with their heights, and want the highest first. Or you want names
in the order of a dictionary, capitals or not.

**Solution.** Give `sorted` a `key`, a function that says for each item what to sort it by:

File `rule/main.byn`:

```python
def height(peak: tuple[str, int]) -> int:
    return peak[1]


def main():
    peaks = [("Denali", 6190), ("Mont Blanc", 4806), ("Aconcagua", 6961)]
    print(sorted(peaks, key=height, reverse=True))
    print(sorted(["pear", "Fig", "apple"], key=lambda name: name.lower()))
    print(sorted(["iron", "gold", "tin"], key=len))
```

```text
$ baryon run rule
[('Aconcagua', 6961), ('Denali', 6190), ('Mont Blanc', 4806)]
['apple', 'Fig', 'pear']
['tin', 'iron', 'gold']
```

**Discussion.** The key only decides the order. The names come out as they went in, with their
capitals. Items with equal keys keep the order they had, so `iron` stays in front of `gold`.

> **In Python**
>
> `sorted` and `key` are the same. Python also lets you give a `lambda` a name. In Baryon it is only
> written inside a call, and a function with a name is made with `def`.

## How do I remove items from a list?

**Problem.** Some measurements are faulty, and you want the list without them.

**Solution.** Do not remove the bad ones. Keep the good ones:

File `cleaning/main.byn`:

```python
def main():
    readings = [20.1, 19.8, -999.0, 20.4, -999.0, 20.0]
    good = [r for r in readings if r > -100.0]
    print(good)
    print(len(readings) - len(good), "faulty")
```

```text
$ baryon run cleaning
[20.1, 19.8, 20.4, 20.0]
2 faulty
```

**Discussion.** Taking items out while you walk along a list is a classic trap: the items behind the
gap move up, and the loop steps over one of them. Baryon refuses to change a list while a loop goes
over it. Making a new list avoids the problem.

## How do I build a table with rows and columns?

**Problem.** You need a grid, such as a game board.

**Solution.** Make a list of lists. The first index picks the row, and the second the column:

File `board/main.byn`:

```python
def main():
    board = [["." for column in range(3)] for row in range(3)]
    board[1][1] = "X"
    board[0][2] = "O"
    for row in board:
        print(" ".join(row))
```

```text
$ baryon run board
. . O
. X .
. . .
```

**Discussion.** For a grid of numbers that you calculate with, use an array instead, from chapter
16. It is faster and knows how to do arithmetic on all its numbers at once.

## What you learned

- A list holds many values of one type, numbered from 0. An index that is not there is a panic.
- `append` and `pop` work at its end, `insert` and `remove` anywhere. `for`, `enumerate` and `zip`
  go through it. `sum`, `min`, `max`, `len` and `sorted` answer questions about it.
- A comprehension makes a new list from an old one.
- A tuple is a small group of values of any types.
- A list has one owner. `b = a` moves it, and `b = a.copy()` makes a second one.
