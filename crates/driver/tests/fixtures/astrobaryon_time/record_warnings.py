"""Writes `warnings.byn`: every kind of `Time` operation that AstroPy warns for, done so that it
warns, with the `ErfaWarning`s AstroPy 8.0.3 gives for the same operation (roadmap 1.7.26).

Run it here with `python3 record_warnings.py`."""

import warnings

from astropy.time import Time

# What each program function builds first: two dates past ERFA's leap seconds and one before.
DATES = "[2466154.5, 2466155.5, 2450000.5]"

SCALES = [
    ("utc", ["tai", "tt", "tdb", "tcg", "tcb"]),
    ("tdb", ["utc", "tt", "tai", "tcb"]),
    ("tcb", ["utc"]),
]
FORMATS = [
    "iso", "isot", "yday", "fits", "datetime", "decimalyear", "jyear", "byear", "unix",
    "unix_tai", "gps", "cxcsec", "jyear_str", "mjd",
]

# Each `Time` built from input that warns, as the program writes it. AstroPy takes a list where
# the program takes an `Array`.
BUILT = [
    'Time(Array([2040.5, 2041.5, 2000.5]), format="decimalyear", scale="utc")',
    'Time(2040.5, format="decimalyear", scale="utc")',
    'Time(Array([2040.5]), format="decimalyear", scale="tt")',
    'Time(Array([2.3e9, 2.4e9]), format="unix_tai", scale="utc")',
    'Time(2.3e9, format="gps", scale="utc")',
    'Time(Array([2040.5]), format="jyear", scale="utc")',
    'Time(["2040-01-01", "2041-01-01", "2020-01-01"])',
    'Time(["2040:001", "2041:001"])',
    'Time(["2040-01-01T00:00:00", "2041-01-01T00:00:00"], format="fits")',
    'Time("2040-01-01T00:00:00")',
    'Time("2010-01-01 23:59:60.5")',
    'Time("2040-01-01 23:59:60.5")',
]

HEADER = '''"""The warnings of `astrobaryon.time` against AstroPy 8.0.3 (roadmap 1.7.26), written by
`record_warnings.py`. Prints each operation whose warnings differ, then `done`.

AstroPy can call one `erfa` routine more than once for an operation and repeats its warning,
which Python then shows once; here each warning comes once."""

import warnings

from astrobaryon.time import Time
from erfa import ErfaWarning


def check(name: str, log: list[warnings.WarningMessage], expected: list[str]):
    """Prints `name` unless `log` holds the `ErfaWarning`s `expected`, in any order."""
    same = len(log) == len(expected)
    for warning in log:
        same = same and warning.message in expected
        same = same and warnings.is_category(warning.category, ErfaWarning)
    if not same:
        print(name)


'''


def recorded(operation: str) -> list[str]:
    """The different texts AstroPy warns with for `operation`."""
    names = {}
    for scale, _ in SCALES:
        names[scale] = Time(eval(DATES), format="jd", scale=scale)
    names["one"] = Time(2466154.5, format="jd", scale="utc")
    with warnings.catch_warnings(record=True) as log:
        warnings.simplefilter("always")
        eval(operation.replace("Array(", "("), globals(), names)
    return sorted({str(warning.message) for warning in log})


def main():
    """Writes the program."""
    operations = [f"{scale}.{to}" for scale, targets in SCALES for to in targets]
    operations += [f"one.{to}" for to in SCALES[0][1]]
    operations += [f"{name}.{to}" for name in ("utc", "one") for to in FORMATS]
    text = HEADER + "def main():\n    try:\n"
    for scale, _ in SCALES:
        text += f'        {scale} = Time(Array({DATES}), format="jd", scale="{scale}")\n'
    text += '        one = Time(2466154.5, format="jd", scale="utc")\n'
    for index, operation in enumerate(operations + BUILT):
        expected = "".join(f"            '{line}',\n" for line in recorded(operation))
        expected = f"[\n{expected}        ]" if expected else "[]"
        text += "        with warnings.catch_warnings(record=True) as log:\n"
        text += '            warnings.simplefilter("always")\n'
        text += f"            made{index} = {operation}\n"
        name = operation.replace('"', "'")
        gap = "\n            " if len(name) > 60 else " "
        text += f'        check({gap.strip(" ")}"{name}",{gap}log.records(), {expected})\n'
    text += "    except ValueError as error:\n        print(error.message)\n"
    text += '    print("done")\n'
    with open("warnings.byn", "w", encoding="utf-8") as file:
        file.write(text)


if __name__ == "__main__":
    main()
