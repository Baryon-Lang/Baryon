"""Write the program that checks `astrobaryon.time`'s other formats against AstroPy (roadmap
4.2.2.3).

Usage, with AstroPy 8.0.3 installed, from this directory:

    python3 record_formats.py .

It writes `formats.byn`: times read back as Unix time, `unix_tai`, GPS time, `cxcsec`, decimal,
Julian and Besselian years, epoch-year text, day-of-year text, FITS text and `datetime` text;
times built from numbers and text in each of those formats, with and without a scale named;
text read with no format named, as AstroPy guesses its format; and the errors AstroPy raises,
with its messages. Inputs come from a fixed seed plus the dates where the formats differ most:
leap seconds, UTC before 1972, the turn of a year and years outside 1 to 9999. Each expected
number is AstroPy's, written as the shortest decimal that reads back as the same `f64`, so every
check asks for AstroPy's bits.
"""

import datetime
import sys
import warnings

import numpy
from astropy.time import Time
from astropy.utils import iers

from record import number, quoted, without_local, wrap

SCALES = ["tai", "tcb", "tcg", "tdb", "tt", "utc"]
"""The scales checked: AstroPy's less UT1, whose table the public checks cover."""

NUMBERS = ["unix", "unix_tai", "gps", "cxcsec", "decimalyear", "jyear", "byear"]
"""The formats that read and write a number."""

TEXTS = ["jyear_str", "byear_str", "yday", "fits"]
"""The formats that read and write text, besides `datetime`."""

HEADER = '''"""`astrobaryon.time`'s other formats against AstroPy 8.0.3 (roadmap 4.2.2.3).

Written by `record_formats.py`, which draws the inputs from a fixed seed and takes each expected
value from AstroPy. Every number must be AstroPy's to the last bit where the maths library is
glibc's, as where the values were recorded; elsewhere TDB and TCB go through `sin` and `cos`
rounded differently, so a value may sit `SLACK` away. A check that fails prints a line; `main`
prints `done` at the end.
"""

from math import fabs
from astrobaryon.time import Time

SAME_LIBM: Final = 1
"""1 where the system's maths library is glibc's, as where the values were recorded; the test
sets it to 0 on other systems."""

SLACK: Final = 1e-14
"""How far a value may sit from AstroPy's under another maths library: this share of the value's
size, or of 1 when the value is smaller (`docs/reference/erfa.md`, Accuracy)."""


def same(got: f64, want: f64, what: str):
    """Checks that `got` is `want` to the last bit, or within `SLACK` of it under another maths
    library."""
    if got == want:
        return
    if SAME_LIBM == 0 and fabs(got - want) <= SLACK * max(fabs(want), 1.0):
        return
    print(f"{what}: want {want} got {got}")


def text(got: str, want: str, what: str):
    """Checks a piece of text."""
    if got != want:
        print(f"{what}: want {want} got {got}")


def time(t: Time, jd1: f64, jd2: f64, scale: str, format: str, what: str):
    """Checks a time's two parts, scale and format."""
    same(t.jd1, jd1, what + " jd1")
    same(t.jd2, jd2, what + " jd2")
    text(t.scale, scale, what + " scale")
    text(t.format, format, what + " format")


def numbers(
    t: Time, unix: f64, unix_tai: f64, gps: f64, cxcsec: f64, decimalyear: f64, jyear: f64,
    byear: f64, what: str,
):
    """Checks `t` read as each format that writes a number."""
    same(t.unix, unix, what + " unix")
    same(t.unix_tai, unix_tai, what + " unix_tai")
    same(t.gps, gps, what + " gps")
    same(t.cxcsec, cxcsec, what + " cxcsec")
    same(t.decimalyear, decimalyear, what + " decimalyear")
    same(t.jyear, jyear, what + " jyear")
    same(t.byear, byear, what + " byear")


def texts(t: Time, jyear_str: str, byear_str: str, yday: str, fits: str, what: str):
    """Checks `t` read as each format that writes text."""
    text(t.jyear_str, jyear_str, what + " jyear_str")
    text(t.byear_str, byear_str, what + " byear_str")
    text(t.yday, yday, what + " yday")
    text(t.fits, fits, what + " fits")


def text_refused(val: str, format: str | None, scale: str | None, message: str):
    """Checks that `Time(val, ...)` raises `ValueError` with `message`."""
    try:
        Time(val, format=format, scale=scale)
        print(f"{val}: no error")
    except ValueError as error:
        text(error.message, message, val)


def number_refused(val: f64, format: str, message: str):
    """Checks that `Time(val, format=format)` raises `ValueError` with `message`."""
    try:
        Time(val, format=format)
        print(f"{val}: no error")
    except ValueError as error:
        text(error.message, message, f"{val}")


def datetime_refused(t: Time, strict: str, message: str):
    """Checks that `t.to_datetime(strict)` raises `ValueError` with `message`."""
    try:
        t.to_datetime(strict)
        print(f"{t.jd1} {t.jd2}: no error")
    except ValueError as error:
        text(error.message, message, "to_datetime")
'''


