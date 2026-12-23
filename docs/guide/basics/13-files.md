# 13. Reading and writing files

Everything a program knows is gone when it ends, unless it writes it down. This chapter is about
text files: writing them, reading them, and finding your way through folders.

## Writing a file

File `diary/main.byn`:

```python
def main() -> Raises[None, OSError]:
    with open("tides.txt", "w") as file:
        file.write("# hour height\n")
        file.write("0 0.4\n")
        file.write("6 3.1\n")
        file.write("12 0.5\n")
    print("saved")
```

```text
$ baryon run diary
saved
```

`open` opens the file `tides.txt` in the current folder. The `"w"` means that you want to write.
`with ... as file:` gives you the open file for as long as the indented block lasts, and closes it
at the end of the block, whatever happens inside. `write` adds text exactly as you give it, so you
put the `\n` at the end of each line yourself.

Look into the folder. There is a new file, and any editor can open it.

Be careful with `"w"`: if the file exists already, its old content is thrown away. `"a"`, for
*append*, adds at the end instead, and `"x"` refuses to touch a file that is there.

Working with files can fail in many ways. The disk may be full, or you may not be allowed to write
there. All of these are an `OSError`, an error reported by the *operating system*, so a function
that touches files has it in its first line.

> **In Python**
>
> `open`, the letters and `with` are the same. In Python you may leave out `with` and forget to
> close the file; it is then closed at some later time. In Baryon a file has an owner, as every
> value does, and it is closed at the latest when its owner goes away.

## Reading it back

A loop over an open file gives you its lines, one at a time:

File `reading/main.byn`:

```python
def main() -> Raises[None, OSError | ValueError]:
    highest = 0.0
    with open("tides.txt") as file:
        for line in file:
            if line.startswith("#"):
                continue
            parts = line.split()
            hour = int(parts[0])
            height = float(parts[1])
            print(f"at {hour}:00 the water stood at {height} m")
            highest = max(highest, height)
    print("highest:", highest)
```

```text
$ baryon run reading
at 0:00 the water stood at 0.4 m
at 6:00 the water stood at 3.1 m
at 12:00 the water stood at 0.5 m
highest: 3.1
```

This is the pattern for nearly every text file: skip the lines you do not want, split the others,
and turn the parts into numbers. Only one line is in memory at a time, so it works for a file that
is larger than your computer's memory.

If the file is small and you want all of it at once, `file.read()` gives you one string, and
`file.readlines()` a list of lines.

> **In Rust**
>
> Files show why "the owner goes away" is about more than memory. Rust closes a file when its owner
> ends, as Baryon does, and for the same reason: the compiler knows the exact place. Rust has no
> `with`, because the end of any block does the job.

## When the file is not there

File `absent/main.byn`:

```python
from os import ErrorKind


def main():
    try:
        with open("tide.txt") as file:
            print(file.read())
    except OSError as error:
        if error.kind == ErrorKind.FILE_NOT_FOUND:
            print("There is no file called", error.filename)
        else:
            print("Could not read it:", error.strerror)
```

```text
$ baryon run absent
There is no file called tide.txt
```

An `OSError` has a `kind`, which the program can test, a `strerror`, which is the operating system's
own explanation, and a `filename`. Always tell the reader which file it was. "File not found"
without a name has wasted more hours than any other message.

## A closer look at a real file

Files made by others have surprises. This one has an empty line and a cell with nothing in it:

File `prices.csv`:

```text
item,price,count
bread,2.40,3
milk,1.15,2

cheese,,1
```

It is a *CSV* file, short for comma-separated values, the most common way of passing tables around:

File `shopping/main.byn`:

```python
class Item(Struct):
    name: str
    price: f64
    count: int


def parse_item(line: str) -> Raises[Item, ValueError]:
    """Reads a line such as `bread,2.40,3`."""
    cells = line.split(",")
    if len(cells) != 3:
        raise ValueError(f"expected 3 cells, found {len(cells)}")
    return Item(cells[0].copy(), float(cells[1]), int(cells[2]))


def read_items(path: str) -> Raises[list[Item], OSError]:
    """The items of the file at `path`. Prints a note for each line that it cannot read."""
    items: list[Item] = []
    with open(path) as file:
        for number, line in enumerate(file.readlines()):
            text = line.strip()
            if number == 0 or len(text) == 0:
                continue
            try:
                items.append(parse_item(text))
            except ValueError as error:
                print(f"{path}, line {number + 1}: {error.message}")
    return items


def main() -> Raises[None, OSError]:
    items = read_items("prices.csv")
    total = 0.0
    for item in items:
        total += item.price * item.count
    print(f"{len(items)} items, {total:.2f} euros")
```

