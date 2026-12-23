"""Write `pyerfa_times.byn` and `pyerfa_places.byn`: `erfa` against `pyerfa` on random inputs.

Usage, with pyerfa 2.0.1.5 installed, from this directory:

    python3 compare.py .

`pyerfa` takes NumPy arrays, so one call per routine gives its results for every random input.
The script draws the inputs from a fixed seed, calls `pyerfa` on the arrays, and writes
Baryon programs that call `erfa` on each input and check each result against `pyerfa`'s to
the last bit. A result that differs prints a line; `main` prints `done` at the end.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import sys
import warnings

import erfa
import numpy

SAMPLES = 10
"""Random inputs per routine: enough to cross each table and branch, few enough to read."""

HELPERS = {
    'two': '''def two(routine: str, got: tuple[f64, f64], first: f64, second: f64):
    """Checks a routine's two results."""
    a, b = got
    vvp(a, first, routine, "1")
    vvp(b, second, routine, "2")
''',
    'three': '''def three(routine: str, got: Vec3, x: f64, y: f64, z: f64):
    """Checks a p-vector's three parts."""
    vvp(got[0], x, routine, "x")
    vvp(got[1], y, routine, "y")
    vvp(got[2], z, routine, "z")
''',
    'triple': '''def triple(routine: str, got: tuple[f64, f64, f64], x: f64, y: f64, z: f64):
    """Checks a routine's three results."""
    three(routine, Vec3(got[0], got[1], got[2]), x, y, z)
''',
    'earth': '''def earth(d1: f64, d2: f64, x: f64, y: f64, z: f64):
    """Checks the Earth's heliocentric position from `epv00`."""
    pvh, pvb = epv00(d1, d2)
    three("epv00", Vec3(pvh[0, 0], pvh[0, 1], pvh[0, 2]), x, y, z)
''',
    'moon': '''def moon(d1: f64, d2: f64, x: f64, y: f64, z: f64):
    """Checks the Moon's geocentric position from `moon98`."""
    pv = moon98(d1, d2)
    three("moon98", Vec3(pv[0, 0], pv[0, 1], pv[0, 2]), x, y, z)
''',
    'observed': '''def observed(
    rc: f64, dc: f64, utc1: f64, utc2: f64, elong: f64, phi: f64, hm: f64, phpa: f64,
    want: tuple[f64, f64, f64, f64, f64],
) -> Raises[None, ErfaError]:
    """Checks ICRS to observed, the steps of `eraAtco13`, against `pyerfa.atco13`."""
    astrom, eo = apco13(utc1, utc2, 0.1, elong, phi, hm, 1e-7, -2e-7, phpa, 10.0, 0.6, 0.55)
    ri, di = atciqz(rc, dc, astrom)
    aob, zob, hob, dob, rob = atioq(ri, di, astrom)
    a, z, h, d, r = want
    vvp(aob, a, "atco13", "aob")
    vvp(zob, z, "atco13", "zob")
    vvp(hob, h, "atco13", "hob")
    vvp(dob, d, "atco13", "dob")
    vvp(rob, r, "atco13", "rob")
''',
    'back': '''def back(
    ob1: f64, ob2: f64, utc1: f64, utc2: f64, elong: f64, phi: f64, rc: f64, dc: f64,
) -> Raises[None, ErfaError]:
    """Checks observed to ICRS, the steps of `eraAtoc13`, against `pyerfa.atoc13`."""
    astrom, eo = apco13(utc1, utc2, 0.1, elong, phi, 500.0, 0.0, 0.0, 800.0, 5.0, 0.4, 0.6)
    ri, di = atoiq("A", ob1, ob2, astrom)
    two("atoc13", aticq(ri, di, astrom), rc, dc)
''',
    'stars': '''def stars(
    ra: f64, dec: f64, pmr: f64, pmd: f64, px: f64, rv: f64, ep: f64,
    want: tuple[f64, f64, f64, f64, f64, f64],
) -> Raises[None, ErfaError]:
    """Checks `starpm` from J2000.0 to `ep` days later."""
    got = starpm(ra, dec, pmr, pmd, px, rv, 2451545.0, 0.0, 2451545.0, ep)
    a, b, c, d, e, f = got
    p, q, r, s, t, u = want
    vvp(a, p, "starpm", "ra")
    vvp(b, q, "starpm", "dec")
    vvp(c, r, "starpm", "pmr")
    vvp(d, s, "starpm", "pmd")
    vvp(e, t, "starpm", "px")
    vvp(f, u, "starpm", "rv")
''',
    'calendar': '''def calendar(dj1: f64, dj2: f64, year: int, month: int, day: int, fraction: f64):
    """Checks `jd2cal`."""
    try:
        iy, im, iday, fd = jd2cal(dj1, dj2)
        viv(iy, year, "jd2cal", "year")
        viv(im, month, "jd2cal", "month")
        viv(iday, day, "jd2cal", "day")
        vvp(fd, fraction, "jd2cal", "fraction")
    except ErfaError:
        print("jd2cal raised")
