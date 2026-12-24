# 0113. `_` holds nothing: it takes any value and cannot be read

Status: Accepted
Date: 2026-12-24
Roadmap: 1.7.103

## Context

Python programmers write `_` for a value they do not need: `for _ in range(3):`,
`slope, _ = line`. Python treats it as an ordinary variable. Baryon did too, and a Baryon variable
keeps one type for its whole function, so the two lines above did not build in one function when
`line` holds floats: "`_` has type `i64`, so it cannot hold `f64`". The same error stopped
`_, _ = (1, "x")` and `for _, _ in pairs`.

In `case _:` the name already holds nothing. Of the 467 uses of `_` in the repository's Baryon
files on the date above, none reads it.

This has to be settled before 1.0.0, because [decision 0105](0105-what-1-0-0-promises.md) promises
that a program keeps building. A rule against reading `_` can be relaxed later, not added later.

The chief designer chose this on 2026-12-24 at 01:18 UTC, with the rule as the question stated it:
`_` takes a value of any type, reading it is an error that says to give the value a name, and the
value is freed at once.

## Decision

1. **Each `_` written as a target stands alone.** It takes a value of any type, whatever other
   `_`s in the function were given.
2. **Reading `_` is an error** that says to write a name in its place. `_ += 1`, passing `_` to a
   call, and reading a parameter, a constant, a function or an import named `_` are reads. A
   parameter named `_` that is not read is allowed, and so is a struct field, which is read
   through its value, `p._`.
3. **A value given to `_` by an assignment or an unpacking is dropped at once**, as a call on its
   own line drops its result. A loop's `_` holds its value for the pass, as any loop variable
   does. `with ... as _` holds its value for the block: a file stays open to the block's end.
4. **Everything else is as for a name:** `_ = xs` moves `xs`, `_: int = e` checks the type, and an
   error the value can raise must be handled or declared.
5. Only `_` itself is special. `__` and `_count` are ordinary names.

## Alternatives

- **`_` stays readable and may change type**, giving the last value as Python does. It would be
  the one variable whose type depends on the line that reads it.
- **Leave it.** People pick `_1` or `unused` for the second value, after an error that Python
  never gives.

## Consequences

- A program that reads `_`, which Python allows and 0.5.0 built, no longer builds.
- `_ = value` no longer keeps a value alive to the end of the function. A program that relied on
  that gives the value a name; nothing reports it.
- `_("text")`, the convention of Python's `gettext`, does not work. Baryon has no such module.
- The resolver gives each `_` a definition of its own, so the checker's rule of one type for each
  variable is unchanged.
