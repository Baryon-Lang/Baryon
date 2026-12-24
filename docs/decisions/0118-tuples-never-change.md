# 0118. A tuple never changes

Status: Accepted (chief designer, 2026-12-24)
Date: 2026-12-24
Roadmap: 1.7.121.10

## Context

Python's tuple never changes: `t = (1, 2)` then `t[0] = 8` raises `TypeError`. Baryon 0.5.0 built that
program and printed `(8, 2)`. No page mentioned it, and it was found by running the examples of
Python's tutorial in both languages. From 1.0.0 on, what a release accepts every 1.x release must
keep accepting ([decision 0105](0105-what-1-0-0-promises.md)), so the choice had to be made first.

The options:

1. **A compile error, as Python's `TypeError`.** A tuple that is read stays as it was made. 1.x may
   allow the change later. A program that does it needs a small edit.
2. **Keep it, and say so.** Nothing breaks, but the same line means something else in Python, and
   it could never be taken away.

## Decision

Option 1.

| Place | Example | Rule |
| --- | --- | --- |
| An item, assigned or changed in place | `t[0] = 8`, `t[0] += 1` | An error |
| An item in an unpacking or a swap | `t[0], n = 5, 6`, `t[0], t[1] = t[1], t[0]` | An error |
| An item of a tuple held elsewhere | `rows[0][1] = 3` with `rows: list[tuple[int, int]]` | An error |
| A number, with a unit or without, `bool`, text, enum member, `None`, function or tuple given as `InOut`, or a `T \| None` or union of only these, or a value of a type parameter `T` | `double(t[1])` | An error: the function could only put another value in its place, which a Python function cannot do |
| What an item holds | `t[1].append(3)`, `t[1][0] = 9`, `t[2].mass = 2.0` | Allowed, as in Python |
| A list, dict, array or struct given as `InOut`, or a `T \| None` or union with one of them | `grow(t[1])` | Allowed: the function changes what is inside it |
| The whole tuple | `t = (8, t[1])`, `rows[0] = (3, 4)` | Allowed |

The error's note writes the new tuple. When every item is copied, that is one statement,
`t = (value, t[1])`. An item that owns memory, such as text or a list, cannot move out of a place, so
the note unpacks the tuple first: `first, second = pair`, then `pair = (value, second)`.

## Consequences

- Tuples behave as in Python, and as `NumPy`'s `shape` does.
- No speed is lost. In release builds, loops that change one item and loops that write the whole
  tuple take the same time, for tuples of three integers or four floats, in a variable or in a list
  of 1,000 or 2,000,000.
- A 0.5.0 program that changes an item needs an edit. The release notes list it under
  "What may need a change in your program".
