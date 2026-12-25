"""Write the program that checks `astrobaryon.time`'s `Time` and `TimeDelta` against AstroPy
(roadmap 4.2.2.2).

Usage, with AstroPy 8.0.2 installed, from this directory:

    python3 record_public.py .

It writes `public.byn`: times built from ISO and ISOT text and from JD and MJD numbers, read back
in every format, changed to every scale, moved by intervals of every scale and format, taken
from one another and compared; intervals added, subtracted, negated, scaled and changed in
scale; and the errors AstroPy raises, with its messages. Inputs come from a fixed seed, and
each expected number is AstroPy's, written as the shortest decimal that reads back as the same
`f64`, so every check asks for AstroPy's bits.
"""

import os
import sys

import astropy_iers_data
import astropy.units as u
import numpy
from astropy.time import Time, TimeDelta
from astropy.utils import iers

from record import number, quoted, without_local, wrap

SCALES = ["tai", "tcb", "tcg", "tdb", "tt", "utc"]
"""The scales `astrobaryon.time` has: AstroPy's, less UT1, which waits for row 4.2.2.1."""

ALLOWED = (
    "['byear', 'byear_str', 'cxcsec', 'datetime', 'decimalyear', 'fits', 'galexsec', 'gps', "
    "'iso', 'isot', 'jd', 'jyear', 'jyear_str', 'mjd', 'plot_date', 'stardate', "
    "'unix', 'unix_tai', 'yday']"
)
"""The formats `Time` reads, as its error for another lists them (roadmap 4.2.2.3)."""

DELTA_SCALES = [None, "tai", "tcb", "tcg", "tdb", "tt"]
"""The scales an interval may have, `None` first."""

HEADER = '''"""`astrobaryon.time`'s `Time` and `TimeDelta` against AstroPy 8.0.2 (roadmap 4.2.2.2).

Written by `record_public.py`, which draws the inputs from a fixed seed and takes each expected
value from AstroPy. Every number must be AstroPy's to the last bit: a check that fails prints a
line; `main` prints `done` at the end.
"""

from astrobaryon import units as u
from astrobaryon.time import Time, TimeDelta
from astrobaryon.utils.iers import IERS_A, IERSRangeError


def same(got: f64, want: f64, what: str):
    """Checks that `got` is `want` to the last bit."""
    if got != want:
        print(f"{what}: want {want} got {got}")


def text(got: str, want: str, what: str):
    """Checks a piece of text."""
    if got != want:
        print(f"{what}: want {want} got {got}")


def truth(got: bool, want: bool, what: str):
    """Checks a comparison's answer."""
    if got != want:
        print(f"{what}: want {want} got {got}")


def time(t: Time, jd1: f64, jd2: f64, scale: str, format: str, what: str):
    """Checks a time's two parts, scale and format."""
    same(t.jd1, jd1, what + " jd1")
    same(t.jd2, jd2, what + " jd2")
    text(t.scale, scale, what + " scale")
    text(t.format, format, what + " format")


def delta(d: TimeDelta, jd1: f64, jd2: f64, scale: str, format: str, what: str):
    """Checks an interval's two parts, scale (`"None"` for none) and format."""
    same(d.jd1, jd1, what + " jd1")
    same(d.jd2, jd2, what + " jd2")
    shown = "None"
    scale_name = d.scale
    if scale_name is not None:
        shown = scale_name
    text(shown, scale, what + " scale")
    text(d.format, format, what + " format")


def joined(got: TimeDelta, jd1: f64, jd2: f64, scale: str, format: str, what: str):
    """Checks `delta` on a sum or difference of intervals that AstroPy accepts."""
    delta(got, jd1, jd2, scale, format, what)


def text_refused(val: str, format: str | None, scale: str, precision: int, message: str):
    """Checks that `Time(val, ...)` raises `ValueError` with `message`."""
    try:
        Time(val, format=format, scale=scale, precision=precision)
        print(f"{val}: no error")
    except ValueError as error:
        text(error.message, message, val)


def number_refused(val: f64, format: str | None, scale: str, message: str):
    """Checks that `Time(val, ...)` raises `ValueError` with `message`."""
    try:
        Time(val, format=format, scale=scale)
        print(f"{val}: no error")
    except ValueError as error:
        text(error.message, message, f"{val}")


def delta_refused(val: f64, format: str | None, scale: str | None, message: str):
    """Checks that `TimeDelta(val, ...)` raises `ValueError` with `message`."""
    try:
        TimeDelta(val, format=format, scale=scale)
        print(f"{val}: no error")
    except ValueError as error:
        text(error.message, message, f"{val}")


def sum_refused(a: TimeDelta, b: TimeDelta, message: str):
    """Checks that `a + b` raises `ValueError` with `message`."""
    try:
        kept = a + b
        print(f"sum: no error, {kept.jd}")
    except ValueError as error:
        text(error.message, message, "sum")


def range_refused(t: Time, table: IERS_A):
    """Checks that `t.to_scale("ut1", table)` raises `IERSRangeError` for a time past the
    table's end, with the Earth orientation module's message."""
    try:
        t.to_scale("ut1", table)
        print(f"{t.jd1} {t.jd2}: no error")
    except IERSRangeError as error:
        if not error.message.startswith("the time MJD "):
            print(f"range: {error.message}")
    except ValueError as error:
        print(f"range: {error.message}")
'''


