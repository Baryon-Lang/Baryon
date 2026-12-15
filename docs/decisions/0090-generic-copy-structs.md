# 0090. A generic `Copy` struct copies for the type arguments that make every field a copy type

Status: Accepted
Date: 2026-12-14
Roadmap: 1.7.34

## Context

[Decision 0084](0084-one-time-or-many.md) makes AstroBaryon's `Time` one generic struct,
`Time[V]`, where `V` is `f64` for one time and `Array[f64, 1]` for many, and `SkyCoord[V]`
follows it. In AstroPy, one time or one position behaves like a number: `b = a` leaves `a`
usable. An array of them should move, so that a large array is never copied without a
`.copy()` in the source.

A struct declared `Copy` is copied by its bits, so each of its fields must be a copy type, and a
type parameter counted as one only when bounded by `Copy`, `Number` or `Float` (card 100, the
reference's [Copy types](../reference/values-and-references.md#copy-types)). So a generic struct
was either a copy type for every type argument, which an array argument cannot be, or for none,
which loses AstroPy's behavior for single values.

The chief designer chose this rule on 2026-12-14 at 14:13 UTC (card 177, "Copyable when every
field is"): a generic struct is a copy type for exactly those type arguments that make all its
fields copy types. The chief designer chose on 2026-12-14 at 16:03 UTC (card 180, "Yes, it
must declare it") that the rule applies only to a generic struct that declares `Copy`.

## Decision

1. **The rule.** A generic struct declared `Copy` is a copy type for exactly those type
   arguments that make all its fields copy types, and moves for every other. `Slot[f64]`, with
   the field `value: V`, copies; `Slot[str]` and `Slot[Array[f64, 1]]` move. (Card 177.)
2. **The declaration.** The rule applies to a generic struct that names `Copy` among its
   bases, as a non-generic struct copies only when it names `Copy`. A generic struct that does
   not name `Copy` moves for every type argument. (Card 180.)

Everything else follows from rules already in place, and this record changes none of them:

- **Fields.** A field of a struct declared `Copy` must be a copy type for some type arguments.
  A field that no type argument makes one, such as a `str`, an `Array` or a `list[V]`, is an
  error where it is declared, as before.
- **Generic code.** Inside a function generic over `V`, `Slot[V]` copies when `V`'s bound is
  `Copy`, `Number` or `Float`, and moves otherwise, as `V` itself does (card 100).
- **`__del__`.** A class declared `Copy` cannot have `__del__`
  ([decision 0063](0063-drop-hooks.md)), whatever its type arguments.
- **Structs that hold themselves.** A `Copy` struct that holds another instance of its class
  through a `T | None` is an error ([decision 0076](0076-structs-that-hold-themselves.md)),
  generic or not.

## How it is built

The checker reads, from the class's syntax, which type parameters a field's annotation names,
outside a `Callable[...]`, whose value copies whatever it takes. A struct declared `Copy` then
copies when each of those parameters is given a copy type. Reading it from the syntax keeps
structs that name each other free of cycles, as the outline already does. Lowering decides each
instance from its field types, after the type arguments are put in. Run-time cost: none; a
struct that copies is copied by its bits, as before.

**Current limit**: a type parameter passed to another generic struct in a field counts even if
that struct ignores it, so such a struct can move where the rule would let it copy, never the
reverse. This is a limit of how it is built, not part of the rule, and may be relaxed later.

## Alternatives considered

- **Make `SkyCoord` and `Time` move-only** (card 177's second option): assigning one position
  would move it, unlike AstroPy.
- **Separate types for one value and for many** (card 177's third option): departs from
  decision 0084 and card 166.
- **A per-instance `Copy` declaration**, such as `Slot[f64](Copy)`: more to write, for the same
  result the field types already give.

## Consequences

- `Time[f64]`, `SkyCoord[f64]` and the other one-or-many AstroBaryon classes copy for one value
  and move for many, so their array forms never copy by accident.
- Whether a generic struct copies can depend on its type arguments, so an error after a move
  names the instance: "`s` was moved" for a `Slot[str]` where the same code with `Slot[f64]`
  builds.
- Cost: estimated at 1 to 2 days on the card; built in about half a day.
