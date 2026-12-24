# 0122. The sum of integers narrower than 64 bits is a 64-bit integer

Status: Proposed
Date: 2026-12-24
Roadmap: 1.14.53

## Context

`a.sum()` kept the element type. [Decision 0030](0030-integer-overflow.md) says what happens when a
result does not fit: a debug build panics, a release build wraps. So the sum of 2,000 pixels of 60,000 in a
`u16` image was 3584 in a release build, with no error, where NumPy gives 120000000. Cameras and
telescopes write 16-bit counts, pictures hold 8-bit samples, and the sum of an image is among the first
things a program computes from it. NumPy, pandas and Python all give the right number, so a program
moved from them was wrong only here. Sums of `bool`s already gave an `int`, and a group-by's sum an
`int`.

[Decision 0105](0105-what-1-0-0-promises.md) fixes the type of `a.sum()` for every 1.x release.

## Decision

1. **`sum`, `prod`, `cumsum` and `cumprod` of integers give 64-bit integers**, whole and along any
   axis: `int` for signed elements and `bool`s, `u64` for unsigned ones, as in NumPy. Each element is
   converted before it is added. The sum of an array with missing values does the same, as in
   pandas.
2. **The built-in `sum`** of a list, an array or a generator of integers follows the same rule.
   Python's integers have no width, so a narrow result could only be a surprise.
3. **The sum of a frame's column**, by group or over the whole frame, gives `u64` for an unsigned
   column, as in pandas; it gave `int`. A sum past `int` stops the program as before.
4. **`dot`, `@`, `a + b` and `+=` keep the element type**, as in NumPy. `min` and `max` always
   fit it.
5. **A sum past 64 bits** follows decision 0030, as before.

## Consequences

- A release build no longer gives a wrapped sum of 8-, 16- or 32-bit integers, and a debug build no
  longer stops there.
- A program that writes `total: u16 = a.sum()` no longer compiles. It writes `u16(a.sum())`, which
  panics when the sum does not fit. A generic function that returns its type parameter from
  `values.sum()` cannot be called with narrow integers; it adds in a loop.
- Integer sums cost more, since a vector register holds fewer 64-bit numbers. On one core a 2,048 by
  2,048 image takes 0.74 ms for `u8`, 0.79 for `u16` and 0.94 for `i32`, where it took 0.15, 0.30
  and 0.59; NumPy 2.5.5 takes 1.6, 1.5 and 1.5. Adding blocks in 16 or 32 bits first would win some
  of that back without changing a result.
- Running sums of narrow integers copy the array in 64 bits first.

## Alternatives

- **Keep the element type and panic in release builds too.** No wrong number, but the sum of an
  ordinary image stops the program, and every program must convert first.
- **Keep the element type and say so more clearly.** The wrong number stays silent.
