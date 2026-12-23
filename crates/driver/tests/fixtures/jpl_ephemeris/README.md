# JPL ephemeris reader checks

The programs here check AstroBaryon's reader of JPL ephemeris files (roadmap 4.2.4.7), the
internal library files `astrobaryon_ephemeris.byn` and its array forms
`astrobaryon_ephemeris_many.byn`, against values `jplephem` and AstroPy recorded for the small
kernel here. The test `crates/driver/tests/build/jpl_ephemeris.rs` copies the kernel and the file
a program reads beside it; each program prints `done` or every value that differs.

| File | What it is |
| --- | --- |
| `earth_sun_2025.bsp` | A 76 KB SPK file: the Earth-Moon barycentre, the Sun, the Earth and the Moon from 2025-01-01 to 2026-01-04 TDB, in the layout of JPL's DE files |
| `make_kernel.py` | Writes `earth_sun_2025.bsp` |
| `record.py` | Writes `segments.txt`, `bodies.txt` and `earth_pv.txt` from the kernel |
| `segments.byn` | Every segment at 175 times split four ways, at the span's ends and interval edges, and `OutOfRangeError`'s message outside, against `segments.txt` |
| `bodies.byn` | Four bodies at 62 times, one at a time and as arrays, against `bodies.txt` |
| `earth_pv.byn` | The Earth's values for ERFA's `apcs` and `apco` at 62 times, one at a time and as arrays, against `earth_pv.txt` |
| `errors.byn` | The error each broken or unusual file the test writes raises, by its whole message |

## The kernel

The kernel holds made-up data, so no third party's licence applies to it: each segment is a
Chebyshev fit, of SPK data type 2 like every DE file, to what ERFA's built-in series give, pyerfa's
`epv00` for the Earth and the Sun and `moon98` for the Moon. The fits follow those series to
about a metre, so the bodies are where the solar system's are, to ERFA's own accuracy. A real DE
file would test nothing more: the reader reads any type 2 segment the same way. The kernel is
committed rather than written by the test, since CI does not install Python, and
`make_kernel.py`'s least-squares fits may differ in the last bit from one machine's NumPy to
another's.

The reader was also checked, outside the tests, against JPL's DE421 (16.8 MB, from PyPI's
`skyfield-data` 7.0.0): all eleven bodies AstroPy names, at 2,000 random times each from 1900 to
2050, agree with `jplephem` to the bit.

The file record's first free address is word 385, the first word after the summary and name
records. An earlier `make_kernel.py` gave 257, the first word of the name record, so the
segment names were written over the start of the first segment, and the Earth-Moon
barycentre's first interval, 2025-01-01 to 2025-01-17, was nonsense in every reader,
`jplephem` included; the file and the recorded values were written again after the fix.

## Versions

`make_kernel.py` and `record.py` ran with Python 3.13, NumPy 2.5.5, pyerfa 2.0.1.5,
`jplephem` 2.24 and AstroPy 8.0.3, on Linux x86_64:

    python3 -I make_kernel.py earth_sun_2025.bsp
    python3 -I record.py

## What is followed exactly

`jplephem` splits a time into an interval and an offset with NumPy's `divmod`, three times, so
the whole days and the fraction stay apart; the reader does the same with NumPy's `npy_divmod`
written out. A time up to one interval past a segment's end is evaluated from the last interval,
as `jplephem` does, rather than refused. Clenshaw's recurrence runs from the highest degree down,
each step rounded as NumPy rounds it, with no fused multiply-add. AstroPy adds a body's segments
to a zero, in its order, and converts km to au with one factor, `1000 / 149597870700` rounded,
for positions and velocities alike.
