# AstroPy's unit equivalencies

The fixtures of `crates/driver/tests/build/astrobaryon_equivalencies.rs` (roadmap 4.2.3.4).

| File | What it is |
| --- | --- |
| `equivalencies.byn` | The check program: 2,510 conversions through `spectral`, `parallax`, `temperature`, `temperature_energy`, `mass_energy`, `dimensionless_angles`, the three Doppler conventions from a rest frequency, wavelength and energy, `spectral_density` at a wavelength and a frequency, `brightness_temperature` with and without a beam, and `spectral() + parallax()`, between units of every kind each joins, with AstroPy 8.0.3's value for each; and AstroPy's message for one pair of units of each kind no pair joins |
| `record.py` | The script that writes `equivalencies.byn` and the library's physical-type table, `crates/driver/library/astrobaryon_units_physical.byn` |

Both files were written with AstroPy 8.0.3:

```sh
python3 record.py
```

Every check asks for AstroPy's value to the last bit where the maths library is glibc's, as on
the Linux x86_64 machine that recorded them. Elsewhere the test sets the program's `SAME_LIBM`
to 0 and `check` allows `SLACK`, 1e-14 of the value, since the Doppler and brightness
conversions go through `pow` and `sqrt`.

The values come from a fixed seed, so the files come out the same each time. The program
imports the library's three equivalency files as its own modules, since no program can import
them until `astrobaryon.units` names them.
