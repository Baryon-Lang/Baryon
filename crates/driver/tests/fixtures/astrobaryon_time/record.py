"""Write the programs that check AstroBaryon's time engine against AstroPy (roadmap 4.2.2.2).

Usage, with AstroPy 8.0.2 and pyerfa 2.0.1.5 installed, from this directory:

    python3 record.py .

The inputs come from a fixed seed. Each expected value is what AstroPy gives for the same input,
written as the shortest decimal that reads back as the same `f64`, so the programs ask for
AstroPy's result to the last bit. It writes `parsing.byn` (ISO and ISOT text, JD and MJD
numbers, the two-part sums), `printing.byn` (ISO, ISOT, JD and MJD of dates in every scale) and
`scales.byn` (every pair of scales, with UT1 − UTC and the observer's place given).
"""

import sys
import warnings

import numpy
from astropy import units
from astropy.coordinates import EarthLocation
from astropy.time import Time, TimeDelta
from astropy.time.utils import day_frac

SCALES = ["tai", "tcb", "tcg", "tdb", "tt", "ut1", "utc"]
"""AstroPy's time scales."""

HEADER = '''"""AstroBaryon's time engine against AstroPy 8.0.2 (roadmap 4.2.2.2): {subject}.

Written by `record.py`, which draws the inputs from a fixed seed and takes each expected value
from AstroPy. Every value must be AstroPy's to the last bit: a check that fails prints a line;
`main` prints `done` at the end.
"""

{imports}


def same(got: f64, want: f64, what: str):
    """Checks that `got` is `want` to the last bit, NaN matching NaN."""
    if got != want and not (got != got and want != want):
        print(f"{{what}}: want {{want}} got {{got}}")


def pair(got: tuple[f64, f64], want1: f64, want2: f64, what: str):
    """Checks both parts of a two-part date."""
    a, b = got
    same(a, want1, what + " jd1")
    same(b, want2, what + " jd2")


def text(got: str, want: str, what: str):
    """Checks a piece of text."""
    if got != want:
        print(f"{{what}}: want {{want}} got {{got}}")
'''


def number(value):
    """The shortest decimal that reads back as the same `f64`, as a Baryon float literal."""
    value = float(value)
    if value != value:
        return 'float("nan")'
    shown = repr(value)
    return shown if any(c in shown for c in ".en") else shown + ".0"


def quoted(value):
    """`value` as a Baryon string literal."""
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"').replace("\n", "\\n") + '"'


def split(arguments):
    """Splits a call's argument text at its top-level commas, outside strings."""
    parts, depth, start, inside = [], 0, 0, False
    for i, c in enumerate(arguments):
        if c == '"' and (i == 0 or arguments[i - 1] != "\\"):
            inside = not inside
        if inside:
            continue
        depth += 1 if c in "([" else -1 if c in ")]" else 0
        if c == "," and depth == 0:
            parts.append(arguments[start:i].strip())
            start = i + 1
    parts.append(arguments[start:].strip())
    return [part for part in parts if part]


def wrap(line, indent="    "):
    """Lays out the call `line` at `indent` within 100 columns, packing its arguments."""
    if len(indent) + len(line) <= 100 or not line.endswith(")"):
        return indent + line
    head, arguments = line[:-1].split("(", 1)
    inner = indent + "    "
    rows, row = [], ""
    for part in split(arguments):
        if len(inner) + len(part) + 1 > 100:
            rows += [inner + row] if row else []
            rows.append(wrap(part, inner) + ",")
            row = ""
        elif len(inner) + len(row) + len(part) + 2 > 100:
            rows.append(inner + row)
            row = part + ","
        else:
            row = f"{row} {part}," if row else part + ","
    rows += [inner + row] if row else []
    return f"{indent}{head}(\n" + "\n".join(rows) + f"\n{indent})"


def program(subject, imports, lines, raises):
    """The text of one program."""
    signature = "def main() -> Raises[None, ValueError]:" if raises else "def main():"
    return (
        HEADER.format(subject=subject, imports=imports)
        + "\n\n" + signature + "\n"
        + "\n".join(wrap(line) for line in lines)
        + '\n    print("done")\n'
    )