''',
}
"""The checking functions the programs call, by name; each program holds the ones it uses."""

PROGRAMS = {
    "times": (
        "Time scales, precession-nutation, Earth rotation, the ephemerides and `jd2cal`",
        ["two", "three", "earth", "moon", "calendar"],
        "from erfa import ErfaError, Vec3, bpn2xy, dtdb, epv00, era00, gst06a, jd2cal, moon98\n"
        "from erfa import nut06a, obl06, pnm06a, s06, taiutc, utctai, utcut1",
    ),
    "places": (
        "ICRS to observed and back, star motion and the geodetic conversions",
        ["two", "three", "triple", "observed", "back", "stars"],
        "from erfa import ErfaError, Vec3, aticq, atciqz, atioq, atoiq, apco13, gc2gd, gd2gc\n"
        "from erfa import starpm",
    ),
}
"""Each program's file stem: its docstring's subject, its helpers and its imports."""


def program(stem, lines):
    """The text of `pyerfa_<stem>.byn`: the docstring, imports, helpers and `main`."""
    subject, names, imports = PROGRAMS[stem]
    docstring = (
        f'"""`erfa` against `pyerfa` 2.0.1.5 on random inputs (roadmap 3.31.1).\n\n{subject}.\n'
        "Written by `compare.py`, which draws the inputs from a fixed seed and takes each expected"
        " value\nfrom `pyerfa` on the whole array of inputs. Every result must be `pyerfa`'s to"
        " the last bit: a\ncheck that fails prints a line; `main` prints `done` at the end.\n"
        '"""\n\n'
    )
    checks = "from check import viv, vvp\n" if "calendar" in names else "from check import vvp\n"
    body = "\n".join(wrap(line.strip(), "    ") for line in lines)
    return (
        docstring + imports + "\n\n" + checks + "\n\n"
        + "\n\n".join(HELPERS[name] for name in names)
        + "\n\ndef main() -> Raises[None, ErfaError]:\n" + body + '\n    print("done")\n'
    )


def split(arguments):
    """Splits a call's argument text at its top-level commas."""
    parts, depth, start = [], 0, 0
    for i, c in enumerate(arguments):
        depth += c in "([" and 1 or c in ")]" and -1 or 0
        if c == "," and depth == 0:
            parts.append(arguments[start:i].strip())
            start = i + 1
    parts.append(arguments[start:].strip())
    return [part for part in parts if part]


def wrap(text, indent):
    """Lays out the call `text` at `indent` within 100 columns, one argument a line if needed."""
    if len(indent) + len(text) <= 100 or not text.endswith(")") or "(" not in text:
        return indent + text
    head, arguments = text[:-1].split("(", 1)
    inner = indent + "    "
    joined = ", ".join(split(arguments))
    if len(inner) + len(joined) <= 100:
        return f"{indent}{head}(\n{inner}{joined}\n{indent})"
    lines, line = [], ""
    for part in split(arguments):
        if len(inner) + len(part) + 1 > 100:
            lines += [inner + line] if line else []
            lines.append(wrap(part, inner) + ",")
            line = ""
        elif len(inner) + len(line) + len(part) + 2 > 100:
            lines.append(inner + line)
            line = part + ","
        else:
            line = f"{line} {part}," if line else part + ","
    lines += [inner + line] if line else []
    return f"{indent}{head}(\n" + "\n".join(lines) + f"\n{indent})"


def number(value):
    """The shortest decimal that reads back as the same `f64`, as a Baryon float literal."""
    text = repr(float(value))
    return text if any(c in text for c in ".en") else text + ".0"


def numbers(*values):
    """Several `number`s, comma-separated."""
    return ", ".join(number(v) for v in values)


def main():
    """Draws the inputs, calls `pyerfa` and writes the program."""
    warnings.simplefilter("ignore")
    random = numpy.random.default_rng(20261209)
    n = SAMPLES
    lines = []

    utc1 = numpy.full(n, 2400000.5)
    utc2 = random.uniform(37000.0, 61000.0, n)
    tai = erfa.utctai(utc1, utc2)
    lines += [f'    two("utctai", utctai({numbers(a, b)}), {numbers(*t)})'
              for a, b, *t in zip(utc1, utc2, *tai)]
    back_utc = erfa.taiutc(*tai)
    lines += [f'    two("taiutc", taiutc({numbers(a, b)}), {numbers(*t)})'
              for a, b, *t in zip(*tai, *back_utc)]
    dut1 = random.uniform(-0.9, 0.9, n)
    ut1 = erfa.utcut1(utc1, utc2, dut1)
    lines += [f'    two("utcut1", utcut1({numbers(a, b, c)}), {numbers(*t)})'
              for a, b, c, *t in zip(utc1, utc2, dut1, *ut1)]

    d1 = numpy.full(n, 2451545.0)
    d2 = random.uniform(-36525.0, 36525.0, n)
    ut = random.uniform(0.0, 1.0, n)
    elong = random.uniform(-numpy.pi, numpy.pi, n)
    u = random.uniform(0.0, 6400.0, n)
    v = random.uniform(-6400.0, 6400.0, n)
    for a, b, c, d, e, f, t in zip(d1, d2, ut, elong, u, v, erfa.dtdb(d1, d2, ut, elong, u, v)):
        lines.append(f'    vvp(dtdb({numbers(a, b, c, d, e, f)}), {number(t)}, "dtdb", "")')
    lines += [f'    two("nut06a", nut06a({numbers(a, b)}), {numbers(*t)})'
              for a, b, *t in zip(d1, d2, *erfa.nut06a(d1, d2))]
    xy = erfa.bpn2xy(erfa.pnm06a(d1, d2))
    lines += [f'    two("pnm06a", bpn2xy(pnm06a({numbers(a, b)})), {numbers(*t)})'
              for a, b, *t in zip(d1, d2, *xy)]
    for a, b, x, y, t in zip(d1, d2, *xy, erfa.s06(d1, d2, *xy)):
        lines.append(f'    vvp(s06({numbers(a, b, x, y)}), {number(t)}, "s06", "")')
    for a, b, t in zip(d1, d2, erfa.obl06(d1, d2)):
        lines.append(f'    vvp(obl06({numbers(a, b)}), {number(t)}, "obl06", "")')
    for a, b, t in zip(d1, d2, erfa.era00(d1, d2)):
        lines.append(f'    vvp(era00({numbers(a, b)}), {number(t)}, "era00", "")')
    for a, b, t in zip(d1, d2, erfa.gst06a(d1, d2, d1, d2)):
        lines.append(f'    vvp(gst06a({numbers(a, b, a, b)}), {number(t)}, "gst06a", "")')

    pvh, _ = erfa.epv00(d1, d2)
    lines += [f"    earth({numbers(a, b, *p[0])})" for a, b, p in zip(d1, d2, pvh)]
    lines += [f"    moon({numbers(a, b, *p[0])})" for a, b, p in zip(d1, d2, erfa.moon98(d1, d2))]

    rc = random.uniform(0.0, 2 * numpy.pi, n)
    dc = random.uniform(-1.2, 1.2, n)
    utc2 = random.uniform(55000.0, 60000.0, n)
    phi = random.uniform(-1.2, 1.2, n)
    hm = random.uniform(0.0, 4000.0, n)
    phpa = random.uniform(500.0, 1013.0, n)
    result = erfa.atco13(rc, dc, 0.0, 0.0, 0.0, 0.0, utc1, utc2, 0.1, elong, phi, hm,
                         1e-7, -2e-7, phpa, 10.0, 0.6, 0.55)
    for a, b, c, d, e, f, g, h, *t in zip(rc, dc, utc1, utc2, elong, phi, hm, phpa, *result[:5]):
        lines.append(f"    observed({numbers(a, b, c, d, e, f, g, h)}, ({numbers(*t)}))")
    ob1 = random.uniform(0.0, 2 * numpy.pi, n)
    ob2 = random.uniform(0.1, 1.4, n)
    icrs = erfa.atoc13("A", ob1, ob2, utc1, utc2, 0.1, elong, phi, 500.0, 0.0, 0.0,
                       800.0, 5.0, 0.4, 0.6)
    for a, b, c, d, e, f, *t in zip(ob1, ob2, utc1, utc2, elong, phi, *icrs):
        lines.append(f"    back({numbers(a, b, c, d, e, f, *t)})")

    pmr = random.uniform(-1e-5, 1e-5, n)
    pmd = random.uniform(-1e-5, 1e-5, n)
    px = random.uniform(0.001, 0.8, n)
    rv = random.uniform(-100.0, 100.0, n)
    ep = random.uniform(-36525.0, 36525.0, n)
    moved = erfa.starpm(rc, dc, pmr, pmd, px, rv, 2451545.0, 0.0, 2451545.0, ep)
    for a, b, c, d, e, f, g, *t in zip(rc, dc, pmr, pmd, px, rv, ep, *moved):
        lines.append(f"    stars({numbers(a, b, c, d, e, f, g)}, ({numbers(*t)}))")

    xyz = random.uniform(-7e6, 7e6, (n, 3))
    geodetic = erfa.gc2gd(1, xyz)
    lines += [f'    triple("gc2gd", gc2gd(1, Vec3({numbers(*p)})), {numbers(*t)})'
              for p, *t in zip(xyz, *geodetic)]
    height = random.uniform(-100.0, 9000.0, n)
    lines += [f'    three("gd2gc", gd2gc(1, {numbers(a, b, c)}), {numbers(*t)})'
              for a, b, c, t in zip(elong, phi, height, erfa.gd2gc(1, elong, phi, height))]

    for a, b, *t in zip(d1, d2, *erfa.jd2cal(d1, d2)):
        year, month, day, fraction = t
        lines.append(f"    calendar({numbers(a, b)}, {year}, {month}, {day}, {number(fraction)})")

    placed = ("observed(", "back(", "stars(", 'triple("gc2gd"', 'three("gd2gc"')
    places = [line for line in lines if line.strip().startswith(placed)]
    times = [line for line in lines if line not in places]
    for stem, chosen in (("times", times), ("places", places)):
        with open(f"{sys.argv[1]}/pyerfa_{stem}.byn", "w") as out:
            out.write(program(stem, chosen))


if __name__ == "__main__":
    main()
