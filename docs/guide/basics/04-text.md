# 4. Text

Names, messages, gene sequences, lines of a file: a large part of what programs handle is text. This
chapter shows how to write text, join it, look inside it, clean it up, and ask the person at the
keyboard for some.

## Writing text

Text goes between quotes, double or single, as long as both ends match. A piece of text is called a
*string*, as in a string of characters, and its type is `str`:

File `quotes/main.byn`:

```python
def main():
    planet = "Saturn"
    remark = 'Galileo called it "a triple star"'
    print(planet)
    print(remark)
    print("one line\nand another")
```

```text
$ baryon run quotes
Saturn
Galileo called it "a triple star"
one line
and another
```

Use single quotes around text that contains double quotes. Inside a string, the pair `\n` stands for
the start of a new line.

A digit in quotes is text, not a number. `"7"` is a character that happens to look like a number,
and adding 1 to it makes no sense. The compiler says so:

File `digit/main.byn`:

```python
def main():
    print("7" + 1)
```

```text
$ baryon check digit
error: `+` cannot combine `str` and `i64`
 --> main.byn:2:11
  |
2 |     print("7" + 1)
  |           ^^^^^^^ no such operation

checked 1 file(s): 1 error(s)
```

> **In Python**
>
> Strings are written the same way in Python, and `"7" + 1` is a mistake there too, found when the
> line runs.

## Joining

`+` joins strings:

File `joining/main.byn`:

```python
def main():
    first = "Ada"
    last = "Lovelace"
    print(first + last)
    print(first + " " + last)
```

```text
$ baryon run joining
AdaLovelace
Ada Lovelace
```

Nothing is added between the parts, so you supply the space yourself.

## Filling in blanks: f-strings

Most text a program prints is a sentence with blanks to fill in. Put `f` before the opening quote,
and every pair of curly brackets is a blank:

File `blanks/main.byn`:

```python
def main():
    planet = "Saturn"
    moons = 274
    diameter = 116460.0
    print(f"{planet} has {moons} known moons.")
    print(f"Its radius is {diameter / 2.0} km.")
    print(f"That is {diameter / 12742.0:.1f} times as wide as the Earth.")
```

```text
$ baryon run blanks
Saturn has 274 known moons.
Its radius is 58230.0 km.
That is 9.1 times as wide as the Earth.
```

A blank can hold a name or a whole calculation. After a colon you may say how the value should look:

| In the blank | What it means | `3.14159` becomes |
| --- | --- | --- |
| `{x:.2f}` | two digits after the point | `3.14` |
| `{x:8.2f}` | the same, at least 8 characters wide, for columns | `    3.14` |
| `{x:.3e}` | with a power of ten | `3.142e+00` |
| `{name:<10}` | text, 10 wide, pushed to the left | |
| `{name:>10}` | text, 10 wide, pushed to the right | |
| `{n:,}` | an integer with commas: `1,500,000` | |

Widths make columns line up:

File `columns/main.byn`:

```python
def main():
    print(f"{'planet':<10}{'km':>10}")
    print(f"{'Mercury':<10}{4879:>10,}")
    print(f"{'Jupiter':<10}{139820:>10,}")
```

```text
$ baryon run columns
planet            km
Mercury        4,879
Jupiter      139,820
```

> **In Python**
>
> F-strings work the same way, and so do the marks after the colon. Whatever you learn here you can
> use there.

## Asking a question

`input` prints a question, waits for a line to be typed, and gives you that line as a string:

File `greet/main.byn`:

```python
def main() -> Raises[None, EOFError]:
    name = input("What is your name? ")
    print(f"Hello, {name}!")
```

Type `Ada` and press Enter when the program asks:

```text
$ baryon run greet
What is your name? Ada
Hello, Ada!
```

The first line of the program has a new part, `-> Raises[None, EOFError]`. It says that `main` may
end with an error, because reading from the keyboard can fail: the typing may stop before there is
an answer. A Baryon function has to say so when something in it can fail. Copy the line for now;
chapter 12 explains it.

`input` always gives you text, even if digits were typed. To calculate with the answer, turn it into
a number first, with `int` or `float`:

File `dogyears/main.byn`:

```python
def main() -> Raises[None, EOFError | ValueError]:
    answer = input("How old is your dog? ")
    age = float(answer)
    print(f"That is about {age * 7.0:.0f} in human years.")
```

Type `4.5` when the program asks:

```text
$ baryon run dogyears
How old is your dog? 4.5
That is about 32 in human years.
```

This can fail in a second way, since the answer might not be a number. That failure is called
`ValueError`, and the `|` between the two means "or". Here is what the reader sees then:

Type `quite old` when the program asks:

```text
$ baryon run dogyears
How old is your dog? quite old
error: ValueError(message="could not convert string to float: 'quite old'")
```

> **In Python**
>
> `input`, `int` and `float` are the same. A Python function does not say that it can fail. You find
> out from the manual, or when it happens.

## Looking inside a string

The characters of a string are numbered from 0. Square brackets take one out, and `len` counts them:

File `inside/main.byn`:

