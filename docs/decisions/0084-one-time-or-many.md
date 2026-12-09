# 0084. A `Time` holds one time or many, chosen at compile time from what it is built from

Status: Accepted
Date: 2026-12-09
Roadmap: 4.2.2.2

## Context

AstroPy's `Time` holds one time or an array of times in one class. `Time("2024-01-01").jd` is a
`float`, and `Time(["2024-01-01", "2024-06-01"]).jd` is a NumPy array: the type of a result
follows the value at run time. A Baryon expression's type never depends on its value
([decision 0066](0066-converting-to-and-naming-type-parameters.md)), so one non-generic `Time`
would make every scalar caller unpack an array, or every array caller loop.

AstroBaryon keeps AstroPy's names ([decision 0039](0039-astrobaryon-keeps-astropy-names.md)), and
the AstroBaryon 0.5.0 prototype must convert one time in a line of code and a million times in
one call ([0.5.0 plan](../design/astrobaryon-0.5.0-plan.md)). The chief designer chose this
rule on card 140 on 2026-12-09 ("Scalar and array forms").

## Decision

1. **One generic struct.** `Time[V]` and `TimeDelta[V]` are generic structs. `V` is `f64` for
   one time and `Array[f64, 1]` for many. A program writes `Time(...)` and the compiler infers
   `V`; an annotation names it, as `Time[f64]` or `Time[Array[f64, 1]]`.
2. **Chosen at compile time from the argument.** One `str` or one `f64` builds one time. An
   array, or a `list[str]` or `list[f64]`, which converts to an array, builds many. A `list`
   holds one type, so a list that mixes text and numbers does not arise.
3. **Results follow `V`.** `t.jd`, `t.mjd`, `t.jd1` and `t.jd2` have type `V`. `t.iso` and
   `t.isot` are a `str` for one time and an `Array[str, 1]` for many. Changing scale, as `t.tt`,
   keeps `V`. The attributes are read-only computed attributes (decision 0083, row 3.34.2).
4. **Taking one time out.** `t[i]` gives a `Time[f64]` once the container dunders of idea I.504
   are built; until then `t.at(i)` does.
5. **Mixing the forms.** Arithmetic and comparisons (row 3.34) take two values of the same form,
   or one single `Time` or `TimeDelta` with an array one, which broadcasts as AstroPy does.
   Nothing else mixes.

## Consequences

- Scalar AstroPy code ports unchanged, and an array of times converts in one call, through the
  same engine as one time, so the two forms give the same bits.
- Differences from AstroPy in the prototype, each listed in the transition guide: arrays have
  one dimension, with no N-dimensional shape or `reshape`; `len(t)` and `t.shape` exist only for
  many times; iterating over a `Time` waits for idea I.504; there is no masked `Time`.
- A function that accepts either form is generic over `V`, as `def f[V](t: Time[V])`.
- SkyCoord (row 4.2.4.2) and the other AstroBaryon classes that hold one value or many can follow
  the same rule.
