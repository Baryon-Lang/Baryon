# 0109. A call follows `/` and `*` in a function's parameters

Status: Accepted
Date: 2026-12-24
Roadmap: 1.9.2168

## Context

In Python, parameters written before `/` must be passed by position, and parameters written after
`*` must be passed by name:

```python
def less(a: int, /, *, b: int) -> bool:
    return a < b
```

Up to 0.5.0, Baryon accepted both marks and ignored them, so `less(a=5, b=2)` and `less(5, 2)` ran
(issue #2707). A program that breaks a mark would build with 1.0.0 and then, by
[decision 0105](0105-what-1-0-0-promises.md), have to build with every 1.x release. So the marks
had to be enforced before 1.0.0 or left without meaning until 2.0.0.

The chief designer chose this on 2026-12-24 at 02:22 UTC ("Yes, enforce them"), with the three rules
below as the card stated them.

## Decision

1. **A call that breaks a mark is a compile error, as in Python.** This holds for functions,
   methods, class functions, `__init__` and `__call__`:

   ```text
   error: `a` of `less` is passed by position only
   error: `b` of `less` is passed by name only
   ```

2. **If a trait lists a method, a class's version of it may not be stricter about the marks.** A
   call made through the trait follows the trait's marks, so every such call must suit the class's
   method too. A method may be freer than the trait's.
3. **A function that needs an argument by name can't be stored in a variable or passed to another
   function.** A `Callable` gives no names. A function whose parameters after `*` all have defaults
   can, and then always uses those defaults.

[Parameters passed only by position or only by name](../reference/function-types.md#parameters-passed-only-by-position-or-only-by-name)
describes the rules for readers.

## How it is built

The checker reads the two marks from the definition where it checks a call, a class against its
trait or a function used as a value. The stages after it receive the same calls as before, so no
interface crate changes and a compiled program is the same.

## Alternatives considered

- **Keep ignoring the marks.** They would promise a reader something that does not hold, and an
  author who renames a parameter before `/` could still break a caller.
- **Refuse the marks themselves.** Python code that uses them would need a change for no gain.

## Consequences

- **What users get.** An author may rename a parameter before `/` without breaking a caller, and
  a call shows the name of each option written after `*`.
- **Existing programs.** One that builds with 0.5.0 and breaks a mark stops building, and the error
  names the parameter. None of the 3,947 programs in the documentation, tests and examples did.