def scale_text(scale):
    """`scale=` as a Baryon keyword argument, `None` included."""
    return "None" if scale is None else quoted(scale)


def built(t):
    """The Baryon call that builds the AstroPy time `t` from its two parts."""
    return f"Time({number(t.jd1)}, {number(t.jd2)}, format=\"jd\", scale={quoted(t.scale)})"


def interval(value, name, scale):
    """An AstroPy interval of `value` in format `name` and `scale`, with the Baryon call that
    builds the same one from the same input."""
    d = TimeDelta(value, format=name, scale=scale)
    d.baryon = (f"TimeDelta({number(value)}, format={quoted(name)}, "
                f"scale={scale_text(scale)})")
    return d


def built_delta(d):
    """The Baryon call that builds the AstroPy interval `d` from its input."""
    return d.baryon


def checked(call, t, what):
    """A line checking the Baryon expression `call` against the AstroPy time `t`."""
    return (f"time({call}, {number(t.jd1)}, {number(t.jd2)}, {quoted(t.scale)}, "
            f"{quoted(t.format)}, {quoted(what)})")


def checked_delta(call, d, what):
    """A line checking the Baryon expression `call` against the AstroPy interval `d`."""
    return (f"delta({call}, {number(d.jd1)}, {number(d.jd2)}, {quoted(str(d.scale))}, "
            f"{quoted(d.format)}, {quoted(what)})")


def building(random):
    """Times read from text and numbers, and read back in every format."""
    lines = []
    for i in range(24):
        scale = SCALES[i % len(SCALES)]
        mjd = random.uniform(41500.0, 62000.0)
        isot = i % 2 == 1
        precision = int(random.integers(0, 10))
        shown = Time(mjd, format="mjd", scale=scale, precision=precision).isot
        if not isot:
            shown = shown.replace("T", " ")
        t = Time(shown, scale=scale, precision=precision)
        call = f"Time({quoted(shown)}, scale={quoted(scale)}, precision={precision})"
        lines.append(checked(call, t, f"text {i}"))
        lines.append(f"text({call}.iso, {quoted(t.iso)}, \"iso {i}\")")
        lines.append(f"text({call}.isot, {quoted(t.isot)}, \"isot {i}\")")
        lines.append(f"same({call}.jd, {number(t.jd)}, \"jd {i}\")")
        lines.append(f"same({call}.mjd, {number(t.mjd)}, \"mjd {i}\")")
    for i in range(12):
        scale = SCALES[i % len(SCALES)]
        first = random.uniform(2440000.0, 2470000.0)
        second = random.uniform(-1.0, 1.0)
        name = "mjd" if i % 2 else "jd"
        if name == "mjd":
            first -= 2400000.5
        t = Time(first, second, format=name, scale=scale)
        call = (
            f"Time({number(first)}, {number(second)}, "
            + f"format={quoted(name)}, scale={quoted(scale)})"
        )
        lines.append(checked(call, t, f"number {i}"))
        lines.append(f"text({call}.isot, {quoted(t.isot)}, \"number isot {i}\")")
    return lines


