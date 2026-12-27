# 0101. How a class defines indexing, membership and length

Status: Accepted, amended by [decision 0110](0110-what-json-loads-gives.md)
Date: 2026-12-23
Roadmap: 3.34.3, from idea I.504

## Context

[Decision 0058](0058-operators-are-dunder-methods.md) settled that a struct takes Python's dunder
methods, and [decision 0081](0081-operator-rules.md) gave the rules for operators. It left out
`__getitem__`, `__setitem__`, `__contains__` and `__len__`. Today a class may define them and call
them by name, but the syntax does not reach them. Checked on 2026-12-23 on main 8988675:

| Written | Result |
| --- | --- |
| `node[0]`, `node[0] = 5` | "a value of type `Node` cannot be indexed" |
| `len(node)` | "a value of type `Node` has no length" |
| `1 in node` | "`in` needs a list, dict, tuple, text or array" |
| `for x in node`, with only `__getitem__` | "a value of type `Node` cannot be looped over" |
| `node.__getitem__(0)`, several by argument type | works |

Libraries differ from their Python originals for this reason alone: `times.at(i)` for `times[i]`,
`isolist.isophotes[i]` for `isolist[i]`, and no `catalog[i]`.

### What Python classes do with an index

They do one of two things, and callers rely on the difference:

- **Hand out a part of themselves.** `root[0]` of an XML element, `isolist[0]` of Photutils and
  `model[0]` of an AstroPy compound model give the stored object. `root[0].text = "x"` changes
  the tree.
- **Make a new value.** `times[0]`, `catalog[0]` and `segm[0:10, 0:10]` build a smaller object.

A Baryon method can do only the second. [Decision 0006](0006-parameter-passing.md) says a borrow
is never returned, so `return self.children[i]` is the error "a value cannot be moved out of an
element" unless the element is a copy type. The built-in list does the first: `people[0]` *is*
the element, so `people[0].name = "z"` changes the list, `show(people[0])` copies nothing, and
only keeping it, `p = people[0]`, is an error.

### What a copy costs

Measured on 2026-12-23 in a `--release` build on a shared cloud machine, three turns each: reading
the text of each of 50,000 tree nodes, each with 20 children, took 88 to 92 ms through a method that
returns a copy, and 1.5 to 1.7 ms through the element where it is. The copy also cannot be used to
change the tree.

## The question: what may `x[i]` be?

1. **The element itself, or a new value, as the method's `return` says.** When every `return` of
   a `__getitem__` names a part of `self`, by the same fields and any indices, as
   `return self.children[i]` does, `x[i]` is that element, under the rules a list's element
   follows. Any other `__getitem__` gives a new value. Python's usual code compiles unchanged.
2. **The same, marked in the signature (recommended).** `-> Borrow[Element]` gives the element, and
   a plain `-> Element` a new value. Python code of this kind needs one word added, and the error
   for leaving it out can say so.
3. **Always a new value.** `x[i]` is a method call and nothing more. A class whose elements are not
   copy types must copy them, and `root[0].text = "x"` is a compile error.

### Option 1 conflicts with the design plan

The [design plan](../design/language-design-plan.md) says inference never crosses functions, and
that "checking one function needs only the signatures of the functions it calls, never their
bodies". That is what makes checking parallel, and why an edit inside one body re-checks only that
body. The checker keeps to it today: it asks for a function's checked body only to report that
function's own errors. Under option 1 a caller's check would depend on the body of `__getitem__`,
the first exception. A trait, which has no bodies, could never promise an element. Option 2 keeps
the rule, so it is recommended although Python code needs an edit.

### Moving from one option to another later

Option 2 or 3 can be widened to option 1 without breaking programs, because of point 6 below.
Returning an element that is not a copy type, unmarked, is an error until then. For a copy type,
`bag[0]` would change from a new value to the element, which matters where a call changes `bag`.
An ordinary method shows the difference: `push(bag, bag.get(0))` compiles today, and
`push(bag, bag.ps[0])` is refused (both run on 2026-12-23). Point 6 refuses `push(bag, bag[0])`
under every option, so no program can come to rely on it. The other way, from option 1 to option
2, breaks every class that would then need the word.

## Decision

