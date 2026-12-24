"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/unit_functions.rs`: functions, built-ins and methods of quantities, their SI and CGS
forms, and units as text (roadmap 3.35.1).

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with Baryon's correctly rounded
functions in place of the C library's: `../rounded/README.md` gives the variables to set.

Each line of `CASES` is one expression, valid in both languages: AstroPy says what the program must
print. `Array`, `math` and `f64` are NumPy's names here and Baryon's there.
"""

import math as standard_math
import types

import astropy.units as u
import numpy as np

math = types.SimpleNamespace(
    **{name: getattr(np, name) for name in dir(np) if not name.startswith("_")}
)
math.asin, math.acos, math.atan, math.atan2 = np.arcsin, np.arccos, np.arctan, np.arctan2
math.asinh, math.acosh, math.atanh = np.arcsinh, np.arccosh, np.arctanh
NAMES = {
    "u": u, "math": math, "Array": np.array, "f64": float,
    "a": 30.0 * u.deg,
    "many": np.array([0.0, 30.0, 90.0]) * u.deg,
    "ratio": 2.0 * u.km / (500.0 * u.m),
    "far": 2.3456 * u.km,
    "near": 2005.0 * u.m,
    "speeds": np.array([1.0, 2.0, 4.0, 2.0]) * u.m / u.s,
    "flux": u.erg / u.s / u.cm**2,
    "rydberg": u.Ry.decompose(),
}

CASES = r"""
math.sin(a)
math.cos(a)
math.tan(a)
math.sinh(a)
math.sin(many)
math.cos(many * 2.0)
math.sin(a) + 1.0
math.sin(a) > 0.25
math.sin(a).value
math.asin(0.5 * u.one)
math.acos(50.0 * u.cm / u.m)
math.atan(2.0 * u.km / u.m)
math.asinh(0.5 * u.one)
math.asin(Array([0.0, 500.0, 1000.0]) * u.m / u.km).to(u.deg)
math.exp(ratio)
math.log(ratio)
math.log2(ratio)
math.log10(ratio)
math.log1p(ratio)
math.expm1(ratio)
math.exp2(ratio)
math.exp(Array([1.0, 2.0]) * u.m / u.cm)
math.sqrt(4.0 * u.m**2)
math.cbrt(8.0 * u.m**3)
math.sqrt(2.0 * u.J / u.kg)
math.sqrt(3.0 * u.m)
math.sqrt(Array([1.0, 4.0]) * u.km**2)
math.hypot(3.0 * u.km, 4000.0 * u.m)
math.hypot(Array([3.0, 6.0]) * u.km, 4000.0 * u.m)
math.hypot(3.0, 4000.0 * u.m / u.km)
math.hypot(3000.0 * u.m / u.km, 4.0)
math.fmod(7.5 * u.km, 2000.0 * u.m)
math.copysign(3.0 * u.km, -1.0)
math.copysign(3.0 * u.km, -1.0 * u.s)
math.copysign(3.0, -1.0 * u.s)
math.atan2(1.0 * u.km, 1000.0 * u.m)
math.atan2(Array([1.0, 0.0]) * u.km, 2.0 * u.m)
math.floor(1.5 * u.km)
math.ceil(1.5 * u.km)
math.trunc(-1.5 * u.km)
math.fabs(-1.5 * u.km)
math.floor(Array([1.5, -2.5]) * u.km)
math.trunc(Array([1.5, -2.5]) * u.km)
math.isnan(1.5 * u.km)
math.isfinite(1.5 * u.km)
math.isnan(Array([1.5, 2.5]) * u.km)
math.degrees(1.0 * u.rad)
math.radians(180.0 * u.deg)
math.degrees(90.0 * u.arcmin)
math.radians(Array([90.0, 180.0]) * u.deg)
math.degrees(1.0 * u.rad) + 30.0 * u.arcmin
round(far)
round(far, 1)
round(1234.5 * u.m, -2)
max(near, 2.0 * u.m)
min(3.0 * u.s, 1.0 * u.s, 2.0 * u.s)
min([3.0 * u.s, 1.0 * u.s])
max([3.0 * u.s, 1.0 * u.s])
sum([3.0 * u.s, 1.0 * u.s], 0.0 * u.s)
min(speeds)
max(speeds)
sum(speeds)
min(3.0 * u.one, 2.0)
sorted([3.0 * u.s, 1.0 * u.s])[0]
f64(ratio)
int(ratio)
7.0 * u.m % (2.0 * u.m)
7.0 * u.m // (2.0 * u.m)
1.0 * u.km % (300.0 * u.m)
1.0 * u.km // (300.0 * u.m)
divmod(7.0 * u.km, 2000.0 * u.m)[1]
Array([7.0, 8.0]) * u.m % (3.0 * u.m)
Array([7.0, 8.0]) * u.m // (300.0 * u.cm)
7.0 * u.one % 2.0
7.5 * u.one // 2.0
pow(3.0 * u.m, 2)
2.0 ** (3.0 * u.one)
2.0 ** (3000.0 * u.m / u.km)
(2.0 * u.one) ** (3.0 * u.one)
speeds.var()
speeds.dot(speeds)
speeds.dot(Array([1.0, 1.0, 1.0, 2.0]))
speeds.clip(1.5 * u.m / u.s, 0.003 * u.km / u.s)
(speeds * 1.111).round(1)
(Array([[1.0, 2.0], [3.0, 4.0]]) * u.m) @ (Array([1.0, 2.0]) * u.s)
(3.0 * u.km / u.h).si
(1.0 * u.Jy).si
(1.0 * u.erg).si
(2.0 * u.V * u.s).si
(3.0 * u.J / u.mol / u.K).si
(3.0 * u.W / u.m**2 / u.K**4).si
(3.0 * u.erg / u.s / u.cm**2 / u.Angstrom).si
(3.0 * u.g / u.cm**3).si
(Array([1.0, 2.0]) * u.km / u.h).si
(1.0 * u.Pa).cgs
(2.0 * u.N).cgs
(2.0 * u.W).cgs
(3.0 * u.Pa * u.s).cgs
(2.0 * u.g * u.cm).cgs
u.km.si
u.Pa.cgs
u.Ry.si
u.J.si
u.L.si
(2.0 * u.km).decompose()
(2.0 * u.km / u.m).decompose()
rydberg
(u.km / u.m).decompose()
u.pc.to(u.m)
u.h.to(u.s, 2.0)
u.h.to(u.s, Array([1, 2, 5]))
u.m.to(u.m, Array([1, 2, 5]))
(u.bar * u.percent * u.H).to_string(fraction=False)
u.m.is_equivalent(u.pc)
u.m.is_equivalent(u.s)
u.m.physical_type
(u.m / u.s).physical_type
(u.m**7).physical_type
u.m.physical_type == "length"
rydberg.to_string("console")
rydberg.to_string("unicode")
rydberg.to_string("latex")
rydberg.to_string("latex_inline")
rydberg.to_string()
rydberg.to_string("generic", fraction=False)
flux.to_string("console", fraction="multiline")
flux.to_string("unicode", fraction="multiline")
flux.to_string("unicode", fraction="inline")
flux.to_string("latex", fraction="inline")
flux.to_string("latex", fraction=False)
(u.deg**2 / u.h).to_string("latex")
u.arcsec.to_string("unicode")
(u.solMass / u.yr).to_string("latex")
(u.m**0.5).to_string("latex")
(u.m**0.5).to_string("unicode")
u.percent.to_string("latex")
(u.s**-1).to_string("latex")
u.um.to_string("unicode")
f"{flux:unicode}|{flux:latex}|{flux:>20s}|{flux}|{flux:20}|"
f"{far:latex}|{far:latex_inline}|{far:.2f}|{far:>20s}|{far:>10}|{far!s:>12}"
far.to_string()
far.to_string(format="latex")
(1247800000000.0 * u.pc / u.Myr).to_string(format="latex", precision=4)
(10.5 * u.deg).to_string(format="latex")
f"{1.0 / 3.0 * u.km:latex} {1e-5 * u.km:latex} {1e20 * u.m:latex} {-1.5e-30 * u.m:latex}"
f"{math.nan * u.m:latex} {math.inf * u.m:latex} {1.0 * u.m / u.m:latex}"
"""

HEAD = '''"""Written by `generate.py`: functions, methods and texts of quantities and units."""

import math

from astrobaryon import units as u


def main():
    a = 30.0 * u.deg
    many = Array([0.0, 30.0, 90.0]) * u.deg
    ratio = 2.0 * u.km / (500.0 * u.m)
    far = 2.3456 * u.km
    near = 2005.0 * u.m
    speeds = Array([1.0, 2.0, 4.0, 2.0]) * u.m / u.s
    flux = u.erg / u.s / u.cm ** 2
    rydberg = u.Ry.decompose()
'''


def main():
    """Writes the two files."""
    assert standard_math.pi == np.pi
    cases = CASES.strip().split("\n")
    with open("main.byn", "w", encoding="utf-8") as program:
        program.write(HEAD + "".join(f"    print({case})\n" for case in cases))
    with open("expected.txt", "w", encoding="utf-8") as expected:
        for case in cases:
            print(eval(case, NAMES), file=expected)  # noqa: S307 (this script's own text)


main()