def built(t):
    """Baryon that builds `t` from its two parts, in its scale, at its precision."""
    return (f"Time({number(t.jd1)}, {number(t.jd2)}, format=\"jd\", scale={quoted(t.scale)}, "
            f"precision={t.precision})")


def checked(t, what):
    """The lines that check `t`, as `built` makes it, read in every new format."""
    values = ", ".join(number(getattr(t, name)) for name in NUMBERS)
    shown = ", ".join(quoted(getattr(t, name)) for name in TEXTS)
    lines = [f"t = {built(t)}",
             f"numbers(t, {values}, {quoted(what)})",
             f"texts(t, {shown}, {quoted(what)})"]
    try:
        lines.append(f"text(t.datetime, {quoted(str(t.datetime))}, {quoted(what + ' datetime')})")
    except ValueError:
        pass
    return lines


def times(t, label):
    """The `Time` `t` in every checked scale, each at a precision of its own."""
    lines = []
    for index, scale in enumerate(SCALES):
        moved = getattr(t, scale)
        moved.precision = (index * 3 + len(label)) % 10
        lines += checked(moved, f"{label} {scale}")
    return lines


def writing(random):
    """Times across the calendar and at the dates where the formats differ most, read back in
    every new format."""
    lines = []
    jds = random.uniform(2378496.5, 2524593.5, 40)  # 1800 to 2200
    for index, jd in enumerate(jds):
        lines += times(Time(jd, random.uniform(-0.5, 0.5), format="jd"), f"random {index}")
    for value in ["1960-06-01 00:00:00", "1970-01-01 00:00:00", "1972-01-01 00:00:00",
                  "1980-01-06 00:00:00", "1998-01-01 00:00:00", "2000-01-01 12:00:00",
                  "2016-12-31 23:59:59.75", "2016-12-31 23:59:60.25", "2017-01-01 00:00:00",
                  "2024-12-31 23:59:59.999", "2024-02-29 12:00:00", "2023-12-31 23:59:59.5"]:
        lines += times(Time(value), value)
    for jd in [1721425.5, 1721424.5, 5373484.5, 5373483.5, 1000000.25, 6000000.75]:
        t = Time(jd, format="jd", scale="tt")
        lines.append(f"t = {built(t)}")
        lines.append(f"text(t.fits, {quoted(t.fits)}, {quoted(f'fits {jd}')})")
    return lines


def reading(random):
    """Times built from a number in each format, with no scale named and with each scale."""
    lines = []
    ranges = {"unix": (-3e9, 7e9), "unix_tai": (-3e9, 7e9), "gps": (-3e9, 7e9),
              "cxcsec": (-3e9, 7e9), "decimalyear": (1800.0, 2200.0),
              "jyear": (1800.0, 2200.0), "byear": (1800.0, 2200.0)}
    for name in NUMBERS:
        low, high = ranges[name]
        values = list(random.uniform(low, high, 8))
        if name in ("decimalyear", "jyear", "byear"):
            values += [2000.0, 1950.0, 2024.0, 2024.999999, 2023.5, 1971.5]
        else:
            values += [0.0, 1e-9, 63072064.184, 630720013.0, 1483228826.5]
        for index, value in enumerate(values):
            second = float(random.uniform(-1.0, 1.0)) if index % 3 == 0 else 0.0
            scale = None if index % 2 == 0 else SCALES[index % len(SCALES)]
            t = Time(value, second, format=name, scale=scale)
            scale_text = "None" if scale is None else quoted(scale)
            lines.append(f"time(Time({number(value)}, {number(second)}, format={quoted(name)}, "
                         f"scale={scale_text}), {number(t.jd1)}, {number(t.jd2)}, "
                         f"{quoted(t.scale)}, {quoted(name)}, {quoted(f'{name} {value}')})")
    return lines


def text_lines(value, format, scale):
    """The line that builds a `Time` from `value` and checks it against AstroPy's."""
    t = Time(value, format=format, scale=scale)
    format_text = "None" if format is None else quoted(format)
    scale_text = "None" if scale is None else quoted(scale)
    return (f"time(Time({quoted(value)}, format={format_text}, scale={scale_text}), "
            f"{number(t.jd1)}, {number(t.jd2)}, {quoted(t.scale)}, {quoted(t.format)}, "
            f"{quoted(value)})")


