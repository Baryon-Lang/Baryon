# Unit reference values

`astropy_units.txt` holds the values the tests of `types::unit`
([`../../../src/unit/tests.rs`](../../../src/unit/tests.rs)) check the unit arithmetic
against, recorded from AstroPy 8.0.3 by [`record.py`](record.py) with a fixed seed. Neither
AstroPy nor Python is needed to run the tests.

Each line starts with its kind:

```text
unit km 1000.0 m:1
mul MW Yyr 3.15576e+37 kg:1 m:2 s:-2 | m2 kg / s2
pow Gk 1/3 4641.588833612776 m:-1/3 | 1 / m(1/3)
to barn dabarn 0.09999999999999999
```

- `unit`: a named unit, its scale written as Python's `repr` writes a float, and its dimension
  as base-unit symbols with their powers. Every unit in AstroPy's default registry that reduces
  to its irreducible units with a real, positive scale is listed: 1,809 of them, SI prefixes
  included. Logarithmic units such as magnitudes are left out.
- `mul`, `div` and `pow`: a product, a quotient or a rational power of named units, AstroPy's
  scale and dimension for the result, and after `|` the text AstroPy writes for that dimension.
- `to`: two named units of one kind and the factor AstroPy's `.to()` gives from the first to the
  second.

The tests allow a scale four rounding steps from AstroPy's, because AstroPy multiplies scales
in the order a unit's definitions nest and `types::unit` multiplies two decomposed scales.

To record the values again, run `python3 -I record.py` here with AstroPy 8.0.3 installed.
