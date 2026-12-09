# Quantity fixtures

Programs for the tests of units of measure (roadmap 3.35,
[decision 0078](../../../../../docs/decisions/0078-units-syntax.md)).

| File | What it is |
| --- | --- |
| `units.byn` | A few units defined with `def_unit`, imported by the programs as `u` |
| `scalars.byn`, `arrays.byn` | The programs `tests/build/units.rs` builds and runs under Valgrind |
| `scalars.expected`, `arrays.expected` | What the same programs print in AstroPy 8.0.3 |
| `record.py` | The AstroPy programs that recorded the expected text |

To record again, with AstroPy 8.0.3 and NumPy installed:

```sh
python record.py scalars > scalars.expected
python record.py arrays > arrays.expected
```

Baryon converts a quantity to the unit a type names, in a parameter, a return type, a field or
an annotation. AstroPy does not, so `record.py` writes each of those conversions out with
`.to(...)`; everything else is the same program.
