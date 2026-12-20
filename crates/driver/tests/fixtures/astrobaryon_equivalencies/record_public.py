"""Writes `public.byn`, the check program of `q.to(unit, equivalencies=e)` and
`q.to_value(...)` (roadmap 4.2.3.4, decision 0094): conversions of single values and arrays
through every public equivalency of `astrobaryon.units`, each with AstroPy's answer, and
AstroPy's message for pairs of units no pair joins. Run `python3 record_public.py` from this
directory with AstroPy 8.0.3 installed."""

import warnings
from pathlib import Path

import numpy as np
import astropy
import astropy.units as u

warnings.simplefilter("ignore")

HERE = Path(__file__).resolve().parent

SPECTRAL = ["u.nm", "u.um", "u.AA", "u.m", "u.Hz", "u.GHz", "u.THz", "u.eV", "u.keV", "u.J",
            "u.cm**-1"]
SPEEDS = ["u.km / u.s", "u.m / u.s"]
FLUXES = ["u.erg / u.s / u.cm**2 / u.AA", "u.Jy", "u.mJy", "u.W / u.m**2",
          "u.ph / u.s / u.cm**2 / u.AA", "u.erg / u.s / u.AA", "u.W / u.Hz"]

# Each public equivalency, as both languages write it, with the units it is tried between.
GROUPS = [
    ("u.spectral()", SPECTRAL, SPECTRAL),
    ("u.parallax()", ["u.mas", "u.arcsec"], ["u.pc", "u.kpc", "u.lyr"]),
    ("u.temperature()", ["u.K", "u.deg_C"], ["u.K", "u.deg_C"]),
    ("u.temperature_energy()", ["u.K"], ["u.eV", "u.keV"]),
    ("u.mass_energy()", ["u.kg", "u.solMass", "u.g / u.s"], ["u.J", "u.erg / u.s", "u.eV"]),
    ("u.dimensionless_angles()", ["u.rad", "u.deg", "u.rad / u.s"], ["u.one", "u.Hz"]),
    ("u.doppler_radio(1420.405751768 * u.MHz)", ["u.MHz", "u.GHz", "u.cm"], SPEEDS),
    ("u.doppler_radio(6562.8 * u.AA)", ["u.AA", "u.nm", "u.THz"], SPEEDS),
    ("u.doppler_radio(13.6 * u.eV)", ["u.eV", "u.nm"], SPEEDS),
    ("u.doppler_optical(1.420405751768 * u.GHz)", SPEEDS, ["u.MHz", "u.cm", "u.eV"]),
    ("u.doppler_optical(6562.8 * u.AA)", SPEEDS, ["u.AA", "u.Hz"]),
    ("u.doppler_relativistic(1420405751.768 * u.Hz)", ["u.MHz", "u.cm"], SPEEDS),
    ("u.doppler_relativistic(0.65628 * u.um)", SPEEDS, ["u.nm", "u.THz", "u.keV"]),
    ("u.spectral_density(5500.0 * u.AA)", FLUXES, FLUXES),
    ("u.spectral_density(1400000000.0 * u.Hz)", ["u.Jy", "u.W / u.Hz"],
     ["u.mJy", "u.erg / u.s / u.AA"]),
    ("u.brightness_temperature(1.4 * u.GHz)", ["u.Jy / u.sr", "u.MJy / u.sr"], ["u.K", "u.mK"]),
    ("u.brightness_temperature(1400.0 * u.MHz)", ["u.K"], ["u.Jy / u.sr"]),
    ("u.brightness_temperature(1.4 * u.GHz, 2.5e-08 * u.sr)", ["u.Jy", "u.mJy / u.beam"],
     ["u.K", "u.mK"]),
    ("u.spectral() + u.parallax()", ["u.nm", "u.mas"], ["u.eV", "u.pc"]),
]


def number(x):
    """`x` as Baryon source text."""
    x = float(x)
    if np.isnan(x):
        return "nan"
    return repr(x)


def pieces(text):
    """`text` as Baryon string literals of at most 60 characters, joined by `+`, one per
    line, for a call's argument list."""
    parts = [text[i:i + 60] for i in range(0, len(text), 60)]
    lines = [f"            {parts[0]!r}"]
    lines += [f"            + {part!r}" for part in parts[1:]]
    lines[-1] += ","
    return lines


