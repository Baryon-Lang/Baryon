# AstroBaryon time engine fixtures

These programs check the engine of AstroBaryon's `Time` (roadmap 4.2.2.2), the internal library
files `astrobaryon_time_arithmetic`, `astrobaryon_time_formats`, `astrobaryon_time_scales` and
`astrobaryon_time_deltas`, against AstroPy 8.0.2. `crates/driver/tests/build/astrobaryon_time.rs` builds each one with the
engine's files beside it and expects it to print only `done`.

| File | What it checks |
| --- | --- |
| `parsing.byn` | ISO and ISOT text read by the fast and the slow parser, text AstroPy refuses with its message, JD and MJD numbers, and `day_frac` with a factor, a divisor and ties |
| `printing.byn` | ISO and ISOT text at precisions 0 to 9, leap seconds included, and JD and MJD |
| `scales.byn` | All 42 ordered pairs of the seven scales, each at a random date and place with a random UT1 − UTC, and `convert_many` on arrays |
| `deltas.byn` | Differences in days and seconds, `Time + TimeDelta` and `Time - TimeDelta` across leap seconds, `Time - Time` between scales, and a difference's change of scale |
| `record.py` | The script that writes the four programs |

Every expected value is AstroPy's, written as the shortest decimal that reads back as the same
`f64`, and every check asks for it to the last bit where the maths library is glibc's, as on
the Linux x86_64 machine that recorded them. Elsewhere the test sets each program's `SAME_LIBM`
to 0 and `same` allows `SLACK`, since `dtdb` goes through `sin` and `cos`
([Accuracy](../../../../../docs/reference/erfa.md#accuracy)).

## Regenerating

With AstroPy 8.0.2 and pyerfa 2.0.1.5 installed, run this from this directory:

```sh
python3 record.py .
```

The inputs come from a fixed seed, so the programs come out the same each time. Each scale
change starts from a new `Time`: AstroPy keeps TDB − TT from an earlier change and reuses it,
which the engine does not.
