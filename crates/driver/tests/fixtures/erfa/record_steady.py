"""Writes `steady_days.txt`: UTC to TAI, TAI to UTC, UTC to UT1 and UT1 to UTC on the days around
every leap second since 1972, and around the end of the table, as `pyerfa` 2.0.1.5 gives them
(roadmap 4.2.18.77). `steady_days.byn` prints the same lines.

Run it here with `python3 record_steady.py`."""

import warnings

import erfa

# The days a new count of leap seconds began, as modified Julian dates, then 2029 January 1.
STARTS = [
    41317, 41499, 41683, 42048, 42413, 42778, 43144, 43509, 43874, 44239, 44786, 45151, 45516,
    46247, 47161, 47892, 48257, 48804, 49169, 49534, 50083, 50630, 51179, 53736, 54832, 56109,
    57204, 57754, 62137,
]

warnings.simplefilter("ignore")
with open("steady_days.txt", "w") as out:
    for start in STARTS:
        for shift in [-7, -6, -2, -1, 0, 1, 5, 6]:
            date = start + shift + (shift + 9) / 17.0
            numbers = [
                erfa.utctai(2400000.5, date)[1],
                erfa.taiutc(2400000.5, date)[1],
                erfa.utcut1(2400000.5, date, 0.3)[1],
                erfa.ut1utc(date, 2400000.5, 0.3)[0],
            ]
            print(start + shift, *(repr(float(number)) for number in numbers), file=out)