def program():
    """The program's text and how many checks and messages it makes."""
    rng = np.random.default_rng(20261221)
    functions = []
    checks = 0
    refusals = 0
    for index, (call, sources, targets) in enumerate(GROUPS):
        equivalency = eval(call, {"u": u})
        body = [f"    e = {call}", "    wrong = 0"]
        for source in sources:
            for target in targets:
                k = len(body)
                value = float(10.0 ** rng.uniform(-2.0, 2.0))
                values = [float(10.0 ** rng.uniform(-2.0, 2.0)) for _ in range(3)]
                q = value * eval(source, {"u": u})
                to = eval(target, {"u": u})
                body.append(f"    q{k} = {number(value)} * {source}")
                try:
                    answer = q.to_value(to, equivalencies=equivalency)
                except u.UnitConversionError as error:
                    body += [
                        "    try:",
                        f"        print(q{k}.to_value({target}, equivalencies=e))",
                        "        wrong += 1",
                        "    except u.UnitConversionError as error:",
                        "        wrong += told(",
                        "            error.message,",
                        *pieces(str(error)),
                        "        )",
                    ]
                    refusals += 1
                    continue
                many = (np.array(values) * eval(source, {"u": u})).to(
                    to, equivalencies=equivalency
                )
                where = f"{index}.{k}"
                body += [
                    f"    x{k} = q{k}.to_value({target}, equivalencies=e)",
                    f"    wrong += same(x{k}, {number(answer)}, {where!r})",
                    f"    n{k} = Array([{', '.join(number(v) for v in values)}])",
                    f"    m{k} = n{k} * {source}",
                    f"    a{k} = m{k}.to({target}, equivalencies=e)",
                ]
                for i, element in enumerate(many.value):
                    body.append(f"    wrong += same(a{k}.value[{i}], {number(element)}, {where!r})")
                checks += 4
        body.append("    return wrong")
        functions.append(
            f"def group_{index}() -> Raises[int, u.UnitConversionError]:\n"
            f'    """The conversions through `{call}`."""\n' + "\n".join(body)
        )
    calls = "\n".join(f"    wrong += group_{i}()" for i in range(len(GROUPS)))
    header = f'''\
"""Checks `q.to(unit, equivalencies=e)` and `q.to_value(...)` (roadmap 4.2.3.4, decision
0094) against AstroPy {astropy.__version__}: {checks} values, single and in arrays, through every
public equivalency of `astrobaryon.units`, to the bit where the maths library is glibc's, and
AstroPy's message for {refusals} pairs of units no pair joins. Written by `record_public.py`; do
not edit it by hand. Prints `done`, or each conversion that differs."""

from astrobaryon import units as u
from math import fabs, isnan

SAME_LIBM: Final = 1
"""1 where the system's maths library is glibc's, as where the values were recorded; the test
sets it to 0 on other systems."""

SLACK: Final = 1e-14
"""How far a value may sit from AstroPy's under another maths library: this share of its size,
the bound the chief designer approved for the platform's last-bit differences (2026-12-13)."""


def same(got: f64, want: f64, what: str) -> int:
    """0 when `got` is `want` to the bit, NaN matching NaN, or within `SLACK` under another
    maths library; else prints both and gives 1."""
    if got == want or (isnan(got) and isnan(want)):
        return 0
    if SAME_LIBM == 0 and fabs(got - want) <= SLACK * fabs(want):
        return 0
    print(what, got, want)
    return 1


def told(message: str, want: str) -> int:
    """0 when `message` is AstroPy's `want`; else prints both and gives 1."""
    if message == want:
        return 0
    print(message, "|", want)
    return 1


'''
    main = f'''

def main() -> Raises[None, u.UnitConversionError]:
    wrong = 0
{calls}
    if wrong > 0:
        print(wrong, "wrong")
    else:
        print("done")
'''
    return header + "\n\n\n".join(functions) + main, checks, refusals


def main():
    text, checks, refusals = program()
    for line in text.splitlines():
        assert len(line) <= 100, line
    (HERE / "public.byn").write_text(text)
    print(checks, "checks,", refusals, "refusals")


if __name__ == "__main__":
    main()
