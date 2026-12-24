# Quantity fixtures

Programs for the tests of units of measure (roadmap 3.35,
[decision 0078](../../../../../docs/decisions/0078-units-syntax.md)).

| File | What it is |
| --- | --- |
| `units.byn` | A few units defined with `def_unit`, imported by the programs as `u` |
| `scalars.byn`, `arrays.byn`, `constants.byn`, `dimensionless.byn`, `lists.byn` | The programs `tests/build/units.rs` builds and runs under Valgrind |
| `scalars.expected`, `arrays.expected`, `constants.expected`, `dimensionless.expected`, `lists.expected` | What the same programs print in AstroPy 8.0.3 (`dimensionless.expected` in 8.0.2) |
| `record.py` | The AstroPy programs that recorded the expected text |
| `converted_again.byn` | Conversions at a chosen overload or operator method, and `.to(...)` converted again (roadmap 1.9.452); its expected text, in `tests/build/units.rs`, follows NumPy's rule for overlapping slices and was not recorded |

To record again, with AstroPy 8.0.3 and NumPy installed:

```sh
python record.py scalars > scalars.expected
python record.py arrays > arrays.expected
python record.py constants > constants.expected
python record.py dimensionless > dimensionless.expected
python record.py lists > lists.expected
```

Baryon converts a quantity to the unit a type names, in a parameter, a return type, a field or
an annotation. AstroPy does not, so `record.py` writes each of those conversions out with
`.to(...)`; everything else is the same program.
