# 0124. A class or function may leave a unit open

Status: Proposed. The chief designer accepted an open unit on 2026-12-25; the details below await their answer
Date: 2026-12-25
Roadmap: 3.35.12

## Context

The unit of a quantity is part of its type ([decision 0078](0078-units-syntax.md)), so a class
names the unit of each of its fields. AstroPy's position classes do not:
`CartesianRepresentation(x, y, z)` holds kiloparsecs, kilometers or plain numbers, whichever it is
given, and its `norm()` is in that unit. The same three numbers in km/s are a velocity,
`CartesianDifferential`. Without a rule, Baryon would need one class for each unit, or one class
that converts every value to a unit it chose, which changes the numbers and what is printed.

Decision 0078 left "a function generic over a unit" to a later record. The chief designer answered
"Yes, allow an open unit" on 2026-12-25 at 15:53 UTC to the question "May a class leave its unit
open, so that one position class can hold kiloparsecs, kilometers or km/s, as in AstroPy?" The
answer covers two details the question stated: such a class marks the parameter as a unit, and one
class serves one position or many.

## Decision

1. **A type parameter bound by `Unit` is a unit.** `class Position[V, U: Unit](Struct)` has a type
   parameter `V` and a unit parameter `U`. `u.Unit`, AstroPy's name for the class of units, says
   the same. A program's own class or trait named `Unit` keeps its meaning, so every program that
   built with 1.0.0 builds as before.
2. **Where it is written.** `U` stands wherever a unit does: `Quantity[V, U]`,
   `Quantity[f64, U ** 2]`, `Quantity[f64, U / W]`, and as a type argument, `Position[f64, U]`. A
   known unit is written the same way, `Position[f64, u.kpc]`, and a plain number is `u.one`. It is
   not a type: `list[U]` is an error.
3. **The arguments decide it**, as they decide a type parameter:
   `Position(1.0 * u.kpc, 500.0 * u.pc)` is a `Position[f64, kpc]`, since the first argument fixes
   `U` and the second converts to it. `U` is also found from its power or its product with units
   already known, so `Quantity[f64, U ** 2]` given `km2` makes `U` `km`.
4. **Positions in different units are different types.** A `Position[f64, u.kpc]` given where a
   `Position[f64, u.pc]` is named is an error, as every other generic struct with another type
   argument is. Only a quantity converts on its own (0078 point 4).
5. **Inside the definition nothing is known of `U`.** The rules of 0078 apply to it as to a named
   unit: products and powers are kept, `U / U` cancels, and only the same parameter converts to
   itself. What needs the unit itself is an error there: a conversion to a known unit, `.si`,
   `.decompose()`, `.unit.physical_type`, a comparison of units, and text, as `print(p.x)`. All of
   these work where the unit is known, outside the definition.
6. **A receiver may leave a parameter open.** `def norm(self: Position[f64, U])` exists for one
   position in any unit, and `def norm(self: Position[Array[f64, 1], U])` for many. Each type
   argument of a receiver is a type or the class's own parameter in its place. Two definitions
   that would both exist for one type are an error on the class. This widens
   [decision 0087](0087-methods-for-one-receiver-type.md), whose receivers gave every type
   argument, and applies to every generic class.
7. **A function may have unit parameters too:** `def speed[L: Unit, T: Unit](...)`. A class whose
   unit is open needs them, since a method may take a second position in another unit, as
   `dot[W: Unit]` does.

This replaces "a function generic over a unit" in point 6 of decision 0078.

## How it is built

A unit in the checker is a scale and named units with their powers. An open unit is one more part
of it, the parameter with its power, so the arithmetic of units is one piece of code for both. Units
leave no trace in a compiled program (0078 point 5), and so neither does a unit parameter: a class
is compiled once for its type arguments, whatever units it is used with. That is why its text is not
known inside the definition.

Measured on 2026-12-25, optimized compilers on 4 cores, against 1.0.0:

- **Programs that do not use it.** Seven programs, from one line to AstroBaryon's sky tests, take the
  compiler 0 to 1.3% more instructions to check and 0 to 0.7% more to build, the C compiler's work
  aside.
- **Programs that do.** In a release build, a loop of 100 million steps over a class with open units
  takes as long as over a class of plain numbers, 0.23 s, and gives the same bits.

## Alternatives considered

- **One class that converts to a unit of its own**, meters say. The numbers change in their last
  digit, and `print` shows a unit the program did not write.
- **A class for each unit.** The number of classes has no end, and the names are not AstroPy's.
- **A unit kept as a value while the program runs**, as AstroPy does. A wrong unit is then found
  only when the program runs, and every operation costs a check.
- **An instance for each unit**, so that the text is known inside the definition. Compile time and
  program size would grow with the number of units used, for code that is otherwise the same.

## Consequences

- AstroPy's representations and differentials can be written as Baryon classes that keep the unit
  they are given.
- A class prints its fields with their units, since `print(p)` is outside its definition. A class
  that writes itself with `__str__` cannot name its open unit there.
