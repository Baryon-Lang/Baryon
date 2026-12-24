"""Write `crates/driver/library/iers_finals.byn`, the Earth orientation table the release carries.

Usage: python3 -I make_finals.py <finals2000A.all> <date obtained, YYYY-MM-DD> [<origin>]

The origin says how the file was obtained, and is "downloaded from USNO" when left out.

Reads an IERS Rapid Service `finals2000A.all` file, as USNO publishes it, and keeps for each day
the columns AstroPy's `IERS_A` uses for UT1-UTC and polar motion: the Bulletin B value where the
file has one, else the Bulletin A value, with its source flag (`B`, `I` or `P`). Rows with no
Bulletin A UT1-UTC or no polar motion flag, the empty dates at the end of the file, are dropped,
as AstroPy drops them. Each number is written as a whole number of the file's last digit, at the
same place on every line, so `IERS_A.open()` finds and reads it without splitting the text, 20
times faster, and a whole number over a power of ten is the same `f64` AstroPy reads. Needs only
Python's standard library.
"""

import decimal
import itertools
import pathlib
import sys
import textwrap

HEADER = '''"""The Earth orientation table the release carries, for `iers` (roadmap 4.2.2.1).

It is internal to the standard library: `iers` reads it, and a program cannot import it.

{source}

Each line of `finals()` is one day, from the day `finals_first()` on: UT1-UTC in units of 0.1
microseconds, plus 10,000,000, in eight digits; then the pole's x and y in microarcseconds, each
plus 1,000,000, in seven. What is added keeps every number above zero, so all lines have one
length and `iers` reads a day's numbers from their place. Each value is the Bulletin B value where
the file has one and Bulletin A's otherwise, as AstroPy's `IERS_A` combines them.
"""


def finals_date() -> str:
    """The date the table's source file was obtained, as ISO text."""
    return "{date}"


def finals_first() -> int:
    """The modified Julian date (UTC) of the table's first line."""
    return {first}


def finals_ut1_flags() -> str:
    """The source of each day's UT1-UTC: `B` for IERS Bulletin B, `I` for Bulletin A's measured
    values, `P` for its predictions."""
    return {ut1_flags}


def finals_pm_flags() -> str:
    """The source of each day's polar motion, as `finals_ut1_flags` writes it."""
    return {pm_flags}


def finals() -> str:
    """The table, one day to a line, as the module's documentation describes."""
    return """'''


def digits(value, places, width):
    """The decimal text `value` in units of its last of `places` decimals, plus one whole, in
    `width` digits."""
    units = decimal.Decimal(value).scaleb(places) + 10**places
    assert units == int(units) and 0 <= units < 10**width, f"{value} does not fit"
    return f"{int(units):0{width}d}"


def runs(letters):
    """The Baryon expression for `letters`, a run of one letter at a time: `"B" * 9 + "P" * 2`."""
    grouped = itertools.groupby(letters)
    return " + ".join(f'"{letter}" * {len(list(run))}' for letter, run in grouped)


def rows(text):
    """Yield (mjd, ut1 flag, ut1-utc, pm flag, x, y) as text, for each day AstroPy keeps."""
    for line in text.splitlines():
        line = line.ljust(185)
        pm_flag, ut1_flag = line[16], line[57]
        ut1_a = line[58:68].strip()
        if not ut1_a or pm_flag == " ":
            continue
        mjd = line[7:15].strip()
        assert mjd.endswith(".00"), line
        x_b, y_b, ut1_b = line[134:144].strip(), line[144:154].strip(), line[154:165].strip()
        if ut1_b:
            ut1, ut1_flag = ut1_b, "B"
        else:
            ut1 = ut1_a
        if x_b and y_b:
            x, y, pm_flag = x_b, y_b, "B"
        else:
            x, y = line[18:27].strip(), line[37:46].strip()
        yield mjd[:-3], ut1_flag, ut1, pm_flag, x, y


def main():
    source, date = sys.argv[1], sys.argv[2]
    origin = sys.argv[3] if len(sys.argv) > 3 else "downloaded from USNO"
    text = pathlib.Path(source).read_text()
    out = pathlib.Path(__file__).resolve().parents[3] / "library" / "iers_finals.byn"
    table = list(rows(text))
    days = [int(row[0]) for row in table]
    assert days == list(range(days[0], days[0] + len(days))), "days are not consecutive"
    source_text = textwrap.fill(
        "Written by `crates/driver/tests/fixtures/iers/make_finals.py` from the IERS Rapid Service"
        " file `finals2000A.all`, published by the U.S. Naval Observatory at"
        f" https://maia.usno.navy.mil/ser7/finals2000A.all, as of {date}: {origin}. USNO marks the"
        ' file "Distribution Statement A: Approved for public release; distribution unlimited."'
        " The release checklist runs the script again before each tag, so each release carries a"
        " recent table.",
        width=96,
    )
    lines = [
        f"{digits(ut1, 7, 8)} {digits(x, 6, 7)} {digits(y, 6, 7)}" for _, _, ut1, _, x, y in table
    ]
    header = HEADER.format(
        date=date, source=source_text, first=days[0], ut1_flags=runs(row[1] for row in table),
        pm_flags=runs(row[3] for row in table),
    )
    out.write_text(header + "\n".join(lines) + '\n"""\n')
    print(f"{out}: {len(lines)} days, MJD {days[0]} to {days[-1]}")


if __name__ == "__main__":
    main()