def parsing(random):
    """Lines that read text and numbers into two-part dates."""
    lines = []
    texts = [
        ("2000-01-01T12:00:00", "utc"), ("1999-12-31T23:59:60.5", "utc"),
        ("2024-02-29T06:30:15.123456789", "utc"), ("1980-01-06", "utc"),
        ("2016-12-31T23:59:60", "utc"), ("2001-09-02T03:04:05.123Z", "utc"),
        ("2015-06-30T23:59:60.999999999", "utc"), ("2010-03-04T05:06", "tt"),
        ("1900-02-28T23:59:59.9999", "tai"), ("2100-07-04T00:00:00.5", "tdb"),
        ("1972-01-01T00:00:00.000001", "utc"), ("2001-9-2T3:4:5.25", "utc"),
        ("2001-09-02T03:04:05.", "utc"), ("2050-12-31T23:59:59.999999999999", "tcb"),
    ]
    for value, scale in texts:
        for isot in (True, False):
            shown = value if isot else value.replace("T", " ")
            t = Time(shown, format="isot" if isot else "iso", scale=scale)
            call = f"from_iso({quoted(shown)}, {quoted(scale)}, {'True' if isot else 'False'})"
            lines.append(f"pair({call}, {number(t.jd1)}, {number(t.jd2)}, {quoted(shown)})")
    refused = [
        ("2001-9-2 3:4:5.25", "isot"), ("2001-13-02", "iso"), ("2001-01-02 25:00:00.5Z", "iso"),
        ("2001-01-02T10:00:00Z", "isot"), ("2001-01-02 10", "iso"), ("20010102", "iso"),
    ]
    for value, name in refused:
        scale = "tt" if value.endswith("Z") and name == "isot" else "utc"
        try:
            Time(value, format=name, scale=scale)
            raise AssertionError(value)
        except ValueError as error:
            message = str(error)
        head, inner = message.split("\n", 1)
        assert head == f"Input values did not match the format class {name}:"
        lines.append(f"refused({quoted(value)}, {quoted(scale)}, {name == 'isot'}, "
                     f"{quoted(inner)})")
    values = numpy.concatenate([random.uniform(2.3e6, 2.6e6, 12), [2451545.0, 2400000.5]])
    seconds = random.uniform(-1.0, 1.0, len(values))
    for value, second in zip(values, seconds):
        t = Time(value, second, format="jd", scale="tt")
        lines.append(f'pair(from_jd({numbers(value, second)}), {numbers(t.jd1, t.jd2)}, "jd")')
        m = Time(value - 2400000.5, second, format="mjd", scale="tt")
        lines.append(f'pair(from_mjd({numbers(value - 2400000.5, second)}), '
                     f'{numbers(m.jd1, m.jd2)}, "mjd")')
    a = random.uniform(-1e7, 1e7, 12)
    b = random.uniform(-1.0, 1.0, 12)
    for x, y in zip(a, b):
        d = day_frac(x, y)
        lines.append(f'pair(day_frac({numbers(x, y)}), {numbers(*d)}, "day_frac")')
        d = day_frac(x, y, factor=1.00000001)
        lines.append(f'pair(day_frac_times({numbers(x, y)}, 1.00000001), {numbers(*d)}, "times")')
        d = day_frac(x, y, divisor=86400.0)
        lines.append(f'pair(day_frac_over({numbers(x, y)}, 86400.0), {numbers(*d)}, "over")')
    for ties in (0.5, 1.5, 2.5, -0.5, -1.5, 2451545.5):
        d = day_frac(ties, 0.0)
        lines.append(f'pair(day_frac({number(ties)}, 0.0), {numbers(*d)}, "tie")')
    return lines


def numbers(*values):
    """Several `number`s, comma-separated."""
    return ", ".join(number(v) for v in values)


