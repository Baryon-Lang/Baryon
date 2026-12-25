# 0078. Units are written as AstroPy writes them, and the unit is part of the type

Status: Accepted
Date: 2026-12-09
Roadmap: D.36

## Context

[Decision 0059](0059-units-compile-time-first.md) settled that physical units are checked at
compile time and erased to plain numbers first (row 3.35), with a run-time unit for values read
from files after (row 4.2.3). It left open how a unit is written, in a type and on a value, and
how units combine and convert. That is question D.36. The AstroBaryon 0.5.0 prototype builds
units first (the chief designer, 2026-12-08, question 2 of the
[0.5.0 plan](../design/astrobaryon-0.5.0-plan.md#q2-units-before-the-time-and-coordinate-apis)),
so every time and coordinate API waits on this answer.

Four things bear on it:

- **AstroBaryon keeps AstroPy's names** ([decision 0039](0039-astrobaryon-keeps-astropy-names.md)),
  and the prototype is measured by the share of AstroPy's names it maps. AstroPy writes a
  quantity as a number times a unit, `5.0 * u.km`, and a type as `u.Quantity[u.km]`.
- **Every source file is valid Python** ([decision 0004](0004-python-syntax.md)), so a unit in a
  type must be a Python expression: `Quantity[u.km / u.s]` is one.
- **Baryon converts explicitly.** A number changes type only through a call such as `f64(n)`
  ([decision 0014](0014-number-conversions-are-calls.md)), and an expression's type never depends
  on where its value goes ([decision 0066](0066-converting-to-and-naming-type-parameters.md)).
- **Operators on user types are dunder methods**
  ([decision 0058](0058-operators-are-dunder-methods.md)), built as row 3.34 before units.

### What AstroPy does

These were checked with AstroPy 8.0.3 on 2026-12-09:

| AstroPy | Result |
| --- | --- |
| `1 * u.km + 1 * u.m` | `1.001 km`: the right operand converts to the left one's unit |
| `(1 * u.km) / (1 * u.m)` | `1.0 km / m`: different named units do not cancel until `.decompose()`, which gives `1000.0` |
| `(5 * u.km / u.s) * (2 * u.s)` | `10.0 km`: the same named unit cancels |
| `(2 * u.m) ** 0.5` | `1.414 m(1/2)`: exponents are rational |
| `5 * u.km + 3` or `5 * u.km + 3 * u.s` | `UnitConversionError` at run time |
| `@u.quantity_input` on `x: u.Quantity[u.m]`, called with `5 * u.km` | `5.0 km`: it checks the kind of unit and does not convert |
| `u.rad.decompose()` | `rad`: an angle is its own base unit, not a plain number |

### Measured costs

Measured on 2026-12-09 on the build container (Intel Xeon at 2.10 GHz, x86_64; AstroPy 8.0.3,
NumPy 2.5.5, clang `-O2`). The scripts are in the project's files under
`units-syntax/bench/`.

| What | Plain numbers | With units | Cost |
| --- | --- | --- | --- |
| AstroPy scalar `a + b` | 19 ns | 5,920 ns | 310 times |
| AstroPy scalar `a + b`, km plus m | 19 ns | 7,690 ns | 400 times |
| AstroPy array add, 1,000 elements | 0.57 µs | 6.7 µs (same unit), 10.2 µs (km plus m) | 12 to 18 times |
| AstroPy array add, 1,000,000 elements | 0.98 ms | 1.07 ms (same unit), 3.25 ms (km plus m) | 1.1 to 3.3 times |
| Compiled loop `c[i] = a[i] + b[i]` against `c[i] = a[i] + k * b[i]`, the multiply a unit conversion adds | 0.176 ns per element (1,000), 0.845 ns (1,000,000) | 0.174 ns, 0.837 ns | none measurable |

Erased units cost what plain numbers cost, by construction: the compiled code is the same. A
conversion between two units of the same kind is one multiply by a constant the compiler knows,
which the loop above could not tell from no multiply at all.

Storing every quantity in SI base units instead changes the number itself. Converting a million
random values from 0.1 to 100 into SI and back changed, by one rounding step, 2.3 percent of
values in km, 4.7 in AU, 11.3 in pc, 13.1 in Mpc, 5.9 in degrees, 10.0 in arcsec, 10.9 in mas,
5.5 in years and 14.0 in solar masses. AstroPy keeps the number in the unit it was given, so
validation data recorded from AstroPy would differ in the last digit, and `print` would show
`4.999999999999999 km` for some values written as `5.0 * u.km`.

Compile-time cost, measured on the arithmetic every option shares (`types::unit`, a release
build on the same machine): reducing a product or quotient of two units to base units, or
finding a conversion factor, takes 72 ns, so a program with 20,000 operations on quantities
spends about 1.4 ms on it. Options 1, 2 and 4 also keep the named units of a type, which row
3.35 adds; that part is an estimate until it is built, of the same order, since a type names
two or three units.

## Options

### Option 1: AstroPy's spelling, the unit in the type, same-kind units convert on their own

```python
from astrobaryon import units as u
from astrobaryon import constants as const

def travel_time(distance: Quantity[u.pc], speed: Quantity[u.km / u.s]) -> Quantity[u.Myr]:
    return distance / speed          # pc s / km: same kind as Myr, converted on return

d = 8.2 * u.kpc                      # Quantity[f64, u.kpc]
v = 220.0 * u.km / u.s
t = travel_time(d, v)                # kpc converts to pc at the call: one multiply
print(t)                             # 36.4... Myr
e = d + v                            # compile error: length plus speed
x = (d / const.c).to(u.yr)           # explicit conversion, AstroPy's spelling
```

A unit is part of the number's type. Its kind (length, speed) decides what may mix; its exact
named unit (kpc, pc) is kept, as AstroPy keeps it. Where code names a unit, in an annotation, a
parameter, a return type or a struct field, a quantity of the same kind converts to it, as
AstroPy's `.to()` would. That is a new implicit conversion; it is limited to units, it is one
multiply by a known constant, and it is what makes an API that takes "any angle" or "any
length" port without generics. A different kind is always a compile error.

### Option 2: the same spelling, every change of unit written out

The same types and values as option 1, but a unit changes only through `.to()`. `d + v` with
`d` in kpc and `v` in pc, or passing kpc where pc is named, is a compile error that suggests
`.to(u.pc)`. Nothing converts on its own, which matches decisions 0014 and 0066 exactly. The
cost is in ports: AstroPy code that adds km to m, or passes degrees to a function written for
radians, stops compiling, and every prototype API needs its callers to convert first or a
generic parameter over units.

### Option 3: kinds in the type, values stored in SI base units

```python
def travel_time(distance: Length, speed: Speed) -> Time:
    return distance / speed

d = 8.2 * u.kpc                      # stored as 2.53e20 (metres)
```

The type names a kind, not a unit, and every value is stored in SI base units, as F#'s and
Boost.Units' SI systems work. It is the simplest checker: no named units in types, nothing to
convert between units of one kind, and no generics needed. It departs from AstroPy where users
see it: `d.value` would be metres, not 8.2, so ported code changes numbers silently unless
`.value` is renamed; printed values show rounding the user did not write; and AstroPy's recorded
validation data differs in the last digit for 2 to 14 percent of values (measured above).

### Option 4: units written as text in types

`Quantity[f64, "km / s"]`, parsed by the compiler with AstroPy's unit-string grammar, with the
behaviour of option 1. It shares one grammar with units read from files (row 4.2.3), but
misspelled units are found only by the compiler, editors cannot complete them, and AstroPy code
writes `u.km / u.s`, not text. Text stays where AstroPy uses it: `u.Unit("km / s")` and units
read from files, both run-time forms for row 4.2.3.

### How each option maps AstroPy's usage

| AstroPy | Option 1 | Option 2 | Option 3 |
| --- | --- | --- | --- |
| `5.0 * u.km`, `x * u.km / u.s` | Same | Same | Same, stored in metres |
| `u.Quantity[u.km]` annotation | Same | Same | `Length` |
| `q.to(u.pc)`, `q.to_value(u.pc)` | Same | Same | Same, from metres |
| `q.value`, `q.unit` | Same | Same | `.value` is metres: renamed or refused |
| `km + m`, `km < m` | Same, in the left unit | Error, write `.to()` | Same |
| `@u.quantity_input(x=u.deg)` | An annotation, `x: Quantity[u.deg]` | An annotation; callers convert | `x: Angle` |
| `q.decompose()`, `q.si`, `q.cgs` | Same, a compile-time unit change | Same | Unneeded |
| `u.def_unit("furlong", 201.168 * u.m)` | A module-level `Final` | Same | A scale on `Length` only |
| `np.sin(30 * u.deg)`, `np.sqrt(q)` | Same; angles convert to rad | `np.sin` needs rad: `.to(u.rad)` | Same |

## Decision

**Option 1.** The chief designer chose it on 2026-12-09 at 15:07 UTC (card 133, "AstroPy
spelling, auto-convert same kind"). The card stated the whole rule below, so the answer
approves it:

1. **Values.** A quantity is a number times a unit, `5.0 * u.km`, or an array times a unit. Its
   type is `Quantity[T, unit]`, written `Quantity[unit]` when `T` is `f64`, as AstroPy's
   annotation is. `T` is `f64`, `f32`, or an `Array` or `Fixed` of either. Integer quantities
   are not made: an integer times a unit is an `f64` quantity, as AstroPy makes it a float.
2. **Units.** A unit is a module-level `Final` value the compiler computes, so a type can name
   it: `u.km`, `u.km / u.s`, `u.m ** 2`, or the user's own,
   `furlong: Final = u.def_unit("furlong", 201.168 * u.m)`. A unit is a scale times a product of
   named units with rational exponents. Its kind is that product reduced to AstroPy's base
   units (m, kg, s, A, K, mol, cd, rad, sr and the rest AstroPy treats as irreducible).
3. **Arithmetic.** `*` and `/` multiply units; the same named unit cancels and different named
   units of one kind stay, as in AstroPy (`km / m` stays until `.decompose()`). `**` takes an
   exponent the compiler knows, a literal or a `Final`, whole or rational. `+`, `-`, `==`, `<`
   and the rest need one kind on both sides and convert the right operand to the left one's
   unit. A plain number mixes with a quantity only by `*` and `/`, except with a dimensionless
   one.
4. **Converting.** `.to(unit)` and `.to_value(unit)` convert explicitly; `.value` is the number
   in its own unit. Wherever code names a unit, in a variable's annotation, a parameter, a
   return type or a struct field, a quantity of the same kind converts to it: one multiply by a
   constant the compiler knows, rounded once, as AstroPy's `.to()` is. A different kind is a
   compile error that names both kinds.
5. **Erasure.** A `Quantity[f64, u.km]` compiles to an `f64`, an array quantity to its array.
   Units leave no trace in the compiled program, and printing a quantity prints its unit from
   the type.
6. **Later.** Equivalencies such as `u.spectral()` and logarithmic units such as magnitudes are
   later records, and so was a function generic over a unit, now
   [decision 0124](0124-a-class-may-leave-its-unit-open.md). The run-time unit of row 4.2.3 is its
   own record and converts to and from these types.
7. **A class that stands for a quantity** (added 2026-12-23 with roadmap 4.2.18.18). `Angle`,
   `TimeDelta` and `Distance` hold a number whose unit is chosen while the program runs, so they
   are classes and not quantities, and AstroPy's `angle.to(u.arcsec)` had no meaning: a method
   cannot take a unit, which only the compiler knows. When a class has a property `quantity` and no
   method of the name, `x.to(unit)` and `x.to_value(unit)` are `x.quantity.to(unit)` and
   `x.quantity.to_value(unit)`. The rule covers the standard library's classes only: there it was
   needed, and a property named `quantity` in a program's own class, such as how many of an item
   were ordered, need not be what `to` should convert. It can be widened to programs' classes
   later without breaking one, since `x.to(unit)` on such a class is a compile error today.
8. **A unit given by itself** (added with roadmap 4.2.18.28, accepted by the chief designer on
   2026-12-24). Nearly every AstroPy program writes `Angle(1.0, u.deg)` or `SkyCoord(text,
   unit=(u.hourangle, u.deg))`. A class that learns its unit while the program runs keeps the unit's
   name, so its parameter is `unit: str`, and the compiler gives such a parameter of the standard
   library the name of the unit written there: `"deg"`, and for a tuple `"hourangle,deg"`. It costs
   nothing while the program runs, and the names keep working. Another parameter, and a program's
   own function, takes no unit: a function that wants a unit takes a quantity, whose unit is
   checked. A type for a unit that a function could name stays open, and would not change these
   calls.
9. **Text written in the program is a unit** (added 2026-12-24 with roadmap 3.35.9). The chief
   designer chose "Yes, for text written in the program" on card 299. Option 4 above left
   `u.Unit("km / s")` to the run-time unit of row 4.2.3, but AstroPy code writes units as text and
   the compiler can read a text that stands in the program. So `q.to("km / s")`,
   `q.to_value("m")`, `5 * u.Unit("erg / (s cm2)")` and `u.Quantity("3 m/s")` are read while
   compiling, in AstroPy's usual notation, with the types and the speed of the `u.` form. A name
   that is no unit's and a unit of another kind are compile errors at the text. Text that only the
   running program knows stays an error that says so. Not covered: `format=`, structured units and
   an empty text. `Quantity["km / s"]` in a type stays refused.

## Consequences

- AstroPy code that computes with units ports with its spelling unchanged, and validation data
  from AstroPy matches to the last digit, because numbers stay in the unit they were given.
- A unit mistake is a compile error at no run-time cost; a change of unit of the same kind costs
  one multiply, measured as none in a compiled loop.
- Option 1 adds one implicit conversion to a language that otherwise has none beyond integer to
  float in arithmetic. It is limited to quantities of one kind, and the compiler can note each
  one in a lint for code that wants them all written out.
- The checker carries named units with rational exponents in types, not only kinds, which is
  more work in row 3.35 than option 3 would be.
- The parts of row 4.2.3.1 that no option changes can be built before the answer: the table of
  AstroPy's units and SI prefixes with their scales and kinds, kind algebra with rational
  exponents, conversion factors, and the CODATA 2022 and IAU 2015 constants with their tests.
