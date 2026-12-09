"""Write `crates/driver/library/iers_finals.byn`, the Earth orientation table the release carries.

Usage: python3 -I make_finals.py <finals2000A.all> <date the file was downloaded, YYYY-MM-DD> [<origin>]

The origin says how the file was obtained, and is "downloaded from USNO" when left out.

Reads an IERS Rapid Service `finals2000A.all` file, as USNO publishes it, and keeps for each day
the columns AstroPy's `IERS_A` uses for UT1-UTC and polar motion: the Bulletin B value where the
file has one, else the Bulletin A value, with its source flag (`B`, `I` or `P`). Rows with no
Bulletin A UT1-UTC or no polar motion flag, the empty dates at the end of the file, are dropped,
as AstroPy drops them. The numbers are copied as the file writes them, so Baryon reads the same
`f64` values AstroPy does. Needs only Python's standard library.
"""

import pathlib
import sys
import textwrap

HEADER = '''"""The Earth orientation table the release carries, for the `iers` module (roadmap 4.2.2.1).

It is internal to the standard library: `iers` reads it, and a program cannot import it.

{source}

Each line of `finals()` is one day: its modified Julian date (UTC), the source of UT1-UTC (`B`
for IERS Bulletin B, `I` for Bulletin A's measured values, `P` for its predictions), UT1-UTC in
seconds, the source of polar motion, and the pole's x and y in arcseconds. Each value is the
Bulletin B value where the file has one and Bulletin A's otherwise, as AstroPy's `IERS_A`
combines them.
"""


def finals_date() -> str:
    """The date the table's source file was obtained, as ISO text."""
    return "{date}"


def finals() -> str:
    """The table, one day to a line, as the module's documentation describes."""
    return """'''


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
    lines = [" ".join(row) for row in rows(text)]
    days = [int(line.split()[0]) for line in lines]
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
    out.write_text(HEADER.format(date=date, source=source_text) + "\n".join(lines) + '\n"""\n')
    print(f"{out}: {len(lines)} days, MJD {days[0]} to {days[-1]}")


if __name__ == "__main__":
    main()
