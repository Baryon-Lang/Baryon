# 0112. A list of numbers times a unit is an array with that unit

Status: Accepted
Date: 2026-12-24
Roadmap: 4.2.18.29

## Context

AstroPy's guide writes a handful of values with a unit as a list: `[10.0, 20.0] * u.deg`. It is in
most of the guide's examples of many positions, and in most programs that start from numbers typed
in. [Decision 0078](0078-units-syntax.md) made an array times a unit a quantity and left a list
times a unit a compile error, so each of those lines had to be rewritten as
`Array([10.0, 20.0]) * u.deg`.

A list already has a `*` of its own: `[1, 2] * 3` is `[1, 2, 1, 2, 1, 2]`, as in Python. NumPy and
AstroPy live with both meanings, since the other side decides.

## Decision

The chief designer approved the rule: a list of numbers times or divided by a unit makes an array
with that unit, as in AstroPy. It only allows what was an error, and `[1, 2] * 2` still repeats the
list.

| Written | Gives |
| --- | --- |
| `[1, 2] * u.deg`, `u.deg * [1, 2]` | `Quantity[Array[f64, 1], u.deg]`, printed `[1. 2.] deg` |
| `[1, 2] / u.s` | `Quantity[Array[f64, 1], 1 / u.s]` |
| `[1, 2] * 3` | The list `[1, 2, 1, 2, 1, 2]`, as before |
| `[[1, 2], [3, 4]] * u.m` | An array of rank 2. The lists of one depth have one length: a compile error where they are written out, a stop with the same words when the program runs otherwise, as for `Array([[1, 2], [3]])` |

1. **The unit decides.** Only a unit on the other side makes an array: `u.deg`, `u.km / u.s`, or a
   variable that holds one.
2. **Any list of numbers**, written in place, held in a variable, or returned by a function. A list
   held in a variable is copied and stays a list.
3. **The numbers become floats**, since a quantity's values are floats: `[1, 2] * u.m` holds `1.0`
   and `2.0`, and a list written out may mix the two, `[1, 2.5] * u.m`. A `list[f32]` gives `f32`s,
   and every other type of number `f64`s.
4. **Anything else in the list is a compile error** that names what it found: text, `bool`, `None`
   and complex numbers. A missing number is written `nan`.
5. **It is a value like any other quantity**: given for a parameter, a field or a return type that
   names another unit of the kind it is converted, and it adds, compares and indexes as an array
   does.

Where a unit is given with a comma, as a value of its own, decision 0078, point 8, has the rule: the
parameter called `unit` of a library class, `Angle(10.5, u.deg)`. This record adds no other place.

A list written out makes no list first: its numbers are stored in the array.

## Consequences

- The lines of AstroPy's guide that make many positions, angles and times from typed numbers run
  as they are. No program that compiled before changes its meaning.
- `Array([1.0, 2.0]) * u.deg` stays, with the same result. The short form costs less: making two
  numbers 1,000 times runs 422,000 instructions against 632,000, and a list of 1,000 held in a
  variable 3.0 million against 4.4 million.
- Written numbers past 32 are kept as data in the program and copied, which compiles faster.
- These stay compile errors, where AstroPy allows them: `u.m / [1, 2]`, a tuple beside a unit, and a
  list beside a quantity, `[1, 2] * (3.0 * u.m)`. `Array(...)` around the numbers builds each.
  An empty list needs its type, `values: list[f64] = []`.

## Alternatives considered

- **Keep `Array(...)` required.** One spelling, and `*` on a list has one meaning. It is the line a
  person coming from AstroPy changes most often, for nothing in return.
- **Let a list be an array wherever a number is on the other side.** `[1, 2] * 3` would then no
  longer repeat the list, which Python programs rely on.
