# 0026. A function passed as an argument is a compile-time argument, compiled once per function

Status: Accepted, amended 2026-11-19, by [0077](0077-callable-modes.md) on 2026-12-08, on
2026-12-20, by [0092](0092-generic-functions-as-values.md) on 2026-12-20, by
[0095](0095-functions-handed-on-to-function-values.md) on 2026-12-20, and on 2026-12-23
Date: 2026-11-08
Roadmap: 1.9.12

## Context

The reference ([Functions as arguments](../reference/function-types.md#functions-as-arguments))
promises two things about a parameter of type `Callable[[f64, Vec3], Vec3]`:

- In version 0, the argument is the name of a module-level function, not a closure.
- The compiler makes one copy of the receiving function per function passed to it, so the call
  is inlined and costs nothing.

[`lorenz_rk4.byn`](../examples/lorenz_rk4.byn) depends on both: `rk4_step(lorenz, t, state,
STEP)` runs 40,000 times, and each step calls `derivative` four times. An ODE integrator, a root
finder, a quadrature rule and a force-field kernel all have this shape. An indirect call in that
inner loop blocks inlining and vectorization, which is the cost the promise rules out.

Today the checker types a function name read as a value as `Callable[[...], R]`, and
`types/src/layout.rs` gives a `Callable` zero bytes. Lowering refuses the name ("names other than
variables, parameters and constants"), and the LLVM backend refuses `Callee::Value`. Building it
touches `types`, the checker, lowering, monomorphization and the driver's instance collection,
so this record settles the shape before code (`CONTRIBUTING.md` rule 7).

## Decision

A function passed as an argument is a compile-time argument, like a type argument. Each function
with `Callable` parameters is compiled once per combination of functions it receives, through
the same monomorphization that generics use (decision [0018](0018-mid-level-ir.md)).

### Each function has its own type

`types` gains `TypeKind::Function { item, callable }`: the type of one module-level function's
name read as a value, such as `lorenz`. `callable` is the function's signature as a `Callable`
type, so diagnostics can show it without reading the declaration. It takes no bytes, because
the value is known when compiling. It is compatible with a `Callable` whose parameter types,
modes and return type match the function's signature exactly, as Rust's function item types
are. The checker reports a mismatch at the argument with both signatures.

A local may hold one (`f = lorenz`), and passing `f` passes `lorenz`. Two branches that assign
different functions to one local give it two types, which is the existing "a variable keeps one
type" error.

### A `Callable` parameter is an implicit type parameter

Each `Callable` parameter of a function is an implicit type parameter of that function. Implicit
parameters come after the written ones, in parameter order. Its bound is the `Callable`
signature, and the checker checks the body against that signature, as it does today.

At a call, the checker appends one type argument per `Callable` parameter: the type of the
argument passed. That is `Function(lorenz)` for a function name, or the caller's own implicit
parameter when the caller passes on a `Callable` it received. The instance key stays the
function and its type arguments, so the driver's instance collection needs no new case.

### Monomorphization turns the call into a direct call

After substitution, the parameter's type is `Function(item)`. Monomorphization rewrites each
`Callee::Value(operand)` whose operand has that type into
`Callee::Function { item, type_arguments: [] }`. Every call in an instance is then direct, and
the backend's inliner sees `lorenz` called from `rk4_step` like any other function. The LLVM
backend never sees `Callee::Value` in a ready body, so it keeps refusing it as a check.

A parameter of `Function` type takes no bytes. The LLVM backend represents it as it represents
`None`, with no LLVM value, and passes nothing for it, as it already returns nothing for a
function that returns `None`.

### Not in version 0

Each of these is a checker error that names this record, never a miscompile:

- A closure, a lambda, a method or a generic function as the argument. Generic functions
  would need their type arguments inferred from the `Callable`'s signature, which can come later
  without changing this design.
- A `Callable` stored in a struct field, in a list or array, or returned from a function. These
  need a run-time function value with an indirect call, a separate feature with its own record.

## Alternatives considered

- **A function pointer and an indirect call.** It needs one copy of `rk4_step` and less compile
  time. Inlining then depends on LLVM propagating a constant pointer through the call, which it
  does only when it chooses to inline or clone the caller. The reference promises the call
  costs nothing, so a pointer is the wrong default. It remains the way to build the stored
  `Callable` values that version 0 leaves out.
- **Inlining the function body in lowering.** It breaks the rule that lowering builds one body
  per function, duplicates code at every call site rather than per function passed, and loses
  the call boundary that debug information and error locations rely on.
- **A new kind of instance key** holding a list of functions next to the type arguments. It
  works, but every pass that handles type arguments would need a second list. Treating the
  function as a type reuses substitution, instance collection and the existing layout rule.

## Consequences

- **What users get.** `rk4_step(lorenz, ...)` compiles to a loop with `lorenz` inlined, as fast
  as writing the derivative by hand. `lorenz_rk4.byn` builds once the built-in `round` is also
  lowered.
- **Code size and compile time.** One copy of the receiving function per distinct function
  passed, the same cost as one instance per type argument. A program that passes ten
  right-hand sides to one integrator gets ten integrators.
- **Error messages.** A type error shows `lorenz` as its signature,
  `Callable[[f64, Vec3], Vec3]`, never as an internal function type.
- **Interface changes.** `types` gains `TypeKind::Function` in its own pull request, with this
  record, as an interface crate must. `mir` needs no change: `Callee::Value` and
  `Callee::Function` already exist. The checker, lowering, monomorphization and the driver follow
  together.

## Amendment, 2026-11-19: variadic generics for `args=`

The chief designer accepted this amendment on 2026-11-19 (card 42, variadic generics; card 44,
points 1 and 2). It is built in roadmap row 3.19.2.

SciPy passes a callback's extra parameters as a tuple, which it spreads into the call:
`solve_ivp(lorenz, (0, 40), y0, args=(10.0, 28.0, 8 / 3))` calls
`lorenz(t, y, 10.0, 28.0, 8 / 3)`. In version 0 a callback can only take that tuple as one
parameter and unpack it, and `args` cannot be left out, because a generic parameter cannot have
a default. Python types this pattern with variadic generics, PEP 646.

### What is added

- **`*Ts` in a type parameter list.** `def solve_ivp[S: VectorSpace, *Ts](...)`. `Ts` stands for
  a list of types, of any length, zero included. A function has at most one.
- **`*Ts` in two places only:** at the end of a `Callable`'s parameters, as in
  `Callable[[f64, S, *Ts], S]`, and in `tuple[*Ts]`.
- **`f(*args)` at a call,** when `args` is a tuple. Its length is known when compiling, so the
  call passes each element as its own argument.
- **One generic default.** `args: tuple[*Ts] = ()` is the only generic parameter that may have
  a default. Leaving `args` out makes `Ts` empty, so `solve_ivp(f, span, y0)` works with no
  `args`. Every other default on a generic parameter stays an error.

The checker binds `Ts` from the tuple passed, or from the `Callable` passed when `args` is left
out, and checks that the two agree. Monomorphization keys on the tuple's element types, like any
other type arguments. Each instance's call is then direct, with no tuple at run time, so passing
`args` still costs nothing.

### Not added

- `def f(*args)`, a function that takes any number of arguments.
- A star on a list, `f(*xs)` with `xs: list[f64]`.

Python allows both. Each would be a row of its own. SciPy's calls, and callbacks with named
parameters, port unchanged without them.

## Amendment, 2026-12-20: a default function, and a function with defaulted extras

The chief designer accepted both parts of this amendment on 2026-12-20 (card 200, "Yes, amend
0026"; card 201, "Yes, match as Python does"). They are built in roadmap row 1.7.36.

Photutils writes `centroid_sources(data, xpos, ypos, centroid_func=centroid_com)`, and its
callers pass functions such as `centroid_com(data, mask=None)` where a `Callable` takes only the
data. Version 0 refuses both: a `Callable` parameter is an implicit type parameter, and a
generic parameter cannot have a default; a function fits a `Callable` only when its parameters
match exactly.

### A `Callable` parameter may default to a named function

`centroid_func: Callable[[Array[f64, 2]], tuple[f64, f64]] = centroid_com` is allowed when the
default is the name of a module-level function that fits the `Callable`. Leaving the argument
out passes that function: the checker appends `Function(centroid_com)` as the implicit type
argument, exactly as if the caller had written it, so the call stays direct and costs nothing.
This is the second generic default, beside `args: tuple[*Ts] = ()`; any other default on a
generic parameter stays an error.

### A function whose extra parameters all have defaults fits a shorter `Callable`

As in Python, a function fits a `Callable` when its first parameters match the `Callable`'s
parameters and every parameter after them has a default. Calls through the `Callable` pass
those defaults. The compiler builds this as a compile-time adapter, so each call is still
direct and costs nothing at run time.

### Not added

Closures, lambdas and methods stay out as arguments and as defaults, and stored `Callable`
values stay out. Generic functions as arguments are a separate amendment: the chief designer
answered card 199 on 2026-12-20 with "Pass generic functions as values", so library code may pass
a generic function, with its type written out, where a `Callable` is expected
([decision 0092](0092-generic-functions-as-values.md), roadmap row 1.7.38).

## Amendment, 2026-12-23: a `lambda` as the argument of a call

The chief designer agreed on 2026-12-23 to add the everyday Python forms that first programs miss,
on the condition that none slows the language down. This one is built in roadmap row 1.7.95.

`sorted(stars, key=lambda star: star[1])` and `quad(lambda x: a * x, 0.0, 1.0)` are how Python
programs pass a small function. Version 0 asked for a `def` at the top level of the module, which
cannot read `a`, so each such call needed a longer way round.

### What is allowed

- A `lambda` is written directly as an argument of a call, by position or by keyword. It is one
  expression, and its parameters are plain names.
- It reads the variables of the function around it. It never changes, moves or keeps them.
- Anywhere else, `f = lambda x: x`, `[lambda x: x]` or `return lambda x: x`, it is an error that
  shows the call form. Nothing keeps a lambda past the call, so nothing it reads can end before it
  does, and the rule needs no lifetimes. A later 1.x release may allow more places: that
  makes programs build which did not, and changes none that did.

### How it is built

- **Its type** is a function's own type, `TypeKind::Function`, named by the lambda's node, with the
  types of the variables it reads in `captures`. The parameter types come from the `Callable` it is
  given to, so a generic call reads its other arguments first and its lambdas last.
- **Its value** is laid out as a tuple of the variables it reads. A number is copied in. A list, a
  `str` or an array goes in as a second handle, never a copy of its elements, and the value is never
  dropped. A lambda that reads nothing takes no bytes, like a function's name.
- **Its body** is a function of its own, which takes the lambda's parameters and then that tuple,
  borrowed. Monomorphization already compiles a copy of the receiving function for each function
  passed; there, a call of the parameter becomes a direct call with the tuple as its last argument.
  The backend's inliner sees it as it sees a named function, so the call costs the same.
- **Its safety** is the exclusivity check that calls already have: each variable a lambda reads
  counts as an argument the call borrows. `xs.sort(key=lambda i: xs[i])` is therefore the same error
  as passing `xs` twice.

### Not added

- A lambda inside a `prange` or `simd` loop, in the default of a parameter or a field, one that
  reads the struct an `__init__` is building or a tuple of functions, and one whose own parameter is
  a function. Each is an error that says it is not built yet. One that reads a variable holding a
  function was on this list until 2026-12-24 (roadmap 1.7.136). The type of the function held is one
  more type argument of the lambda, so there is one copy of its body for each, as there is of a
  function that takes a `Callable`.
- Nested `def`s, closures that change what they read, and stored function values, which need a
  function value at run time.

## Amendment, 2026-12-24: what a `lambda` gives chooses the overload

Roadmap row 1.7.119. The chief designer chose this on 2026-12-24 ("Let the result decide"). Pillow's
`image.point(lambda v: v * 20)` gives whole numbers for one kind of image and fractions for another,
which in Baryon are two overloads: `point(Callable[[int], int])` and `point(Callable[[int], f64])`.
A lambda takes its parameters' types from the overload, so it fits both, and the call was ambiguous.

- When a call given a lambda fits several overloads equally well, the lambda is checked with the
  parameter types of each. The overload whose `Callable` returns exactly the type of the lambda's
  expression is chosen. A conversion is not exact: `lambda v: v * 20` gives an `int`, so it runs
  the first overload, though a plain call would turn that `int` into an `f64` too.
- When none is exact, or more than one, the call stays the error it was. So this makes programs
  build which did not, and changes none that did.
- The choice is made while compiling, and a call with no lambda or with one fitting overload is not
  looked at again.
