# 11b. Recipes for ownership

The rules of [chapter 11](11-who-owns-a-value.md) are few. This part goes through the places where
beginners run into them, and says what to write.

## How do I keep an item from a list?

**Problem.** You want to remember one name out of a list of names, and the compiler says that it
cannot be moved out.

File `takeout/main.byn`:

```python
def main():
    names = ["Vega", "Sirius", "Rigel"]
    favorite = names[1]
    print(favorite, names)
```

```text
$ baryon check takeout
error: `names[1]` belongs to `names`, so it cannot be moved out
 --> main.byn:3:16
  |
3 |     favorite = names[1]
  |                ^^^^^^^^ moved out of an element
  = note: move a copy instead: `favorite = names[1].copy()`

checked 1 file(s): 1 error(s)
```

**Solution.** Take a copy:

File `takeout/main.byn`:

```python
def main():
    names = ["Vega", "Sirius", "Rigel"]
    favorite = names[1].copy()
    print(favorite, names)
```

```text
$ baryon run takeout
Sirius ['Vega', 'Sirius', 'Rigel']
```

**Discussion.** The list owns its items. If you could move one out, there would be a hole in the
list. You need the copy only to *keep* the item. `print(names[1])` reads it in place and needs none,
and neither does a list of numbers, since numbers are copied anyway. `.copy()` works on your own
types from chapter 10 as well, and copies every field.

> **In Rust**
>
> The same line fails in Rust for the same reason, `cannot move out of index`, and
> `names[1].clone()` is the same cure.

## How do I keep the best item of a loop?

**Problem.** A loop looks for the longest word, and you want it after the loop.

**Solution.** Copy each new best, or remember its index and leave the item where it is:

File `longest/main.byn`:

```python
def main():
    words = ["ion", "neutrino", "quark"]

    longest = ""
    for word in words:
        if len(word) > len(longest):
            longest = word.copy()
    print(longest)

    best = 0
    for i in range(len(words)):
        if len(words[i]) > len(words[best]):
            best = i
    print(words[best])
```

```text
$ baryon run longest
neutrino
neutrino
```

**Discussion.** In `for word in words`, the variable `word` borrows each item for one round. The
second form makes no copies at all, which matters if the items are large.

## How do I put a variable into a list and go on using it?

**Problem.** After `rows.append(row)`, the compiler says that `row` was moved.

**Solution.** Usually you want a fresh row for each round anyway, so make it inside the loop. If you
need the value afterward, append a copy:

File `rows/main.byn`:

```python
def main():
    rows: list[list[int]] = []
    for size in range(1, 4):
        row = [size * column for column in range(1, 4)]
        rows.append(row)
    print(rows)

    history: list[list[int]] = []
    state = [0, 0]
    for step in range(3):
        state[step % 2] += 1
        history.append(state.copy())
    print(history)
    print(state)
```

```text
$ baryon run rows
[[1, 2, 3], [2, 4, 6], [3, 6, 9]]
[[1, 0], [1, 1], [2, 1]]
[2, 1]
```

**Discussion.** The two halves look alike and are not. In the first, every row is new, and moving it
into the list costs nothing. In the second, there is one `state` that goes on changing, and the
history needs a photograph of it at every step.

> **In Python**
>
> Leave out the copy in Python and you get the best-known surprise of the language, a history in
> which every entry is the last state:
>
> ```python
> history = []
> state = [0, 0]
> for step in range(3):
>     state[step % 2] += 1
>     history.append(state)
> print(history)
> ```
>
> ```text
> [[2, 1], [2, 1], [2, 1]]
> ```

## How do I swap two values?

**Problem.** Two variables should trade places.

**Solution.** Write them on one line:

File `swap/main.byn`:

```python
def main():
    left = [1, 2]
    right = [3, 4, 5]
    left, right = right, left
    print(left, right)
```

```text
$ baryon run swap
[3, 4, 5] [1, 2]
```

**Discussion.** Both lists move at once, so each has an owner at every moment. Nothing is copied.
This is useful in simulations that keep an old state and a new one and trade them after each step.

## How do I return a value that I built?

**Problem.** Does a function that returns a large list copy it?

**Solution.** No. Returning moves it out:

File `building/main.byn`:

```python
def primes_below(limit: int) -> list[int]:
    found: list[int] = []
    for n in range(2, limit):
        prime = True
        for p in found:
            if n % p == 0:
                prime = False
                break
        if prime:
            found.append(n)
    return found


def main():
    primes = primes_below(50)
    print(len(primes), "primes, the last is", primes[-1])
```

```text
$ baryon run building
15 primes, the last is 47
```

**Discussion.** The list has one owner at a time: first `found`, then `primes`. Return what you
build, and do not worry about its size.

## How do I choose between sharing and copying?

**Problem.** Two parts of a program need the same large table.

**Solution.** Let one place own it, usually `main`, and lend it to every function that needs it:

File `sharing/main.byn`:

```python
def count_above(values: list[f64], limit: f64) -> int:
    count = 0
    for value in values:
        if value > limit:
            count += 1
    return count


def describe(values: list[f64]) -> str:
    return f"{len(values)} values, {count_above(values, 0.5)} above one half"


def main():
    values = [0.1 * i for i in range(10)]
    print(describe(values))
    print(count_above(values, 0.8))
```

```text
$ baryon run sharing
10 values, 4 above one half
1
```

**Discussion.** `describe` borrows the list and lends it on. Borrowing costs nothing at any size and
as often as you like. Good programs have a few owners near the top and many borrowers below. If you
find yourself writing `.copy()` in many places, look for a function that takes `Owned` or keeps
something that it could have borrowed.

## How do I use a name again after a move?

**Problem.** You gave a list away and want to start a new one under the old name.

**Solution.** Give the name a new value:

File `again/main.byn`:

```python
def main():
    a = [1, 2]
    b = a
    a = [0]
    print(a, b)
```

```text
$ baryon run again
[0] [1, 2]
```

**Discussion.** Only the value moved. The name `a` is still there, with nothing in it, and it can
own something else.

## How do I let a method keep what it is given?

**Problem.** A team has a list of members, and a method adds one.

**Solution.** The method changes the team and keeps the name, so it says both:

File `team/main.byn`:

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
$ baryon run team
Team(name='Blue', members=['Ann', 'Ben'])
```

**Discussion.** Without `Owned`, `person` would be borrowed, and the method would have to append
`person.copy()`. Both work. `Owned` saves a copy when the caller no longer needs the text.

## When the compiler says no

These are the messages of this chapter, with what they mean:

| The message says | What happened | What to do |
| --- | --- | --- |
| `a` was moved | You used a value after giving it away | Use it before, or give away `a.copy()` |
| `a[0]` belongs to `a` | You tried to take an item out of a list | `a[0].copy()` |
| is a read-only parameter | A function changes what it borrowed | Declare `InOut[...]`, or change a copy |
| is borrowed from the caller | A function gives away what it borrowed | Return a copy, or take it `Owned[...]` |
| changed while a loop goes over it | A loop changes its own list | Build a new list |
| is changed by this call and also passed to it | One call reads and changes the same value | Pass a copy to one side |

The compiler's own note under each message says the same. Do what the note says, and then ask
yourself whether you agree with it. After a few weeks you will see these places coming.

## What you learned

- Every value has one owner. When the owner goes away, the memory is given back.
- `b = a` moves a list and copies a number. `.copy()` makes a second list.
- Functions borrow. `InOut` lets them change what they borrow, and `Owned` hands it over for good.
- While a value is being changed, nobody else can use it.