def converting(random):
    """Every scale to every other, from fresh times."""
    lines = []
    utc = Time(random.uniform(41500.0, 62000.0, 12), format="mjd", scale="utc")
    for i in range(len(utc)):
        source = SCALES[i % len(SCALES)]
        start = getattr(utc[i], source)
        start = Time(start.jd1, start.jd2, format="jd", scale=source)
        for target in SCALES:
            fresh = Time(start.jd1, start.jd2, format="jd", scale=source)
            lines.append(checked(f"{built(start)}.{target}", getattr(fresh, target),
                                 f"{source} to {target} {i}"))
    return lines


def moving(random):
    """Times moved by intervals of every scale and format, and taken from one another."""
    lines = []
    utc = Time(random.uniform(41500.0, 62000.0, 36), format="mjd", scale="utc")
    for i in range(len(utc)):
        scale = SCALES[i % len(SCALES)]
        start = getattr(utc[i], scale)
        start = Time(start.jd1, start.jd2, format="jd", scale=scale)
        dscale = DELTA_SCALES[(i // len(SCALES)) % len(DELTA_SCALES)]
        days = random.uniform(-400.0, 400.0)
        d = interval(days, "jd", dscale)
        if i % 3 == 0:
            d = interval(days * 86400.0, "sec", dscale)
        fresh = Time(start.jd1, start.jd2, format="jd", scale=scale)
        lines.append(checked(f"{built(start)} + {built_delta(d)}", fresh + d, f"plus {i}"))
        fresh = Time(start.jd1, start.jd2, format="jd", scale=scale)
        lines.append(checked(f"{built(start)} - {built_delta(d)}", fresh - d, f"minus {i}"))
        fresh = Time(start.jd1, start.jd2, format="jd", scale=scale)
        lines.append(checked(f"{built_delta(d)} + {built(start)}", d + fresh, f"delta plus {i}"))
        other_scale = SCALES[(i * 5 + 1) % len(SCALES)]
        other = getattr(utc[(i + 7) % len(utc)], other_scale)
        other = Time(other.jd1, other.jd2, format="jd", scale=other_scale)
        fresh = Time(start.jd1, start.jd2, format="jd", scale=scale)
        lines.append(checked_delta(f"{built(start)} - {built(other)}", fresh - other,
                                   f"difference {i}"))
        for name in ["<", "<=", ">", ">=", "==", "!="]:
            fresh = Time(start.jd1, start.jd2, format="jd", scale=scale)
            want = eval(f"fresh {name} other")
            lines.append(f"truth({built(start)} {name} {built(other)}, {bool(want)}, "
                         f"\"compare {name} {i}\")")
    return lines


def intervals(random):
    """Intervals added, subtracted, negated, scaled, divided and changed in scale."""
    lines = []
    for i in range(30):
        a_scale = DELTA_SCALES[i % len(DELTA_SCALES)]
        group = {None: DELTA_SCALES, "tai": [None, "tai", "tt", "tcg"],
                 "tt": [None, "tai", "tt", "tcg"], "tcg": [None, "tai", "tt", "tcg"],
                 "tdb": [None, "tdb", "tcb"], "tcb": [None, "tdb", "tcb"]}[a_scale]
        b_scale = group[(i // len(DELTA_SCALES)) % len(group)]
        if i % 2:
            a = interval(random.uniform(-50.0, 50.0), "jd", a_scale)
        else:
            a = interval(random.uniform(-4e6, 4e6), "sec", a_scale)
        b = interval(random.uniform(-50.0, 50.0), "jd", b_scale)
        lines.append(checked_delta(f"{built_delta(a)} + {built_delta(b)}", a + b,
                                   f"sum {i}").replace("delta(", "joined(", 1))
        lines.append(checked_delta(f"{built_delta(a)} - {built_delta(b)}", a - b,
                                   f"less {i}").replace("delta(", "joined(", 1))
        lines.append(checked_delta(f"-{built_delta(a)}", -a, f"negated {i}"))
        factor = random.uniform(-10.0, 10.0)
        lines.append(checked_delta(f"{built_delta(a)} * {number(factor)}", a * factor,
                                   f"times {i}"))
        lines.append(checked_delta(f"{number(factor)} * {built_delta(a)}", factor * a,
                                   f"times left {i}"))
        lines.append(checked_delta(f"{built_delta(a)} / {number(factor)}", a / factor,
                                   f"over {i}"))
        lines.append(f"same({built_delta(a)}.value, {number(a.value)}, \"value {i}\")")
        lines.append(f"same({built_delta(a)}.sec, {number(a.sec)}, \"sec {i}\")")
        lines.append(f"same({built_delta(a)}.jd, {number(a.jd)}, \"jd {i}\")")
        if a_scale is not None:
            for target in {"tai": ["tt", "tcg"], "tt": ["tai", "tcg"], "tcg": ["tai", "tt"],
                           "tdb": ["tcb"], "tcb": ["tdb"]}[a_scale]:
                lines.append(checked_delta(f"{built_delta(a)}.{target}", getattr(a, target),
                                           f"{a_scale} to {target} {i}"))
        for name in ["<", "==", ">="]:
            want = eval(f"a {name} b")
            lines.append(f"truth({built_delta(a)} {name} {built_delta(b)}, {bool(want)}, "
                         f"\"delta compare {name} {i}\")")
    return lines


def refused():
    """Inputs AstroPy refuses, with the message it gives, where the module gives the same."""
    lines = []
    cases = [("2020-01-01", None, "xyz", 3), ("2020-01-01", "abc", "utc", 3),
             ("2020-01-01", None, "utc", 12), ("2020-01-01T00:00", "iso", "utc", 3),
             ("2020-13-01", "iso", "utc", 3), ("2020-01-01 25:00:00", "iso", "utc", 3)]
    for value, name, scale, precision in cases:
        try:
            Time(value, format=name, scale=scale, precision=precision)
            raise AssertionError(value)
        except Exception as error:  # AstroPy's ScaleValueError is not a ValueError
            message = without_local(str(error))
        if name is None and precision == 12:
            message = "precision attribute must be an int between 0 and 9"
        if name == "abc":  # AstroPy also lists formats this module does not read
            message = f"Format 'abc' is not one of the allowed formats {ALLOWED}"
        lines.append(f"text_refused({quoted(value)}, {scale_text(name)}, {quoted(scale)}, "
                     f"{precision}, {quoted(message)})")
    try:
        Time(1.0, format="iso")
    except ValueError as error:
        lines.append(f"number_refused(1.0, \"iso\", \"utc\", {quoted(str(error))})")
    for value, name, scale in [(1.0, "mjd", None), (1.0, "jd", "utc")]:
        try:
            TimeDelta(value, format=name, scale=scale)
        except Exception as error:  # AstroPy's ScaleValueError is not a ValueError
            message = without_local(str(error))
        if name == "mjd":
            message = "Format 'mjd' is not one of the allowed formats ['jd', 'sec']"
        lines.append(f"delta_refused({number(value)}, {quoted(name)}, {scale_text(scale)}, "
                     f"{quoted(message)})")
    a = interval(1.0, "jd", "tt")
    b = interval(1.0, "jd", "tdb")
    try:
        a + b
    except TypeError as error:
        lines.append(f"sum_refused({built_delta(a)}, {built_delta(b)}, {quoted(str(error))})")
    return lines


def with_ut1(random):
    """UT1: every scale to and from it, by the property and by `to_scale` with a table read
    once, times in UT1 moved and compared, intervals in UT1, and a time past the table's end.
    The table is the release's, `astropy-iers-data`'s `finals2000A.all`, read by both."""
    lines = ["table = IERS_A.open()"]
    scales = SCALES + ["ut1"]
    utc = Time(random.uniform(41700.0, 61700.0, 14), format="mjd", scale="utc")
    for i in range(len(utc)):
        source = scales[i % len(scales)]
        start = getattr(utc[i], source)
        start = Time(start.jd1, start.jd2, format="jd", scale=source)
        for target in scales:
            if source != "ut1" and target != "ut1":
                continue
            fresh = Time(start.jd1, start.jd2, format="jd", scale=source)
            want = getattr(fresh, target)
            lines.append(checked(f"{built(start)}.{target}", want, f"{source} to {target} {i}"))
            lines.append(checked(f"{built(start)}.to_scale({quoted(target)}, table)", want,
                                 f"{source} to {target} with table {i}"))
    ut1 = Time(utc.ut1.jd1, utc.ut1.jd2, format="jd", scale="ut1")
    for i in range(len(ut1)):
        start = Time(ut1[i].jd1, ut1[i].jd2, format="jd", scale="ut1")
        d = interval(random.uniform(-400.0, 400.0), "jd", [None, "ut1", "tai"][i % 3])
        fresh = Time(start.jd1, start.jd2, format="jd", scale="ut1")
        lines.append(checked(f"{built(start)} + {built_delta(d)}", fresh + d, f"ut1 plus {i}"))
        other = Time(utc[(i + 3) % len(utc)].jd1, utc[(i + 3) % len(utc)].jd2, format="jd",
                     scale="utc")
        fresh = Time(start.jd1, start.jd2, format="jd", scale="ut1")
        lines.append(checked_delta(f"{built(start)} - {built(other)}", fresh - other,
                                   f"ut1 difference {i}"))
        fresh = Time(start.jd1, start.jd2, format="jd", scale="ut1")
        lines.append(f"truth({built(start)} < {built(other)}, {bool(fresh < other)}, "
                     f"\"ut1 compare {i}\")")
    a = interval(1.5, "jd", "ut1")
    for b in [interval(0.25, "jd", "ut1"), interval(0.25, "jd", None)]:
        lines.append(checked_delta(f"{built_delta(a)} + {built_delta(b)}", a + b,
                                   f"ut1 sum {b.scale}"))
    b = interval(1.0, "jd", "tai")
    try:
        a + b
    except TypeError as error:
        lines.append(f"sum_refused({built_delta(a)}, {built_delta(b)}, {quoted(str(error))})")
    lines.append('range_refused(Time(2470000.5, format="jd", scale="utc"), table)')
    return lines


def quantities(random):
    """Intervals built from quantities of time, read back as quantities, and times moved by
    quantities. A quantity reaches `TimeDelta` as seconds (`Quantity[u.s]`), so the checks
    take what that converts exactly: any number of seconds, and whole numbers of minutes,
    hours, days, weeks and years. AstroPy splits other values in their own unit, so there
    the last bits of `jd2` may differ (see the reference page's Accuracy)."""
    lines = []
    cases = [("s", random.uniform(-1e6, 1e6)), ("s", random.uniform(-10.0, 10.0))]
    for name in ["min", "h", "d", "wk", "yr"]:
        cases.append((name, float(random.integers(-5000, 5000))))
    utc = Time(random.uniform(41700.0, 61700.0, len(cases)), format="mjd", scale="utc")
    for i, (name, value) in enumerate(cases):
        q = value * getattr(u, name)
        d = TimeDelta(q)
        call = f"TimeDelta({number(value)} * u.{name})"
        lines.append(checked_delta(call, d, f"from {name} {value}"))
        lines.append(f"same({call}.quantity.to_value(u.s), {number(d.to_value(u.s))}, "
                     f"\"to s {name}\")")
        if abs(q.to_value(u.day)) > 20000.0:
            continue
        start = Time(utc[i].jd1, utc[i].jd2, format="jd", scale="utc")
        lines.append(checked(f"{built(start)} + {number(value)} * u.{name}", start + q,
                             f"plus {name}"))
        start = Time(utc[i].jd1, utc[i].jd2, format="jd", scale="utc")
        lines.append(checked(f"{built(start)} - {number(value)} * u.{name}", start - q,
                             f"minus {name}"))
    return lines


def main():
    """Writes `public.byn` into the directory named on the command line."""
    iers.conf.auto_download = False
    iers.conf.auto_max_age = None
    finals = os.path.join(os.path.dirname(astropy_iers_data.__file__), "data",
                          "finals2000A.all")
    iers.earth_orientation_table.set(iers.IERS_A.open(finals))
    random = numpy.random.default_rng(20261212)
    lines = building(random) + converting(random) + moving(random) + intervals(random)
    lines += refused() + with_ut1(random) + quantities(random)
    body = "\n".join(wrap(line) for line in lines)
    with open(f"{sys.argv[1]}/public.byn", "w") as file:
        main = "\n\ndef main() -> Raises[None, OSError | ValueError | IERSRangeError]:\n"
        file.write(HEADER + main + body + '\n    print("done")\n')


if __name__ == "__main__":
    main()
