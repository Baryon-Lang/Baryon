# 0101. How a class defines indexing, membership and length

Status: Proposed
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

## The open question: what may `x[i]` be?

1. **The element itself, or a new value, as the method's `return` says (recommended).** When
   every `return` of a `__getitem__` names a part of `self`, by the same fields and any indices, as
   `return self.children[i]` does, `x[i]` is that element, under the rules a list's element follows.
   Any other `__getitem__` gives a new value. Python's usual code compiles unchanged.
2. **The same, marked in the signature.** `-> Borrow[Element]` gives the element, and a plain
   `-> Element` a new value. The reader sees which from the signature, at the price of a new word
   that Python code does not have.
3. **Always a new value.** `x[i]` is a method call and nothing more. A class whose elements are not
   copy types must copy them, and `root[0].text = "x"` is a compile error.

Option 3 is a part of option 1: programs written for it compile and mean the same under
option 1, so starting with it closes no door.

## Proposed decision

Points 1 to 7 hold whichever option is chosen. Point 8 is option 1.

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
4. **Membership and length.** `v in x` calls `x.__contains__(v)`, which returns `bool`; `not in`
   is its opposite. `len(x)` calls `x.__len__()`, which returns `int`; a negative length panics,
   where Python raises `ValueError`. Python tries a loop when a class has no `__contains__`;
   here that is a compile error. A class still has no truth value: `if x:` stays an error.
5. **Loops.** A class with no `__iter__` or `__next__`, but with `__len__` and a `__getitem__` that
   takes an `int`, can be looped over: `for v in x` visits `x[0]` to `x[len(x) - 1]`. Python instead
   counts up until `IndexError`.
6. **Errors and modes.** A method may return `Raises[T, KeyError]`, handled as any call's error.
   The exclusivity checks treat `x[i]` as a use of `x`, as they treat a list's element.
7. **Found as operators are:** on the class itself, at compile time, as one direct call. An
   `Embed` field's methods are not used. A trait may list these methods.
8. **The element itself (option 1).** When a `__getitem__`'s every `return` names the same part of
   `self`, `x[i]` can be read, passed to a call, changed in place where `x` can be changed, and
   indexed again. Keeping it is an error that suggests `.copy()`, unless it is a copy type. A loop
   by point 5 borrows each element. This holds for `__getitem__` only: `root.find("a")` still
   gives a new value, and a trait's `__getitem__` gives a new value, since a trait has no body to
   read.

## How point 8 can be built

The compiled method does not return a reference. It returns *where* the element is: the indices in
`self.children[...]`. The caller, which knows the field, then goes there as it goes to a list's
element, and the bounds check stays with that step. Nothing new should be needed after lowering, and
no borrow outlives its statement, so decision 0006 keeps its reason.

The equivalent program, written by hand as `root.children[root.where(0)].text = "z"`, compiles on
main today, reads, writes, passes the element as `InOut`, and nests. The compiler work itself has
not been tried.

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

Of the five exceptions, `os.environ`'s can go on that condition, the header's is already a general
rule, the path's belongs to `@property`, and the frame's two stay.

## Consequences

- `root[0]`, `isolist[i]`, `times[i]`, `catalog[i]`, `len(...)` and `in` read as in Python.
- No program that compiles today changes: each form is an error now.
- Under option 1 the body of a `__getitem__` decides what callers may do. Changing
  `return self.children[i]` to return a copy turns callers' `root[0].text = "x"` into a compile
  error, never into a silent loss. Documentation and the editor must show which kind it is.
- A class that passes its index to a list, `return self.children[i]`, panics on `root[-1]` as a
  list does for a negative index known only when the program runs. It must add the length itself.

## Alternatives considered

- **Return a real reference**, with rules for how long it lives. It would serve every method, not
  only `__getitem__`, but it is what decision 0006 rules out.
- **Leave it as it is:** every class keeps names of its own, such as `at`, and each library lists
  the difference.
