# 0095. A function a call receives can be handed on to a function value and its extra arguments

Status: Accepted (the chief designer, 2026-12-20)
Date: 2026-12-20
Roadmap: 1.7.39

## Context

AstroPy's fitters apply each parameter tie on every step of the minimizer: the residual function
the minimizer calls sets the free values, then calls `tied(model)`. Card 218 chose to give
Baryon's fitters (roadmap row 4.2.7.2) a plain module-level function for each tie, passed as
`tied=same_width`, which [decision 0026](0026-functions-as-arguments.md) already accepts at the
fitter.

The fitter must then hand the function on to the residual function it gives the minimizer, and
version 0 could not:

- **In the extra arguments.** The minimizers take the residual function and a tuple of extra
  arguments, `args=(model, points, limits)`, which they spread into each call,
  `fun(x, *args)`. A tuple holding a function was refused: 0026 lets a function match a
  `Callable` "only as a parameter's whole type, not inside another type", and the LLVM backend
  had no representation for a function inside a tuple.
- **As a function that takes a function.** A residual function with a `tie` parameter of its own,
  passed as a value, was compiled with that parameter left open, and the backend refused the
  call through it.

The chief designer answered card 219 on 2026-12-20 with "Compiler work first": a new compiler row
and a record extending [decision 0092](0092-generic-functions-as-values.md), so a function can be
handed on to a generic function value, and ties then take a plain function. This record says how.
It decides two details the card did not state, which the chief designer accepted with card 220
on 2026-12-20 ("Accept both details"): the function's type argument is never written, and a tuple
may hold a function.

## Decision

### A function value takes its `Callable` arguments where it is called

A function that has a `Callable` parameter, such as

```python
def residual[M: Model](x: Array[f64, 1], model: M, tie: Callable[[InOut[M]], None]) -> ...:
```

may be passed as a value like any other: by name in a program, or with its written type arguments
in the standard library, `residual[M]` (decision 0092). The `Callable` parameter's implicit type
argument (0026) is not written. It is filled at the place where the value is finally called,
from the function that call passes there, as 0026 fills it at a direct call. Inside a driver
instance that calls `fun(x, *args)` with a tuple holding `same_width`, the call becomes a direct
call of `residual[Gaussian1D, same_width]`. Each function handed on gets its own instance, and
every call stays direct and costs nothing.

### A tuple may hold a module-level function

A tuple may hold a module-level function, as in `args=(model, points, same_width)` or
`t = (sq, 2.0)`. The item takes no bytes, as a function passed as an argument takes none, and its
type names the function, so `t[0](3.0)` and a spread `fun(x, *args)` call it directly.

When a variadic type parameter `*Ts` is found both from a `Callable`'s signature and from the
tuple passed as its extra arguments, the tuple's types win where they name a function that the
signature gives only as a `Callable`. A function whose parameter is a `Callable` fits a
`Callable` whose parameter at that place is a function of that signature.

### Still not in version 0

- A tuple's type names the function it holds, so tuples that hold different functions of one
  signature are different types. A variable that held `(sq, 1.0)` cannot then hold
  `(cube, 2.0)`, and one list cannot hold both: each is the existing "a variable keeps one type"
  or "list items must share one type" error, with a note that names the two functions.
- A function cannot return a tuple that holds a function, written or inferred: the 0026 error
  for a returned `Callable`.
- A parameter whose written type holds a `Callable` inside it, such as
  `args: tuple[f64, Callable[[f64], f64]]`, stays the 0026 error; only a `tuple[*Ts]` may hold one.
- A function in a list, an array, a dict, an optional or a struct field, and a function
  returned, stay the 0026 errors.
- A generic body that puts two of its `Callable` parameters of one signature into one tuple,
  `(f, g)`, when they received different functions, is refused when building, as a local that
  holds one of two functions is: the instance's types cannot say which item holds which.

## Alternatives considered

- **A tie struct with one method** (card 219's option A). It works today with no rule change, but
  each tie is a class a program writes. The chief designer chose plain functions.
- **Writing the function's type as a type argument**, `residual[M, same_width]`. A function's
  type has no spelling, and it would have to be a type parameter of the fitter, which a user
  never writes. Filling it at the call needs no spelling and matches direct calls.
- **Run-time function values with indirect calls** (idea I.90). They would let a function sit in
  any container, but each call would be indirect, which 0026 rules out by default, and the
  backend work is larger.

## Consequences

- Ties (row 4.2.7.2) take a plain function and reach both fitters' residual functions, so fits
  apply the tie on every step, as AstroPy's do.
- One more instance of the residual function and of the minimizer per tie function passed, the
  same cost as one per function passed today.
- No interface crate changes: `types` already has `TypeKind::Function`. The checker binds and
  matches the tuple's types, monomorphization fills the implicit type arguments of a value's
  call, and the LLVM backend gives a function inside a tuple no bytes.
