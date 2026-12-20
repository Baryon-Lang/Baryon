# 0094. A unit conversion may go through AstroPy's equivalencies, checked when it runs

Status: Accepted
Date: 2026-12-20
Roadmap: 4.2.3.4

## Context

[Decision 0078](0078-units-syntax.md) checks units at compile time: `q.to(u.m)` compiles
only when `q`'s unit and `u.m` are of one kind, and the conversion is one multiply by a factor
the compiler knows. That is right for a length into another length, and it catches a wrong unit
before the program runs.

AstroPy also converts between units of different kinds through an *equivalency*: a pair of
units and the formula that joins them for one purpose. A wavelength and a frequency are joined by
`c / λ` for light, a parallax and a distance by `1 / p`, a frequency and a radio velocity by a
rest frequency. Astronomy code writes them everywhere:

```python
wavelength.to(u.GHz, equivalencies=u.spectral())
frequency.to(u.km / u.s, equivalencies=u.doppler_radio(1420.405751768 * u.MHz))
```

Which pairs `e` holds is a value: `u.doppler_radio(rest)` depends on `rest`, and
`u.spectral() + u.parallax()` joins two lists. The library side, every pair of AstroPy 8's
equivalency functions applied with AstroPy's arithmetic, merged with pull request 1676.

The chief designer answered card 210 on 2026-12-20 with "Library pairs, checked when run". This
record states that rule and decides nothing beyond the card.

## Decision

- `q.to(unit, equivalencies=e)` and `q.to_value(unit, equivalencies=e)` take the keyword
  `equivalencies`, which holds a library value of type `Equivalencies`, as `u.spectral()`,
  `u.doppler_radio(rest)` and their kin give, alone or summed with `+`.
- With `equivalencies=`, any target unit compiles, whatever its kind.
- When the program runs, the library applies AstroPy's first pair that joins the two units, with
  AstroPy's arithmetic, so the result has AstroPy's bits. Two units of one kind convert by their
  scales, as AstroPy converts them before it looks at the pairs.
- When no pair joins them, the call raises `UnitConversionError` with AstroPy's message, such as
  `'nm' (length) and 's' (time) are not convertible`. The call can fail, so it needs a `try` or
  a `Raises` that lists `u.UnitConversionError`, as any call that can fail does
  ([decision 0005](0005-error-handling.md)).
- A plain `q.to(unit)`, without `equivalencies=`, stays checked at compile time, as 0078 says.

## Alternatives considered

- **Pairs the compiler knows.** The checker could know each equivalency function's pairs and
  refuse a conversion no pair joins at compile time. But which pairs a value holds depends on
  how the program built it, a sum or a value passed in, so the check would cover only the calls
  written in place, and the compiler would have to copy the library's table of pairs.
- **No keyword, a function per conversion.** `spectral_to(q, u.GHz)` and its kin would keep every
  check at compile time, but every AstroPy program that converts through an equivalency would
  need rewriting, which the AstroBaryon prototype exists to avoid.

## Consequences

- AstroPy code that converts through equivalencies reads the same in Baryon, and a wrong pair of
  units is an error with AstroPy's message, when the program runs rather than when it compiles.
- The conversion is a library call, not one multiply: it finds its pair once and, for an array,
  converts every element in parallel.
- Units still have no value at run time: the compiler passes the library each unit's scale,
  irreducible units and name, read from the types.
