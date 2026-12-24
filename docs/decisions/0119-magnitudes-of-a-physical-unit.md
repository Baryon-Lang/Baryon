# 0119. A magnitude carries the unit its flux is in, `mag(AB)` or `mag(ct / s)`

Status: Proposed
Date: 2026-12-24
Roadmap: 4.2.3.5

## Context

A magnitude is the logarithm of a flux against a reference: 20 AB magnitudes is 36.3 µJy. Today
`u.mag`, `u.dex` and `u.dB` are plain units (the chief designer's card 179, 2026-12-14: "Plain
units now, magnitudes later"). So `20.0 * u.mag` does not say which flux it stands for, nothing
stops an AB magnitude from being compared with an ST one, and going to a flux is a formula the
program writes by hand. This record is the "later".

AstroPy writes the reference in the unit, `u.mag(u.ct / u.s)` or `u.ABmag`. Of the parts of its
units guide that Baryon lacks, this is the largest. Run with AstroPy 8.0.3 on 2026-12-24:

| AstroPy | Result |
| --- | --- |
| `20 * u.ABmag` | `20.0 mag(AB)`, a `Magnitude` |
| `u.Magnitude(10 * u.ct / u.s)` | `-2.5 mag(ct / s)` |
| `(20 * u.ABmag).to(u.Jy)`, `(3631 * u.Jy).to(u.ABmag)` | `3.630780547701003e-05 Jy`, `-6.562228223391705e-05 mag(AB)` |
| `(20 * u.ABmag).to(u.STmag, u.spectral_density(5500 * u.AA))` | `20.0097616901514 mag(ST)` |
| `20 * u.ABmag + 1 * u.mag` | `21.0 mag(AB)`: a plain magnitude keeps the reference |
| `20 * u.ABmag - 18 * u.ABmag` | `2.0 mag`: a color has no reference left |
| `20 * u.ABmag - 18.5 * u.mag(u.ct / u.s)` | `1.5 mag(AB s / ct)`, a zero point |
| `20 * u.ABmag + 18 * u.ABmag`, `2 * (20 * u.ABmag)` | `38.0 mag(AB2)`, `40.0 mag(AB2)` |
| `20 * u.ABmag < 21 * u.STmag` | `UnitConversionError` when it runs |
| `20 * u.ABmag == 20 * u.STmag` | `False` |
| `(20 * u.ABmag) / u.s`, `-(20 * u.ABmag)`, `sum()` of an array | errors when they run |
| `mean()` of 20 and 21, `std()`, `var()` | `20.5 mag(AB)`, `0.5 mag`, `0.25 mag2` |
| `(0 * u.Jy).to(u.ABmag)`, of a negative flux | `inf mag(AB)`, `nan mag(AB)` |
| `(4.4 * u.dex(u.cm / u.s**2)).to(u.m / u.s**2)` | `251.18864315095823 m / s2`, a surface gravity |

AstroPy has two kinds of plain magnitude. `2 * u.mag` is a `Quantity`, and a color,
`20 * u.ABmag - 18 * u.ABmag`, is a `Magnitude`. Both print `2.0 mag`, but `.to(u.one)` gives the
ratio of the fluxes for the second and an error for the first.

[Decision 0105](0105-what-1-0-0-promises.md) lets 1.1 add forms and not change what a program
that builds means. Every form below is a compile error in 1.0.0.

## Options

### Option 1: the reference is part of the unit, as in AstroPy (recommended)

`u.mag(unit)`, `u.dex(unit)` and `u.dB(unit)` are units, and so are `u.ABmag`, `u.STmag`,
`u.M_bol` and `u.m_bol`. A value of one is a `Quantity` like any other, checked by the compiler
and stored as its plain number.

```python
from astrobaryon import units as u


def flux(magnitude: Quantity[u.ABmag]) -> Quantity[u.Jy]:
    return magnitude.to(u.Jy)


def main():
    extinction = 0.12 * u.mag
    print(flux(20.0 * u.ABmag - extinction))
    flux(20.0 * u.STmag)          # compile error: ST is a flux per wavelength, AB per frequency
```

### Option 2: a class in the library

A `Magnitude` class holding a number and the name of its reference, as `Angle` and `Distance` hold
theirs. The compiler does not change. But a wrong reference is found only when the program runs,
an array of magnitudes needs a class of its own, tables cannot hold one in a column without more
work, and `20.0 * u.ABmag` cannot be written.

### Option 3: two functions and nothing else

`u.Magnitude` stays out, and the library gains functions such as `ab_magnitude(flux)`. This is a
day of work. Ported code changes everywhere, and an AB magnitude still mixes with an ST one.

## Proposed decision

**Option 1**, with these rules. Those marked "as AstroPy" were run for the table above.

1. **Making one.** A number or array times a logarithmic unit, or `u.Magnitude(flux)`,
   `u.Dex(...)` and `u.Decibel(...)`, which take the logarithm of a quantity, or take a number and
   a unit. The type is `Quantity[u.ABmag]` or `Quantity[u.mag(u.ct / u.s)]`; `u.Magnitude[u.ABmag]`
   means the same. As AstroPy, a prefixed unit takes no reference: `u.mmag(u.AB)` is an error.
2. **Adding and subtracting** multiplies and divides the references, as AstroPy: a color is
   `mag`, a zero point `mag(AB s / ct)`, and a plain `mag`, `dex` or `dB` keeps the other side's
   reference. A plain number is not a magnitude, so `m + 1` is a compile error.
3. **One plain magnitude.** A color has the type `Quantity[u.mag]` that `2.0 * u.mag` has, and
   `.to(u.one)` of either gives the ratio. AstroPy refuses the second; ours is one kind, not two.
4. **Multiplying by a number** raises the reference to that power, as AstroPy: `(a + b) / 2` of
   two AB magnitudes is in `mag(AB)` again. The number must be one the compiler knows, as the
   exponent of `**` must, because the type depends on it. Any other factor is a compile error that
   names `.value`. A plain magnitude takes any factor, as today.
5. **Comparing** needs references of one kind and converts the right side to the left one's. Unlike
   AstroPy, `==` between two kinds is a compile error and not `False`, as for every quantity.
6. **Converting.** `.to(unit)` goes between a magnitude and a flux, or between magnitudes, and
   takes `equivalencies=`. Where code names a unit, a magnitude converts on its own to another
   reference of the same kind, by adding a constant. A magnitude and a flux never convert on
   their own: that costs a logarithm or a power, and is more often a mistake than meant.
7. **Reductions.** `mean`, `median`, `min`, `max`, `std` and `var` are those of the numbers, as
   AstroPy: a mean magnitude is not the magnitude of the mean flux, and the reference will say so.
   With a reference, `sum`, negation, `abs`, `sqrt` and the rest are compile errors, as they are
   errors there. A plain magnitude keeps them.
8. **Zero and negative fluxes** give `inf` and `nan`, as AstroPy.
9. **Text.** `print` writes `20.0 mag(AB)`. A unit written as text may be `"mag(ct/s)"` or
   `"dex(cm/s2)"`, and a table's column with one is read and written.

### What it costs

Nothing is stored beside the number. A conversion between references is one addition, and a
magnitude plus an extinction is the addition it is today. A flux to a magnitude is a
multiplication and a logarithm. In 200,000 random values, `-2.5 * log10(flux * factor)` gave
AstroPy's bits every time, and `10 ** (-0.4 * m) * factor` did too on the way back.

Those two functions are slower here than in AstroPy today. A million values on the build container
(Intel Xeon at 2.10 GHz), the formula in Baryon 0.5.0's release build against AstroPy's `.to()`:

| | Baryon | AstroPy |
| --- | --- | --- |
| flux to magnitude | 7.9 ms | 2.6 ms |
| magnitude to flux | 15.1 ms | 6.9 ms |

The time is in `log10` and `10 ** x` of an array, which take one element at a time. `exp`, `sin`
and `cos` take several since 0.5.0 (roadmap 1.13.26). It is work of its own, and it helps every
program that takes a logarithm.

### The work

About three weeks as the roadmap counts them (estimate), in four pull requests:

1. `crates/types`: a `Unit` holds an optional logarithm and its reference (an interface change).
2. The checker's rules 1 to 7. `UnitStep` gains an added constant beside its factor, for rule 6.
3. `u.ABmag`, `u.STmag`, `u.M_bol` and `u.m_bol`, with their conversions and equivalencies. The
   fluxes they stand on, `u.AB`, `u.ST`, `u.Bol` and `u.bol`, are in the table already.
4. Text and tables, rule 9, which lets `[cm/s2]` and `mag(AB)` columns be read with their unit.

## Questions for the chief designer

1. **Where does the reference live?** Recommended: in the unit (option 1).
2. **May a magnitude become a flux on its own** where a function asks for one? Recommended: no,
   only by `.to()` (rule 6). The other answer saves a call and hides a logarithm.
3. **Is a color the same type as a plain magnitude?** Recommended: yes (rule 3). The other answer
   copies AstroPy's two kinds, which print alike and behave differently.
4. **May `==` compare two kinds?** Recommended: no, a compile error (rule 5), as for all
   quantities today.
5. **Is a magnitude times a number allowed?** Recommended: as AstroPy, for numbers the compiler
   knows (rule 4). The stricter answer refuses it, and `(a + b) / 2` with it.

## Consequences

- AstroPy's photometry examples port with their spelling, and mixing AB, ST and instrumental
  magnitudes is found before the program runs.
- `u.mag`, `u.dex` and `u.dB` keep their meaning, so 1.0.0 programs build unchanged.
- A unit in a type is no longer only a scale and powers, so everything that reads a `Unit`
  has to say what it does with a logarithm.
- A magnitude scaled by a number read at run time is written with `.value`.
