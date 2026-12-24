# Ownership errors and how to fix them

Python frees memory with a garbage collector, so two names can share one list and either can
change it. Baryon has no garbage collector. Every value has exactly one owner, a variable, a field
or an element, and it is freed where its owner ends, at a point the source shows. The compiler
checks that rule before the program runs, which is what lets Baryon run at the speed of C without
reading freed memory, freeing a value twice, or letting two names change one array at once.

This page is the second half of [How strict the compiler is](compiler-checks.md): the errors that
come from ownership, each with a short program, the message `baryon check` prints, and the fix.
CI checks every program and message on this page exactly as shown. The rules themselves, with the
reasons, are in [Values and references](../reference/values-and-references.md).

Numbers, `bool`, enums, `Fixed` arrays, tuples of those, and structs declared `Copy` are *copy
types*: using one copies it, as in Python, and none of the errors below can happen to them. A
`str`, a `list`, a `dict`, an `Array` and any other struct *moves*.

## 1. Moves

`b = a` moves the value from `a` to `b`, so `a` holds nothing until it is assigned again. Passing
a value to an `Owned` parameter moves it too. Python would make two names for one list instead.

File `moves/main.byn`:

```python
class Particle(Struct):
    mass: f64
    name: str


class Sample(Struct, Copy):
    value: f64
    label: str


def consume(values: Owned[list[f64]]) -> f64:
    return values[0]


def main():
    a = [1.0, 2.0, 3.0]
    b = a
    print(len(a))
    print(consume(b))
    print(len(b))
    names = ["H", "He"]
    first = names[0]
    p = Particle(1.0, "e")
    q = p
    print(first, p.mass, q.mass)
```

```text
$ baryon check moves
error: `Sample` is declared `Copy`, but its field `label` has type `str`, which is not a copy type
 --> main.byn:8:12
  |
8 |     label: str
  |            ^^^ not a copy type
  = note: remove `Copy`; the struct then moves, and `.copy()` is written where a second one is wanted

error: `a` was moved
  --> main.byn:18:15
   |
18 |     print(len(a))
   |               ^ read after the move
  ::: main.byn:17:9
   |
17 |     b = a
   |         - `a` moved here
   = note: a value has one owner, so once it is moved `a` no longer holds it; to keep both, move a copy: `b = a.copy()`

error: `b` was moved
  --> main.byn:20:15
   |
20 |     print(len(b))
   |               ^ read after the move
  ::: main.byn:19:19
   |
19 |     print(consume(b))
   |                   - `b` moved here
   = note: a value has one owner, so once it is moved `b` no longer holds it; to keep both, move a copy: `print(consume(b.copy()))`

error: `names[0]` belongs to `names`, so it cannot be moved out
  --> main.byn:22:13
   |
22 |     first = names[0]
   |             ^^^^^^^^ moved out of an element
   = note: move a copy instead: `first = names[0].copy()`

error: `p` was moved
  --> main.byn:25:18
   |
25 |     print(first, p.mass, q.mass)
   |                  ^ read after the move
  ::: main.byn:24:9
   |
24 |     q = p
   |         - `p` moved here
   = note: a value has one owner, so once it is moved `p` no longer holds it; to keep both, move a copy: `q = p.copy()`

checked 1 file(s): 5 error(s)
```

