"""Writes `main.byn` and `expected.txt`, and `through.byn` and `through.txt`, whose conversions go
through equivalencies: the programs and outputs of the build tests in
`../../build/magnitudes.rs`: magnitudes, dex and decibels with their reference, `20.0 * u.ABmag`
(decision 0119, roadmap 4.2.3.5).

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with Baryon's correctly rounded
functions in place of the C library's: `../rounded/README.md` gives the variables to set.

Each line of `CASES` is one expression, valid in both languages: AstroPy says what the program must
print. `Array`, `math` and `f64` are NumPy's names here and Baryon's there. Between two references
AstroPy raises ten to the value and takes the logarithm again, and Baryon adds a constant, so the
lines where the two differ in the sixteenth digit are rounded.
"""

import pathlib

import astropy.units as u
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent

VALUES = """
star = 20.0 * u.ABmag
faint = 21.5 * u.ABmag
counts = 10.0 * u.ct / u.s
seen = u.Magnitude(counts)
gravity = 4.4 * u.dex(u.cm / u.s ** 2)
power = u.Decibel(200.0 * u.mW)
sun = 4.74 * u.M_bol
many = Array([20.0, 21.5, 23.0]) * u.ABmag
fluxes = Array([1.0, 0.0, -1.0]) * u.Jy
"""

CASES = r"""
star
star.unit
star.value
-2.5 * u.ABmag
u.ABmag * 20.0
1000.0 * u.STmag
2.0 * u.m_bol
u.mag(u.ct / u.s)
u.mag()
u.mag(u.one)
u.dex(u.cm / u.s ** 2)
u.dB(u.mW)
u.ABmag == u.mag(u.AB)
u.ABmag == u.STmag
u.ABmag != u.mag
u.ABmag.is_equivalent(u.Jy)
u.ABmag.is_equivalent(u.STmag)
u.ABmag.is_equivalent(u.dex(u.Jy))
u.ABmag.is_equivalent(u.mag)
u.ABmag.physical_type
u.ABmag.to(u.Jy)
u.ABmag.to(u.Jy, 20.0)
u.Jy.to(u.ABmag, 3631.0)
u.ABmag.si
u.ABmag.cgs
u.ABmag.decompose()
u.MagUnit(u.AB)
u.DexUnit(u.cm / u.s ** 2)
u.DecibelUnit(u.mW)
u.LogUnit(u.AB)
seen
u.LogQuantity(100.0 * u.m)
u.LogQuantity(20.0, u.ABmag)
u.Magnitude([1.0, 2.0] * u.Jy)
[20.0, 21.0] * u.ABmag
u.Magnitude([1, 2], u.ABmag)
u.Magnitude(20.0)
u.Magnitude(20.0, u.ABmag)
u.Magnitude(100.0 * u.ct, u.mag(u.ct))
u.Magnitude(3631.0 * u.Jy, unit=u.ABmag)
u.Magnitude(Array([1.0, 2.0]) * u.Jy)
u.Dex(100.0 * u.m)
u.Decibel(100.0 * u.m)
power
star.to(u.Jy)
star.to(u.uJy)
star.to_value(u.Jy)
star.to(u.mag(u.Jy))
star.to(u.dex(u.Jy))
round(star.to(u.dB(u.uJy)), 9)
(3631.0 * u.Jy).to(u.ABmag)
gravity.to(u.m / u.s ** 2)
gravity.to(u.dex(u.m / u.s ** 2))
(9.81 * u.m / u.s ** 2).to(u.dex(u.cm / u.s ** 2))
power.to(u.W)
sun.to(u.L_sun)
(10.0 * u.L_sun).to(u.M_bol)
round(star.si, 9)
round(star.cgs, 9)
round(star.decompose(), 9)
round(star.decompose(bases=[u.cm, u.g, u.s]), 9)
u.mag(u.m / u.s).decompose(bases=[u.cm, u.s])
u.Unit("km").decompose()
star.physical
seen.physical
(faint - star).physical
many.physical
fluxes.to(u.ABmag)
many.to(u.uJy)
many.to(u.uJy).to(u.ABmag)
star + 1.0 * u.mag
1.0 * u.mag + star
star + 10.0 * u.mmag
10.0 * u.mmag + star
star + 0.1 * u.dex
star - 0.12 * u.mag
faint - star
star - faint
(faint - star).to(u.one)
star + faint
star - 18.5 * u.mag(u.ct / u.s)
star - seen
seen + (star - seen)
star + 11.1 * u.mag(u.Jy)
star - 11.1 * u.mag(u.Jy)
many + 1.0 * u.mag
many - star
many - many
many + Array([1.0, 2.0, 3.0]) * u.mag
2.0 * star
star * 2.0
star * 2
star / 2.0
0.5 * star
(star + faint) / 2.0
(star + faint) / 2
star * 1.0
star * -1.0
many * 2.0
(many + star) / 2.0
star < faint
star >= faint
star == faint
star != faint
star > 11.0 * u.mag(u.Jy)
star > 5.0 * u.dex(u.Jy)
many > star
many == 21.5 * u.ABmag
many.mean()
many.std()
many.var()
many.min()
many.max()
many.argmin()
many[1]
many[1:]
many[::-1]
many.reshape(3, 1)
many.copy()
round(12.3456 * u.ABmag, 2)
min(star, faint)
max(star, faint)
f"{star}"
f"{star:.2f}"
f"{star:latex}"
f"{many[0]:.3f} and {star.unit}"
str(star)
u.ABmag.to_string()
u.ABmag.to_string("latex")
u.ABmag.to_string("unicode")
u.ABmag.to_string("console")
u.mag(u.ct / u.s).to_string("generic")
u.mag(u.ct / u.s).to_string("latex")
u.mag(u.ct / u.s).to_string("latex_inline")
u.mag(u.ct / u.s).to_string("unicode")
u.mag(u.ct / u.s).to_string("console")
u.mag(u.ct / u.s).to_string("unicode", fraction="inline")
u.mag(u.ct / u.s).to_string("unicode", fraction="multiline")
u.mag(u.ct / u.s).to_string("console", fraction="multiline")
u.Magnitude(star, u.mag(u.Jy))
u.isclose(star, star + 1e-12 * u.mag)
math.floor(12.7 * u.ABmag)
math.isfinite(star)
math.isnan(many)
many.argsort()
many.round(1)
"""

