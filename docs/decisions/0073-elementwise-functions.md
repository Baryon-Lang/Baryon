# 0073. Math functions and `abs` take arrays, and `@elementwise` marks library functions that do

Status: Accepted
Date: 2026-12-05
Roadmap: 1.14.13

## Context

A NumPy program writes `np.sin(x)` or `np.abs(x)` of a whole array. In Baryon on main 2370a4d,
both are compile errors: `sin(a)` of an `Array[f64, 1]` reports "`sin` takes a real number, not
`Array[f64, 1]`", and `abs(a)` reports "lowering does not handle `abs` of this type yet". A
program writes a loop, or `Array([sin(v) for v in a])`, which builds a list and then copies it.
[Coming from NumPy](../guide/numpy.md) lists this as the first gap a NumPy user meets.

SciPy's special functions have the same need. Row 3.18.13 wants `gamma(x)` of an array to work
as SciPy's ufuncs do, and it waits on idea I.61, which asked how a library function would say
that it applies element by element. [Decision 0067](0067-library-overloading.md) lets the
standard library overload a name by argument type, rank included, so one overload per rank is
possible today. Each such call would build a whole temporary array, though, and nothing would
fuse it into the expression around it.

Whole-array expressions are already one tree in the mid-level IR. Array fusion
([roadmap 3.1](../../ROADMAP.md)) merges a temporary into the one expression that reads it, and
array expansion turns each tree into one loop. `**` of two arrays already sits in that tree and
becomes a `math` call per element, so a function call per element has a precedent.

The chief designer chose on 2026-12-05 to keep NumPy's spelling (card 84, "Same names take
arrays", tapped at 12:30 UTC and again on the reshown card at 12:31 UTC). The card stated the
five points below, so the answer approves them.

## Decision

1. **The same names.** Each `math` function of one number, such as `sqrt`, `exp`, `sin`,
   `floor` and `isnan`, and the built-in `abs`, also takes an `Array` or a `Fixed` array of
   numbers, of any rank, as NumPy's `np.sin` does. Each `math` function of two numbers, such as
   `atan2`, `hypot`, `copysign`, `fmod`, `pow` and `log(x, base)`, takes numbers and arrays in
   any mix, and its array arguments broadcast together as the operands of `+` do.
2. **`@elementwise` in the library.** In a standard-library file, `@elementwise` before a `def`
   marks a function of numbers that returns a number, such as `special.gamma`. The compiler then
   applies it to arrays of any rank, element by element, with broadcasting, as in point 1. A
   function whose signature has `Raises` cannot be marked. In a user's file, `@elementwise` is a
   compile error, as overloads are library-only ([decision 0067](0067-library-overloading.md)).
3. **The result.** A call with an array argument gives an array of the broadcast shape. Its
   element type is the type the function gives for one element: `sin` of an `Array[f32, 1]` is an
   `Array[f32, 1]`, `sin` of an `Array[int, 1]` an `Array[f64, 1]`, as `sin(2)` is an `f64`, and
   `isnan` of floats an array of `bool`s. The result is a `Fixed` array when every array argument
   is `Fixed`, and an `Array` otherwise. Shapes that do not broadcast are treated as
   whole-array arithmetic treats them: a panic when the line runs, or a compile error for
   `Fixed` arrays.
4. **No temporary.** The call is a node of the whole-array expression it stands in, as `+` is.
   `y = 2.0 * sin(x) + 1.0` runs as one loop that writes only `y`, and array fusion and in-place
   updates treat the call as they treat any element-wise operation. The result is allocated only
   where the expression is stored.
5. **`simd`.** A call per element stays a call. A `simd` loop that holds one keeps the rule of
   [decision 0011](0011-checked-simd.md): it is vectorized, or the build fails with the reason.

A call of numbers alone is unchanged. `fma`, the one `math` function of three numbers, does not
take arrays yet.

## Alternatives

- **Methods on arrays**, `a.sin()` and `a.abs()` (card 84's second option): simpler to resolve,
  but not NumPy's spelling, and it gives `special` nothing.
- **Overloads per rank** under decision 0067 (third option): no compiler change, but every call
  builds a temporary array, nothing fuses, and each function needs a copy for each rank.
- **Loops for now** (fourth option): nothing to build, and row 3.18.13 stays blocked.

## Consequences

- The mid-level IR's whole-array tree gains a node for a function call per element. The IR is
  an interface crate, so that node is its own pull request, ahead of the checker, lowering and
  array expansion changes that use it.
- The checker accepts arrays where point 1 says. The NumPy page and the arrays reference drop
  `np.sin(a)` and `np.abs(a)` from what is not built.
- Row 3.18.13 marks `special`'s functions `@elementwise` instead of waiting on idea I.61, which
  this record settles.
- An estimate, not a measurement: about two weeks of compiler work under row 1.14.13.
