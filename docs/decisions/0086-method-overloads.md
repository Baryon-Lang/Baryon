# 0086. A struct's methods and `__init__` may share a name, chosen by argument type

Status: Accepted, amended by [decision 0087](0087-methods-for-one-receiver-type.md)
Date: 2026-12-09
Roadmap: 1.7.27

## Context

[Decision 0067](0067-library-overloading.md) lets the standard library give two top-level
functions one name, picked by argument type, and keeps a name defined twice an error everywhere
else. [Decision 0081](0081-operator-rules.md) lets a struct define an operator method once per
operand type, by the same picking rules. A plain method or `__init__` defined twice is still an
error, in user code and in the library.

The AstroBaryon prototype needs AstroPy's constructors, which take more than one kind of
argument under one name ([decision 0039](0039-astrobaryon-keeps-astropy-names.md)):

- `Time("2000-01-01T12:00:00", scale="utc")` parses text, and `Time(2451545.0, format="jd")`
  takes a number.
- `Angle(10.5 * u.deg)` takes a quantity, and `Angle("10d30m")` takes text.
- A cosmology takes `H0` as a plain number or as a quantity, which it converts first.

A generic `__init__` covers "the same body for different element types", such as a `Time` of
one number or of an array of numbers. It does not cover a different body per argument type,
such as parsing text against reading a number, unless a trait supplies the step that differs.
The other way that works today is a named class function per form, `Time.from_text(...)`,
which AstroPy does not have.

The chief designer chose on 2026-12-09 at 20:13 UTC (card 145, "Yes, build overloads now") to
build overloads on struct methods and `__init__` now, with the rule the card stated, which is
this record's decision. Idea I.505 asked for the same thing for methods and `__init__`.

## Decision

1. **Methods and `__init__` may be overloaded.** A struct may define two or more methods of one
   name, or two or more `__init__`, in user code and in the standard library alike. These are
   the name's overloads. A top-level function defined twice in user code stays an error
   (decision 0067 point 1 is unchanged).
2. **A call picks as decision 0067 and 0081 do.** Each overload is checked against the call's
   arguments, and the one that accepts them runs. An argument of exactly the parameter's type
   comes first; literals take their nearest type by 0067 point 4's ranks; any other tie is a
   compile error naming both overloads. The return type plays no part in the choice, so
   overloads may return different types. No overload accepting the call is a compile error that
   lists every overload's signature.
3. **Defaults and keywords are checked per overload**, as 0067 point 2 checks them: an overload
   accepts a call when its own parameters, with their own defaults, take the call's positional
   and keyword arguments.
4. **Generic structs.** Each overload's own parameters fix the struct's type arguments, as one
   `__init__` does today ([decision 0068](0068-struct-init.md) point 6). A call two overloads
   fit equally well is a compile error. *Amended by
   [decision 0087](0087-methods-for-one-receiver-type.md): an overload may write its receiver,
   `self: Time[f64]`; it then exists only for that type, and an `__init__` written that way
   decides the struct's type arguments.*
5. **Traits list one signature per name** in this version. A struct whose overloads include one
   that matches the trait's signature exactly satisfies it.
6. **Through the class or an instance alike.** A constructor call, `Time("2000-01-01")`, and a
   method call, `t.to_value("jd")`, pick an overload the same way.
7. **A method read as a value** (no call) stands for the one overload whose signature equals the
   expected `Callable`, as 0067 point 5 says for functions. Anywhere else, and where none or more
   than one fits, it is a compile error.
8. **Each overload is its own function.** Each `__init__` overload sets every field on its own
   paths (0068 point 2), and each declares its own `Raises`
   ([0068's amendment of 2026-12-09](0068-struct-init.md#amendment-2026-12-09-a-constructor-may-raise)).

## How it is built

The checker records which overload each call, or each method read as a value, resolves to.
Later stages see only that function, with a symbol of its own, as 0067 and 0081 already do, so
lowering and the backends change only in naming the chosen overload. The per-class overload
bookkeeping 0081 added for operator methods is extended to every method name.

## Alternatives considered

- **A named class function per form** (card 145's second option): `Time.from_text(...)` beside
  `Time(...)`. Works today, but every call differs from AstroPy, against decision 0039.
- **One generic `__init__` per class, with traits for the differing step:** works for the
  number-or-array cases, not for text against a number without a trait per class.

## Consequences

- AstroPy's constructors port unchanged: `Time`, `Angle`, `Latitude`, `Longitude`, and the
  cosmology classes taking `H0` as a number or a quantity.
- A reader finds every form of a method in one class body.
- Cost: not measured; estimated 1.5 to 2 weeks with tests and docs, built after the amendment
  to decision 0068 (constructors that raise), so each overload carries its own `Raises`.
