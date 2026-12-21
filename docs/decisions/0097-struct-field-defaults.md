# 0097. A struct field may have a default, as a dataclass field does

Status: Accepted (the chief designer, 2026-12-21, card 227)
Date: 2026-12-21
Roadmap: 1.7.40

## Context

A command-line tool written in Baryon declares its options as a struct with typed fields and
defaults, which `argparse` fills (roadmap 1.13.27; the chief designer chose this on card 226,
2026-12-21). Until this record no struct could declare a default: `radius: f64 = 3.0` in a
struct was the error "a struct field has no default value", and the only way to give a field
a value its caller leaves out was an `__init__` with a defaulted parameter
([decision 0068](0068-struct-init.md)). The same check covered error types, which are structs.

Python's dataclasses, Typer and pydantic all write options as fields with defaults, and
function parameters already have defaults with settled rules
([Default parameter values](../reference/function-types.md#default-parameter-values),
[decision 0027](0027-default-parameter-evaluation.md)). The chief designer answered card 227
on 2026-12-21 with "Allow, not with init yet": field defaults follow the parameter-default
rules, the field constructor may leave them out, and a default beside an `__init__` of the
struct's own is not built yet.

## Decision

1. **A field may have a default**, written after its type: `radius: f64 = 3.0`. The field
   constructor of a struct, `Options("m31.fits")`, may leave out any field that has one, by
   position or by keyword, and the field takes the default.
2. **The parameter-default rules apply unchanged.** The default has the field's type and is
   checked as an argument is: `x: float = "fast"` is an error at the default. Once a field has
   a default, every later field needs one too, so a constructor that leaves arguments out leaves
   out the last ones. A default may use literals, `Final` constants, arithmetic and calls, but
   not another field of the struct, which does not exist yet when the default is computed.
3. **A default is computed at each construction that leaves the field out** (decision 0027),
   after the arguments that were passed, in the order the fields are declared, so every struct
   built gets a value of its own: a default list is never shared, unlike a Python class
   attribute. A literal or `Final` constant is written by the constructor call itself; any
   other default is a function of its own that the call calls.
4. **A constructor raises nothing**, so a default that can raise is the usual "not handled
   here" error, with a note that says so.
5. **Not with `__init__` yet.** A struct that defines `__init__` and gives a field a default is
   an error: "a field default beside `__init__` is not built yet". Lifting it later breaks no
   program.
6. **Every kind of struct takes defaults**, under the same rules: error types
   (`class NotConverged(Exception)`), `Copy` structs, and generic structs. A field of a generic
   struct whose type is a type parameter may default to a number literal or the parameter's
   conversion of one, `step: T = T(1)`, as a generic function's parameter may. Leaving out
   any other default of a generic struct, such as `label: str = make_label()`, is a listed limit
   of building today, as it is for a generic function's parameter.

What stays from decision 0068: `__init__` still replaces the field constructor and still sets
every field (its points 1 to 7). A struct's layout, `match` class patterns, `Copy`, embedding
and frames read fields as before; a default changes only what a constructor may leave out.

## Alternatives considered

- **Defaults beside `__init__`, as Python allows** (card 227's option 2): a field with a default
  counts as set when `__init__` starts. More checker and lowering work in `__init__` for a case
  no port needs yet; it can be an amendment later.
- **No field defaults** (option 3): `argparse` would take a struct instance holding the
  defaults, which leaves a required positional with a dummy value, and is not how dataclasses,
  Typer or pydantic write options.
- **A default evaluated once and shared**, as a Python class attribute is: rejected for
  parameters by decision 0027, for the same reasons.

## Consequences

- Programs that compiled before mean the same: every field default was an error.
- `types::Field` gains a `default` flag (an interface change, in its own pull request); the
  checker reads and checks the defaults, and lowering passes them where a constructor leaves
  a field out.
- `argparse` (row 1.13.27) can take an options struct whose defaults are its options' defaults.
