# AstroBaryon time engine fixtures

These programs check AstroBaryon's `Time` (roadmaps 4.2.2.2 and 4.2.2.3): the public module
`astrobaryon.time`, and its engine, the internal library
files `astrobaryon_time_arithmetic`, `astrobaryon_time_formats`, `astrobaryon_time_scales` and
`astrobaryon_time_deltas`, against AstroPy 8.0.2. `crates/driver/tests/build/astrobaryon_time.rs`
builds each one with the engine's files beside it and expects it to print only `done`.

| File | What it checks |
| --- | --- |
| `parsing.byn` | ISO and ISOT text read by the fast and the slow parser, text AstroPy refuses with its message, JD and MJD numbers, and `day_frac` with a factor, a divisor and ties |
| `printing.byn` | ISO and ISOT text at precisions 0 to 9, leap seconds included, and JD and MJD |
| `scales.byn` | All 42 ordered pairs of the seven scales, each at a random date and place with a random UT1 − UTC, and `convert_many` on arrays |
| `deltas.byn` | Differences in days and seconds, `Time + TimeDelta` and `Time - TimeDelta` across leap seconds, `Time - Time` between scales, and a difference's change of scale |
| `public.byn` | The public module `astrobaryon.time`: `Time` built from text and numbers, read in every format and scale, UT1 included, by the property and by `to_scale` with a table, intervals from quantities of time, moved by `TimeDelta`s, subtracted and compared; `TimeDelta` sums, products, scale changes and comparisons; and AstroPy's error messages |
| `formats.byn` | The formats of roadmap 4.2.2.3 against AstroPy 8.0.3: times in every scale read as Unix time, `unix_tai`, GPS time, `cxcsec`, decimal, Julian and Besselian years and their text, day-of-year, FITS and `datetime` text, leap seconds, UTC before 1972 and five-digit FITS years included; times built from each format's numbers or text, named, guessed and with each scale; and AstroPy's error messages |
| `many.byn` | `Time` holding many times, from texts and Julian dates, checked element by element against single `Time`s in every scale and format, and AstroPy 8.0.3's messages for a bad text and a `val2` of another length |
| `many_formats.byn` | The formats of roadmap 4.2.2.3 on `Time` holding many times: every number and text format written and read back, named and guessed, checked element by element against single `Time`s, leap seconds and the turn of a year included; and AstroPy 8.0.3's messages for FITS texts of two scales, texts no format reads and no texts, written into the program by hand from AstroPy's output |
| `edges.byn` | Text past ASCII, decimal years no date reaches, one of many times ERFA refuses in UT1 and the `local` scale, each with AstroPy 8.0.3's message but for the two differences the file names, written by hand from AstroPy's output |
| `warnings.byn` | The `ErfaWarning`s of every kind of `Time` operation on dates past ERFA's leap seconds, against AstroPy 8.0.3's |
| `record_warnings.py` | The script that writes `warnings.byn`, with AstroPy 8.0.3 |
| `record.py` | The script that writes the four engine programs |
| `record_public.py` | The script that writes `public.byn`; it imports its number formatting from `record.py` |
| `record_formats.py` | The script that writes `formats.byn`, with AstroPy 8.0.3 |

Every expected value is AstroPy's, written as the shortest decimal that reads back as the same
`f64`, and every check asks for it to the last bit where the maths library is glibc's, as on
the Linux x86_64 machine that recorded them. Elsewhere the test sets each program's `SAME_LIBM`
to 0 and `same` allows `SLACK`, since `dtdb` goes through `sin` and `cos`
([Accuracy](../../../../../docs/reference/erfa.md#accuracy)).

## Regenerating

With AstroPy 8.0.2 and pyerfa 2.0.1.5 installed, run this from this directory:

```sh
python3 record.py .
python3 record_public.py .
```

`formats.byn` was recorded with AstroPy 8.0.3 and pyerfa 2.0.1.5:

```sh
python3 record_formats.py .
```

`record_public.py` gives AstroPy the release's Earth orientation table, the `finals2000A.all`
of `astropy-iers-data` 0.2026.12.7.0.34.41 that `crates/driver/library/iers_finals.byn` was
written from, with automatic downloads off, so UT1 is read from the same days by both.

The inputs come from a fixed seed, so the programs come out the same each time. Each scale
change starts from a new `Time`: AstroPy keeps TDB − TT from an earlier change and reuses it,
which the engine does not.
