# 0098. A property may raise, and reading it follows a call's rules

Status: Accepted
Date: 2026-12-22
Roadmap: 1.7.42

## Context

[Decision 0083](0083-read-only-properties.md) reads a method decorated `@property` as an
attribute, `t.jd`. It said nothing about a property that can fail, and the compiler refused one
as not built yet.

Python lets any property raise, and AstroPy and Photutils use that. Without it, a library class
written in Baryon has three ways out, each worse than Python's: stop the program, which no
`except` can catch; become a method, with parentheses the reference does not have; or give
another type.

A call that can fail has no mark in Baryon ([decision 0005](0005-error-handling.md)): the
error passes on by itself, and the compiler checks that the enclosing function catches or
declares it. A property that raises can work the same way.

The chief designer chose this on 2026-12-22 at 14:27 UTC (card 238, "Allow it, with a call's
rules"), with the rule as the card stated it: code that reads such a property must catch or
declare the error, as for a call.

## Decision

1. **A property may declare `Raises[T, E]`** as its return type, with one error type or several,
   as any method may.

   ```python
   class Reading(Struct):
       volts: f64

       @property
       def checked(self) -> Raises[f64, ValueError]:
           if self.volts < 0.0:
               raise ValueError("below zero")
           return self.volts
   ```

2. **Reading it follows a call's rules.** `r.checked` has the type `T`. Each error type in `E`
   must be caught by a `try` around the read or listed in the enclosing function's `Raises`.
   Everywhere a call that can fail may stand, the read may stand, and what happens there is what
   happens for the call.

Nothing else in decision 0083 changes: a property still takes only `self`, is computed on every
read, cannot be assigned and is not called with parentheses.

This record is about the language. Which properties of the standard library start to raise is a
separate choice, because each one makes the programs that read it handle the error. The chief
designer chose on 2026-12-23 (card 263, "Only the ones data can trip") that `t.datetime` raises for
a time in a leap second, `SkyPolygonAperture.vertices` becomes a property, and the changes of time
scale, `t.decimalyear` and the stretches' `inverse` go on stopping the program. Card 264 made
one exception the same day: `t.ut1` raises `IERSRangeError` for a date past the Earth orientation
table, as the sky frames do, and one line of the settings file accepts the lower accuracy instead.
`t.utc` and `t.tt` of a time already in UT1 still stop the program.

## How it is built

The checker already records a property read as a call of its method, as it records an operator on
a struct. It now also records the errors of the method's signature at the read, which is what an
operator method that raises does, so lowering gives the read the error edge a call has. No
interface crate changes. A property that declares no `Raises` compiles to the code it did.

## Alternatives considered

- **Keep refusing, for good.** An attribute read could then never leave the function that holds
  it. The library would keep the three ways out above.
- **A mark at the read**, such as `r.checked?`. A call has no mark, so a property would be the
  only place with one, and Python has no such spelling.

## Consequences

- **What users get.** Python's spelling for a computed attribute that can fail, with errors that
  a program can catch.
- **What a reader must know.** An attribute read may leave the function, as a call may.
- **Existing programs.** None changes: a property that raises was an error before.
