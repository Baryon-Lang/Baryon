# 11. Who owns a value

You have met the message "was moved" already. This chapter explains it. The idea behind it, that
every value has one owner, is what makes Baryon both fast and safe, and it is the one part of the
language that will be new to you even if you have programmed before. Take it slowly.

## Where values live

A running program keeps its values in the computer's *memory*, a very long row of numbered boxes. A
number takes a few boxes, always the same count. A list can be any size and can grow, so the program
asks the computer for a piece of memory to put its items in. When the list is no longer needed, that
piece has to be given back. If a program never gives anything back, it needs more and more memory
until none is left.

So who gives it back, and when? This question has occupied language designers for sixty years. If
memory is given back too early, the program reads boxes that now hold something else. If it is given
back twice, the bookkeeping is ruined. There are three common answers:

1. The programmer does it by hand, and must never make a mistake. C works this way.
2. A helper runs along with the program, watches which values are still in use, and clears up the
   rest. Python works this way. It is safe, and the watching costs time and memory.
3. The compiler works it out before the program runs. Baryon works this way, and so does Rust.

For the compiler to work it out, one rule has to hold: **every value has exactly one owner.** The
owner is usually a variable. When the owner goes away, the value goes with it.

File `owner/main.byn`:

```python
def average_of_squares(count: int) -> f64:
    squares = [f64(i * i) for i in range(count)]
    return sum(squares) / len(squares)


def main():
    print(average_of_squares(1000))
```

```text
$ baryon run owner
332833.5
```

The variable `squares` owns a list of a thousand floats. When the function returns, `squares` is
gone, and so the list's memory is given back, right there. You write nothing for it, and nothing
runs in the background.

## Moving

If a value has one owner, what does `b = a` mean? The value gets a new owner, and `a` has nothing
any more:

File `moving/main.byn`:

```python
def main():
    a = [1.5, 2.5, 4.0]
    b = a
    print("b has", b)
    print("a has", a)
```

```text
$ baryon check moving
error: `a` was moved
 --> main.byn:5:20
  |
5 |     print("a has", a)
  |                    ^ read after the move
 ::: main.byn:3:9
  |
3 |     b = a
  |         - `a` moved here
  = note: a value has one owner, so once it is moved `a` no longer holds it; to keep both, move a copy: `b = a.copy()`

checked 1 file(s): 1 error(s)
```

Think of a book. If I give you my book, you have it and I do not. We do not both have it, and
nothing was photocopied. The message shows both places: where the list was given away, and where the
program tried to use it afterward.

If you want two, say so:

File `copying/main.byn`:

```python
def main():
    a = [1.5, 2.5, 4.0]
    b = a.copy()
    b.append(100.0)
    print("a has", a)
    print("b has", b)
```

```text
$ baryon run copying
a has [1.5, 2.5, 4.0]
b has [1.5, 2.5, 4.0, 100.0]
```

Copying a list of ten million numbers takes time and memory. That is why Baryon never does it behind
your back. When a large copy is made, the word `copy` stands in your program.

> **In Python**
>
> `b = a` makes a second name for the same list. No copy, no move, and a change through one name
> shows through the other:
>
> ```python
> a = [1.5, 2.5, 4.0]
> b = a
> b.append(100.0)
> print("a has", a)
> ```
>
> ```text
> a has [1.5, 2.5, 4.0, 100.0]
> ```
>
> Python's helper counts how many names each value has and clears it up when the count reaches zero.

> **In Rust**
>
> Rust's rule is the same, and so is its message. Its word for copying is `clone`:
> `let mut b = a.clone();`.

## What moves and what copies

Numbers do not move:

File `numbers/main.byn`:

```python
def main():
    a = 7
    b = a
    b += 1
    print(a, b)
```

```text
$ baryon run numbers
7 8
```

A number is so small that copying it is as quick as anything else the computer could do. So numbers,
`True` and `False`, and enums are always copied, and you never have to think about it.

Text, lists, dictionaries, arrays, and structs *move*. A struct made only of numbers can ask to be
copied instead, with the word `Copy`:

File `points/main.byn`:

```python
class Point(Struct, Copy):
    x: f64
    y: f64


def main():
    start = Point(0.0, 0.0)
    here = start
    here.x += 3.0
    print(start, here)
```

```text
$ baryon run points
Point(x=0.0, y=0.0) Point(x=3.0, y=0.0)
```

