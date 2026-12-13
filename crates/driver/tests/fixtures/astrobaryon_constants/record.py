"""Write AstroBaryon's physical and astronomical constants and the program that checks them
against AstroPy (roadmap 4.2.3.1).

Usage, with AstroPy 8.0.2 installed, from this directory:

    python3 record.py

It writes three files:

- `crates/driver/library/astrobaryon.constants.byn`, the module `astrobaryon.constants`: every
  constant `astropy.constants` gives at its top level, CODATA 2022 and IAU 2015 as AstroPy
  8.0.2 chooses by default, as a quantity in the unit AstroPy keeps it in;
- `table.byn`, a program that prints each constant, its value, its unit, the same quantity in
  CGS units where AstroPy has them, and quantities worked out from several constants;
- `table.expected`, what the same lines print in AstroPy.
"""

import pathlib

import astropy
import astropy.constants as const
import astropy.units as u
from astropy import astronomical_constants, physical_constants

HERE = pathlib.Path(__file__).resolve().parent
LIBRARY = HERE.parents[2] / "library" / "astrobaryon.constants.byn"

# Quantities worked out from several constants, with `const` and `u`, as an astronomer would
# write them. AstroPy needs `const.e.si` where `e` takes part in arithmetic; Baryon's `e` is the
# SI one already.
DERIVED = [
    "const.G * const.M_sun / const.R_sun ** 2",
    "(2.0 * const.G * const.M_sun / const.R_sun) ** 0.5",
    "(const.G * const.M_earth / const.R_earth).to(u.km ** 2 / u.s ** 2)",
    "2.0 * const.G * const.M_sun / const.c ** 2",
    "(2.0 * const.G * const.M_sun / const.c ** 2).to(u.km)",
    "const.h * const.c / const.k_B",
    "(const.h * const.c).to(u.eV * u.nm)",
    "const.L_sun / (4.0 * 3.141592653589793 * const.au ** 2)",
    "(const.au / const.c).to(u.min)",
    "(const.pc / const.c).to(u.yr)",
    "const.m_p / const.m_e",
    "(const.m_e * const.c ** 2).to(u.keV)",
    "const.sigma_sb * (5772.0 * u.K) ** 4",
    "const.GM_sun / const.G",
    "const.e ** 2 / (const.hbar * const.c)",
    "(const.k_B * 1.0e4 * u.K).to(u.eV)",
    "const.R / const.N_A",
]


# A function that takes quantities in other units, and constants imported by name: Baryon's
# text, then the line AstroPy prints for each call in `CALLS`.
FUNCTION = """def escape_speed(
    mass: Quantity[u.solMass], radius: Quantity[u.km]
) -> Quantity[u.km / u.s]:
    return (2.0 * G * mass / radius) ** 0.5"""
CALLS = [("1.0 * u.solMass", "695700.0 * u.km"), ("0.6 * u.solMass", "6000.0 * u.km")]


def escape_speed(mass, radius):
    """What `FUNCTION` computes, in AstroPy."""
    return ((2.0 * const.G * mass / radius) ** 0.5).to(u.km / u.s)


def defined():
    """(name, constant) for every constant `astropy.constants` gives, sorted by name."""
    for name in sorted(vars(const)):
        value = getattr(const, name)
        if isinstance(value, const.Constant):
            yield name, value


def unit_text(unit, prefix):
    """`unit` as Baryon writes it after a number: ` * u.m ** 3 / (u.kg * u.s ** 2)`."""
    over = []
    under = []
    for base, power in zip(unit.bases, unit.powers):
        name = prefix + base.to_string()
        size = abs(power)
        written = name if size == 1 else f"{name} ** {int(size)}"
        (over if power > 0 else under).append(written)
    text = "".join(f" * {part}" for part in over)
    if len(under) == 1:
        text += f" / {under[0]}"
    elif under:
        text += " / (" + " * ".join(under) + ")"
    return text


def library_line(name, constant):
    """The module's lines for one constant: its name and source as a comment, then the
    constant."""
    value = float(constant.value)
    comment = f"# {constant.name} ({constant.reference})"
    if constant.unit == u.dimensionless_unscaled:
        line = f"{name}: Final = {value!r}"
    else:
        line = f"{name}: Final = {value!r}{unit_text(constant.unit, '_u.')}"
    return [comment, line]


