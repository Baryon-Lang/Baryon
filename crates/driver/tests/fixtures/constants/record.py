"""Write the `constants` module, its table in the reference and the program that checks it
against SciPy (roadmap 3.36.6).

Usage, with SciPy 1.18.1 installed, from any directory:

    python3 record.py

It writes four files:

- `crates/driver/library/constants.byn`, every number `scipy.constants` gives, by SciPy's name;
- `docs/reference/constants.md`, whose tables list them;
- `table.byn`, a program that prints every constant and what two everyday formulas give;
- `table.expected`, what the same lines print in Python.
"""

import pathlib

import scipy
import scipy.constants as constants

HERE = pathlib.Path(__file__).resolve().parent
LIBRARY = HERE.parents[2] / "library" / "constants.byn"
REFERENCE = HERE.parents[4] / "docs" / "reference" / "constants.md"

# The names in the order and under the headings of SciPy's own page. A name after the first of a
# line is another name of the same number.
GROUPS = [
    ("Mathematics", "", [
        ("pi", "π", ""),
        ("golden golden_ratio", "The golden ratio", ""),
    ]),
    ("Physics", "The values CODATA recommended in 2022, in SI units.", [
        ("c speed_of_light", "Speed of light in vacuum", "m/s"),
        ("mu_0", "Magnetic constant µ₀", "N/A²"),
        ("epsilon_0", "Electric constant ε₀", "F/m"),
        ("h Planck", "Planck constant", "J s"),
        ("hbar", "h / 2π", "J s"),
        ("G gravitational_constant", "Newton's constant of gravitation", "m³/(kg s²)"),
        ("g", "Standard acceleration of gravity", "m/s²"),
        ("e elementary_charge", "Elementary charge", "C"),
        ("R gas_constant", "Molar gas constant", "J/(mol K)"),
        ("alpha fine_structure", "Fine-structure constant", ""),
        ("N_A Avogadro", "Avogadro constant", "1/mol"),
        ("k Boltzmann", "Boltzmann constant", "J/K"),
        ("sigma Stefan_Boltzmann", "Stefan-Boltzmann constant σ", "W/(m² K⁴)"),
        ("Wien", "Wien wavelength displacement constant", "m K"),
        ("Rydberg", "Rydberg constant", "1/m"),
        ("m_e electron_mass", "Electron mass", "kg"),
        ("m_p proton_mass", "Proton mass", "kg"),
        ("m_n neutron_mass", "Neutron mass", "kg"),
        ("m_u u atomic_mass", "Atomic mass constant", "kg"),
    ]),
    ("Prefixes", "", [
        (name, "", "") for name in (
            "quetta ronna yotta zetta exa peta tera giga mega kilo hecto deka deci centi milli "
            "micro nano pico femto atto zepto yocto ronto quecto "
            "kibi mebi gibi tebi pebi exbi zebi yobi").split()
    ]),
    ("Mass", "In kilograms.", [
        ("gram", "", ""), ("metric_ton", "", ""), ("grain", "", ""), ("lb pound", "", ""),
        ("blob slinch", "", ""), ("slug", "", ""), ("oz ounce", "", ""), ("stone", "", ""),
        ("long_ton", "", ""), ("short_ton", "", ""), ("troy_ounce", "", ""),
        ("troy_pound", "", ""), ("carat", "", ""),
    ]),
    ("Angle", "In radians.", [
        ("degree", "", ""), ("arcmin arcminute", "", ""), ("arcsec arcsecond", "", ""),
    ]),
    ("Time", "In seconds.", [
        ("minute", "", ""), ("hour", "", ""), ("day", "", ""), ("week", "", ""),
        ("year", "365 days", ""), ("Julian_year", "365.25 days", ""),
    ]),
    ("Length", "In metres.", [
        ("inch", "", ""), ("foot", "", ""), ("yard", "", ""), ("mile", "", ""), ("mil", "", ""),
        ("pt point", "", ""), ("survey_foot", "", ""), ("survey_mile", "", ""),
        ("nautical_mile", "", ""), ("fermi", "", ""), ("angstrom", "", ""), ("micron", "", ""),
        ("au astronomical_unit", "", ""), ("light_year", "", ""), ("parsec", "", ""),
    ]),
    ("Pressure", "In pascals.", [
        ("atm atmosphere", "", ""), ("bar", "", ""), ("torr mmHg", "", ""), ("psi", "", ""),
    ]),
    ("Area", "In square metres.", [("hectare", "", ""), ("acre", "", "")]),
    ("Volume", "In cubic metres.", [
        ("liter litre", "", ""), ("gallon gallon_US", "", ""), ("gallon_imp", "", ""),
        ("fluid_ounce fluid_ounce_US", "", ""), ("fluid_ounce_imp", "", ""),
        ("bbl barrel", "", ""),
    ]),
    ("Speed", "In metres per second.", [
        ("kmh", "", ""), ("mph", "", ""), ("mach speed_of_sound", "At 15 °C and 1 atm", ""),
        ("knot", "", ""),
    ]),
    ("Temperature", "In kelvins.", [
        ("zero_Celsius", "0 °C", ""), ("degree_Fahrenheit", "One degree, for differences", ""),
    ]),
    ("Energy", "In joules.", [
        ("eV electron_volt", "", ""), ("calorie calorie_th", "", ""), ("calorie_IT", "", ""),
        ("erg", "", ""), ("Btu Btu_IT", "", ""), ("Btu_th", "", ""), ("ton_TNT", "", ""),
    ]),
    ("Power", "In watts.", [("hp horsepower", "", "")]),
    ("Force", "In newtons.", [
        ("dyn dyne", "", ""), ("lbf pound_force", "", ""), ("kgf kilogram_force", "", ""),
    ]),
]

