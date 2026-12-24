# AstroBaryon modeling: compound models, units on parameters and tied parameters

`astrobaryon.modeling` has AstroPy's single models and fitters (rows 4.2.7.1 and 4.2.7.3).
Three parts of `astropy.modeling` remain, and each needs a design choice before code can be
written:

1. **Compound models**: `g1 + g2`, `g * c`, `shift | scale`, `a & b`, `fix_inputs`, `Mapping`
   and `Identity` (row 4.2.7.5).
2. **Parameters that carry units**: `Parameter(unit=)`, which `BlackBody` needs (row 4.2.7.4,
   idea I.91).
3. **Tied parameters**: `tied={"stddev_1": lambda m: m.stddev_0}` (row 4.2.7.2, idea I.90).

For each question this study sets out the options, what each costs to build, to compile and to
run, and what it decides beyond the records already accepted. Each ends with a recommendation
and a question for the chief designer. The rows themselves, with status and owners, are in
[`ROADMAP.md`](../../ROADMAP.md); this file cites rows by ID and never copies their status
([decision 0002](../decisions/0002-roadmap-source-of-truth.md)).

## Summary

| Question | Recommendation | New language rule |
| --- | --- | --- |
| 1. Compound models | One library struct per input count, `CompoundModel1D` and `CompoundModel2D`, holding a run-time tree of the library's models (chosen, card 216) | None |
| 2. Units on parameters | Fixed-unit models now, such as `BlackBody(temperature: Quantity[u.K])`; `Parameter(unit=)` after the run-time unit of row 4.2.3 (chosen, card 217) | None now |
| 3. Tied parameters | The tie is a function passed to the fitter, `fitter(model, x, y, tied=tie)`, with a `tied` flag on each parameter (chosen, card 218) | None |

None of the three needs a compiler change. Each is a choice of API that departs from AstroPy's
spelling where Baryon has no inheritance, no dynamic attributes and no closures.

## What the language gives

These facts constrain every option. Each was checked on `main` on 2026-12-20.

- **Traits are nominal and compiled per type** ([decision
  0031](../decisions/0031-traits-are-protocols.md)). `Fittable1DModel` and `Fittable2DModel` are
  traits; a fitter is a generic function compiled once per model type, so a call to `fit_evaluate`
  costs a direct call.
- **No trait objects yet.** `Dyn[Fittable1DModel]`, a value of any type with the trait, is reserved
  by decision 0031 and waits on row 3.5. A run-time mix of types is a union of structs ([decision
  0032](../decisions/0032-sum-types-are-unions-of-structs.md)), whose members are named structs: a
  type parameter cannot be a member in version 0.
- **Operators are dunder methods** ([decision
  0058](../decisions/0058-operators-are-dunder-methods.md)), one per operand type ([decision
  0081](../decisions/0081-operator-rules.md)). A parameter typed as a union accepts any member, so
  `def __add__(self, other: Model1D)` takes any model in the union `Model1D`.
- **An operator method has no type parameters of its own yet.** A prototype of
  `def __add__[B: Model](self, other: B) -> Sum[Line, B]` failed with "this form of `__add__`
  is not built yet: an operator method ... has no type parameters of its own". The same
  generic sum built by a module function, `def add[A: Model, B: Model](a, b) -> Sum[A, B]`,
  compiled and gave the right values for `Sum[Sum[Line, Bump], Bump]`.
- **Functions are compile-time arguments** ([decision
  0026](../decisions/0026-functions-as-arguments.md)). A module-level function passed to a
  `Callable` parameter is compiled into the callee. A `Callable` cannot be stored in a struct field,
  a list or a return value, and a `lambda` is only an argument of a call.
- **Units are compile-time first** ([decisions 0059](../decisions/0059-units-compile-time-first.md)
  and [0078](../decisions/0078-units-syntax.md)). `Quantity[u.K]` is a type; a quantity of the same
  kind converts where a unit is named. A run-time unit, for units known only when the program runs,
  is row 4.2.3's and has no record yet. There is no generic over units: a function cannot be written
  for "a quantity of unit `U`" and compute `U * U`.

## 1. Compound models

### What AstroPy does