def parsing(random):
    """Times built from text in each text format, named and guessed."""
    lines = []
    samples = []
    for jd in random.uniform(2378496.5, 2524593.5, 12):
        t = Time(jd, format="jd")
        t.precision = int(random.integers(0, 10))
        samples += [t.yday, t.fits, t.jyear_str, t.byear_str]
    samples += ["2000:001", "2000:001:12:30", "2000:366:23:59:59.5", "2016:366:23:59:60.5",
                "2001:1:2:3:4.5", "2001:032:01:02:03Z", "2001:365:1:2:3", "2001:366",
                "2000:060:00:00:00.",
                "2000-01-01", "2000-01-01T12:30:15", "2000-01-01T12:30:15.", "+12000-01-01",
                "-04713-11-24T12:00:00", "+00010-03-04T05:06:07.890123456", "J2000", "j1999.5",
                "B1950.0", "b1900", "J2000.123456789", "B1875.5e0"]
    for value in samples:
        lines.append(text_lines(value, None, None))
    for value in ["2000-01-01T00:00:00(TT)", "2000-01-01(UTC)", "2000-01-01T00:00:00(TDT)",
                  "2000-01-01T00:00:00(IAT)", "2000-01-01T00:00:00(ET(TAI))",
                  "2000-01-01T00:00:00.5(TCB)"]:
        lines.append(text_lines(value, "fits", None))
    lines.append(text_lines("2000-01-01T00:00:00(TT)", "fits", "tt"))
    for scale in SCALES:
        lines.append(text_lines("2010:200:10:20:30.25", "yday", scale))
        lines.append(text_lines("2010-07-19T10:20:30.25", "fits", scale))
        lines.append(text_lines("J2010.5", "jyear_str", scale))
        lines.append(text_lines("B2010.5", "byear_str", scale))
    moments = [datetime.datetime(2000, 1, 1), datetime.datetime(2024, 4, 5, 12, 34, 56, 789000),
               datetime.datetime(1969, 7, 20, 20, 17, 40, 1), datetime.datetime(9999, 12, 31)]
    for moment in moments:
        for scale in [None, "tt"]:
            t = Time(moment, scale=scale)
            scale_text = "None" if scale is None else quoted(scale)
            for shown in [str(moment), moment.isoformat()]:
                lines.append(f"time(Time({quoted(shown)}, format=\"datetime\", "
                             f"scale={scale_text}), {number(t.jd1)}, {number(t.jd2)}, "
                             f"{quoted(t.scale)}, \"datetime\", {quoted(shown)})")
    return lines


def refused():
    """The errors AstroPy raises for values the formats cannot read, with its messages."""
    lines = []
    for value, format, scale in [
        ("junk", None, None), ("2000:367", "yday", None),
        ("2000:001:12", "yday", None), ("2000:001Z", "yday", "tt"), ("2000-01-01T12", "fits", None),
        ("2000-01-01T12:00:00.5junk", "fits", None), ("2000-01-01T00:00:00(XX)", "fits", None),
        ("2000-01-01T00:00:00(TT)", "fits", "utc"), ("X2000", "jyear_str", None),
        ("J2000", "byear_str", None), ("Jabc", "jyear_str", None), ("", "jyear_str", None),
        ("2000-13-01", "fits", None), ("2000:000", "yday", None), ("abc", "nonsense", None),
    ]:
        try:
            with warnings.catch_warnings():
                warnings.simplefilter("ignore")
                Time(value, format=format, scale=scale)
            raise AssertionError(value)
        except ValueError as error:
            message = without_local(str(error))
        if format == "nonsense":  # AstroPy also lists formats this module does not read
            message = message[: message.index("[")] + (
                "['byear', 'byear_str', 'cxcsec', 'datetime', 'decimalyear', 'fits', 'gps', "
                "'iso', 'isot', 'jd', 'jyear', 'jyear_str', 'mjd', 'unix', 'unix_tai', 'yday']")
        format_text = "None" if format is None else quoted(format)
        scale_text = "None" if scale is None else quoted(scale)
        lines.append(f"text_refused({quoted(value)}, {format_text}, {scale_text}, "
                     f"{quoted(message)})")
    for value, format in [(1.0, "yday"), (1.0, "fits"), (1.0, "jyear_str"),
                          (float("nan"), "unix"), (float("inf"), "decimalyear")]:
        try:
            Time(value, format=format)
            raise AssertionError(value)
        except (ValueError, TypeError) as error:
            message = str(error)
        shown = 'float("inf")' if value == float("inf") else number(value)
        lines.append(f"number_refused({shown}, {quoted(format)}, {quoted(message)})")
    for strict in ["raise", "loud"]:
        t = Time("2016-12-31 23:59:60.5")
        try:
            t.to_datetime(leap_second_strict=strict)
            raise AssertionError(strict)
        except ValueError as error:
            message = str(error)
        lines.append(f"datetime_refused(Time(\"2016-12-31 23:59:60.5\"), {quoted(strict)}, "
                     f"{quoted(message)})")
    for strict in ["warn", "silent"]:
        with warnings.catch_warnings():
            warnings.simplefilter("ignore")
            shown = str(Time("2016-12-31 23:59:60.5").to_datetime(leap_second_strict=strict))
        lines.append(f"text(Time(\"2016-12-31 23:59:60.5\").to_datetime({quoted(strict)}), "
                     f"{quoted(shown)}, {quoted('leap ' + strict)})")
    return lines


def main():
    """Writes `formats.byn` into the directory named on the command line."""
    iers.conf.auto_download = False
    warnings.simplefilter("ignore")
    random = numpy.random.default_rng(20261220)
    lines = writing(random) + reading(random) + parsing(random) + refused()
    body = "\n".join(wrap(line) for line in lines)
    with open(f"{sys.argv[1]}/formats.byn", "w") as file:
        file.write(HEADER + "\n\ndef main() -> Raises[None, ValueError]:\n" + body
                   + '\n    print("done")\n')


if __name__ == "__main__":
    main()