PROGRAM = '''from constants import N_A, c, e, epsilon_0, h, k, sigma
from math import expm1, pi


def radiance(wavelength: f64, temperature: f64) -> f64:
    """Planck's law: W / (m³ sr) at a wavelength in metres."""
    return 2.0 * h * c**2 / wavelength**5 / expm1(h * c / (wavelength * k * temperature))


def main():
    print(f"{radiance(500e-9, 5772.0):.6e}")
    print(f"{sigma * 5772.0**4:.6e}")
    # Two protons a femtometre apart, in millions of electron volts.
    print(f"{e**2 / (4.0 * pi * epsilon_0 * 1e-15) / e / 1e6:.6f}")
    # Water molecules in a gram.
    print(f"{N_A / 18.015:.6e}")
'''


def check_names():
    """Stop unless the groups hold each number of `scipy.constants` once, under equal names."""
    listed = [name for _, _, lines in GROUPS for names, _, _ in lines for name in names.split()]
    given = [
        name for name, value in vars(constants).items()
        if not name.startswith("_") and isinstance(value, (int, float))
    ]
    assert sorted(listed) == sorted(given), set(listed) ^ set(given)
    for _, _, lines in GROUPS:
        for names, _, _ in lines:
            assert len({getattr(constants, name) for name in names.split()}) == 1, names


def number(name):
    """The constant as Python writes it, a whole number as a float."""
    return repr(float(getattr(constants, name)))


def write_library():
    """Write the module."""
    lines = [
        '"""The `constants` module: the numbers of `scipy.constants` by their names there, as',
        "plain `f64` values in SI units (roadmap 3.36.6).",
        "",
        f"The values are those of SciPy {scipy.__version__} to the last bit: CODATA 2022 for physics, and",
        "for each unit, such as `eV` or `light_year`, its size in the SI unit of its kind.",
        "`astrobaryon.constants` gives constants that carry their units.",
        "",
        "GENERATED FILE: do not edit it by hand.",
        "`crates/driver/tests/fixtures/constants/record.py` writes it from SciPy; change that",
        "script and run it again.",
        '"""',
    ]
    for title, text, entries in GROUPS:
        lines += ["", f"# {title}. {text}".rstrip().removesuffix(".") + "."]
        for names, _, _ in entries:
            lines += [f"{name}: Final = {number(name)}" for name in names.split()]
    LIBRARY.write_text("\n".join(lines) + "\n", encoding="utf-8")