Checked with AstroPy 8.0.3:

| AstroPy | Result |
| --- | --- |
| `Gaussian1D(1, 0, 1) + Gaussian1D(2, 1, 1) * Const1D(3)` | A `CompoundModel` with `param_names` `amplitude_0, mean_0, stddev_0, amplitude_1, mean_1, stddev_1, amplitude_2` |
| `model[1]` | The second leaf, sharing its parameters with the compound: setting `model.amplitude_1` changes `model[1].amplitude` |
| `model.fit_deriv` | The chain rule over `+`, `-`, `*` and `/` when every leaf has derivatives; None for `**`, `\|` and `&`, so fitters estimate by differences |
| `s = Gaussian1D(); for i in range(3): s = s + Gaussian1D(mean=i)` | A compound of 4 leaves, built in a loop |
| `Gaussian1D() \| Shift(1)` | One input, one output: the output of the left feeds the right |
| `Gaussian1D() & Gaussian1D()` | Two inputs, two outputs, side by side |

Fitting uses only the arithmetic operators in practice: a sum of Gaussians on a polynomial
baseline is the common spectroscopy model, and the number of lines often comes from a peak
finder at run time. `|`, `&`, `Mapping` and `Identity` build coordinate transforms; GWCS
builds its pipelines from them, and Baryon's WCS (row 3.32) does not.

### Options

**A. A generic tree of types.** Each operator makes a generic struct, `Sum[A, B]`,
`Product[A, B]` and the rest, which implements `Fittable1DModel` when both sides do. `g1 + g2`
has the type `Sum[Gaussian1D, Gaussian1D]`, and a fitter is compiled for that type.

- Run speed: every call is direct and can be inlined.
- Any model works, a program's own included, and a mismatch of inputs is a compile error.
- It needs operator methods with type parameters, which the compiler does not build yet (a
  compiler row, though no new rule).
- A compound cannot grow in a loop: `s = s + g` changes the type of `s`, the existing "a
  variable keeps one type" error. A sum of as many Gaussians as a peak finder returns cannot
  be written, and that is the most common compound model in spectroscopy.
- Compile time grows with each shape: each distinct compound type compiles its own fitter,
  and errors name types such as `Sum[Sum[Gaussian1D, Gaussian1D], Polynomial1D]`.
- The prototype also found a checker bug: inside `Sum[A, B]`'s own method, building
  `Sum[Sum[A, B], C]` was typed `Sum[Sum[A, C], C]`. It will be reported as a bug.

**B. A run-time tree in one struct per input count (recommended).** `CompoundModel1D` holds its
leaves as a list of `Model1D`, the union of the library's one-input models, with the operator
of each node and where each leaf's parameters start. `CompoundModel2D` does the same for
two-input models. Each library model gets the arithmetic dunders, taking the union, so
`g1 + g2` is a `CompoundModel1D`, and so is `s + g`, whatever `s` holds.

- A compound grows in a loop, as AstroPy's does, and has one type, so a fitter compiles once.
- Leaves keep AstroPy's names and order: `param_names` gives `amplitude_0, mean_0, ...`,
  `model[1]` gives the leaf as a `Model1D` (taken apart with `match`), and
  `model.parameter("amplitude_1")` reads or sets a parameter by name.
- Derivatives follow AstroPy's chain rule for `+`, `-`, `*` and `/`, and are None otherwise, so
  fits match AstroPy's step for step.
- Run speed, measured: a release build evaluating a three-leaf sum (two Gaussians and a line)
  dispatched through a `match` on the union took 0.85 to 1.10 s for 33,000 calls on 1,000
  points, against 0.79 to 0.89 s for the same sum as direct calls, within the run-to-run
  noise; on one point per call both took 11 to 14 s, dominated by making an array per leaf.
  A `match` per leaf per call costs nanoseconds; the call's arrays cost microseconds.
- A program's own model enters through a type parameter, `CompoundModel1D[U]`, whose leaves of
  type `U` are held in a list of their own, since a union cannot hold a type parameter. Two
  of a program's own model types in one compound need `U` to be a union of them.
- The union of the library's models is one list in one file; a new library model joins it.

