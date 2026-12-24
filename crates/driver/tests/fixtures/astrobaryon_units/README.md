# AstroBaryon units fixtures

The table of units in `astrobaryon.units` (roadmap 4.2.3.1) and the program that checks it
against AstroPy 8.0.3, and the table of names a unit's text is read with, and of what each unit
is in irreducible units (roadmap 4.2.15.1 and 1.9.2054, card 204), and of the units FITS has
(roadmap 4.2.6.7).
`crates/driver/tests/build/astrobaryon_units.rs` builds the program and expects it to print
`table.expected` exactly.

| File | What it is |
| --- | --- |
| `record.py` | The script that writes the table, `crates/driver/library/astrobaryon.units.byn`, the two files below, and the table of names and sizes, `crates/driver/library/astrobaryon_units_names.byn` |
| `page.py` | The script that writes the reference page of every unit's name, `docs/reference/astrobaryon-units-names.md`, from the module |
| `table.byn` | `1.5` of every unit by every name AstroPy gives it, printed and converted to AstroPy's irreducible units, then 1,000 conversions between random pairs of units of one kind |
| `table.expected` | What AstroPy prints for the same lines |
| `imperial.byn`, `imperial.expected` | The same check of every name in `astropy.units.imperial`; `record.py` writes both, and the library's `astrobaryon.units.imperial.byn` |
| `written_forms.byn`, `written_forms.expected` | `u.Quantity(...)`, `u.def_unit` in a function, and temperatures, with what AstroPy prints for the same lines, copied from a run by hand |

Each unit in the table is defined by AstroPy's own decomposition of it, `unit.decompose()`, so
the factor of every conversion is the one AstroPy uses, and the numbers match to the last bit.
No maths library is involved, so they match on every platform.

## Regenerating

With AstroPy 8.0.3 installed, run these from this directory:

```sh
python3 record.py
python3 page.py
```

The random pairs come from a fixed seed, so the files come out the same each time. A new
AstroPy release may add, rename or rescale units: regenerate, read the diff of the table, and
update the reference page, [AstroPy's units](../../../../../docs/reference/astrobaryon-units.md),
for anything that changed.