def cgs_unit(constant):
    """The CGS unit AstroPy converts `constant` to, as Baryon writes it, or None for one CGS
    has no single unit for (the electromagnetic constants) and the dimensionless one."""
    if constant.unit == u.dimensionless_unscaled:
        return None
    try:
        converted = u.Quantity(constant).cgs
    except u.UnitsError:
        return None
    unit = converted.unit
    if constant.unit.physical_type != unit.physical_type or getattr(constant, "_system", ""):
        return None
    if any(base.to_string() in ("Fr", "statA", "Bi", "abC") for base in unit.bases):
        return None
    if unit.scale != 1.0:
        return None
    return unit


def check_lines():
    """(Baryon statement, what AstroPy prints) for every check."""
    for name, constant in defined():
        quantity = u.Quantity(constant)
        if constant.unit == u.dimensionless_unscaled:
            yield f"print(const.{name})", str(float(quantity.value))
            continue
        yield f"print(const.{name})", str(quantity)
        yield f"print(const.{name}.value, const.{name}.unit)", f"{quantity.value} {quantity.unit}"
        unit = cgs_unit(constant)
        if unit is not None and unit != constant.unit:
            written = unit_text(unit, "u.").removeprefix(" * ")
            if written.startswith(" / "):
                written = written.removeprefix(" / ") + " ** -1"
            yield f"print(const.{name}.to({written}))", str(quantity.to(unit))
    for text in DERIVED:
        namespace = {"const": const, "u": u}
        astropy_text = text.replace("const.e ", "const.e.si ")
        yield f"print({text})", str(eval(astropy_text, namespace))
    for mass, radius in CALLS:
        namespace = {"u": u}
        result = escape_speed(eval(mass, namespace), eval(radius, namespace))
        yield f"print(escape_speed({mass}, {radius}))", str(result)
    yield "print(M_sun.to(u.solMass))", str(const.M_sun.to(u.solMass))


def write_library():
    """Write `astrobaryon.constants.byn`."""
    lines = [
        '"""The `astrobaryon.constants` module: AstroPy\'s physical and astronomical constants,',
        "with AstroPy's names (roadmap 4.2.3.1).",
        "",
        "`from astrobaryon import constants as const` gives `const.G`, `const.c`, `const.M_sun`",
        "and every other constant `astropy.constants` gives, as a quantity in the unit AstroPy",
        "keeps it in: `const.c.to(u.km / u.s)`. The values are AstroPy's to the last bit:",
        f"{physical_constants.get().upper()} for the physical constants and "
        f"{astronomical_constants.get().upper()} for the",
        f"astronomical ones, AstroPy {astropy.__version__}'s defaults. The fine-structure "
        "constant `alpha`,",
        "which has no unit, is a plain number.",
        "",
        "GENERATED FILE: do not edit it by hand.",
        "`crates/driver/tests/fixtures/astrobaryon_constants/record.py` writes it from AstroPy;",
        "change that script and run it again.",
        "",
        "AstroPy is copyright (c) 2011-2026, Astropy Developers, under the BSD 3-clause license;",
        "the full notice is in `THIRD-PARTY-NOTICES.md`.",
        '"""',
        "",
        "from astrobaryon import units as _u",
    ]
    for name, constant in defined():
        lines.append("")
        lines.extend(library_line(name, constant))
    LIBRARY.write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_checks():
    """Write `table.byn` and `table.expected`."""
    checks = list(check_lines())
    program = [
        '"""AstroBaryon\'s constants against AstroPy (roadmap 4.2.3.1). Written by `record.py`;',
        '`table.expected` is what AstroPy prints for the same lines."""',
        "",
        "from astrobaryon import constants as const",
        "from astrobaryon import units as u",
        "from astrobaryon.constants import G, M_sun",
        "",
        "",
        FUNCTION,
        "",
        "",
        "def main():",
    ]
    program.extend(f"    {statement}" for statement, _ in checks)
    (HERE / "table.byn").write_text("\n".join(program) + "\n", encoding="utf-8")
    expected = "".join(f"{printed}\n" for _, printed in checks)
    (HERE / "table.expected").write_text(expected, encoding="utf-8")


def main():
    """Write the module, the program and its expected output."""
    write_library()
    write_checks()


if __name__ == "__main__":
    main()