**C. A sum of one model type only.** `ModelSum[M]` holds a list of `M`. It covers a sum of
Gaussians, but not the baseline beside them, and no other operator. Too narrow alone; B
covers it.

**D. Wait for trait objects.** Leaves as `Dyn[Fittable1DModel]` would take any mix of types
without a union. It waits on row 3.5, which has no record or date. B's public API does not
change when B's leaves later become `Dyn`, so B does not close this road.

### Inputs and outputs

`+`, `-`, `*`, `/`, `**` and `|` between one-input, one-output models give `CompoundModel1D`;
the arithmetic of two-input models gives `CompoundModel2D`; `fix_inputs(model2d, {"y": 3.0})`
gives a `CompoundModel1D`. `&`, `Mapping` and `Identity` make models of several outputs, which
no fitter takes; they come later as a general transform type with the WCS rows that need them.

### What B decides beyond accepted records

No language rule. User-visible departures from AstroPy, to tell the chief designer:

- `model.amplitude_1` as an attribute is not provided; `model.parameter("amplitude_1")` and
  `model.parameters`, the array of every value, are.
- `model[1]` returns a union, used through `match`, and its parameters are a copy, not shared
  with the compound: setting one does not change the other.
- A compound of a program's own model is written `CompoundModel1D(MyModel(...))` first; after
  that, operators work as on the library's models.
- `&`, `Mapping` and `Identity` are not provided in the first rows.

### Question 1 for the chief designer

**Answered 2026-12-20 (card 216): A, "A run-time tree in one struct", this study's option B.** One
run-time tree type per number of inputs, AstroPy's parameter names, parameters read by name. Row
4.2.7.5 builds it.

**How should compound models be built?** Recommended: **B, a run-time tree in one struct**,
because compounds built in a loop are the common case and the measured dispatch cost is lost
in the noise. Why not: a program's own model needs one more step, and the union of library
models is a list to maintain. Option A is the alternative: zero dispatch and any model type,
but no loops and a compiler row first.

## 2. Parameters that carry units

### What AstroPy does

`Parameter(unit=)` holds a value with a unit. `Gaussian1D(1 * u.Jy, 5 * u.um, 1 * u.um)`
called on `6 * u.um` returns `0.607 Jy`; `input_units` is `{"x": um}`. Fitting with quantities
strips the units, fits plain numbers, and puts the units back
(`without_units_for_data`, `with_units_from_data`). `BlackBody(temperature=5000 * u.K)` has
fixed-kind parameters: its temperature is in kelvin, and its output is in
`erg / (cm2 Hz s sr)` unless `scale` carries another unit of the same kind.

### Options

**A. Fixed-unit models now, `Parameter(unit=)` later (recommended).** A model whose
parameters have one kind each, such as `BlackBody`, holds compile-time quantities:
`temperature: Quantity[u.K]`, so `BlackBody(9000 * u.deg_C ...)` is a compile error and
`BlackBody(5000 * u.K)` costs nothing. Its output unit follows `scale`: overloads by the kind of
`scale`, one per frequency or wavelength density, as the library may overload
([decision 0067](../decisions/0067-library-overloading.md)). The general models, `Gaussian1D`
and the rest, stay plain numbers until the run-time unit of row 4.2.3 exists; then
`Parameter` gains `unit: Unit | None` as AstroPy has it.

- Builds `BlackBody` (row 4.2.7.4) now, with no new rule.
- Fitting with quantities waits on row 4.2.3's record; until then users convert at the edges
  with `.to_value(u.um)`.

