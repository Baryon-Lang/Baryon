"""Writes `warnings.byn`: every `erfa` routine that `pyerfa` warns for, called so that it warns,
with the `ErfaWarning`s `pyerfa` 2.0.1.5 gives for the same call (roadmap 1.7.26).

Run it here with `python3 record_warnings.py`."""

import textwrap
import warnings

import erfa

# An observer: dut1, elong, phi, height, xp, yp, pressure, temperature, humidity, wavelength.
SITE = "0.1, -0.5, -1.2, 2738.0, 2.4e-7, 1.8e-6, 731.0, 12.8, 0.59, 0.55"

# Each call: the routine and its arguments, as both languages write them. The last few give no
# warning, though a routine they call inside finds something: ERFA drops that status.
CALLS = [
    ("cal2jd", "2003, 2, 30"),
    ("dat", "1950, 1, 1, 0.0"),
    ("dat", "2040, 1, 1, 0.0"),
    ("d2dtf", '"UTC", 3, 2470000.5, 0.25'),
    ("dtf2d", '"UTC", 2040, 1, 1, 0, 0, 1.0'),
    ("dtf2d", '"UTC", 2010, 1, 1, 23, 59, 60.5'),
    ("dtf2d", '"UTC", 2040, 1, 1, 23, 59, 60.5'),
    ("utctai", "2470000.5, 0.25"),
    ("taiutc", "2470000.5, 0.25"),
    ("utcut1", "2470000.5, 0.25, 0.1"),
    ("ut1utc", "2470000.5, 0.25, 0.1"),
    ("jdcalf", "12, 2450000.5, 0.25"),
    ("plan94", "2000000.5, 0.0, 3"),
    ("epv00", "2400000.5, 0.0"),
    ("af2a", '"-", 400, 13, 27.2'),
    ("af2a", '"-", 40, 70, 27.2'),
    ("af2a", '"-", 40, 13, 67.2'),
    ("tf2a", '"+", 24, 13, 27.2'),
    ("tf2a", '"+", 4, 63, 27.2'),
    ("tf2a", '"+", 4, 13, 67.2'),
    ("tf2d", '"+", 24, 13, 27.2'),
    ("tf2d", '"+", 4, 63, 27.2'),
    ("tf2d", '"+", 4, 13, 67.2'),
    ("tpxes", "1.3, 1.55, 2.3, -0.0208"),
    ("tpxes", "1.3, 0.5, 1.3, 2.0707963267948966"),
    ("tpxes", "1.3, 0.5, 1.3, 2.0707968"),
    ("tpxes", "1.3, 0.5, 4.3, -0.5"),
    ("starpv", "0.01, -1.0, 1e-5, 1e-6, 0.0, 10.0"),
    ("starpv", "0.01, -1.0, 1e-5, 1e-6, 1e-6, 10.0"),
    ("starpv", "0.01, -1.0, 1e-5, 1e-6, 0.0, 200000.0"),
    ("starpv", "0.01, -1.0, 1e-9, 1e-9, 0.7, 200000.0"),
    ("starpm", "0.01, -1.0, 1e-9, 1e-9, 0.0, 10.0, 2400000.5, 50083.0, 2400000.5, 53736.0"),
    ("starpm", "0.01, -1.0, 1e-9, 1e-9, 0.7, 200000.0, 2400000.5, 50083.0, 2400000.5, 53736.0"),
    ("pmsafe", "0.01, -1.0, 1e-9, 1e-9, 0.7, 200000.0, 2400000.5, 50083.0, 2400000.5, 53736.0"),
    ("pmsafe", "0.01, -1.0, 1e-9, 1e-9, 0.0, 10.0, 2400000.5, 50083.0, 2400000.5, 53736.0"),
    ("apco13", f"2470000.5, 0.25, {SITE}"),
    ("apio13", f"2470000.5, 0.25, {SITE}"),
    ("atco13", f"1.0, 0.5, 1e-6, 1e-6, 0.1, 5.0, 2470000.5, 0.25, {SITE}"),
    ("atio13", f"1.0, 0.5, 2470000.5, 0.25, {SITE}"),
    ("atoc13", f'"R", 1.0, 0.5, 2470000.5, 0.25, {SITE}'),
    ("atoi13", f'"R", 1.0, 0.5, 2470000.5, 0.25, {SITE}'),
    ("fk52h", "1.7, -0.29, -1.9e-7, -5.8e-6, 0.0, -7.6"),
    ("apci13", "2400000.5, 0.0"),
    ("apcg13", "2400000.5, 0.0"),
    ("utctai", "2455000.5, 0.25"),
    ("dat", "2017, 1, 1, 0.0"),
]

HEADER = '''"""The warnings of `erfa`'s routines against `pyerfa` 2.0.1.5 (roadmap 1.7.26), written by
`record_warnings.py`. Prints each routine whose warnings differ, then `done`."""

import warnings

from erfa import ErfaError, ErfaWarning
'''

CHECK = '''

def check(name: str, log: list[warnings.WarningMessage], expected: list[str]):
    """Prints `name` unless `log` holds the `ErfaWarning`s `expected` and nothing else."""
    same = len(log) == len(expected)
    for index in range(min(len(log), len(expected))):
        same = same and log[index].message == expected[index]
        same = same and warnings.is_category(log[index].category, ErfaWarning)
    if not same:
        print(name)


def main() -> Raises[None, ErfaError]:
'''


def recorded(name: str, arguments: str) -> list[str]:
    """The texts `pyerfa` warns with when its routine `name` is called with `arguments`."""
    values = eval(f"({arguments})")
    if name == "cal2jd":
        # `pyerfa` 2.0.1.5 fails on a bad day given as numbers, not arrays.
        values = [[value] for value in values]
    elif name in ("atoc13", "atoi13"):
        values = (values[0].encode(), *values[1:])
    with warnings.catch_warnings(record=True) as log:
        warnings.simplefilter("always")
        getattr(erfa, name)(*values)
    return [str(warning.message) for warning in log]


def main():
    """Writes the program."""
    text = HEADER
    names = ", ".join(sorted({name for name, _ in CALLS}))
    text += f"from erfa import (\n{textwrap.indent(textwrap.fill(names, 90), '    ')},\n)\n"
    text += CHECK
    for index, (name, arguments) in enumerate(CALLS):
        call = f"{name}({arguments})"
        if len(call) > 80:
            head, tail = arguments.split(f", {SITE}")[0], SITE
            inner = f"{head},\n            {tail}" if SITE in arguments else arguments
            call = f"{name}(\n            {inner},\n        )"
        text += "    with warnings.catch_warnings(record=True) as log:\n"
        text += '        warnings.simplefilter("always")\n'
        text += f"        {call}\n"
        expected = ", ".join(f"'{line}'" for line in recorded(name, arguments))
        line = f'    check("{index} {name}", log.records(), [{expected}])\n'
        if len(line) > 100:
            line = f'    check("{index} {name}", log.records(), [\n        {expected},\n    ])\n'
        text += line
    text += '    print("done")\n'
    with open("warnings.byn", "w", encoding="utf-8") as file:
        file.write(text)


if __name__ == "__main__":
    main()
