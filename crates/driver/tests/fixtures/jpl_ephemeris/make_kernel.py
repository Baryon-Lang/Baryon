"""Write `earth_sun_2025.bsp`, the small JPL-format ephemeris (SPK) file the tests read.

The file holds made-up but realistic data, so it carries no third party's licence: each
segment is a Chebyshev fit, in the layout of JPL's DE files, to positions that ERFA's own
built-in series give (pyerfa's `epv00` for the Earth and the Sun and `moon98` for the Moon),
from 2025-01-01 to 2026-01-04 TDB, 368 days, a whole number of every segment's intervals. Its
four segments are the ones a DE file uses for the Earth, the Moon and the Sun, each of SPK data
type 2 (Chebyshev positions):

| Center | Target | Interval | Coefficients per coordinate |
| --- | --- | --- | --- |
| 0, solar system barycentre | 3, Earth-Moon barycentre | 16 days | 13 |
| 0, solar system barycentre | 10, Sun | 16 days | 11 |
| 3, Earth-Moon barycentre | 399, Earth | 4 days | 13 |
| 3, Earth-Moon barycentre | 301, Moon | 4 days | 13 |

The Earth-Moon split uses DE440's Earth-Moon mass ratio. The fits follow ERFA's series to
about a metre, so the Earth here is within ERFA's own 4.6 km of the true one; the tests need a
valid file whose numbers are those of the solar system, not a better ephemeris.

`jplephem`'s own writer, `DAF.add_array`, lays out the summaries and arrays, so the file is the
format `jplephem` and NAIF's toolkit read. Run with the versions in the README:

    python3 -I make_kernel.py earth_sun_2025.bsp
"""

import struct
import sys

import erfa
import numpy
from jplephem.daf import DAF, FTPSTR

AU_KM = 149597870.7  # the astronomical unit, km (IAU 2012)
EMRAT = 81.30056822149722  # DE440's Earth-Moon mass ratio
J2000 = 2451545.0  # the epoch of SPK times, a TDB Julian date
DAY_S = 86400.0  # seconds in a day
START = 2460676.5  # 2025-01-01 0h TDB
END = 2461044.5  # 2026-01-04 0h TDB


def positions(jd):
    """The barycentric positions, km, of the Earth-Moon barycentre, the Sun, and the Earth and
    the Moon relative to that barycentre, at TDB Julian dates `jd`."""
    heliocentric, barycentric = erfa.epv00(jd, numpy.zeros_like(jd))
    earth = barycentric["p"] * AU_KM
    sun = (barycentric["p"] - heliocentric["p"]) * AU_KM
    moon = erfa.moon98(jd, numpy.zeros_like(jd))["p"] * AU_KM
    barycentre = earth + moon / (1.0 + EMRAT)
    return {
        (0, 3): barycentre,
        (0, 10): sun,
        (3, 399): earth - barycentre,
        (3, 301): earth + moon - barycentre,
    }


def segment(center, target, days, count):
    """The SPK type 2 array of `(center, target)`: one record per `days`-day interval, each its
    midpoint and half-length in seconds then `count` coefficients for x, y and z, followed by
    the initial epoch, interval length, record size and record count."""
    intervals = int((END - START) / days)
    records = []
    for index in range(intervals):
        first = START + index * days
        nodes = numpy.cos(numpy.pi * (numpy.arange(count) + 0.5) / count)
        jd = first + (nodes + 1.0) * days / 2.0
        values = positions(jd)[(center, target)]
        mid = (first - J2000) * DAY_S + days * DAY_S / 2.0
        record = [mid, days * DAY_S / 2.0]
        for axis in range(3):
            record.extend(numpy.polynomial.chebyshev.chebfit(nodes, values[:, axis], count - 1))
        records.extend(record)
    init = (START - J2000) * DAY_S
    records.extend([init, days * DAY_S, 2 + 3 * count, intervals])
    return numpy.array(records)


def write(path):
    """Write the kernel to `path`: an empty DAF of SPK shape, then the four segments."""
    # The file record names records 2 and 3 as the first and last summary records and word
    # 385, the first of record 4, as the first free one: record 2 holds the summaries and
    # record 3 their names, so the first segment starts after both.
    record = struct.pack(
        "<8sII60sIII8s603s28s297s", b"DAF/SPK ", 2, 6, b"BARYON TEST KERNEL".ljust(60),
        2, 2, 385, b"LTL-IEEE", b"\0" * 603, FTPSTR, b"\0" * 297,
    )
    summaries = struct.pack("<ddd", 0.0, 0.0, 0.0).ljust(1024, b"\0")
    names = b" " * 1024
    with open(path, "wb") as file:
        file.write(record + summaries + names)
    with open(path, "r+b") as file:
        daf = DAF(file)
        start = (START - J2000) * DAY_S
        end = (END - J2000) * DAY_S
        for center, target, days, count in [
            (0, 3, 16.0, 13), (0, 10, 16.0, 11), (3, 399, 4.0, 13), (3, 301, 4.0, 13),
        ]:
            name = f"BARYON TEST {center}-{target}".encode()
            values = (start, end, target, center, 1, 2, 0, 0)
            daf.add_array(name, values, segment(center, target, days, count))


if __name__ == "__main__":
    write(sys.argv[1])