def table(title, text, entries):
    """The Markdown section of one group."""
    lines = ["", f"## {title}", ""]
    if text:
        lines += [text, ""]
    described = any(description for _, description, _ in entries)
    if not described:
        lines += ["| Name | Value |", "| --- | --- |"]
    else:
        lines += ["| Name | Value | What it is |", "| --- | --- | --- |"]
    for names, description, unit in entries:
        written = ", ".join(f"`{name}`" for name in names.split())
        value = f"{number(names.split()[0])} {unit}".rstrip()
        lines.append(f"| {written} | {value} |" + (f" {description} |" if described else ""))
    return [line.replace("|  |", "| |") for line in lines]


def write_reference(printed):
    """Write the page of the reference; `printed` is what `PROGRAM` prints."""
    page = f'''# Physical constants and units: `constants`

The module `constants` holds the numbers of `scipy.constants` by their names there: the constants
of physics as CODATA recommended them in 2022, the prefixes, and the size of everyday units in SI
units. Each is a plain `f64`, so `scipy.constants.h` is written `constants.h`, or `h` after
`from constants import h`. For values that carry their units, which the compiler then checks, use
[`astrobaryon.constants`](astrobaryon-constants.md).

```python
{PROGRAM}```

prints

```text
{printed}```

- A unit is a number to multiply by: `3.0 * eV` is three electron volts in joules, and
  `energy / eV` turns joules back into electron volts.
- The numbers know nothing of units, so adding a mass to a length compiles. Quantities whose units
  the compiler checks are in [`units`](units.md).
- The compiler puts each number into the program where it is used, so an unused one costs nothing.
- A program's own `constants.byn`, or its folder `constants`, wins: `import constants` reads that, as
  before this module existed, and `baryon check` notes that the library has one too. To use the
  library's, give the program's another name.

Differences from SciPy: `kibi` and the other powers of 1024 are `f64` too; and there is no
`physical_constants` with `value`, `unit`, `precision` and `find`, and no `convert_temperature`,
`lambda2nu` or `nu2lambda`. A frequency is `c / wavelength`, and a temperature in kelvins
`celsius + zero_Celsius`.
'''
    lines = [page.rstrip("\n")]
    for group in GROUPS:
        lines += table(*group)
    lines += [
        "",
        "The module, this page and its test are written by",
        "[`record.py`](../../crates/driver/tests/fixtures/constants/record.py) from SciPy "
        f"{scipy.__version__}.",
    ]
    REFERENCE.write_text("\n".join(lines) + "\n", encoding="utf-8")


def formulas():
    """What `PROGRAM` prints, run by Python."""
    import contextlib
    import io
    import sys

    sys.modules["constants"] = constants
    output = io.StringIO()
    with contextlib.redirect_stdout(output):
        exec(PROGRAM + "\nmain()\n", {"f64": float})
    return output.getvalue()


def write_checks():
    """Write `table.byn` and `table.expected`."""
    names = [name for _, _, entries in GROUPS for line, _, _ in entries for name in line.split()]
    program = [
        '"""Every number of `constants` (roadmap 3.36.6). Written by `record.py`; `table.expected`',
        'is what Python prints for the numbers of `scipy.constants`."""',
        "",
        "import constants",
        "",
        "",
        "def main():",
    ]
    program += [f'    print("{name}", constants.{name})' for name in names]
    (HERE / "table.byn").write_text("\n".join(program) + "\n", encoding="utf-8")
    expected = "".join(f"{name} {number(name)}\n" for name in names)
    (HERE / "table.expected").write_text(expected, encoding="utf-8")


if __name__ == "__main__":
    check_names()
    write_library()
    write_reference(formulas())
    write_checks()