```python
def main():
    word = "hydrogen"
    print(len(word))
    print(word[0], word[1])
    print(word[-1])
    print(word[0:5])
    print(word[5:])
```

```text
$ baryon run inside
8
h y
n
hydro
gen
```

- `word[0]` is the first character. Counting from 0 feels odd for a day or two. It helps to read the
  number as "how many characters come before it".
- `word[-1]` is the last character.
- `word[0:5]` is a *slice*: the characters from number 0 up to, but not including, number 5. If you
  leave out one side of the colon, the slice runs to that end.

Asking for a character that is not there is a mistake, and the program panics:

File `past/main.byn`:

```python
def main():
    word = "hydrogen"
    position = 20
    print(word[position])
```

```text
$ baryon run past
panic: index 20 is out of range for dimension 0 of length 8
  --> main.byn:4:16
backtrace, most recent call last:
  ...
```

> **In Python**
>
> The numbering and the slices are the same. One thing differs: a Python slice that runs past the
> end is quietly shortened, while Baryon treats it as a mistake.
>
> ```python
> word = "hydrogen"
> print(word[5:100])
> ```
>
> ```text
> gen
> ```

> **In Rust**
>
> Rust does not let you write `word[0]` for a string, because a character can take more than one
> byte of memory and the answer would be ambiguous. Baryon stores text the same way Rust does, as
> UTF-8, and counts characters for you, as Python does.

## What strings can do

Strings come with abilities of their own, called *methods*. You write the string, a point, and the
method's name:

File `methods/main.byn`:

```python
def main():
    title = "  The Origin of Species "
    print(title.strip())
    print(title.strip().upper())
    print(title.strip().lower())
    print(title.replace("Species", "Stars"))
    print("Origin" in title)
    print(title.find("Origin"))
    print(title.strip().startswith("The"))
```

```text
$ baryon run methods
The Origin of Species
THE ORIGIN OF SPECIES
the origin of species
  The Origin of Stars 
True
6
True
```

`strip` removes spaces from both ends, which you will want whenever a person has typed something. As
the second line shows, methods can follow one another: strip first, then change to capitals. `in`
asks whether one string is part of another, and `find` says at which position it starts, or -1 when
it is not there.

None of these changes `title`. Each gives you a new string and leaves the old one as it was. To keep
the result, give it a name: `clean = title.strip()`.

> **In Python**
>
> These methods have the same names and results. Python has more of them, such as `count` and
> `title`. If you try one that Baryon does not have, the compiler lists those it does.

## How do I compare text without minding capitals?

**Problem.** The answer may be `yes`, `Yes` or `YES `, and all three should count.

**Solution.** Clean the text first, then compare. Two equals signs ask "are these the same?":

File `compare/main.byn`:

```python
def main():
    answer = " YES "
    print(answer == "yes")
    print(answer.strip().lower() == "yes")
```

```text
$ baryon run compare
False
True
```

**Discussion.** `=` gives a name to a value, and `==` compares two values. The answer to a
comparison is `True` or `False`, which are the subject of the next chapter.

## How do I split a line into words?

**Problem.** You have a line such as `Mars,227.9,687` and need its three parts.

**Solution.** `split` cuts a string wherever it finds what you name:

File `splitting/main.byn`:

```python
def main() -> Raises[None, ValueError]:
    line = "Mars,227.9,687"
    parts = line.split(",")
    print(parts[0])
    print(float(parts[1]) * 2.0)
    print(f"{int(parts[2]) / 365.25:.2f} years")
```

```text
$ baryon run splitting
Mars
455.8
1.88 years
```

**Discussion.** The result is a *list*, several values under one name, which chapter 8 covers. Its
parts are numbered from 0 as characters are. The parts are text, so `float` and `int` turn them into
numbers. Without an argument, `line.split()` cuts at spaces.

## How do I join words with commas?

**Problem.** You have several words and want one line, with commas between them and none at the end.

**Solution.** `join` is `split` the other way round. The text to put *between* the words comes
first:

File `commas/main.byn`:

```python
def main():
    words = "iron nickel cobalt".split()
    print(", ".join(words))
    print("/".join(words))
```

```text
$ baryon run commas
iron, nickel, cobalt
iron/nickel/cobalt
```

**Discussion.** The two together replace one separator with another: split at spaces, join with
commas. `join` wants text, so a number has to become a string first. An f-string with
nothing but the blank does that: `f"{7.5}"`.

## What you learned

- Text goes in quotes. `+` joins it, `len` measures it, and square brackets look inside, counting
  from 0.
- F-strings fill in blanks, and a colon says how the value should look.
- `input` reads a line of text. `int` and `float` turn text into numbers.
- Methods such as `strip`, `lower`, `replace` and `split` give you new strings.

## Exercises

1. Ask for a person's first and last name, and print the initials, such as `A. L.`.
2. Ask for a temperature in Celsius and print it in Fahrenheit with one digit after the point.
3. Print the word `level` backward. A slice can take a third number, the step, and `[::-1]` steps
   backward through everything. Print whether the word is the same both ways.
4. Print a table of three foods and their prices, with the names pushed left and the prices pushed
   right with two digits.

The answers are in [Answers to the exercises](answers-1.md).
