# AstroBaryon constants fixtures

The constants in `astrobaryon.constants` (roadmap 4.2.3.1) and the program that checks them
against AstroPy 8.0.2. `crates/driver/tests/build/astrobaryon_constants.rs` builds the program
and expects it to print `table.expected` exactly.

| File | What it is |
| --- | --- |
| `record.py` | The script that writes the module, `crates/driver/library/astrobaryon.constants.byn`, and the two files below |
| `table.byn` | Every constant printed, its value and unit, the same quantity in CGS units, 17 quantities worked out from several constants, and a function given constants in other units |
| `table.expected` | What AstroPy prints for the same lines |

Each constant in the module is AstroPy's own `f64`, written with the digits Python prints for
it, in the unit AstroPy keeps it in, so the numbers match to the last bit. No maths library is
involved, so they match on every platform.

## Regenerating

With AstroPy 8.0.2 installed, run this from this directory:

```sh
python3 record.py
```

A new AstroPy release may change a constant's value, as a new CODATA or IAU set does, or add
one: regenerate, read the diff of the module, and update the reference page,
[AstroPy's constants](../../../../../docs/reference/astrobaryon-constants.md), for anything
that changed.
