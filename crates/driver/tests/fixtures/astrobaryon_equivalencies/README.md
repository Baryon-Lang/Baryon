# AstroPy's unit equivalencies

The fixtures of `crates/driver/tests/build/astrobaryon_equivalencies.rs` (roadmap 4.2.3.4).

| File | What it is |
| --- | --- |
| `equivalencies.byn` | The check program: 2,510 conversions through `spectral`, `parallax`, `temperature`, `temperature_energy`, `mass_energy`, `dimensionless_angles`, the three Doppler conventions from a rest frequency, wavelength and energy, `spectral_density` at a wavelength and a frequency, `brightness_temperature` with and without a beam, and `spectral() + parallax()`, between units of every kind each joins, with AstroPy 8.0.3's value for each; and AstroPy's message for one pair of units of each kind no pair joins |
| `record.py` | The script that writes `equivalencies.byn` and the library's physical-type table, `crates/driver/library/astrobaryon_units_physical.byn` |
| `public.byn` | The check program of `q.to(unit, equivalencies=e)` and `q.to_value(...)` (decision 0094): 872 conversions of single values and arrays through every public equivalency of `astrobaryon.units`, with rest values and beams in several units, with AstroPy 8.0.3's value for each; and AstroPy's message for 32 pairs of units no pair joins |
| `record_public.py` | The script that writes `public.byn` |
| `names.py` | The script that writes the library's public names, `crates/driver/library/astrobaryon_units_equivalency_names.byn`: one overloaded function per equivalency that takes a quantity, with a form for each common unit of its kinds. It needs no AstroPy |

The check programs were written with AstroPy 8.0.3:

```sh
python3 record.py
python3 record_public.py
python3 names.py
```

Every check asks for AstroPy's value to the last bit where the maths library is glibc's, as on
the Linux x86_64 machine that recorded them. Elsewhere the test sets the program's `SAME_LIBM`
to 0 and `check` allows `SLACK`, 1e-14 of the value, since the Doppler and brightness
conversions go through `pow` and `sqrt`.

The values come from fixed seeds, so the files come out the same each time. `equivalencies.byn`
imports the library's equivalency files as its own modules, to reach the functions by unit that
`astrobaryon.units` does not name; `public.byn` uses only `astrobaryon.units`. Its rest values
are in Hz, Å and eV: AstroPy turns a rest value in another unit, such as GHz or nm, through a
scale that can move its last bit, where Baryon converts it exactly.