**B. A run-time unit on every parameter now.** `Parameter` holds `unit: Unit | None`, and a
call with a run-time quantity converts its inputs to the parameters' units: one multiply per
element when the units differ, none when they match. It ports AstroPy most closely, but needs
the run-time unit's record first, which decides how the two kinds of unit convert into each
other (decision 0059's open point). `BlackBody` waits for it.

**C. Generic models over units.** `Gaussian1D[XU, YU]` with `mean: Quantity[XU]`. The model's
formula divides `x - mean` by `stddev`, which needs the type of `XU / XU`, and Baryon has no
generics over units. Not possible without a new language feature; listed to rule it out.

### What A decides beyond accepted records

No language rule. `BlackBody` takes and returns compile-time quantities; the general models
take plain numbers until row 4.2.3. Departure: `Gaussian1D(1 * u.Jy, ...)` does not compile
yet.

### Question 2 for the chief designer

**Answered 2026-12-20 (card 217): A, "Fixed-unit models now".** `BlackBody` with a temperature in
kelvin is built now (row 4.2.7.4); units on any parameter wait for the run-time unit record of row
4.2.3.

**When should model parameters carry units?** Recommended: **A, fixed-unit models now and
`Parameter(unit=)` after the run-time unit**, because it builds `BlackBody` without waiting
and leaves the run-time design to the record that row 4.2.3 owes anyway. Why not: fitting a
Gaussian to data in Jy and microns needs the user to strip units first, as AstroPy does
inside its fitter. Option B ports more but waits on that record.

## 3. Tied parameters

### What AstroPy does

`Gaussian1D(..., tied={"stddev": lambda m: m.stddev_0})` on a compound, or
`model.stddev_1.tied = tie`, holds a function of the model in the parameter. The fitter drops
tied parameters from the values it varies and, after each step, sets each one from its
function. The functions are almost always one line: equal widths, a fixed ratio of
amplitudes, a fixed separation of two lines of a doublet.

### Options

**A. The tie is a function passed to the fitter (recommended).** Each `Parameter` gains a
`tied: bool` flag, which removes it from the varied values. The fitter takes the function that
sets the tied values:

```python
def same_width(model: InOut[CompoundModel1D]) -> None:
    model.set("stddev_1", model.get("stddev_0"))

model.parameter("stddev_1").tied = True   # sketch: the exact setter comes with the row
fitted = fitter(model, x, y, tied=same_width)
```

- Works today: a function passed to a `Callable` parameter is compiled into the fitter
  (decision 0026), so a tie costs a direct call and nothing at run time.
- Checked at compile time: a tie of the wrong model type does not compile.
- Departure: the function sits on the fitter's call, not on the parameter, so a model does not
  carry its ties from one fit to the next. AstroPy's lambdas do not port as written in any
  option, since Baryon keeps no lambda in a field; each becomes a named function.

**B. Functions stored in struct fields (idea I.90).** A new record amends decision 0026: a
`Callable` may be stored, as a function pointer called indirectly. `Parameter.tied` then holds
a function, as in AstroPy. `Parameter` is not generic over its model, so the function cannot
take the model; it would take the values by name, `Callable[[Values], f64]`. The indirect call
costs nanoseconds per tie per step. It is a language feature, typed, lowered and compiled in
the backend, and it serves more than modeling (stored callbacks, such as an ODE solver's event
list), so it deserves its own record judged on all its uses.

**C. Ties as data.** `Parameter.tied_to = Tie("stddev_0", factor=1.0, offset=0.0)`, a linear
function of one other parameter. No function at all, carried by the model, and it covers equal
widths, ratios and separations. It cannot express a tie that is not linear in one parameter.

### What A decides beyond accepted records

No language rule; decision 0026 stands as it is. User-visible: `tied` is a flag on the
parameter plus a function on the fitter's call, and the model does not keep the function.

### Question 3 for the chief designer

**Answered 2026-12-20 (card 218): A, "Pass the function to the fitter".** A `tied` flag on
each parameter, the tie function passed to the fitter as `tied=`, and decision 0026 as it
stands. Row 4.2.7.2 no longer waits on I.90.

**Where should a tie's function live?** Recommended: **A, a function passed to the fitter**,
because it works with the language as it is, costs nothing at run time and is checked at
compile time. Why not: the model does not carry its ties, so code that fits the same model
twice passes the function twice, and AstroPy code moves the tie from the parameter to the
call. Option B keeps AstroPy's placement but needs a new record amending 0026; option C needs
nothing new but covers linear ties only.

## Rows

- **4.2.7.5**, compound models: question 1 is answered (option B), built on the models of
  4.2.7.3.
- **4.2.7.4**, `BlackBody`: question 2 is answered (option A), so it can be built now.
- **4.2.7.2**, `tied`: question 3 is answered (option A), so it no longer waits on I.90.
