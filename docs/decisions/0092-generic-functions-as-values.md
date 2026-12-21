# 0092. The standard library may pass a generic function as a value, its type arguments written

Status: Accepted, amended by [0095](0095-functions-handed-on-to-function-values.md) on 2026-12-20
Date: 2026-12-20
Roadmap: 1.7.38

## Context

[Decision 0026](0026-functions-as-arguments.md) lets a program pass a module-level function where
a `Callable` is expected, and compiles the receiving function once per function passed, so each
call is direct and costs nothing. It leaves generic functions out: "their type arguments would
need to be inferred from the `Callable`'s signature".

AstroPy-style model fitting (roadmap row 4.2.7.1) needs one. Models are a trait, so a program can
write its own, and a fitter written for any model of that trait hands `least_squares` a residual
function made for that model's type:

```python
def residuals[M: FittableModel](parameters: Array[f64, 1], model: M, ...) -> Array[f64, 1]:
    ...


def fit[M: FittableModel](model: M, x: Array[f64, 1], y: Array[f64, 1]) -> M:
    found = least_squares(residuals[M], start, args=(model, x, y))
    ...
```

Today `residuals` read as a value is the error "the generic function `residuals` cannot be used as
a value in version 0". Centroids, PSF photometry and profile fitting need the same thing.

The chief designer answered card 199 on 2026-12-20 with "Pass generic functions as values":
library code may pass a generic function, with its type written out, where a `Callable` is
expected. This record amends 0026 to say how, and decides nothing beyond that card.

## Decision

### The form

A generic module-level function with every type argument written out, `residuals[M]` or
`pair[f64, i64]`, is a value wherever 0026 lets a function's name be one. One type argument is
written per type parameter, in declaration order, and each must meet its parameter's bound, as
the type arguments of a generic struct must. The value is one instance of the function: its
`Callable` signature is the function's signature with the type arguments put in, and that is the
signature it must fit.

A type argument may name a type parameter of the function the form is written in, as `M` above.
Each instance of that function then passes the matching instance of the generic function.

Nothing is inferred: the type arguments are always written out, and a generic function's name
alone, `residuals`, stays an error.

### Standard library only

The form is allowed in standard-library files only, the files under `<std>/`. In a program's own
file it is an error that names this record. Python parses `residuals[M]` but cannot run it on a
plain function, so keeping it to the library keeps every program a user writes readable as
Python. Users never write it: they call `fitter(model, x, y, z)`, and the library passes the
instance inside.

### How it is built

`types` gives `TypeKind::Function` a list of type arguments, empty for a function that is not
generic. The type of `residuals[M]` is `Function { item: residuals, type_arguments: [M],
callable }`, with `callable` already holding the instance's signature. Monomorphization
substitutes inside the list, as it does inside any type, so `fit[Gaussian2D]` passes
`residuals[Gaussian2D]`. It turns a call of the value into a direct call of that instance,
`Callee::Function { item: residuals, type_arguments: [Gaussian2D] }`, which the driver's instance
collection already compiles. Calls stay direct, with no run-time cost, as 0026 promises.

## Alternatives considered

- **Built-in models only for now** (card 199's option B). Fitters would take the four built-in
  models, and a model a user writes could not be fitted until a later language change. The same
  wall would come back for centroids and PSF photometry.
- **Callable structs, as in Python** (option C). Any struct with a matching `__call__` would be
  accepted where a `Callable` is. A `Callable` would then carry data at run time, which breaks
  0026's promise of zero-size, direct calls, and it is the largest compiler change of the three.
- **Inferring the type arguments from the `Callable`.** It would let users pass `residuals`
  without brackets, but it needs unification against the `Callable`'s signature, fails for a type
  parameter only the return type names, and is more than the card decided.

## Consequences

- The model fitters of row 4.2.7.1 can take a model a program writes, with no run-time cost.
- One more copy of the generic function per instance passed, the same cost as one per type
  argument today.
- A type error shows the instance as its signature, `Callable[[Array[f64, 1], Gaussian2D, ...],
  Array[f64, 1]]`, never as an internal function type.
- `types` changes in its own pull request, as an interface crate must; the checker,
  monomorphization and the driver follow together.
