# 0087. A struct's `__init__`, methods and properties may be written for one receiver type

Status: Accepted
Date: 2026-12-13
Roadmap: 1.7.33

## Context

[Decision 0084](0084-one-time-or-many.md) makes AstroBaryon's `Time` one generic struct,
`Time[V]`, where `V` is `f64` for one time and `Array[f64, 1]` for many, chosen at compile time
from what the `Time` is built from. Two things it needs were not possible:

- **A constructor that decides `V`.** `Time("2024-01-01")` and `Time(["2024-01-01",
  "2024-06-01"])` take text, so no argument's type names `V`. An `__init__` fixed the struct's
  type arguments only through its parameters ([decision 0068](0068-struct-init.md) point 6,
  [decision 0086](0086-method-overloads.md) point 4), and its `self` took no type (0068).
- **A property whose type depends on `V`.** `t.iso` is a `str` for one time and an
  `Array[str, 1]` for many, so it needs one definition per `V`. A property's name had one
  definition ([decision 0083](0083-read-only-properties.md)), and overloads were chosen by their
  arguments' types only (0086 point 2), never by the receiver's.

The other ways out were two types, one for one time and one for many, whose array code reads
unlike AstroPy and whose shared functions need two versions, or free functions such as
`iso(t)`, which read unlike the property. The chief designer chose this rule on 2026-12-13 at
04:34 UTC (card 166, "Add the rule, keep one Time"), with the rule as the card stated it.

## Decision

1. **A receiver may be written with type arguments.** A generic struct's `__init__`, method or
   property may write its receiver as the struct with every type argument given, as
   `def iso(self: Time[f64]) -> str`. A receiver written with a mode keeps it,
   `self: InOut[Time[f64]]`.
2. **It exists only for that type.** A definition written that way is found on a value of
   exactly that type and on no other. Every other definition, with `self` alone, exists for
   every type, as before.
3. **An `__init__` written that way decides the type arguments.** `def __init__(self:
   Time[f64], value: str)` builds a `Time[f64]`, so a call of the class that runs it gives a
   `Time[f64]` with no type argument found from the arguments or written at the call. Writing
   the type arguments at the call, `Time[Array[f64, 1]](...)`, runs only the `__init__`s that
   exist for that type.
4. **One definition per receiver type.** One name may have one such definition per receiver
   type, chosen by the value's type. Among the definitions that exist for a value's type, a
   method's and an `__init__`'s are still chosen by their arguments (0086), and a property's
   name has one definition for each type (amending 0083's one definition).
5. **Generic code waits for the type.** Code generic over `Time[V]` that uses a name defined
   only for some receiver types is a compile error until `V` is known, because no definition
   can be chosen for it.

This amends decisions 0068 (`self` takes no type in `__init__`), 0083 (a property has one
definition) and 0086 (overloads are chosen by argument types only).

## How it is built

The rule needs no new type information: a signature already records its first parameter's type,
and an `__init__`'s return type, which are the written receiver. The checker reads them where it
finds a struct's methods by name, so a definition for another receiver type is never seen, and
where it checks a class for names defined twice. A call of the class that runs an `__init__`
written for one type takes its type arguments from the receiver. Lowering and monomorphization
build each definition only for the type it is written for, as they build any method only for
the types it is called on. Run-time cost: none.

A receiver may also leave a type argument open, `self: Pair[f64, B]`, since
[decision 0124](0124-a-class-may-leave-its-unit-open.md).

## Alternatives considered

- **Two types** (card 166's second option): `Time` for one time and another type for many.
  Array code reads unlike AstroPy, and every function over times needs two versions.
- **Functions for arrays** (card 166's third option): one time keeps its properties, many times
  use functions such as `iso(t)`. The two forms read differently.
- **Choosing at monomorphization:** generic code could call `t.iso` and the definition be chosen
  once `V` is known. This breaks the rule that a generic body is checked once, before any of its
  instances, so the error of point 5 was chosen instead.

## Consequences

- `Time`, and the other AstroBaryon classes that hold one value or many, such as `SkyCoord` and
  `Angle`, read as AstroPy does for both forms, and keep decision 0084 unchanged.
- A definition written for one receiver type does not meet a trait's method, which every type
  that names the trait must have. A rule that lets per-type definitions meet a trait needs a
  decision of its own.
- Cost: estimated at 5 to 6 days of compiler work before the card; not measured.
