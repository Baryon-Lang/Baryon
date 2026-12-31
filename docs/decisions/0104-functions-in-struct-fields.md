# 0104. A struct field may hold a function, called through a pointer

Status: Accepted
Date: 2026-12-23
Roadmap: 1.7.50

On 2026-12-23 the chief designer let the project's coordinator settle the design questions then
queued, each by its own recommendation. The coordinator accepted the nine points below that way, to
be built after 1.0.0. The chief designer did not choose them one by one.

## Context

[Decision 0026](0026-functions-as-arguments.md) lets a program pass a module-level function to a
`Callable` parameter. The receiving function is compiled once per function passed, so every call
is direct and costs nothing. The record leaves out a `Callable` stored in a struct field: that
needs "a run-time function value with an indirect call, a separate feature with its own record".
This is that record. An *indirect call* is a call through a pointer that holds the function's
address, so the compiler cannot see which function it reaches.

Photutils' classes keep what they are made with, and use it each time they are called:

```python
photometry = PSFPhotometry(model, (5, 5), finder=find_peaks, fitter=fit_star)
first = photometry(image)
second = photometry(other)
```

Baryon's classes cannot keep a program's own function, so today it goes in the call instead,
`photometry(image, finder=mine)` or `ring(image, x, y, bkg_estimator=low_level)`. A port changes
each call, and two objects that work together cannot share one choice. The same shape appears in
an ODE solver object that keeps its right-hand side, and in a table of named methods.

## Decision

### What is allowed

1. **A struct field may have the type `Callable[[...], R]`, or `Callable[[...], R] | None`.** The
   struct may be generic, and the `Callable` may name its type parameters.
2. **The value is a module-level function**, given by name, by a local that holds one, by a
   `Callable` parameter, or by another such field. It fits by the rules of 0026: same parameters,
   modes and result, extra parameters with defaults allowed, and a function that raises only
   where the `Callable` raises the same. Closures, lambdas and methods stay out.
3. **The field may be given another function later**, `photometry.finder = other`, and one list
   may hold structs whose fields hold different functions, since the struct's type does not name
   the function.
4. **`self.finder(data)` calls it.** The call follows a call's rules for modes, conversions and
   errors. A field that may be `None` is checked first, as any optional is.
5. **The function may be handed on.** `apply(self.finder, x)` and `f = self.finder` work. The
   receiving function then has one more instance, whose calls are indirect.

### How it behaves as a value

6. **It is a pointer, 8 bytes, and can be copied**, so it changes nothing about whether its struct
   can be `Copy`.
7. **It prints as `<function find_peaks>`**, inside its struct's text too. Python adds an address,
   which changes from run to run.
8. **`==` on two structs compares such a field by which function it holds**, as Python does.
9. **A `prange` loop may call it. A GPU loop may not**: a GPU has no address for the function, so
   the check reports it.

### What stays as it is

Passing a function to a parameter stays a compile-time argument whose calls are direct. A
`Callable` in a list, a dict, an array or a tuple type, and as a function's result, stays the
0026 error. The pointer would serve them too, and an amendment can add them without changing any
program.

## Worked examples

A finder, a fitter and a background estimator of a program's own, each a plain function:

```python
def find_peaks(data: Array[f64, 2], mask: Array[bool, 2] | None = None) -> Stars | None: ...


def fit_star(model: Gaussian, x: Pixels, y: Pixels, z: Pixels) -> Raises[Gaussian, FitError]: ...


def low_level(values: Array[f64, 1]) -> f64:
    return percentile(values, 35.0)


class Photometry[M: Model](Struct):
    model: M
    estimator: Callable[[Array[f64, 1]], f64]
    fitter: Callable[[M, Pixels, Pixels, Pixels], Raises[M, FitError]]
    finder: Callable[[Array[f64, 2]], Stars | None] | None = None

    def __call__(self, data: Array[f64, 2]) -> Raises[list[M], FitError]:
        level = self.estimator(data.ravel())
        ...


photometry = Photometry(Gaussian(1.0), low_level, fit_star, finder=find_peaks)
```

`find_peaks` has a second parameter with a default, so it fits the shorter `Callable`.

**What this does not cover.** In Photutils a finder is often an object with settings, such as
`Peaks(threshold=20.0)`. A module-level function has no settings: they must be constants in it. A
finder with settings stays a struct with the trait `PSFFinder`, given in the call or held by a
struct that is generic over it. Holding any such struct in one plain field is the work of trait
objects ([decision 0031](0031-traits-are-protocols.md), roadmap 3.5).

## Cost

Measured on a prototype of the two call forms in Rust, which uses the same LLVM optimizer, on a
4-core x86-64 machine that was also running other work, best of 15 runs:

| Function called | Direct | Through a pointer |
| --- | --- | --- |
| `x * x + 1` on each item of an array | 0.24 ns an item | 1.4 ns an item |
| One RK4 step of the Lorenz system, 4 calls | 24 ns | 63 ns |
| The median of 2,500 pixels, 1 call | 4.9 µs | 4.9 µs |

A stored function costs about a nanosecond a call and stops the compiler from merging it into the
loop around it. That is nothing for a finder, a fitter or an estimator, and several times slower
for a tiny function called per item. The reference will say so, and say to pass the function as a
parameter there.

## Alternatives considered

- **Each such field an implicit type parameter of its struct**, as 0026 does for parameters.
  Calls stay direct, but the struct's type then names the function: `photometry.finder = other`
  is a type error, a list cannot hold two photometries with different finders, and a function
  that returns a `Photometry` cannot choose the finder. The type written in the program,
  `Photometry[Gaussian]`, would not be the whole type, so errors would have to explain a part no
  one wrote.
- **Any struct with a matching `__call__` fits a `Callable` field.** It covers a finder with
  settings and is closest to Python. The field must then own a struct whose size is not known
  when compiling, which is what trait objects are, so it belongs to roadmap 3.5.
- **`Dyn[Callable[[...], R]]`.** Decision 0031 writes `Dyn` wherever a trait's method is looked up
  at run time, so that no slow call goes unnoticed. The same mark here would show the cost in the
  field's type. But a `Callable` field has one meaning only, so its type shows the cost already,
  and the plain spelling is the one a Python program has.
- **Leave it out.** A program's own function goes in the call, as the Photutils pages show today.
  It works, at the price of a changed call in each port.

## Consequences

- Photutils' `finder=`, `fitter=`, `bkg_estimator=` and similar can take a plain function where the
  object is made, as in Python.
- The driver must compile every function whose name is stored, and one adapter per function that
  fits a shorter `Callable`.
- `mir` may need a constant for a function's address: an interface change in its own pull request.
  The checker, lowering, monomorphization and the LLVM backend, which has no indirect call today,
  follow it.
- The ownership sweep gains a struct with a function field as a kind.