def printing(random):
    """Lines that write two-part dates as text and numbers."""
    lines = []
    jd1 = numpy.round(random.uniform(2.40e6, 2.50e6, 24))
    jd2 = random.uniform(-0.5, 0.5, 24)
    leap = Time(["2015-06-30T23:59:60.25", "2016-12-31T23:59:60.9996"], scale="utc")
    jd1 = numpy.concatenate([jd1, leap.jd1])
    jd2 = numpy.concatenate([jd2, leap.jd2])
    for i, (a, b) in enumerate(zip(jd1, jd2)):
        scale = SCALES[i % len(SCALES)] if i < 24 else "utc"
        t = Time(a, b, format="jd", scale=scale)
        precision = i % 10
        t.precision = precision
        for isot in (True, False):
            shown = t.isot if isot else t.iso
            lines.append(f"text(to_iso({numbers(a, b)}, {quoted(scale)}, {precision}, "
                         f"{isot}), {quoted(shown)}, {quoted(scale)})")
        lines.append(f'same(to_jd({numbers(a, b)}), {number(t.jd)}, "jd")')
        lines.append(f'same(to_mjd({numbers(a, b)}), {number(t.mjd)}, "mjd")')
    return lines


def scales(random):
    """Lines that change dates between every pair of scales. Each start is a new `Time`, since
    AstroPy keeps TDB − TT from an earlier change and reuses it, and the engine does not."""
    lines = []
    pairs = [(s, t) for s in SCALES for t in SCALES if s != t]
    count = len(pairs)
    utc = Time(random.uniform(41500.0, 62000.0, count), format="mjd", scale="utc")
    dut = random.uniform(-0.9, 0.9, count)
    xyz = random.uniform(-6.4e6, 6.4e6, (count, 3))
    for i in range(count):
        source, target = pairs[i % len(pairs)]
        where = EarthLocation.from_geocentric(*xyz[i], unit=units.m)
        start = Time(utc[i].jd1, utc[i].jd2, format="jd", scale="utc", location=where)
        start.delta_ut1_utc = dut[i]
        moved = getattr(start, source)
        start = Time(moved.jd1, moved.jd2, format="jd", scale=source, location=where)
        start.delta_ut1_utc = dut[i]
        end = getattr(start, target)
        elong = where.lon.to_value(units.radian)
        u = numpy.hypot(where.x, where.y).to_value(units.km)
        v = where.z.to_value(units.km)
        lines.append(
            f"pair(convert({numbers(start.jd1, start.jd2)}, {quoted(source)}, {quoted(target)}, "
            f"{numbers(dut[i], elong, u, v)}), {numbers(end.jd1, end.jd2)}, "
            f"{quoted(source + '-' + target)})"
        )
    return lines


REFUSED = '''

def refused(value: str, scale: str, isot: bool, message: str):
    """Checks that `from_iso` refuses `value` with AstroPy's message, whose second line is
    `message`."""
    name = "isot" if isot else "iso"
    try:
        from_iso(value, scale, isot)
        print(f"{value}: not refused")
    except ValueError as error:
        first = f"Input values did not match the format class {name}:\\n"
        text(error.message, first + message, value)
'''


def main():
    """Writes the three programs."""
    warnings.simplefilter("ignore")
    random = numpy.random.default_rng(20261209)
    out = sys.argv[1]
    imports = ("from astrobaryon_time_arithmetic import day_frac, day_frac_over, day_frac_times\n"
               "from astrobaryon_time_formats import from_iso, from_jd, from_mjd")
    with open(f"{out}/parsing.byn", "w") as file:
        text = program("reading dates", imports, parsing(random), True)
        head, tail = text.split("\n\ndef main()")
        file.write(head + REFUSED + "\n\ndef main()" + tail)
    imports = "from astrobaryon_time_formats import to_iso, to_jd, to_mjd"
    with open(f"{out}/printing.byn", "w") as file:
        file.write(program("writing dates", imports, printing(random), False))
    imports = "from erfa import ErfaError\nfrom astrobaryon_time_scales import convert"
    with open(f"{out}/scales.byn", "w") as file:
        text = program("changing scales", imports, scales(random), False)
        file.write(text.replace("def main():", "def main() -> Raises[None, ErfaError]:"))


if __name__ == "__main__":
    main()
