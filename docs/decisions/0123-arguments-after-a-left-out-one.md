# 0123. A library function takes the arguments after one it leaves out by name only

Status: Accepted (chief designer, 2026-12-24)
Date: 2026-12-24
Roadmap: 1.14.54, 1.14.55

## Context

A library function follows a function of SciPy, Photutils or Python, with its names and its order.
Some leave out an argument that Baryon does not have yet, most often `axis` or `output`. Every
argument after it then stood one place too early, and a call without names could mean something
else without an error. `scipy.stats.sem(a, 0)` is the standard error along axis 0, 1.2276 for one
sample. Here the same call set `ddof` to 0 and gave 1.1206. A comparison of 1,445 functions with
their originals found ten such calls that were accepted, and about 70 functions whose order differed
in the same way.

From 1.0.0 on the order of the arguments is part of what a program can rely on
([decision 0105](0105-what-1-0-0-promises.md)). Adding `axis` later in its right place would then break
programs that pass the ones after it by position.

## Decision

**From the first argument that a library function leaves out, or has in another place, the rest are
passed by name only.** The definition has a `*` there
([decision 0117](0117-parameters-passed-in-one-way.md)):

```python
def sem(a: Array[f64, 1], *, ddof: int = 1) -> f64: ...
```

`stats.sem(a, 0)` is a compile error that shows the same call with the name put in,
`stats.sem(a, ddof=0)`.

The rule does not apply where another overload has the original's order, and a class that only the
library builds is free of it.

## Consequences

- A call copied from Python either means the same or does not compile.
- A 1.x release can add the missing argument in its place and take the `*` away. Programs written
  before that keep building and keep their meaning.
- A program for 0.5.0 that passed one of these by position has to name it. The error says how.
- A new library function that leaves out an argument of its original starts with the `*`.
