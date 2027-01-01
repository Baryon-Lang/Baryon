# 2. Install Baryon and run a program

In this chapter you put Baryon on your computer, write a program into a file and run it. You need a
Mac with an Apple processor (an M1 or later) or a computer that runs Linux.

## The terminal

You will talk to Baryon through the *terminal*, a window where you type a command, press Enter and
read the answer. On a Mac, open **Applications**, then **Utilities**, then **Terminal**. On Linux,
look for **Terminal** among your programs.

The terminal is always "in" one folder, called the *current folder*, and commands work on the files
there. Four commands get you around:

| Command | What it does |
| --- | --- |
| `pwd` | Shows which folder you are in |
| `ls` | Lists what is in it |
| `mkdir hello` | Makes a new folder called `hello` |
| `cd hello` | Goes into the folder `hello`; `cd ..` goes back out |

In this book a line that starts with `$` is a command for the terminal. The `$` stands for the
terminal waiting for you, so do not type it.

## Installing

Installing takes about five minutes and is a matter of copying commands into the terminal. They
change a little with every release, so they are kept in one place on the web:

**<https://baryon-lang.github.io/Baryon/guide/install.html>**

Follow the steps for your computer. They install two things: `baryon`, and a tool called `clang`
that `baryon` uses to make machine code. At the end, this command:

```sh
baryon --version
```

prints `baryon` and a version number. If it prints `command not found` instead, close the terminal
window, open a new one and try again. If that does not help, the page above has a section for what
can go wrong.

## An editor

A program is kept in a plain text file. A word processor will not do, because it saves fonts and
margins along with the words. Use a *code editor*. Visual Studio Code is free, runs on a Mac and on
Linux, and has an extension for Baryon that colors your code and underlines mistakes while you
type. The page <https://baryon-lang.github.io/Baryon/guide/vscode.html> shows how to set it up.

## Your first program

1. In the terminal, make a folder for your work and go into it:

   ```sh
   mkdir baryon-book
   cd baryon-book
   ```

2. Make a folder for the first program. In Baryon every program has a folder of its own:

   ```sh
   mkdir hello
   ```

3. In your editor, make a new file in that folder called `main.byn`, and type this into it:

File `hello/main.byn`:

```python
def main():
    print("Hello, world!")
```

4. Save the file. Go back to the terminal and run it:

```text
$ baryon run hello
Hello, world!
```

That is your first program. The command has three parts: `baryon` is the compiler, `run` is what you
want it to do, and `hello` is the *folder* that holds the program, not the file. The first run of a
program can take a moment, because Baryon is translating it. Run it again without a change and it
starts at once.

If something else appeared, compare your file with the listing one character at a time. The usual
suspects are a missing colon at the end of the first line, a missing quote, and a second line that
is not indented by four spaces.

> **In Python**
>
> In Python you would type `python3 hello.py`, naming the file. Baryon runs a folder, because larger
> programs are made of several files and it finds them all. The rest is the same:
>
> ```python
> print("Hello, world!")
> ```
>
> ```text
> Hello, world!
> ```

## Checking without running

`baryon check` reads a program and reports its mistakes without running it. It is quick, so use it
often. Here is a program with two mistakes:

File `mistakes/main.byn`:

```python
def main():
    print("Two and two make", 2 + 2)
    print("Three and three make", 3 + tree)
    print("Four and four make", 4 + fuor)
```

```text
$ baryon check mistakes
error: undefined name `tree`
 --> main.byn:3:39
  |
3 |     print("Three and three make", 3 + tree)
  |                                       ^^^^ not defined in this scope

error: undefined name `fuor`
 --> main.byn:4:37
  |
4 |     print("Four and four make", 4 + fuor)
  |                                     ^^^^ not defined in this scope

checked 1 file(s): 2 error(s)
```

It reports both at once, and nothing is printed by the program itself, because the program never
started. Fix the first message first. Often one mistake causes several messages, and the rest go
away with it.

Some mistakes are about how the text is put together, its *syntax*. Leave out the closing quote:

File `unclosed/main.byn`:

```python
def main():
    print("Hello, world!)
```

```text
$ baryon check unclosed
error: this string is never closed
 --> main.byn:2:11
  |
2 |     print("Hello, world!)
  |           ^^^^^^^^^^^^^^^ the string starts here
  = note: close it with the same quote it opens with

error: unexpected EOF while parsing
 --> main.byn:3:1
  |
3 | 
  | ^

checked 1 file(s): 2 error(s)
```

The computer cannot tell where your text was meant to end. The first message shows where it began.
The second one, about the end of the file (`EOF`), is a result of the first: still looking for the
quote, the compiler ran out of file.

A forgotten colon is the other slip that everybody makes:

File `nocolon/main.byn`:

```python
def main()
    print("Hello, world!")
```

```text
$ baryon check nocolon
error: expected `:`, found newline
 --> main.byn:1:11
  |
1 | def main()
  |           ^ expected `:`

checked 1 file(s): 1 error(s)
```

"Newline" is the compiler's word for the end of a line.

## Notes to yourself

Everything after a `#` on a line is a *comment*. The computer ignores it. Comments are for people,
and the person who needs them most is you, next month:

File `comments/main.byn`:

```python
def main():
    # The Moon's distance changes by about 10% during a month. This is the average.
    kilometers = 384400.0
    print(kilometers * 0.621371, "miles")  # one kilometer is 0.621371 miles
```

```text
$ baryon run comments
238855.0124 miles
```

A good comment says why, or where a number came from. The code already says what.

## Making a program you can keep

`baryon run` translates your program and runs it at once. `baryon build` translates it and leaves
you the result, a program file you can start later without `baryon`. After the folder, say what the
file should be called:

```text
$ baryon build hello hello/program
built hello/program from 1 file(s)
```

Now `hello/program` is a program like any other on your computer, and you can start it by typing its
path:

```sh
./hello/program
```

You can give that file to a friend with the same kind of computer, and it will run there, with no
Baryon installed. On Linux, your friend's system must be at least as new as yours.

> **In Python**
>
> A Python program needs Python on the machine where it runs, and usually the same version of every
> library it was written with. A Baryon program is one file with everything in it.

## What you learned

- Each program lives in a folder with a file called `main.byn`.
- `baryon run hello` runs the program in the folder `hello`, `baryon check hello` only looks for
  mistakes, and `baryon build hello hello/program`
  makes a program file to keep.
- Text after `#` is a comment, for people.