```text
$ baryon run shopping
prices.csv, line 5: could not convert string to float: ''
2 items, 9.50 euros
```

Three pieces, each simple: one turns a line into an item, one goes through the file, and one uses
the result. The parser does not know about files, so you can try it on a string. Bad lines are
reported with the file name and the line number, and they do not stop the rest.

For large tables, chapter 19 has a ready-made reader. Knowing how to write one yourself is still
worth it, because one day a file comes along that no ready-made reader understands.

## Folders and paths

The place of a file is called its *path*, such as `results/2026/tides.txt`. `Path` puts paths
together and takes them apart, and `os.makedirs` makes folders:

File `folders/main.byn`:

```python
import os
from pathlib import Path


def main() -> Raises[None, OSError]:
    folder = Path("results") / "2026"
    os.makedirs(folder, exist_ok=True)
    for month in ["jan", "feb", "mar"]:
        file = folder / f"{month}.txt"
        file.write_text(f"report for {month}\n")

    names = sorted(os.listdir(folder))
    print(names)

    path = folder / "jan.txt"
    print(path)
    print(path.name, path.stem, path.suffix, path.parent)
    print(path.exists(), (folder / "apr.txt").exists())
```

```text
$ baryon run folders
['feb.txt', 'jan.txt', 'mar.txt']
results/2026/jan.txt
jan.txt jan .txt results/2026
True False
```

A `/` between a path and a name joins them. `exist_ok=True` says that it is fine if the folder is
there already. `write_text` and `read_text` write and read a whole small file in one step.

A folder's files come in no particular order, which is why the list is sorted. A program that
depends on the order works on your computer and fails on someone else's.

> **In Python**
>
> `pathlib` and `os` have the same names and do the same things.

## How do I add a line to a log file?

**Problem.** Every run of the program should leave one line behind.

**Solution.** Open the file with `"a"`:

File `logging/main.byn`:

```python
def log(message: str) -> Raises[None, OSError]:
    with open("runs.log", "a") as file:
        file.write(message + "\n")


def main() -> Raises[None, OSError]:
    log("started")
    log("finished")
    with open("runs.log") as file:
        print(file.read(), end="")
```

```text
$ baryon run logging
started
finished
```

Run it a second time:

```text
$ baryon run logging
started
finished
started
finished
```

**Discussion.** `"a"` makes the file if it is not there yet, so the first run needs no special case.

## How do I write a table that others can read?

**Problem.** You have results and want to open them in a spreadsheet.

**Solution.** Write a CSV file, with a first line that names the columns and their units:

File `export/main.byn`:

```python
from math import exp


def main() -> Raises[None, OSError]:
    with open("cooling.csv", "w") as file:
        file.write("minute,celsius\n")
        for minute in range(0, 31, 10):
            celsius = 20.0 + 70.0 * exp(-0.05 * minute)
            file.write(f"{minute},{celsius:.2f}\n")
    with open("cooling.csv") as file:
        print(file.read(), end="")
```

```text
$ baryon run export
minute,celsius
0,90.00
10,62.46
20,45.75
30,35.62
```

**Discussion.** Put the unit in the name of the column if there is any doubt, `distance_km`. Decide
how many digits you mean. If the file is to be read back for more calculation, write all of them,
`{celsius}` without a `.2f`.

## How do I count the words in a file?

**Problem.** Which words appear most often in a text?

**Solution.** Put together what you have: lines, words, a dictionary.

File `poem.txt`:

```text
The sun is but a morning star
and every star is but a sun
```

File `wordcount/main.byn`:

```python
def main() -> Raises[None, OSError]:
    counts: dict[str, int] = {}
    with open("poem.txt") as file:
        for line in file:
            for word in line.lower().split():
                counts[word] = counts.get(word, 0) + 1
    for word, count in counts.items():
        if count > 1:
            print(count, word)
```

```text
$ baryon run wordcount
2 sun
2 is
2 but
2 a
2 star
```

**Discussion.** `lower()` makes `The` and `the` the same word. A longer text also needs its commas
and full stops removed: `word.strip(".,;:!?")` takes them off both ends.

## What you learned

- `with open(path, mode) as file:` opens a file and closes it again. The modes are `"r"` to read,
  `"w"` to start afresh, `"a"` to add at the end.
- A loop over a file reads it line by line.
- Failures are `OSError`s, and they say what went wrong and with which file.
- `Path` handles the names of files and folders.

## Exercises

1. Write the numbers 1 to 10 and their squares to a file, one pair per line. Then read the file back
   and add up the squares.
2. Write a program that prints a file with line numbers in front.
3. Extend the shopping program: write the good items to `clean.csv`, with a fourth column for the
   total of each line.

The answers are in [Answers to the exercises](answers-3.md).
