# 0075. A place a call changes or moves is not used elsewhere in the same statement

Status: Accepted
Date: 2026-12-07
Roadmap: 1.9.96, 1.9.97

## Context

The exclusivity check ([values and
references](../reference/values-and-references.md#the-exclusivity-check)) looks at one call at a
time: while a call changes or moves a value, no other argument of the same call may refer to it. It
said nothing about the rest of the statement around the call.

The bug scan before 0.4.0 found that gap to be memory-unsafe. An element read `x[i]` next to a
call is bounds-checked when it is met but read after the call, and an assignment target
`x[i] = ...` has its address worked out before the value is computed. When the call replaces
`x` with a shorter array or list, the read or write lands past the end. Valgrind confirmed an
invalid read or write for more than 20 forms on 2026-12-07, among them:

| Statement | Result |
| --- | --- |
| `print(a[5] + f64(shrink(a)))` | invalid read |
| `t = (xs[2], cut(xs))` | invalid read |
| `print(total(a[2:], f64(shrink(a))))` | invalid read: the view is built before the call |
| `print(a[0:shrink(a)])`, `a[shrink(a):] = 9.0` | slice bounds use the old length |
| `if a[shrink(a)] > 0.0:`, `print(f"{a[shrink(a)]}")` | invalid read |
| `a[shrink(a)] += 4.0`, `xs[cut(xs)] = 4` | invalid read or write |
| `b[0] = grow(b)`, `xs[0] = push(xs)`, `bx.data[3] = rebox(bx)` | invalid write |

Here `shrink`, `cut`, `grow`, `push` and `rebox` take their argument as `InOut` and replace it.
Patching each form in lowering would leave the next one open, and the forms that do not crash
still depend on the order the compiler happens to evaluate the statement in.

The chief designer chose on 2026-12-07 at 01:41 UTC to make these statements a compile error in
0.4.0 (card 91, "Compile error in 0.4.0"). Applied to the standard library, that rule also
rejected two calls that each change the same variable, as in `self._more() and self._advance()`
or `generator.uniform() + generator.uniform()`. Those were measured on 2026-12-07: under
Valgrind with full leak checking they read and write nothing out of bounds and leak nothing,
and they run left to right as Python's do, short-circuit `and` and `or`, f-strings and list
displays included. At 01:54 UTC the chief designer chose to allow them (card 92, "Allow calls
side by side"). The two cards stated the points below, so the answers approve them.

## Decision

1. **The rule.** When a call in a statement passes a place `InOut` or moves it, any other use
   of an overlapping place in the same statement, outside that call's own arguments, is a
   compile error. Places overlap as the one-call check defines it: the same variable, and one
   place's steps a prefix of the other's, with indices never compared. The places the call's
   own arguments name stay under the one-call check, unchanged.
2. **The message.** The error names the variable, points at the use and at the call, and tells
   the user to compute one part in a statement of its own:

   ```text
   error: `a` is changed by a call in this statement and is also used in it
     --> main.byn:3:11
      |
    3 |     print(a[5] + f64(shrink(a)))
      |           ^^^^ `a[5]` is used here
   ```

3. **Methods count.** A method that changes its receiver, `xs.pop()`, `d.pop("a")` or a struct
   method taking `self: InOut[Self]`, is a call that changes that receiver, built-in methods
   included. So `xs[2] = xs.pop()` and `d["a"] += d.pop("a")` are errors; today they store
   past the end or drop the value.

4. **Calls side by side.** Next to a call that only changes a variable or field, another call that
   changes or moves the same variable or field, as an argument or a receiver, is not a use. The
   calls run one after the other, left to right, each on the whole of it: `generator.uniform() +
   generator.uniform()`, `f.readline() + f.readline()` and `while reader.more() and reader.more():`
   are legal. A read, a borrowed argument, a view or a store target of that place next to such a
   call stays an error, and so does an element passed to the other call, as in `addf(a[5],
   f64(shrink(a)))`: its address is worked out before the calls run. One difference from Python:
   when the inner call of `xs.append(push(xs))` binds `xs` to a new list, which a Python function
   cannot do to its caller's variable, `append` adds to the new list. Next to a call that moves the
   variable, any other use is an error, another call's included: the move leaves nothing to share.
   So `two(s, eats(s))`, where both calls move `s`, is an error (roadmap 1.9.121; it freed `s`
   twice), and so is `g(s) + eats(s)`, where `g` only changes `s` first, though it is safe.
   **Amendment (card 186):** a change nested inside the moving call's own arguments, as in
   `two(s, mutate(s))` or `take(cat, rename(cat))`, runs before the move, which happens when
   the moving call starts, so it is allowed: the call receives the changed value, as in Python
   (roadmap 1.9.403 and 1.9.1039).

**Clarification: a plain variable as the whole assignment target is not a use.** In
`x = step(x)` or `xs = consume(xs)`, the variable is bound after every call in the statement
has run, so the call cannot leave it stale, and the statement stays legal. A target with steps,
`xs[0] = push(xs)` or `bx.data = rebox(bx)`, is a use. This point reads the card's word "use";
removing it makes those statements errors and touches nothing else.

**Clarification (2026-12-24): each item of a `with` is a statement of its own.** `with a, b:` is
`with a:` around `with b:`, as in Python: an item's value is bound, and its temporaries are
dropped, before the next item starts. So `with open(p) as a, open(a.readline().strip()) as b:`
stays legal, as the two nested statements are, and the rule holds within each item (roadmap
1.7.134).

## Consequences

- Every form the scan found is a compile error, closing rows 1.9.96 and 1.9.97, and the
  diagnostics are tested by their full text.
- Some common Python idioms become errors, each fixed by one more line. The
  [reference](../reference/values-and-references.md#one-statement-one-change) lists them with
  their rewrites.
- Ten statements in the standard library's Parquet, LZMA, gzip and LZ4 readers broke the rule
  and were split in two; none changed what it computes.

## Alternatives

- **Patch the assignment forms in lowering, list the rest as known limits** (card 91's second
  option): ships the reads past the end that the other forms give.
- **Patch now, the rule in 0.4.1** (third option): the same, for one release.
- **Two calls side by side are errors too** (card 92's second option, card 91's rule as first
  read): rejects everyday code such as two draws from one generator in an expression, which
  is safe and runs as Python's does.
- **Evaluate in Python's order and re-check bounds after each call**: closes the crashes but
  keeps results that depend on what a call did to a value the statement already read, and
  costs a check on every element read next to a call.