THROUGH = """
star.to(u.STmag, u.spectral_density(5500.0 * u.AA))
star.to(u.STmag, equivalencies=u.spectral_density(5500.0 * u.AA))
star.to(u.erg / u.s / u.cm ** 2 / u.AA, equivalencies=u.spectral_density(5500.0 * u.AA))
(1e-15 * u.erg / u.s / u.cm ** 2 / u.AA).to(u.ABmag, u.spectral_density(5500.0 * u.AA))
star.to_value(u.STmag, u.spectral_density(5500.0 * u.AA))
many.to(u.STmag, u.spectral_density(5500.0 * u.AA))
many.to(u.erg / u.s / u.cm ** 2 / u.AA, equivalencies=u.spectral_density(5500.0 * u.AA))
fluxes.to(u.STmag, equivalencies=u.spectral_density(5500.0 * u.AA))
star.to(u.nmgy, u.zero_point_flux(3631.1 * u.Jy))
(10.0 * u.nmgy).to(u.ABmag, u.zero_point_flux(3631.1 * u.Jy))
star.to(u.mag(u.mgy), u.zero_point_flux(3631.1 * u.Jy))
star.to(u.Jy, u.spectral())
"""


def write(name, output, cases, signature):
    """Writes the program `name` that prints each of `cases`, and what AstroPy prints for them to
    `output`."""
    values = {"u": u, "math": np, "Array": np.array, "f64": float}
    exec(VALUES, values)
    cases = [line for line in cases.splitlines() if line]
    body = [line for line in VALUES.splitlines() if line] + [f"print({case})" for case in cases]
    program = [
        '"""Written by `generate.py`: magnitudes, dex and decibels with their reference."""',
        "",
        *(["import math", ""] if any("math." in case for case in cases) else []),
        "from astrobaryon import units as u",
        "",
        "",
        signature,
        *(f"    {line}" for line in body),
    ]
    (HERE / name).write_text("\n".join(program) + "\n")
    expected = [str(eval(case, values)) for case in cases]
    (HERE / output).write_text("\n".join(expected) + "\n")


def main():
    """Writes the four files beside this one."""
    np.seterr(all="ignore")
    write("main.byn", "expected.txt", CASES, "def main():")
    raises = "def main() -> Raises[None, u.UnitConversionError]:"
    write("through.byn", "through.txt", THROUGH, raises)


if __name__ == "__main__":
    main()