Without `Copy`, `here = start` would move the point, and the last line would be an error.

| These are copied | These move |
| --- | --- |
| `int`, `float`, `bool`, enums | `str`, `list`, `dict`, arrays, tables |
| structs declared `Copy` | all other structs |
| tuples of the above | tuples with something in them that moves |

## Lending to a function

If handing a list to a function moved it, you could use each list only once. It does not. A function
*borrows* what it is given. It may look, and when it returns, you still have it:

File `lending/main.byn`:

```python
def largest_gap(values: list[f64]) -> f64:
    widest = 0.0
    for i in range(1, len(values)):
        widest = max(widest, values[i] - values[i - 1])
    return widest


def main():
    arrivals = [0.0, 1.5, 1.9, 6.2, 7.0]
    print("widest gap:", largest_gap(arrivals))
    print("still mine:", arrivals)
```

```text
$ baryon run lending
widest gap: 4.300000000000001
still mine: [0.0, 1.5, 1.9, 6.2, 7.0]
```

You lent me your book, I read it, and I gave it back. Nothing was copied, however long the list. A
borrower may not write in the book:

File `scribble/main.byn`:

```python
def largest(values: list[f64]) -> f64:
    values[0] = 0.0
    return max(values)


def main():
    print(largest([3.0, 1.0]))
```

```text
$ baryon check scribble
error: `values` is a read-only parameter, so it cannot be changed
 --> main.byn:2:5
  |
2 |     values[0] = 0.0
  |     ^^^^^^^^^ changed here
  = note: to change the caller's value, declare `values: InOut[list[f64]]`; to change a copy, start with `work = values.copy()`

checked 1 file(s): 1 error(s)
```

And a borrower may not give the book away, since it is not theirs. Returning it is a way of giving
it away:

File `giveaway/main.byn`:

```python
def longer(a: list[f64], b: list[f64]) -> list[f64]:
    if len(a) >= len(b):
        return a
    return b


def main():
    print(longer([1.0], [2.0, 3.0]))
```

```text
$ baryon check giveaway
error: `a` is borrowed from the caller, so it cannot be moved
 --> main.byn:3:16
  |
3 |         return a
  |                ^ moved here
  = note: a call only lends its values, so the function cannot store or return one; move a copy instead: `return a.copy()`, or take it over with `a: Owned[list[f64]]`

error: `b` is borrowed from the caller, so it cannot be moved
 --> main.byn:4:12
  |
4 |     return b
  |            ^ moved here
  = note: a call only lends its values, so the function cannot store or return one; move a copy instead: `return b.copy()`, or take it over with `b: Owned[list[f64]]`

checked 1 file(s): 2 error(s)
```

`return a.copy()` would be fine, because the copy belongs to the function.

> **In Rust**
>
> Rust writes the borrowing out: the function takes `values: &[f64]`, and the call says
> `largest_gap(&arrivals)`. Leave out the `&`, and the list moves into the function. Baryon turns
> the two around. Borrowing is what you nearly always want, so it is what you get when you write
> nothing.

## Lending for changes

Sometimes changing the value is the whole point. Then the function says so with `InOut`: the value
goes in, and comes out changed:

File `doubling/main.byn`:

```python
def double_all(values: InOut[list[f64]]):
    for i in range(len(values)):
        values[i] *= 2.0


def main():
    doses = [1.0, 2.5, 0.5]
    double_all(doses)
    print(doses)
```

```text
$ baryon run doubling
[2.0, 5.0, 1.0]
```

This is the exception that chapter 7 spoke of. The first line of a function tells you whether your
value can be different afterward. If there is no `InOut`, it cannot.

> **In Python**
>
> Any function may change a list it is given, and its first line does not tell:
>
> ```python
> def average_without_extremes(values):
>     values.sort()
>     values.pop()
>     values.pop(0)
>     return sum(values) / len(values)
>
>
> doses = [1.0, 2.5, 0.5, 9.0]
> print(average_without_extremes(doses))
> print(doses)
> ```
>
> ```text
> 1.75
> [1.0, 2.5]
> ```
>
> The answer is right, and two measurements are gone from the caller's list.

