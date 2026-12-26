"""Writes `main.byn` and `expected.txt`: units written as text, and what AstroPy 8.0.3 prints.

Run it with a Python that has AstroPy 8.0.3: `python3 generate.py`. Each line of the program is an
expression that both languages read, and each line of the output is what `print` writes for it.
"""

from pathlib import Path

import astropy.units as u

TEXTS = [
    "m", "km / s", "km/s", "km s-1", "km.s**-1", "km*s^-1", "km s(-1)", "kg m2 / s2", "kg/m/s2",
    "erg / (s cm2)", "erg/s/cm2/Angstrom", "erg s-1 cm-2 AA-1", "J / m s", "/ s", "1 / s",
    "Hz(1/2)", "Hz(0.5)", "nV / Hz(1/2)", "(m s) kg", "m m", "m / m", "10 km", "1000*m", "1e-3 m",
    "10**-17 erg / (s cm2)", "1e-17 erg/s/cm2/AA", "10-3 Jy", "10^3 yr", "10(-3) m", "3 10**8 m / s",
    "2.5 / s", "0.5*arcsec/pix", "solMass / yr", "L_sun / Lsun", "Msun", "electron / s", "ct/s",
    "photon s-1 cm-2 keV-1", "mag / arcsec2", "dex", "%", "µm", "um", "Å", "Ohm", "Ω", "kΩ", "mℓ",
    "mag(AB)", "mag (AB)", "mag(ct/s)", "mag(1)", "mag(1e-3 Jy)", "dex(cm/s2)", "dB(mW)",
    "sqrt(m)", "sqrt(2 m)", "km / sqrt(s)", "erg/s/sqrt(Hz)",
    "as", "hourangle", "deg2", "MJy / sr", "K km / s", "eV",
]  # fmt: skip

EXPRESSIONS = [
    '(5.0 * u.km / u.s).to("m / s")',
    '(5.0 * u.km / u.s).to_value("cm/s")',
    '(Array([1.0, 2.0]) * u.Unit("kpc")).to("pc")',
    'u.Quantity("3 m/s")',
    'u.Quantity(" -1.5e3 km ")',
    'u.Quantity("7")',
    'u.Quantity("3 km / s", "m / s")',
    'u.Quantity("3 km / s", u.m / u.s)',
    'u.Quantity(5.0, "km")',
    'u.Quantity(Array([1.0, 2.0]), unit="km")',
    'u.Quantity(3.0 * u.km, "m")',
    'u.km.to("m")',
    'u.km.to("cm", 2.0)',
    'u.km.is_equivalent("lyr")',
    'u.km.is_equivalent("s")',
    'u.Unit("J") == u.N * u.m',
    'u.Quantity("1 km") + u.Quantity("1 m")',
    'u.Quantity("1 km") > u.Quantity("999 m")',
]

HEADER = '''"""Units written as text. GENERATED FILE: `generate.py` beside it writes it."""

from astrobaryon import units as u


def main():
'''


def main() -> None:
    """Writes both files beside this one."""
    here = Path(__file__).parent
    lines = [f'2.0 * u.Unit("{text}")' for text in TEXTS] + EXPRESSIONS
    program = HEADER + "".join(f"    print({line})\n" for line in lines)
    (here / "main.byn").write_text(program)
    names = {"u": u, "Array": lambda values: values}
    output = "".join(f"{eval(line, names)}".strip() + "\n" for line in lines)
    (here / "expected.txt").write_text(output)


if __name__ == "__main__":
    main()
