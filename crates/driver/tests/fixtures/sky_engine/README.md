# Sky coordinate engine checks

The programs here check the engine of AstroBaryon's sky coordinates (roadmap 4.2.4.2), the
internal library files `astrobaryon_frames.byn`, `astrobaryon_frames_dated.byn`,
`astrobaryon_frames_bodies.byn` and their array forms `astrobaryon_frames_many.byn` (roadmap
4.2.16), against values AstroPy 8.0.2 recorded. The values are in
[`../astropy/`](../astropy/README.md), written by its `record.py`; the test
`crates/driver/tests/build/sky_engine.rs` copies the file a program reads beside it, and each
program prints `done` or every value that differs.

| Program | Checks | Against |
| --- | --- | --- |
| `fixed_frames.byn` | ICRS to FK5 J2000 and J2025.5, Galactic and the barycentric mean ecliptic | `frames_fixed.txt` |
| `fixed_frames_back.byn` | FK5, Galactic and the mean ecliptic back to ICRS, and Galactic to FK5 J2025.5 | `frames_fixed_back.txt` |
| `dated_frames.byn` | ICRS to GCRS and CIRS at the geocentre and to the true ecliptic of date | `frames_dated.txt` |
| `dated_frames_back.byn` | GCRS, CIRS, the true ecliptic and `AltAz` with and without refraction back to ICRS | `frames_dated_back.txt` |
| `altaz.byn` | Places from longitude, latitude and height; ICRS to `AltAz` with and without refraction; airmass | `frames_altaz.txt` |
| `itrs.byn` | ICRS to ITRS through CIRS | `frames_itrs.txt` |
| `separations.byn` | Separations and position angles | `separations.txt` |
| `space_motion.byn` | Proper motion, parallax and radial velocity applied over 16 to 50 years | `space_motion.txt` |
| `catalog_frames.byn` | A 100-star catalog through the array forms, against `AstroPy` and the scalar functions | `frames_catalog.txt` |
| `altaz_located.byn` | `AltAz` for a time located at the observatory, through the one-epoch array form | `frames_altaz_located.txt` |
| `sun_moon.byn` | The Sun and the Moon from the built-in ephemeris, in GCRS and `AltAz` | `sun_moon.txt` |

Every value agrees to the bit except 19 of the 312 separations and position angles, which agree
to two units in the last place. AstroPy computes those two with NumPy's `arctan2`, which on an
x86_64 processor with AVX-512, where the values were recorded, comes from Intel's SVML and
differs in the last bit from the C library's `atan2` that Baryon and ERFA call.

That holds on Linux, where AstroPy recorded the values. Baryon's sines, cosines and arctangents
come from the platform's C library, as NumPy's do, and macOS's rounds some of them differently
in the last bit, so AstroPy itself gives other last bits there. On macOS the test accepts an
angle within one microarcsecond of the recorded one (the chief designer, 2026-12-13, card 169),
and any other value, a distance, a position in metres, an airmass or a unit vector's part,
within 1e-13 of it, relative to the value or 1, whichever is larger, as `quad_weight.rs` does
for SciPy's values (the chief designer, 2026-12-13).

Three more of NumPy's choices on that machine are followed exactly, and may differ on another:
a 3×3 matrix product forms each element with two fused multiply-adds, `numpy.einsum` adds a
3-vector's squares as `(x² + z²) + y²`, and the other elementwise operations round each step.
The values that need UT1 or polar motion were recorded with the release's Earth orientation
table, so a program reads it with `IERS_A.open()`.
