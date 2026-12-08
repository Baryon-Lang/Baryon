# 0077. A `Callable` writes its parameters' modes as a `def` does, and they are part of its type

Status: Accepted
Date: 2026-12-08
Roadmap: 1.9.158

## Context

Decision [0026](0026-functions-as-arguments.md) lets a module-level function be passed where a
`Callable[[A, B], R]` is expected. A `Callable` type could not spell a parameter's mode
([decision 0006](0006-parameter-passing.md)), and a function read as a value got a `Callable`
built from its parameter types alone. So a function whose parameter is `InOut` or `Owned` was
accepted where a `Callable` of the same types was expected, and a call through it was checked
and compiled as if every argument were a read-only borrow:

```python
def eat(s: Owned[str]) -> i64:
    return len(s)


def apply(f: Callable[[str], i64], s: str) -> i64:
    return f(s)  # `eat` frees `s`, and so does the caller: a double free
```

The bug hunt before 0.4.0 found this (issue #827). Nothing moved, nothing was checked for
exclusivity or by the statement rule ([decision 0075](0075-statement-level-exclusivity.md)), and
an `Owned` argument went by the wrong calling convention.

The chief designer chose on 2026-12-07 at 16:22 UTC to carry modes in `Callable` in 0.4.0, with
full checking (card 99, "Carry modes in Callable now"). On 2026-12-08 at 13:40 UTC he chose how
they are written (card 102, "Same wrappers as a def"):
`Callable[[InOut[list[i64]], list[i64]], i64]`, a bare type is a read-only borrow, and a function
matches only when every mode matches. The cards stated the rule, so the answers approve it. This
record amends decision 0026 with those two answers and nothing more.

## Decision

1. **Writing a mode.** A `Callable`'s parameter list writes `InOut[T]` and `Owned[T]` exactly as
   a `def`'s parameters do. A bare `T` is a read-only borrow, as it is in a `def`, so every
   `Callable` written before this record keeps its meaning.

   ```python
   def grow(xs: InOut[list[i64]], n: i64) -> i64: ...
   def eat(s: Owned[str]) -> i64: ...

   f: Callable[[InOut[list[i64]], i64], i64] = grow
   g: Callable[[Owned[str]], i64] = eat
   ```

2. **Modes are part of the type.** Two `Callable` types are the same type only when their
   parameter types, their modes and their return types all match. A function matches a
   `Callable` only when every parameter's mode matches too; otherwise it is a compile error at
   the argument, showing both signatures with their modes. The same holds for a `Callable`
   parameter passed on to another `Callable` parameter.

3. **A call through a `Callable` is checked as a direct call is.** Each argument is checked and
   passed by its parameter's mode: an `Owned` argument moves, an `InOut` argument must be a
   place the caller may change and is covered by the exclusivity check and the statement rule,
   and a read-only borrow is what it is today.

## Alternatives considered

- **A list of modes after the types**, `Callable[[list[i64], list[i64]], i64, ["inout",
  "borrow"]]` (card 102's other option). It keeps the parameter list as plain types, but the
  modes sit away from the parameters they describe, and the checker would need a new parse of
  a list of strings and a check that its length matches. The wrappers reuse what a `def`'s
  parameters already read.
- **Refusing a function with an `InOut` or `Owned` parameter as a `Callable`.** It closes the
  memory bug with less work, but such functions could not be passed at all until a later
  release.

## Consequences

- **What users get.** A function with an `InOut` or `Owned` parameter can be passed as a
  `Callable` that says so, and a call through it is as safe as a direct call. A function passed
  where its modes do not match is a compile error, never a miscompile.
- **Existing programs.** A `Callable` written with bare types means what it meant before. A
  program that passed a function with an `InOut` or `Owned` parameter to such a `Callable` was
  unsound and now gets a compile error that shows the mode to write.
- **Interface changes.** `types::TypeKind::Callable` gains `modes`, one per parameter, in its own
  pull request, as an interface crate must. Its display writes the wrappers, so every message
  that shows a `Callable` shows its modes.
- **Not changed.** Everything else in decision 0026 stands. A variadic `*Ts` in a `Callable`
  stays as written there; this record gives it no mode.
