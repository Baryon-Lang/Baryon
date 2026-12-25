# Values and references

[What works and what is coming](status.md#values-and-references) says which parts of this chapter
the compiler builds into programs yet.

This chapter is what makes the language as safe as Rust without a garbage collector, and it is the
one with no Python equivalent. It is written as a decision procedure: a finite list of checks the
compiler runs, each with the error it reports. The Phase 0 gate requires exactly this.

The rules come from [decision 0006](../decisions/0006-parameter-passing.md) and the design plan's
memory model. Three ideas carry them:

1. Every value has one owner, and is destroyed when its owner goes away.
2. A function borrows its arguments for the length of the call, unless it says otherwise.
3. While a function can change a value, nothing else can see that value.

## Ownership

Every value has exactly one owner: a variable, a field of a struct, an element of a container, or a
temporary inside an expression.

A value is destroyed when its owner is destroyed:

- a local variable's value, when the function returns, on every path, including through a `raise`;
- a variable's old value, when a new value is assigned to it;
- a field's or element's value, when the struct or container holding it is destroyed.

Destroying an array frees its memory. There is no garbage collector and no reference counting, so
memory is freed at a point the source shows, and a loop that allocates frees as it goes.

### Code that runs when a value is dropped: `__del__`

A struct class may define `__del__`, which the compiler calls when a value of the class is
dropped ([decision 0063](../decisions/0063-drop-hooks.md)). It is for a value that holds work
not yet done, such as a writer that keeps data in memory until it is closed:

```python
class Buffered(Struct):
    path: str
    lines: list[str]
    closed: bool

    def close(self: InOut[Self]) -> Raises[None, OSError]:
        if not self.closed:
            self.closed = True
            with open(self.path, "w") as f:
                for line in self.lines:
                    f.write(line)

    def __del__(self: InOut[Self]) -> Raises[None, OSError]:
        self.close()
```

- **The method is `def __del__(self: InOut[Self])`**, returning `None`, or `Raises[None, E]`
  when it can fail. `self` is the whole value, still owning every field. Any other signature,
  one that names the parameter something else included, is an error that shows this one.
- **It runs exactly once for each value, where the value is dropped:** at the end of the function
  that owns it, last declared first, on every path out, `return` and `raise` included; at the end of
  the `except E as e:` block that caught it, where Python deletes `e`; when the variable, field or
  element holding it gets a new value; at the end of the statement that made a temporary; and when
  what holds it, a list, dict, tuple, optional, union or struct, is dropped. A moved value runs it
  once, where its last owner drops it. A value being built when a call in it raises is dropped too:
  in `d = {"a": make(1), "b": risky(2)}`, the dict and the first value are dropped, each once, and
  `d` keeps what it held.
- **It runs first, then the fields are dropped**, in declared order, as are list and tuple items.
- **An error that escapes it panics.** A drop cannot raise, since it may come at the end of a
  function that raises nothing, so the program prints the error as an uncaught error is
  printed, then stops:

  ```text
  error: OSError: [Errno 2] No such file or directory: 'results/out.txt'
  panic: `Buffered.__del__` raised the error above when its value was dropped
  ```

  Code inside `__del__` can still catch an error with `try`.
- **A panic and `sys.exit` do not run it** for the values still alive. To finish a value on
  every path, use [`with`](syntax.md#with-and-context-managers) or call `close()` yourself.
- **The compiler forbids** calling `__del__` by name, since it would then run twice; moving a
  field out of a value whose class has it, at any depth, `kept = log.lines` or
  `kept = log.inner.lines`, since it needs the whole value (take a copy with `.copy()`);
  assigning `self` a new value inside `__del__`, `self = ...` or `with ... as self:`, since
  dropping the old value would run `__del__` again without end (change the fields instead);
  `__del__` on a class declared `Copy`, which is copied and never dropped; and, for now,
  `__del__` on a generic class.
  Passing `self` from `__del__` to a function that assigns its `InOut` parameter whole recurses
  the same way, and the compiler does not catch it: such a helper should change fields too.

## Copy types

Some types copy instead of moving. Using a value of a copy type leaves the original untouched:
every number type, `bool`, `None`, enums without data, `Fixed` arrays, tuples and optionals of
copy types, and `Copy` structs whose fields are all copy types, a generic one for the type
arguments that make them so. [Copy types](copy-types.md) gives the whole rule, with generic
structs and why structs move by default.

## Moves

A value of any other type (an `Array`, a `list`, a `str`, a struct without `Copy`) moves when it is:

- assigned to a variable, field or element: `b = a`;
- passed as an `Owned` argument;
- returned from a function;
- placed in a struct, tuple or list being built: `Atoms(positions, velocities, forces)`.

A conditional expression passes its move on to each branch: `b = x if ok else y` moves `x` or
`y`, so both count as moved after it, as on the two branches of an `if`.

A conditional expression that is only lent, to a read-only parameter, a method, an operator, a loop
or `print`, moves nothing: it lends whichever branch runs, in place. A branch may name a variable,
a part of one, or a part of a new value, which is dropped when the statement ends:

```python
import sys


def longest(first: str, second: str) -> int:
    print(first if len(first) > len(second) else second)
    print(first, second)            # both are still there
    return len(first if len(first) > len(second) else second)


def main():
    print(sys.argv[1] if len(sys.argv) > 1 else "none")
```

Nothing is copied but the value's header (a pointer and its lengths) or a struct's fields, however
large the list or array is. A slice of an array, `a[1:n]`, on a branch is copied, element by
element.

Since either branch may be lent, a call or a loop's body that changes one of them is refused as if
it were named alone: `push(xs, (xs if ok else ys)[0])` with `xs` passed as `InOut` is an error. And
a lent value is only read. Storing into a part of it, using a file or an iterator through it, or
moving a part out of it is an error:

```text
error: a conditional expression cannot lend `cat` here yet
  --> main.byn:10:6
   |
10 |     (cat if first else dog).name = "Tom"
   |      ^^^ changed or moved through the conditional
   = note: choose with an `if` statement and use `cat` itself
```

After a move, the old owner holds nothing. Using it is an error until a new value is assigned:

```text
error: `a` was moved
  --> heat.byn:12:13
   |
12 |     total = a.sum()
   |             ^ read after the move
  ::: heat.byn:11:9
   |
11 |     b = a
   |         - `a` moved here
   = note: a value has one owner, so once it is moved `a` no longer holds it; to keep both, move a copy: `b = a.copy()`
```

A variable moved on only one branch of an `if` counts as moved after it, and so does one moved in a
`match` guard, `case 1 if keep(a):`, in the later cases and after the `match`, since the guard runs
before its case is chosen. A guard may not move the `match` subject, or the variable it is part of,
even into a list a read-only call takes, `case 1 if len([s]) > 0:`, or into a tuple it only indexes,
`case 1 if (s, 1)[1] == 0:`: the value is dropped when the guard ends, and the later cases would
read what it freed. Nor may it move another field of a narrowed variable the subject is in,
`len([opt.b])` in `match opt.a:`, since that move takes the whole variable. A variable moved inside
a loop, `for` or `while`, is an error at the move when the next pass may read it before assigning it
again: the pass starting after the end of the body, or after a `continue`, reads the moved value
unless every path through it, a `while` loop's condition first, assigns the variable first. An
assignment under an `if`, or one that a `continue` skips, does not count. After the loop, a move
before a `break` counts too, and so does a move in a `while` condition, even when the body always
returns: `while (x, 1)[1] == 0: return` moves `x` before the loop ends.

A call or `raise` inside a `try` body can fail after the body moved a value, so the `except` that
catches the failure starts with the moves made before it, and so does the code after the `try`
when the handler falls through:

```python
try:
    x = eat_and_fail(x)  # x moves into the call, which then fails
except SolverError:
    print(x[0])  # error: `x` was moved
```

A read-only or `InOut` parameter belongs to the caller, so it cannot be moved, returned included:

```text
error: `u` is borrowed from the caller, so it cannot be moved
  --> heat.byn:23:12
   |
23 |     return u
   |            ^ moved here
   = note: a call only lends its values, so the function cannot store or return one; move a copy instead: `return u.copy()`, or take it over with `u: Owned[Array[f64, 1]]`
```

The copy a note suggests is one that compiles. A tuple has no `copy` method yet, so for a tuple
the note rebuilds it from copies of its items, `(t[0].copy(), t[1])`, and for a `T | None`
variable it copies the value only where there is one: `o.copy() if o is not None else None`.
That conditional needs an expected type, so assigned to a name it needs an annotation,
`kept: list[f64] | None = o.copy() if o is not None else None`, and the note says so. A `T | None`
in a field or an element that owns memory is read where it is, since giving it a name would move
it out: the note shows the `match`, with `case None:` and `case value:`, and `value.copy()` inside
it makes a copy. For a value that has no copy, such as one that holds a file, the note says that instead
([What `.copy()` makes](copy-types.md#what-copy-makes)).

Python programmers expect `b = a` to make two names for one list. Here it moves, and the error
appears at the first use that would have shared data, which is where a Python bug of the same shape
would have been introduced.

Moving a value out of a field ends the struct that held it, because a struct with a hole in it
cannot be used. So a field may be moved out only of a struct owned by a local variable or an
`Owned` parameter, and that struct cannot be used again unless it is assigned a new value. Its
other fields are destroyed when the function returns. In any other case, such as
`x = atoms.positions` with `atoms` used later, write `x = atoms.positions.copy()`, or pass
`atoms.positions` straight to the function that needs it. Values cannot be moved out of array or
list elements at all, and neither can their fields: `first = people[0].name` is an error, because
the list still owns that `str` and would free it a second time. Copy it instead,
`first = people[0].name.copy()`, in a comprehension too. Elements of arrays are copy types anyway.
A character of a text is no such element: `text[i]` makes a new `str`, so `c = text[i]` keeps it
([Strings](types.md#indexing-slicing-and-methods)).

```text
error: `people[0].name` belongs to `people`, so it cannot be moved out
 --> main.byn:7:13
  |
7 |     first = people[0].name
  |             ^^^^^^^^^^^^^^ moved out of an element
  = note: move a copy instead: `first = people[0].name.copy()`
```

### Tuple assignment

`a, b = e1, e2` evaluates every expression on the right, in order, before assigning anything on the
left. The values on the right move into temporaries first, then into the targets. So swapping two
arrays moves two pointers and copies no data:

```python
u, out = out, u
```

Two elements, or two fields, swap the same way, though a value cannot otherwise be moved out of an
element: both places are filled again, so the list never holds a freed value.

```python
names[i], names[j] = names[j], names[i]
node.left, node.right = node.right, node.left
```

Nothing is copied or destroyed, and `i == j` leaves the list as it was. The rule is for exactly
two places of one type, each in a list or a struct, written the same on both sides. Their indices
may use numbers, variables, fields, elements of other lists, `len` and arithmetic, but call no
function, since it could give another place the second time. Anything else, such as three elements
or two values of a `dict`, is the error above.

### Several targets

`x = y = e` computes `e` once and assigns it to `x`, then to `y`, as in Python (roadmap 1.7.98). A
target may be a variable, a field or an element:

```python
class Box(Struct):
    width: f64
    height: f64

    def __init__(self):
        self.width = self.height = 0.0


def main():
    rows = columns = 100
    print(Array.zeros((rows, columns)).shape)  # (100, 100)
    seen = {"a": 0, "b": 0}
    seen["a"] = seen["b"] = last = 3
    print(seen, last)                          # {'a': 3, 'b': 3} 3
```

- **The value is one that is copied by its bits**: a number, a `bool`, a quantity, `None`, or a tuple
  or `Copy` struct of them. A list, an array or a `str` is a compile error. In Python `a = b = [0]`
  gives one list two names, so `a.append(1)` changes `b` too; here a value has one owner. Write
  `a = [0]`, then `b = a.copy()` for a list each.
- **It has one type for every target.** `x = y = 0` makes two integers, or sets two `f64` variables
  to `0.0`. Where `x` is an `f64` and `y` is new, write two lines.
- **A tuple is not one of the targets**: unpack it on a line of its own.

## Parameters

A function says, for each parameter, how it receives its argument
([decision 0006](../decisions/0006-parameter-passing.md)):

| Annotation | Mode | The caller | The function |
| --- | --- | --- | --- |
| `x: T` | read-only borrow | keeps `x`, unchanged | may read `x`, never change it |
| `x: InOut[T]` | exclusive borrow | keeps `x`, and sees the function's changes | may read and change `x`, or assign it a new value |
| `x: Owned[T]` | move | loses `x`, as in a move | owns `x`, and may keep or return it |

Call sites look the same in every mode: `saxpy(2.0, x, y)`.

A return type takes no mode: what a function returns is a new value, or one moved out. The one
exception is a class's `__getitem__`, whose `-> Borrow[T]` hands out the element where it is
stored ([indexing on classes](class-indexing.md#a-new-value-or-the-element-itself)).

An `InOut` argument has exactly its parameter's type. A read-only parameter of type `str | None`
accepts a `str`, but an `InOut[str | None]` one does not: the function may assign it `None`, which
a `str` variable cannot hold. The same goes for a member of a union passed where the union is
changed. Declare the variable with the parameter's type, `a: str | None = name.copy()`, to pass it.

A borrow lasts exactly as long as the call. A function cannot store a borrowed parameter in a
struct, return it, or put it in a list; it can copy it, or pass it on to another call. This is what
lets the language skip Rust's lifetime annotations: every borrow ends where the call ends, so the
compiler never has to reason about how long one lives.

Returning a read-only parameter is therefore an error that suggests `return x.copy()`.

A read-only parameter is never changed: assigning it, its fields or its elements, using it as the
target of `+=`, passing it as `InOut` and calling a method that changes it are all errors. The
exception is a copy type, such as an `f64`, a `Fixed` vector or a `Copy` struct. It is passed by
value, so the function holds its own copy and may change it, as in `n = abs(n)`, without the caller
seeing. A `Copy` struct costs no copy when the function only reads it: it is passed as a pointer to
the caller's value, and copied when the call starts only if the function changes it.

```text
error: `values` is a read-only parameter, so it cannot be changed
 --> stats.byn:3:5
  |
3 |     values.append(0.0)
  |     ^^^^^^ changed here
  = note: to change the caller's value, declare `values: InOut[list[f64]]`; to change a copy, start with `work = values.copy()`
```

## Methods

A method's first parameter is `self`. Its mode follows the same table:

```python
class Histogram(Struct):
    counts: Array[i64, 1]
    width: f64

    def total(self) -> i64:                       # reads the histogram
        return self.counts.sum()

    def add(self: InOut[Self], value: f64):       # changes the histogram
        self.counts[i64(value / self.width)] += 1

    def into_counts(self: Owned[Self]) -> Array[i64, 1]:  # consumes it
        return self.counts
```

`Self` is Python's `typing.Self`: the struct the method belongs to. A method called on a place,
`histogram.add(2.5)`, borrows that place in the method's mode, so the exclusivity check below
treats `self` like any other argument.

## The exclusivity check

The check guarantees that while a function can change a value, no other argument of the same call
refers to it. That guarantee is what lets the compiler tell LLVM that arrays never alias, so loops
vectorize with no run-time overlap tests, as Fortran's do.

### Places and overlap

A **place** is a variable followed by zero or more steps, each either `.field` or `[...]`:
`atoms`, `atoms.forces`, `atoms.forces[i]`, `grid[1:n, 0]`.

Two places **overlap** when they start at the same variable and, step by step, one is a prefix of
the other, where:

- `.a` and `.a` match, and `.a` and `.b` do not;
- any `[...]` matches any `[...]`, whatever the indices or slices.

A view `a.T` or `a.reshape(shape)` is the place of its array, `a`, since it shares every element
of `a` in another order ([Slices](#slices)).

A frame's column named by a string literal, `df["price"]`, is the step `.price`, so it is the
same place as `df.price`: a call that changes `df.price` cannot also be passed `df["price"]`, and
a loop over `df["price"]` keeps `df.price` from being replaced in its body.

So `atoms.positions` and `atoms.forces` do not overlap, `atoms` and `atoms.forces` do, `a[0:5]` and
`a[5:10]` do, because the check does not compare index values, and `m.T` overlaps `m`, `m[:, :]` and
`m.reshape(4)`. A call that changes `m` cannot also be passed `m.T`, and a loop over `a.reshape(4)`
keeps `a` from being replaced in its body: either would read memory freed under the view. Comparing
indices would make the check depend on arithmetic it cannot always do; version 0 keeps it simple and
predictable. Disjoint parts of one array go through separate parameters by splitting with a library
function, planned with the array views work (roadmap 1.14).

### The procedure

For every call, including method calls and operators that change their left side, the compiler:

1. Lists the call's arguments that are places, each with its mode. A conditional argument, `a if c
   else b`, may be either branch, so each branch counts as a place of its own, and so does the
   same part of each for `(a if c else b).name`. An argument that is
   not a place, such as `x + 1`, is a temporary and cannot conflict; a variable moved into a list,
   tuple or dict display, `eat([xs])`, is a place passed in the display's mode (roadmap 1.9.413). A
   temporary passed as `InOut`, or the receiver of a method that changes it, is changed and then
   dropped, as in Python: `numbers(3).pop()` returns the last element of a list nothing else holds.
2. For every `InOut` or `Owned` argument, checks that its place overlaps no other argument's place.
   If one does, it reports both arguments:

   ```text
   error: `atoms` is changed by this call and also passed to it
    --> md.byn:40:5
      |
   40 |     integrate(atoms, atoms.forces)
      |               -----  ^^^^^^^^^^^^ `atoms.forces` is part of `atoms`
      |               |
      |               `atoms` is passed as `InOut`
   ```

3. For every `Owned` argument, marks its place as moved when the call starts ([Errors](errors.md)).
4. Checks the arguments' types against the parameters.

Reading the same place twice is always allowed: `dot(residual, residual)`.

A borrow cannot outlive its call, so there is no analysis across statements, and no case where
a borrow made in one line blocks a use on another. Within one statement, one more rule applies.

### One statement, one change

When a call in a statement, even in an index or a view's shape, changes a place (passes it `InOut`,
as a receiver or called struct, `acc(7)`, that it changes, or moves it), no part outside that call
may use an overlapping place ([decision 0075](../decisions/0075-statement-level-exclusivity.md)):

```text
error: `a` is changed by a call in this statement and is also used in it
  --> main.byn:3:11
   |
 3 |     print(a[5] + f64(shrink(a)))
   |           ^^^^ `a[5]` is used here
```

The rest of the statement could see `a` either before the call changed it or after, and an
element read or a store whose address was worked out before the call could land past the end of
an array the call shortened. Compute one part in a statement of its own:

```python
n = f64(shrink(a))
print(a[5] + n)
```

Two calls that each change the same variable, or the same field, may share a statement: they run one
after the other, left to right, each on the whole of it, as Python's do. So `generator.uniform() +
generator.uniform()` and `while reader.more() and reader.more():` are legal, and so is a call that
moves the variable after one that only changes it, as in `keep(xs, push(xs))`. One difference from
Python: in `xs.append(push(xs))`, when `push` binds `xs` to a new list, which a Python function
cannot do to its caller's variable, `append` adds to the new list. A call that moves the variable
shares it with nothing: `two(s, eats(s))`, where both calls move `s`, is an error, and so is `g(s) +
eats(s)`.

What counts as a use is any other appearance of an overlapping place: a read, an element or a slice,
even one passed to a call that changes it, an argument the call around it borrows, or an assignment
target with steps, such as `xs[0]` or `box.data`. A plain variable that the statement assigns, as in
`x = step(x)` or `xs = consume(xs)`, is not a use: it is bound after every call in the statement has
run. Each item of a `with` counts as a statement of its own, so a later one may read what an earlier
one opened: `with open(p) as a, open(a.readline().strip()) as b:`.

Common Python idioms the rule rejects, each with a rewrite that keeps Python's meaning:

| Rejected | Rewrite |
| --- | --- |
| `xs[i] = xs.pop()` | `last = xs.pop()`, then `xs[i] = last` |
| `d["a"] += d.pop("b")` | `b = d.pop("b")`, then `d["a"] += b` |
| `total = xs[0] + xs.pop()` | `first = xs[0]`, then `total = first + xs.pop()` |
| `print(len(xs), xs.pop())` | `n = len(xs)`, then `print(n, xs.pop())` |
| `d[k] = d.setdefault(k, 0) + 1` | `count = d.setdefault(k, 0) + 1`, then `d[k] = count`; or `d[k] = d.get(k, 0) + 1`, since `get` changes nothing |
| `print(f.name, f.read())` | `name = f.name.copy()`, then `print(name, f.read())` |
| `print(fill(grid), grid[0])` | `filled = fill(grid)`, then `print(filled, grid[0])` |
| `while len(buffer) < 8 and reader.more(buffer):` | `while len(buffer) < 8:` with `if not reader.more(buffer): break` inside |
| `n = cursor[0] + read_varint(data, cursor)` | `start = cursor[0]`, then `n = start + read_varint(data, cursor)` |

### Compound assignment

`target op= value` changes `target`, and `value` may read it: `residual -= alpha * residual`. The
result is as if `value` were computed in full before `target` changes. On arrays, the compiler
writes the result in place, with no temporary array, when every read of `target` in `value` is at
the same index being written, which is the common case, or at another part of the array: a different
row, or a range that ends before the other starts, as in `a[i, :] -= f * a[k, :]`. The program
compares the indices when the statement runs. Otherwise it computes `value` into a temporary array
first. NumPy behaves the same way, and so does a plain assignment such as
`a[i, :] = 0.5 * (a[i, :] + a[i - 1, :])`. A single element of `target` that `value`
reads, such as `a[0]` in `a /= a[0]`, is read once before any element changes, so
`a = Array([2.0, 4.0, 6.0]); a /= a[0]` gives `[1. 2. 3.]`.

## Loops over collections

`for v in values:` gives `v` each element in turn. Elements of arrays are copy types, so `v` is a
copy. For a `list` of a non-copy type, `v` is a read-only borrow of the element for one iteration.

The collection is borrowed for the whole loop, so neither the body nor the loop's own target,
`for d[k] in d:` or `[0 for d[k] in d]`, can change it: no `append`, no assignment to its
elements. Nor can it move another field of a variable narrowed from `None` whose field the loop
walks, `z = ob.ys` in `for v in ob.xs:`, since moving a field of a narrowed variable takes all of
it; move a copy, `ob.ys.copy()`. To change elements, loop over the indices:
`for i in range(len(values)):`. A loop over
`enumerate`, `zip` or `reversed` borrows each collection it wraps the same way, however the calls
nest: `for i, (x, s) in enumerate(zip(xs, reversed(ss))):` borrows `xs` and `ss`.

```text
error: `values` cannot be changed while a loop goes over it
 --> stats.byn:3:9
  |
3 |         values.append(v * 2.0)
  |         ^^^^^^ changed here
 ::: stats.byn:2:14
  |
2 |     for v in values:
  |              ------ the loop goes over `values` here
  = note: loop over a copy instead: `for v in values.copy():`
```

A loop variable that borrows a non-copy element cannot be changed or moved either; keep a copy,
`v.copy()`, to hold on to one. A tuple target borrows each part the same way: in
`for name, mass in species:` over a `list[tuple[str, f64]]`, `name` is a borrow and `mass` a
copy. A loop over a temporary, such as `range(n)` or a call's result,
borrows no collection, so the body may change any variable. Its elements are borrowed all the
same, because the loop frees the temporary when it ends: in `for word in words(3):`, keeping
`word` takes `kept.append(word.copy())`.

The characters of a text are different. `for c in text:` lends each `c` too, but no `str` of one
character is part of `text`, so keeping one always makes a new `str`, and the program need not say
so: `found.append(c)`, `[c for c in text if c.isdigit()]` and `return c` work as they are, also in a
loop over `enumerate`, `zip` or `reversed` of a text. Keeping an ASCII character asks for no memory,
and any other a small block. An element of a `list[str]` still takes `word.copy()`. A string literal
is never freed ([decision 0022](../decisions/0022-str-values.md)), so `for c in "aeiou":` may also
change each `c`.

The borrow ends with the loop. In Python, `name` still holds the last element after
`for name in names:`; here a variable that borrowed a non-copy element holds nothing after its
loop, or in a handler an error out of it reached, so reading it there before assigning it is
an error. Assigning it a new value is fine, and so is a loop variable of a copy type, such as
`f64`, which keeps the last value as in Python. To keep an element, copy it inside the loop:

```text
error: `name` is read after its loop ended
 --> roster.byn:4:11
  |
4 |     print(name)
  |           ^^^^ read after the loop
 ::: roster.byn:2:9
  |
2 |     for name in names:
  |         ---- `name` borrows each element only while the loop runs
  = note: to keep an element, copy it inside the loop: `last = name.copy()`
```

Keeping the last element would mean a hidden copy of it, a whole row in
`for row in grid:` over a `list[list[f64]]`, so the copy is written out where it is wanted.

A list comprehension loops the same way, and its value moves into the new list. So
`[w for w in words]` over a `list[str]` is the same error as `kept = w` in a loop, with the same
fix, `[w.copy() for w in words]`; `[len(w) for w in words]` copies nothing and needs no fix. A
variable from outside the comprehension, `[name for _ in range(n)]`, would move on every pass,
so it needs `name.copy()` too.

## Slices

A slice of an array, `a[1:n]` or `grid[:, 0]`, is a view: it refers to the array's own memory and
copies nothing. So are `a.T` and `a.reshape(shape)`
([Transpose and reshape](arrays.md#transpose-and-reshape)), and the rules below apply to them
alike. A view is a borrow, so in version 0 it can be used only where a borrow can:

- as an argument: `total = sum_of(a[1:n])`;
- as the target of an assignment or compound assignment: `a[1:n] = 0.0`, `a[1:n] += b[0:n - 1]`;
- inside an array expression that builds a new array: `c = a[1:n] - a[0:n - 1]`.

Assigning into a view writes the array's own elements. When the right side reads the same array
in another place, as in `a[1:n] = a[0:n - 1]`, every element is read before any is written, as
NumPy does, so the result is the shifted array rather than one value smeared along it.

A view passed as an `InOut` argument behaves as the array's own memory: the function's changes
reach those elements. A function may also give an `InOut` parameter a whole new array; a view
cannot take one of another shape, so that panics, as whole-array arithmetic on arrays of different
lengths does.

Passing a view of neighbouring elements costs nothing: a range `a[1:n]`, a row `m[i, :]` or `m[i]`,
a block `m[2:4, 1:]` and `a.reshape(shape)` are passed where they lie. A view that skips elements,
such as a column `m[:, j]`, `a[::2]`, `a[::-1]` or `m.T`, is passed as a copy that is written back
after the call, which costs one pass over it each way. So is any view given to a function that may
give the parameter a whole new array, itself or through a function it passes the parameter to. The
results are the same either way.

The `reshape` of an array made in the same expression, `a = Array.arange(6).reshape(2, 3)`, is not a
borrow: nothing else holds that array, so it moves into its new shape and `a` owns it
([Keeping a new array in another shape](arrays.md#keeping-a-new-array-in-another-shape)).

Binding a view to a name, `edge = grid[:, 0]`, is an error that suggests `.copy()`. Python
programmers expect the name to share memory with the array (NumPy's rule), and silently copying
would break that expectation; allowing the name would make the view a stored borrow, which the
rules above exclude. Named views may come with the reference work planned for Phase 3.
