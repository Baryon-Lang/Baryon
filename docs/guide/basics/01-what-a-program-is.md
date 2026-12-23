# 1. What a program is

A program is a list of instructions for a computer, written down so that the computer can follow
them without you. This chapter shows a whole program, says what each line of it does, and follows
it from the text you type to the answer on the screen. You do not need to install anything yet;
that is the next chapter.

## A first program

Here is a complete program. It works out how long light takes to travel from the Sun to the Earth.

File `sunlight/main.byn`:

```python
def main():
    distance = 149600000.0
    speed = 299792.458
    seconds = distance / speed
    print("Light from the Sun takes", seconds, "seconds to reach us")
```

When a computer runs it, this appears on the screen:

```text
$ baryon run sunlight
Light from the Sun takes 499.0118864164355 seconds to reach us
```

Every program in this book is shown this way. First comes the program itself, under the name of the
file it is kept in. Then comes the command that runs it, on the line that starts with a dollar sign,
and under that line is what the program prints. All of it is real: every program in the book was
run, and what you see is what it printed.

## Reading it line by line

You can already guess most of it. Line by line:

- `def main():` starts the part of the program that the computer runs. Every Baryon program has a
  part called `main`, and the computer begins there. The lines that belong to `main` are moved four
  spaces to the right, or *indented*, so you can see at a glance what is inside it.
- `distance = 149600000.0` gives a number a name. The number is the distance from the Sun to the
  Earth in kilometers. From here on, `distance` means that number.
- `speed = 299792.458` names a second number, the speed of light in kilometers per second.
- `seconds = distance / speed` divides one by the other, `/` being the sign for division, and names
  the result.
- `print(...)` puts what is between its round brackets on the screen. The words inside double quotes
  appear exactly as written. `seconds` has no quotes, so the computer prints the number that the
  name stands for.

The computer does these one at a time, from top to bottom. It never skips ahead, never guesses what
you meant, and never gets bored. Most of learning to program is learning to say what you mean in
steps that small.

If you change `149600000.0` to `227900000.0`, the distance from the Sun to Mars, the program answers
the same question for Mars. That is why numbers get names: the recipe stays, and the ingredients
change.

> **In Python**
>
> Python is the language Baryon looks most like, and probably the most widely taught language in the
> world. The same program in Python:
>
> ```python
> distance = 149600000.0
> speed = 299792.458
> seconds = distance / speed
> print("Light from the Sun takes", seconds, "seconds to reach us")
> ```
>
> ```text
> Light from the Sun takes 499.0118864164355 seconds to reach us
> ```
>
> The four lines are the same. Python does not need `def main():` around them, because it runs a
> file from its first line to its last. Baryon always starts at `main`.

## About the boxes

Boxes like the one above compare Baryon with other languages. Those marked **In Python** are for
readers who have seen some Python, and for anyone curious about it. Those marked **In Rust** appear
where a program's memory is the subject, because Rust is the language best known for keeping memory
safe. The book makes sense without them. If you have never programmed, skip every box on your first
reading; you will miss nothing you need.

## From text to answer

A computer's processor cannot read `distance / speed`. It follows *machine code*, very small
instructions written as numbers: fetch this number, divide it by that one, store the result there.
Something has to translate.

In Baryon that something is the *compiler*, a program called `baryon`. When you ask it to run your
program, it does three things:

1. **It reads** your text and checks it. If something does not make sense, such as a name that was
   never given a value, it stops here and tells you where.
2. **It translates** the whole program into machine code and saves the result as a file.
3. **It runs** that file.

The check in step 1 matters more than it seems. Suppose a program works for an hour and has a
mistake in its last line. The compiler reads the last line before the hour starts.

Here is the first program again with the name `speed` misspelled in one place:

File `misspelled/main.byn`:

```python
def main():
    distance = 149600000.0
    speed = 299792.458
    seconds = distance / sped
    print("Light from the Sun takes", seconds, "seconds to reach us")
```

```text
$ baryon run misspelled
error: undefined name `sped`
 --> main.byn:4:26
  |
4 |     seconds = distance / sped
  |                          ^^^^ not defined in this scope

```

This is an *error message*. It looks unfriendly the first time, but it is a helpful thing with a
fixed shape, and you will read many of them:

- The first line says what is wrong: nothing is called `sped`.
- The line with the arrow says where: the file `main.byn`, line 4, and how many characters along.
- Then it shows that line, with marks under the exact spot.

Nothing ran, and nothing was harmed. You fix the spelling and try again. People who write programs
for a living see messages like this all day.

> **In Python**
>
> Python translates as it goes, one line at a time, so it finds a mistake only when it arrives at
> it. Everything before the mistake has already happened:
>
> ```python
> distance = 149600000.0
> speed = 299792.458
> print("working...")
> seconds = distance / sped
> ```
>
> ```text
> working...
> Traceback (most recent call last):
>   File "example.py", line 4, in <module>
>     seconds = distance / sped
>                          ^^^^
> NameError: name 'sped' is not defined. Did you mean: 'speed'?
> ```
>
> In a short program that makes no difference. In one that works for an hour first, it costs an
> hour.

## Why Baryon

There are hundreds of programming languages, and most of them could print the answer above. Baryon
was made for one kind of work: calculating things. It tries to join two qualities that usually come
apart.

- **It is easy to read.** A Baryon program looks like the steps you would write on paper.
- **It is fast.** The compiler turns the whole program into machine code before it starts, so a
  calculation with a billion steps takes about a second instead of a minute or more.

You do not need mathematics beyond school arithmetic for this book. The examples count, measure,
sort and draw things, and the last chapter moves the planets around the Sun.

## How to use this book

Type the programs in yourself, even though you could copy them. Typing makes you look at every
character, and the mistakes you make are half of the lesson. When a program works, change something
in it and guess what will happen before you run it.

Each chapter from the third on ends with a few *recipes*, answers to questions of the form "how do
I...?", and with exercises. The answers to the exercises are at the back of the book.

## What you learned

- A program is a list of steps, done in order from the top of `main` to the bottom.
- `=` gives a value a name, and `print` shows values on the screen.
- The compiler checks the whole program and turns it into machine code before anything runs.
- An error message says what is wrong and where.