The chief designer chose **option 2** on 2026-12-23 (card 253, "The element, marked in the
signature"). The answer accepts points 1 to 7, which the card stated, and point 8's choice. That
every `return` of point 8 must name the same fields is a limit of the first build, not part of the
answer: a later build may lift it without breaking a program.

1. **Reading and writing.** `x[i]` calls `x.__getitem__(i)`. `x[i] = v` calls
   `x.__setitem__(i, v)`, whose `self` is `InOut[Self]`. `del x[i]` calls `x.__delitem__(i)`.
   `x[i] += v` reads, adds and writes, with `x` and `i` computed once, as in Python. Assigning a
   whole element always needs `__setitem__`.
2. **The index.** It arrives as written: `x[-1]` passes -1, and `x[i, j]` passes one tuple. A
   method per index type is chosen by [decision 0086](0086-method-overloads.md)'s rules, so
   `x[0]` and `x["name"]` can differ, as `x[k] = 1.5` and `x[k] = "text"` can.
3. **Slices.** `x[1:3]` passes a `slice`, a new copy type with Python's `start`, `stop` and `step`,
   each `int | None`. A `slice` value also indexes a list, a text or an array, so a class can
   pass it on. `...` and `None` in a class's index are left for later, each a compile error that
   says so.
   A `start` or `stop` in the brackets that is computed and negative, `x[n - 5:]` where `n` is 3,
   panics before the method runs, as an array's range does. A written negative bound, `x[-2:]`, a
   `Final` constant's, and `slice(-2, None)` written as a value count from the end. A single index
   is unaffected: `x[n - 5]` passes -2. So a class indexed by lag builds its range by hand,
   `x[slice(-k, k)]`.
4. **Membership and length.** `v in x` calls `x.__contains__(v)`, which returns `bool`; `not in`
   is its opposite. `len(x)` calls `x.__len__()`, which returns `int`; a negative length panics,
   where Python raises `ValueError`. Python tries a loop when a class has no `__contains__`;
   here that is a compile error. A class still has no truth value: `if x:` stays an error.
5. **Loops.** A class with no `__iter__` or `__next__`, but with `__len__` and a `__getitem__` that
   takes an `int`, can be looped over: `for v in x` visits `x[0]` to `x[len(x) - 1]`. Python instead
   counts up until `IndexError`.
6. **Errors and modes.** A method may return `Raises[T, KeyError]`, handled as any call's error.
   Under every option the exclusivity checks treat `x[i]` as they treat a list's element, so
   `push(x, x[0])` is an error when `push` changes `x`, even where `x[0]` is a new value.
7. **Found as operators are:** on the class itself, at compile time, as one direct call. An
   `Embed` field's methods are not used. A trait may list these methods.
8. **The element itself (option 2).** A `__getitem__` declared `-> Borrow[T]` returns a part of
   `self`: in the first build, the same fields at every `return`, with any indices; anything else
   is an error there. `x[i]` can then be read, passed to a call, changed in place where `x` can be
   changed, and indexed again. Keeping it is an error that suggests `.copy()`, unless it is a copy
   type. A loop by point 5 borrows each element. `Borrow[T]` is allowed on `__getitem__` only:
   `root.find("a")` still gives a new value.

## How point 8 can be built

The compiled method does not return a reference. It returns *where* the element is: the indices in
`self.children[...]`. The method checks them against the length, so an index out of range panics
there, at the line that names it. The caller, which knows the field, then goes there as it goes to a
list's element. For an entry of a dict the method returns the position its lookup found. Nothing new
is needed after lowering, and no borrow outlives its statement, so decision 0006 keeps its reason.

The caller's lowering, unlike its check, must know which field the method returns. Lowering already
reads a called function's checked body for its default arguments.

The equivalent program, written by hand as `root.children[root.where(0)].text = "z"`, compiles on
main before this decision, reads, writes, passes the element as `InOut`, and nests. The build of
roadmap 3.34.3 works this way: measured on 2026-12-23 in a `--release` build, reading the text of
50,000 tree nodes took 0.7 to 1.4 ms through `root[i]` and the same through the list itself.

## What the compiler can drop

Idea I.504 expected these methods to replace the compiler's hooks for library types and five
exceptions in the checker's move rules. Read against the code, less goes than it says, and the
same under all three options:

| Hook | Goes? |
| --- | --- |
| `header[key] = value`, `key in header` | Yes: one `__setitem__` per value type does it |
| `header.comments[key] = text` | Only if `comments` becomes a stored field: a property gives a new value |
| `name in f` on HDF5 files and groups | Yes |
| `os.environ[name]` | Only once a module can hold a constant of a library class, an error today |
| `exposure: float = header["EXPTIME"]`, `f["temp"]`, `var[:]` | No: the type comes from where the value goes (idea I.503) |
| `df[i]` and a DataFrame's attributes | No: the row's type comes from the frame's columns |
| A path's `name` and the like | Not by indexing: they are `@property` methods (decision 0083) |

Building it (roadmap 3.34.4) moved `key in header` only. No union holds a number
([decision 0032](0032-sum-types-are-unions-of-structs.md)), so the header's writes would be one
method for each type of key and value, with and without a comment: 16. An HDF5 group takes its type
from the context, `name in f["runs"]`, so its hook stays for the reason a read's does.

Of the five exceptions, `os.environ`'s can go on that condition, the header's is already a general
rule, the path's belongs to `@property`, and the frame's two stay.

## Consequences

- `root[0]`, `isolist[i]`, `times[i]`, `catalog[i]`, `len(...)` and `in` read as in Python.
- No program that compiles today changes: each form is an error now.
- Under option 2 the signature tells the reader, the documentation and the editor which kind an
  index gives. A Python class that hands out its elements needs `Borrow[...]` added.
- A class that passes its index to a list, `return self.children[i]`, panics on `root[-1]` as a
  list does for a negative index known only when the program runs. It must add the length itself.

## Alternatives considered

- **Return a real reference**, with rules for how long it lives. It would serve every method, not
  only `__getitem__`, but it is what decision 0006 rules out.
- **Leave it as it is:** every class keeps names of its own, such as `at`, and each library lists
  the difference.
