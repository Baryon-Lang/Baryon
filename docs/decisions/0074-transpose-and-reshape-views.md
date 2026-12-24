# 0074. `.T` and `reshape` give views of the array, under the rules slices follow

Status: Accepted
Date: 2026-12-05
Roadmap: 1.14.8

## Context

NumPy's `a.T` and `a.reshape(shape)` give views: arrays that read and write `a`'s own memory.
`a.T[0, 1] = 5.0` changes `a[1, 0]`. `reshape` gives a view when the elements lie in memory in
the order the new shape reads them, and a copy otherwise. In Baryon on main 2370a4d, both are
compile errors: "`Array[f64, 1]` has no attribute `T`" and "has no method `reshape`".

A slice in Baryon is already a view, with an offset and a stride for each dimension, and
`x[:, None]` is a view of a different rank. A view can be passed as an argument, used in an
array expression, and assigned into, but not bound to a name: `b = a[1:]` is a compile error
that suggests `.copy()`. [Values and references](../reference/values-and-references.md#slices)
gives the reason: Python programmers expect such a name to share memory with the array, and
silently copying would break that expectation.

Copying costs time where a view costs none. Measured on 2026-12-05 with a `--release` build on
a four-core cloud container, on a 4,000 × 4,000 array of `f64` (128 MB), three runs each:

| Operation | Time |
| --- | --- |
| A transpose copied by a loop in Baryon | 0.16 to 0.20 s |
| A copy in row-major order, as `reshape` would copy | 0.07 to 0.10 s |
| `a + 1.0`, for scale | 0.05 to 0.07 s |
| NumPy's `a.T.copy()` on the same machine | 0.07 to 0.10 s |

The chief designer chose on 2026-12-05 at 12:31 UTC to keep NumPy's meaning (card 85, "Views,
as slices are"). The card stated the four points below, so the answer approves them.

## Decision

1. **`.T` is a view.** `a.T` of a rank-2 array is its transpose, a view of `a`'s memory with
   the two dimensions swapped. Nothing is copied.
   Since roadmap 1.14.40, an array of more dimensions has the same view, with all of them the
   other way round, and `c.transpose(1, 2, 0)` gives the view with its dimensions in that order.
2. **`reshape` is a view.** `a.reshape(shape)` gives a view of `a` with the new shape, for
   results of rank 1 to 4.
3. **The slice rules.** Both are views under the rules slices follow. They can be passed as an
   argument, used in an array expression, and assigned into, and a write reaches `a`'s
   elements, as in NumPy. Binding one to a name is the compile error a slice gives, with
   `.copy()` as the fix: `b = a.T.copy()`.
4. **A copy where NumPy copies.** `reshape` of a view whose elements are not in the order the
   new shape reads them, such as `a.T` reshaped to rank 1, gives a new array, as NumPy's
   does. Writes to that result do not reach `a`, again as in NumPy.

Not decided here, so left for a card if the build needs them: a `-1` length that NumPy infers,
NumPy's `order=`, what a shape whose lengths do not multiply to `a.size` does, and whether
`Fixed` arrays get `.T` and `reshape`.

## Alternatives

- **Copies now, views later** (card 85's second option): both could be kept in a name at once.
  Turning them into views later would change what writing into the result does, which
  silently changes the results of programs that write into it, the break the slice rule was
  written to avoid. Every use would pay the copy measured above.
- **Copies, permanently** (third option), as `Array.frombuffer` copies
  ([decision 0036](0036-files-and-processes.md)): simple and stable, but a lasting difference
  from NumPy, and every use pays the copy.
- **Wait for named views** (fourth option): nothing until the reference work of Phase 3, which
  has no date.

## Consequences

- Named views, when they come, apply to `.T` and `reshape` as to slices. No program's results
  change then.
- The NumPy page and the arrays reference move `.T` and `reshape` from what is not built into
  the slicing section.
- An estimate, not a measurement: about one week of compiler work under row 1.14.8, through the
  view machinery slices already use.

## Amendment, 2026-12-24: a length of -1

The chief designer chose "Yes, as NumPy does" on a card that asked whether `reshape` may work out
one length by itself, which this record had left open:

1. **One length of a `reshape` call may be written `-1`.** It is the number of elements divided by
   the product of the other lengths, as in NumPy: `a.reshape(3, -1)`, `a.reshape(-1)`. A second
   `-1` is a compile error.
2. **Lengths that do not divide the elements evenly panic**, with both counts, as every shape that
   does not fit does, where NumPy raises `ValueError`.
3. **Only a `-1` written in the call counts.** A length that the program computes, and that turns
   out to be -1, panics as any negative length does: it is more likely a mistake than a request.
   So does a -1 in a shape held in a variable.

The cost is one division for each call that uses it.

## Amendment, 2026-12-24: a new array is kept in its new shape

The chief designer chose "Yes, for new arrays" on a card that asked whether a program may keep a
newly made array in a new shape without `.copy()`, as nearly every NumPy tutorial does on its first
page:

1. **The reshape of an array made in the same expression is that array.** In
   `a = Array.arange(15).reshape(3, 5)` and `b = (a * 2).reshape(5, 3)`, nothing else holds the
   array that `reshape` reads, so it moves into its new shape. No element is copied, and writing to
   the result can surprise no one, since no other name shows the same elements.
2. **An array with a name still needs `.copy()`.** `b = a.reshape(5, 3)` stays the compile error of
   point 3 above, and the error now says why: `a` still holds the array.
3. **"Made in the same expression" is read from the code**: the receiver of `reshape` is a call or
   an operation whose result is an `Array`. A slice, a parameter, a field, a conditional
   expression, a `Fixed` array and a quantity array are not, so theirs is a view as before.
   `.T` of a new array is a view too, since its elements do not lie in memory in the order an owned
   array's do.

No program that built before changes its meaning: each place this allows was a compile error. The
new array is never copied, so it costs one allocation less than `.copy()`.

## Amendment, 2026-12-24: dimensions left out are read whole

The chief designer chose "Yes, as in NumPy" on a card that asked whether `m[0]` may name the first
row of a matrix, which was a compile error that asked for `m[0, :]`:

1. **A subscript with fewer indices than the array has dimensions reads the others whole.** `m[0]`
   is `m[0, :]`, `m[1:3]` is `m[1:3, :]`, `x[None]` is `x[None, :]`, and `c[0]` is the first image
   of a stack. It holds for `Array`s and `Fixed` arrays, with a unit or without.
2. **It is a view, under the rules of point 3 above.** Nothing is copied, it can be read, passed
   and assigned to, and keeping it needs `.copy()`.
3. **`m[i][j]` is `m[i, j]`.** Lowering joins the indices, so both compile to the same code. A test
   compares the two.
4. **A `DeviceArray` still needs every index**: a loop on a GPU takes no views (decision 0093).

What a reader loses is that the number of dimensions an expression has no longer shows in the
subscript alone. The compiler still knows it: using the row of a matrix as a number is a type error
where it is used. No program that built before changes its meaning. A loop over the rows of a
matrix, `for row in m`, stays an open question (issue #2564).

## Amendment, 2026-12-24: a table unpacks into copies of its rows

The chief designer chose "Yes, into its rows" on a card that asked whether
`t, v = Array.loadtxt("run.csv", unpack=True)` may work, which was a compile error:

1. **An array of two or more dimensions unpacks into its rows.** In `first, second = grid`, `first`
   is `grid[0]`, and `x, y = grid.T` gives each name a column. A number of names that is not the
   number of rows panics with both counts.
2. **Each name gets its own copy.** NumPy gives views, but a name cannot hold a view here (point 3
   of the decision), so a write to `first` does not reach `grid`. A large table is copied once.
3. **`Array.loadtxt` takes `unpack=True`**, which gives the columns of the file as rows.

No program that built before changes its meaning.