> **In Rust**
>
> `InOut[list[f64]]` is Rust's `&mut Vec<f64>`, and Rust asks for the mark at the call as well:
>
> ```rust
> fn double_all(values: &mut Vec<f64>) {
>     for value in values.iter_mut() {
>         *value *= 2.0;
>     }
> }
>
> fn main() {
>     let mut doses = vec![1.0, 2.5, 0.5];
>     double_all(&mut doses);
>     println!("{doses:?}");
> }
> ```
>
> ```text
> [2.0, 5.0, 1.0]
> ```

## Giving to a function

The third possibility is that the function keeps the value for good. It says so with `Owned`:

File `giving/main.byn`:

```python
class Album(Struct):
    title: str
    songs: list[str]


def make_album(title: str, songs: Owned[list[str]]) -> Album:
    return Album(title.copy(), songs)


def main():
    songs = ["Sunrise", "Noon"]
    album = make_album("A Day", songs)
    print(album)
```

```text
$ baryon run giving
Album(title='A Day', songs=['Sunrise', 'Noon'])
```

The list `songs` moves into the function and from there into the album, without a copy. After the
call, `main` no longer has it. The title was only borrowed, so the album needs a copy of it.

The three ways to take a value, side by side:

| A parameter written | The function may | Afterward the caller |
| --- | --- | --- |
| `values: list[f64]` | read it | still has it, unchanged |
| `values: InOut[list[f64]]` | read and change it | still has it, maybe changed |
| `values: Owned[list[f64]]` | do anything, and keep it | has it no longer |

Begin with the first. Move to the second when the function's job is to change something. You will
need the third least of all.

## One at a time

While somebody is changing a value, nobody else may use it. Here one call is asked to read a list
and to change it at the same time:

File `both/main.byn`:

```python
def add_all(target: InOut[list[f64]], more: list[f64]):
    for value in more:
        target.append(value)


def main():
    values = [1.0, 2.0]
    add_all(values, values)
    print(values)
```

```text
$ baryon check both
error: `values` is changed by this call and also passed to it
 --> main.byn:8:21
  |
8 |     add_all(values, values)
  |                     ^^^^^^ `values` again
 ::: main.byn:8:13
  |
8 |     add_all(values, values)
  |             ------ `values` is passed as `InOut`
  = note: a value this call changes cannot also be read through another argument; pass a copy: `values.copy()`

checked 1 file(s): 1 error(s)
```

Imagine it ran. The loop takes the next item of `more`, and appends it to `target`, which is the
same list, so now `more` is longer. The end moves away as fast as the loop walks. It would never
finish.

The rule stops the same mistake in a loop:

File `growing/main.byn`:

```python
def main():
    values = [1.0, 2.0]
    for value in values:
        values.append(value * 10.0)
```

```text
$ baryon check growing
error: `values` cannot be changed while a loop goes over it
 --> main.byn:4:9
  |
4 |         values.append(value * 10.0)
  |         ^^^^^^ changed here
 ::: main.byn:3:18
  |
3 |     for value in values:
  |                  ------ the loop goes over `values` here
  = note: loop over a copy instead: `for value in values.copy():`

checked 1 file(s): 1 error(s)
```

> **In Python**
>
> The same loop in Python, with a limit so that it ends:
>
> ```python
> values = [1.0, 2.0]
> for value in values:
>     values.append(value * 10.0)
>     if len(values) > 6:
>         break
> print(values)
> ```
>
> ```text
> [1.0, 2.0, 10.0, 20.0, 100.0, 200.0, 1000.0]
> ```

> **In Rust**
>
> Rust calls this rule "one writer or many readers", and enforces it everywhere:
>
> ```rust
> fn main() {
>     let mut values = vec![1.0, 2.0];
>     for value in &values {
>         values.push(value * 10.0);
>     }
> }
> ```
>
> ```text
> error[E0502]: cannot borrow `values` as mutable because it is also borrowed as immutable
>  --> example.rs:4:9
>   |
> 3 |     for value in &values {
>   |                  -------
>   |                  |
>   |                  immutable borrow occurs here
>   |                  immutable borrow later used here
> 4 |         values.push(value * 10.0);
>   |         ^^^^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
>
> error: aborting due to 1 previous error
>
> For more information about this error, try `rustc --explain E0502`.
> ```

The rule has a reward. Because the compiler knows that nobody else is looking at a value while it
changes, it can rearrange the work and do several steps at once. That is a large part of why Baryon
programs are fast, and chapter 20 shows it.

[Recipes for ownership](11b-ownership-recipes.md), the second half of this chapter, shows what to do
in the situations that come up most.