| Python habit | Write instead |
| --- | --- |
| `b = a`, then use both | Keep using `a`, or move a copy: `b = a.copy()`, which says in the source that the data is copied |
| Use a list after passing it to an `Owned` parameter | Pass a copy, `consume(b.copy())`, or use the list before the call |
| `first = names[0]` for a `str` or a list | `names[0].copy()`; the list still owns its element. Reading it in place, `print(names[0])`, needs no copy, and neither does a swap, `names[i], names[j] = names[j], names[i]` |
| `c = text[0]` or `word = text[2:5]` | The same: a character or a slice of a text is a new text, so it needs no copy, nor does `c` kept in `for c in text:` |
| `q = p` for a struct, then use both | Move a copy, `q = p.copy()`, which copies each field ([What `.copy()` makes](../reference/copy-types.md#what-copy-makes)) |
| A `Copy` struct with a `str` field | Remove `Copy`; only a struct of copy types can be one |

## 2. Parameters are read-only

A parameter borrows the caller's value and cannot change it, unless it is declared `InOut[T]`. A
method's `self` is the same: `self: InOut[Self]` lets it change the struct. A borrowed parameter
cannot be moved, by returning it or keeping it, since the caller still owns it.

File `borrowed/main.byn`:

```python
class Counter(Struct):
    count: int

    def tick(self):
        self.count += 1


def reset(values: list[f64]):
    values[0] = 0.0


def keep(values: list[f64]) -> list[f64]:
    return values


def main():
    c = Counter(0)
    c.tick()
    v = [1.0, 2.0]
    reset(v)
    print(c.count, keep(v))
```

```text
$ baryon check borrowed
error: `self` is a read-only parameter, so it cannot be changed
 --> main.byn:5:9
  |
5 |         self.count += 1
  |         ^^^^^^^^^^ changed here
  = note: to change the struct, declare the method's first parameter `self: InOut[Self]`

error: `values` is a read-only parameter, so it cannot be changed
 --> main.byn:9:5
  |
9 |     values[0] = 0.0
  |     ^^^^^^^^^ changed here
  = note: to change the caller's value, declare `values: InOut[list[f64]]`; to change a copy, start with `work = values.copy()`

error: `values` is borrowed from the caller, so it cannot be moved
  --> main.byn:13:12
   |
13 |     return values
   |            ^^^^^^ moved here
   = note: a call only lends its values, so the function cannot store or return one; move a copy instead: `return values.copy()`, or take it over with `values: Owned[list[f64]]`

checked 1 file(s): 3 error(s)
```

The fixes are in the notes: `def reset(values: InOut[list[f64]])`, `def tick(self: InOut[Self])`,
and `return values.copy()` or `values: Owned[list[f64]]`. The caller writes nothing different:
`reset(v)` changes `v` once `reset` declares `InOut`, and the signature is where a reader looks to
see what a call can change.

## 3. One change at a time

While a call can change a value, nothing else in the same call or the same statement may use it.
That guarantee is what lets the compiler tell the optimizer that two arrays never overlap, which
NumPy and C cannot promise. The same rule stops a loop from changing the list it is going over,
keeps a slice from outliving the line that made it, and keeps a file open by `with` in the
block's hands.

File `exclusive/main.byn`:

```python
def add_into(target: InOut[Array[f64, 1]], source: Array[f64, 1]):
    for i in range(len(target)):
        target[i] += source[i]


def grow(xs: InOut[list[f64]]) -> int:
    xs.append(0.0)
    return len(xs)


def main() -> Raises[None, OSError]:
    a = Array.ones(4)
    add_into(a, a)
    left = a[0:2]
    xs = [1.0, 2.0]
    print(len(xs) + grow(xs), left)
    for x in xs:
        xs.append(x * 2.0)
    with open("data.txt", "w") as f:
        f.write("1.0\n")
        f.close()
```

```text
$ baryon check exclusive
error: `a` is changed by this call and also passed to it
  --> main.byn:13:17
   |
13 |     add_into(a, a)
   |                 ^ `a` again
  ::: main.byn:13:14
   |
13 |     add_into(a, a)
   |              - `a` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `a.copy()`

error: a slice of an array cannot be kept
  --> main.byn:14:12
   |
14 |     left = a[0:2]
   |            ^^^^^^ a view of the array's memory
   = note: a slice shows part of an array and holds no numbers of its own; to keep it, copy it: `left = a[0:2].copy()`

error: `xs` is changed by a call in this statement and is also used in it
  --> main.byn:16:15
   |
16 |     print(len(xs) + grow(xs), left)
   |               ^^ `xs` is used here
  ::: main.byn:16:21
   |
16 |     print(len(xs) + grow(xs), left)
   |                     -------- this call changes `xs`
   = note: the rest of the statement may see `xs` before or after the call; compute one of them in a statement of its own: `value = grow(xs)`

error: `xs` cannot be changed while a loop goes over it
  --> main.byn:18:9
   |
18 |         xs.append(x * 2.0)
   |         ^^ changed here
  ::: main.byn:17:14
   |
17 |     for x in xs:
   |              -- the loop goes over `xs` here
   = note: loop over a copy instead: `for x in xs.copy():`

error: `f` is held by a `with` block, so it cannot be moved
  --> main.byn:21:9
   |
21 |         f.close()
   |         ^ moved here
  ::: main.byn:19:35
   |
19 |     with open("data.txt", "w") as f:
   |                                   - `f` is closed when the block ends
   = note: use the file inside the block; the block's end closes it

checked 1 file(s): 5 error(s)
```

| Python habit | Write instead |
| --- | --- |
| `add_into(a, a)` | `add_into(a, a.copy())`, so the call reads one array and changes another |
| `len(xs) + grow(xs)` | Two statements: `n = grow(xs)`, then `len(xs) + n`, in the order meant |
| `left = a[0:2]` | Pass the slice straight to a call, `total(a[0:2])`, or keep a copy: `a[0:2].copy()` |
| Appending to a list inside a loop over it | Loop over a copy, `for x in xs.copy():`, or build a new list |
| `f.close()` inside `with open(...) as f:` | Nothing: the block closes the file where it ends |

## 4. Loop variables

`for name in names:` borrows each element in turn. Once the loop ends the element belongs to the
list again, so reading `name` after the loop is an error when the elements move. A loop over
numbers keeps its last value, as in Python. To keep an element, write `kept.append(name.copy())`.
A loop over the characters of a text needs no copy: `kept.append(c)` makes the new text it needs.

File `loops/main.byn`:

```python
def main():
    names = ["H", "He"]
    for name in names:
        print(name)
    print(name)
```

```text
$ baryon check loops
error: `name` is read after its loop ended
 --> main.byn:5:11
  |
5 |     print(name)
  |           ^^^^ read after the loop
 ::: main.byn:3:9
  |
3 |     for name in names:
  |         ---- `name` borrows each element only while the loop runs
  = note: to keep an element, copy it inside the loop: `last = name.copy()`

checked 1 file(s): 1 error(s)
```

## 5. Functions passed as arguments

A parameter of type `Callable[[A], R]` takes a function defined with `def` at the top level of a
module. Each parameter of the `Callable` has a mode, as in a `def`: a bare type is read-only,
`InOut[T]` may be changed and `Owned[T]` is taken over. The modes are part of the type, so a
function that changes its argument does not fit a `Callable` that promises not to
([decision 0077](../decisions/0077-callable-modes.md)). A `Callable` is a parameter's whole type
only: it cannot be a struct field, a list element or a return type in version 0.

A variadic generic function takes its extra arguments as `args: tuple[*Ts]`. Since `*Ts` may stand
for a `str` or a list, `args` moves, as any value of an unknown type does, and a body that uses it
twice is refused.

File `callables/main.byn`:

```python
class Model(Struct):
    rate: Callable[[f64], f64]


def grow(xs: InOut[list[i64]]) -> i64:
    xs.append(7)
    return len(xs)


def apply(f: Callable[[list[i64]], i64], xs: list[i64]) -> i64:
    return f(xs)


def twice[*Ts](args: tuple[*Ts]) -> tuple[tuple[*Ts], tuple[*Ts]]:
    return (args, args)


def main():
    print(apply(grow, [1, 2]), twice(("H", 1.0)))
```

```text
$ baryon check callables
error: a struct field cannot hold a `Callable` in version 0
 --> main.byn:2:11
  |
2 |     rate: Callable[[f64], f64]
  |           ^^^^^^^^^^^^^^^^^^^^ a `Callable` kept as a value
  = note: a `Callable` is a parameter type only (decision 0026); pass the function to each function that calls it, or give the struct a method

error: `args` is borrowed from the caller, so it cannot be moved
  --> main.byn:15:13
   |
15 |     return (args, args)
   |             ^^^^ moved here
   = note: a call only lends its values, so the function cannot store or return one; a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner, or take it over with `args: Owned[tuple[*Ts]]`

error: `args` is borrowed from the caller, so it cannot be moved
  --> main.byn:15:19
   |
15 |     return (args, args)
   |                   ^^^^ moved here
   = note: a call only lends its values, so the function cannot store or return one; a copy of `tuple[*Ts]` is not built, as its types are known only at each call; restructure so the value has one owner, or take it over with `args: Owned[tuple[*Ts]]`

error: `f` has type `Callable[[list[i64]], i64]`, found `Callable[[InOut[list[i64]]], i64]`
  --> main.byn:19:17
   |
19 |     print(apply(grow, [1, 2]), twice(("H", 1.0)))
   |                 ^^^^ type `Callable[[InOut[list[i64]]], i64]`

checked 1 file(s): 4 error(s)
```

| Python habit | Write instead |
| --- | --- |
| Pass a function that changes its argument where a read-only one is expected | Write the mode in the `Callable`, `Callable[[InOut[list[i64]]], i64]`, and pass `xs` as `InOut` too |
| A function stored in an object | Pass the function to each function that calls it, or give the struct a method |
| A nested function, or a `lambda` kept in a variable | A `lambda` written in the call that runs it, or a function defined with `def` at the top level ([Functions as arguments](../reference/function-types.md)) |
| Use `args` twice in a variadic function | Use it once, or take `args: Owned[tuple[*Ts]]` and move it once |

## 6. Parallel loops

The iterations of `for i in prange(n):` run in any order on any number of threads, so the
compiler proves the result cannot depend on that order. An array written in the loop is read and
written only at the loop variable's index, and a variable from before the loop is written only as
a reduction such as `total += x`.

File `parallel/main.byn`:

```python
def main():
    n = 100
    a = Array.ones(n)
    total = 0.0
    last = 0.0
    for i in prange(1, n):
        a[i] = a[i - 1] + 1.0
        total += a[i]
        last = a[i]
    print(total, last)
```

```text
$ baryon check parallel
error: an iteration of this parallel loop may read an element of `a` that another iteration writes
 --> main.byn:7:16
  |
7 |         a[i] = a[i - 1] + 1.0
  |                ^^^^^^^^ indexed by `i - 1`, not by the loop variable `i`
 ::: main.byn:6:14
  |
6 |     for i in prange(1, n):
  |              ------------ iterations run in parallel
  = note: an array the loop writes may be read only at the loop variable's index; read a copy made before the loop instead

error: iterations of this parallel loop all write `last`
 --> main.byn:9:9
  |
9 |         last = a[i]
  |         ^^^^ not a reduction
 ::: main.byn:6:14
  |
6 |     for i in prange(1, n):
  |              ------------ iterations run in parallel
  = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
  = note: to keep a value for one iteration, assign a new variable inside the loop

checked 1 file(s): 2 error(s)
```

A recurrence such as `a[i] = a[i - 1] + 1.0` is serial by nature: write it with `range`. A value
needed by one iteration only is assigned to a new variable inside the loop.
[Parallel loops](../reference/parallel-loops.md) has every rule.

## What next

[What is checked when a program runs](runtime-checks.md) covers the checks that wait for values,
such as index bounds and integer overflow.
