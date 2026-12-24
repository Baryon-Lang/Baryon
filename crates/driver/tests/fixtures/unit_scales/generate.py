"""Writes `main.byn` and `expected.txt`, the program and output of the build test in
`../../build/unit_scales.rs`: AstroPy's equivalencies set by a scale or a constant (roadmap
4.2.18.4).

Run it in this directory with AstroPy 8.0.3 and NumPy 2.5, with Baryon's correctly rounded
functions in place of the C library's: `../rounded/README.md` gives the variables to set.

It makes each equivalency from random numbers, a fixed seed's, and converts values forth and back
through it, one at a time and as an array, in the units of its pairs and in others of their kinds.
Every float is written as its shortest round-trip text, so the test checks each digit.
"""

import random

import astropy.units as u
import numpy as np

random.seed(42184)
program = []
expected = []


def converted(value, unit, target, call):
    """One conversion of `value`, a number or a list, and what AstroPy gives for it."""
    given = np.array(value) if isinstance(value, list) else value
    names = {"u": u, "np": np}
    quantity = given * eval(unit, names)  # noqa: S307 (this script's own text)
    result = quantity.to_value(eval(target, names), equivalencies=eval(call, names))  # noqa: S307
    if isinstance(value, list):
        program.append(f"    many = (Array({value!r}) * ({unit})).to_value(")
        program.append(f"        {target}, equivalencies={call},")
        program.append("    )")
        program.append('    print(" ".join([f"{value}" for value in many]))')
        expected.append(" ".join(repr(float(one)) for one in result))
    else:
        program.append(f"    print(({value!r} * ({unit})).to_value(")
        program.append(f"        {target}, equivalencies={call},")
        program.append("    ))")
        expected.append(repr(float(result)))


def both(call, pairs, low=1e-3, high=1e3):
    """Conversions through `call`, each way between the units of each of `pairs`."""
    for one, other in pairs:
        for unit, target in ((one, other), (other, one)):
            converted(random.uniform(low, high), unit, target, call)
            converted([random.uniform(low, high) for _ in range(3)], unit, target, call)


def number(low, high):
    """A random number's text."""
    return repr(random.uniform(low, high))


for _ in range(3):
    for area in (f"{number(1e-9, 1e-7)} * u.sr", f"{number(1.0, 90.0)} * u.arcsec**2"):
        both(
            f"u.beam_angular_area({area})",
            [
                ("u.Jy / u.beam", "u.MJy / u.sr"), ("u.beam", "u.arcsec**2"),
                ("u.mJy / u.beam", "u.Jy / u.arcsec**2"), ("u.beam**-1", "u.sr**-1"),
            ],
        )
    for scale, target in (
        ("u.arcsec / u.pix", "u.arcmin"), ("u.pix / u.arcsec", "u.deg"),
        ("u.um / u.pix", "u.mm"), ("u.pix / u.um", "u.um"), ("u.km / u.s / u.pix", "u.km / u.s"),
    ):
        both(f"u.pixel_scale({number(0.01, 20.0)} * {scale})", [("u.pix", target)])
    for scale in ("u.arcsec / u.mm", "u.mm / u.arcsec"):
        both(f"u.plate_scale({number(0.01, 100.0)} * {scale})", [("u.mm", "u.arcsec"), ("u.m", "u.rad")])
    both(f"u.zero_point_flux({number(100.0, 4000.0)} * u.Jy)", [("u.mgy", "u.mJy"), ("u.nmgy", "u.uJy")])
    per_wavelength = "u.erg / u.s / u.cm**2 / u.AA"
    both(
        f"u.zero_point_flux({number(1e-9, 1e-8)} * {per_wavelength})",
        [("u.maggy", per_wavelength), ("u.nanomaggy", "u.W / u.m**2 / u.um")],
    )
    for call in (
        f"u.thermodynamic_temperature({number(20.0, 900.0)} * u.GHz)",
        f"u.thermodynamic_temperature({number(0.3, 10.0)} * u.mm)",
        f"u.thermodynamic_temperature({number(20.0, 900.0)} * u.GHz, {number(2.0, 9.0)} * u.K)",
        f"u.thermodynamic_temperature({number(20.0, 900.0)} * u.GHz, T_cmb={number(2.0, 9.0)} * u.K)",
    ):
        both(call, [("u.MJy / u.sr", "u.uK"), ("u.Jy / u.sr", "u.K")])
    for call in ("u.magnetic_flux_field()", f"u.magnetic_flux_field(mu_r={number(0.5, 5.0)})"):
        both(call, [("u.T", "u.A / u.m"), ("u.G", "u.A / u.m")])
    both("u.molar_mass_amu()", [("u.g / u.mol", "u.u"), ("u.kg / u.mol", "u.Da")])
    both("u.logarithmic()", [("u.dimensionless_unscaled", "u.dex")], 1e-3, 5.0)
    both("u.logarithmic()", [("u.dimensionless_unscaled", "u.mag"), ("u.percent", "u.dB")], 1e-3, 5.0)
    converted(random.uniform(0.0, 5.0), "u.dimensionless_unscaled", "u.km / u.s", "u.doppler_redshift()")
    converted([-0.5, 0.0, 1e-5, 9.0], "u.dimensionless_unscaled", "u.m / u.s", "u.doppler_redshift()")
    converted(random.uniform(-9e4, 9e4), "u.km / u.s", "u.dimensionless_unscaled", "u.doppler_redshift()")
    converted([-2e5, 0.0, 12.5, 2.9e5], "u.km / u.s", "u.dimensionless_unscaled", "u.doppler_redshift()")
converted(20.0, "u.pix", "u.kpc", "u.pixel_scale(0.4 * u.arcsec / u.pix) + u.pixel_scale(3.0 * u.um / u.pix)")

# Units no pair joins, with AstroPy's message.
for unit, target, call in (
    ("u.pix", "u.s", "u.pixel_scale(0.4 * u.arcsec / u.pix)"),
    ("u.Jy / u.beam", "u.K", "u.beam_angular_area(1e-9 * u.sr)"),
    ("u.dimensionless_unscaled", "u.m", "u.doppler_redshift()"),
):
    program.append("    try:")
    program.append(f"        print((1.0 * ({unit})).to({target}, equivalencies={call}))")
    program.append("    except u.UnitConversionError as error:")
    program.append("        print(error.message)")
    try:
        converted(1.0, unit, target, call)
    except u.UnitConversionError as error:
        expected.append(str(error))

head = [
    '"""Written by generate.py: AstroPy 8.0.3\'s equivalencies set by a scale or a constant."""',
    "",
    "from astrobaryon import units as u",
    "",
    "",
    "def main() -> Raises[None, u.UnitConversionError]:",
]
with open("main.byn", "w", encoding="utf-8") as file:
    file.write("\n".join(head + program) + "\n")
with open("expected.txt", "w", encoding="utf-8") as file:
    file.write("\n".join(expected) + "\n")
