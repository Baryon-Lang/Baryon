"""Record what `jplephem` and AstroPy give for `earth_sun_2025.bsp`, for the tests of
AstroBaryon's JPL ephemeris reader (roadmap 4.2.4.7) to match to the last bit.

Writes three files beside this script, one value a line, each float as Python's `repr`:

- `segments.txt`: `center target tdb1 tdb2` then the position (km) and velocity (km a day) that
  `jplephem`'s `kernel[center, target].compute_and_differentiate(tdb1, tdb2)` gives, at random
  times split in different ways, at each segment's first and last moment, at interval edges,
  one day past the last moment, which `jplephem` extrapolates from the last interval rather
  than refuse, and, as `range` lines, the `OutOfRangeError` message for a time outside.
- `bodies.txt`: `body tdb1 tdb2` then AstroPy's `get_body_barycentric_posvel` with
  `solar_system_ephemeris.set(file)`, in km and km a day, for the Sun, the Earth, the Moon and
  the Earth-Moon barycentre, at times AstroPy splits itself.
- `earth_pv.txt`: `tdb1 tdb2` then the Earth's barycentric position (au) and velocity (au a day)
  and heliocentric position (au) that AstroPy's `prepare_earth_position_vel` passes to ERFA.

Run with the versions in the README:

    python3 -I record.py
"""

import os

import numpy
from astropy.coordinates import get_body_barycentric_posvel, solar_system_ephemeris
from astropy.coordinates.builtin_frames.utils import prepare_earth_position_vel
from astropy.time import Time
from jplephem.exceptions import OutOfRangeError
from jplephem.spk import SPK

HERE = os.path.dirname(os.path.abspath(__file__))
KERNEL = os.path.join(HERE, "earth_sun_2025.bsp")
START = 2460676.5  # the kernel's first moment, TDB
END = 2461044.5  # its last moment, TDB
PAIRS = [(0, 3), (0, 10), (3, 399), (3, 301)]
BODIES = ["sun", "earth", "moon", "earth-moon-barycenter"]


def text(values):
    """The numbers `values` as one line of `repr`s."""
    return " ".join(repr(float(value)) for value in values)


def splits(random):
    """Times as `(tdb1, tdb2)` pairs: random ones split four ways, the span's ends, and the
    edges of 16-day and 4-day intervals."""
    times = []
    for jd in random.uniform(START, END, 40):
        times.append((float(jd), 0.0))
        times.append((float(numpy.floor(jd)) + 0.5, float(jd - numpy.floor(jd) - 0.5)))
        times.append((2451545.0, float(jd - 2451545.0)))
        times.append((float(jd - 0.25), 0.25))
    times += [(START, 0.0), (END, 0.0), (START + 1.0, -1.0), (END - 0.5, 0.5), (END, 1.0)]
    times += [(START + 16.0 * k, 0.0) for k in (1, 7, 22)]
    times += [(START + 4.0 * k, 1e-9) for k in (1, 45, 91)]
    times += [(START + 4.0 * k, -1e-9) for k in (1, 45, 92)]
    return times


def segments(kernel, random):
    """The lines of `segments.txt`."""
    lines = []
    for center, target in PAIRS:
        segment = kernel[center, target]
        for tdb1, tdb2 in splits(random):
            position, velocity = segment.compute_and_differentiate(tdb1, tdb2)
            lines.append(f"{center} {target} {text([tdb1, tdb2])} {text(position)} "
                         + text(velocity))
        for tdb1, tdb2 in [(START - 1.0, 0.0), (END + 20.0, 0.0), (START, -1e-6)]:
            try:
                segment.compute(tdb1, tdb2)
                raise AssertionError("no error outside the segment")
            except OutOfRangeError as error:
                lines.append(f"range {center} {target} {text([tdb1, tdb2])} {error}")
    return lines


def bodies(random):
    """The lines of `bodies.txt` and `earth_pv.txt`."""
    body_lines = []
    earth_lines = []
    jd = numpy.concatenate([random.uniform(START, END, 60), [START, END]])
    times = Time(jd, format="jd", scale="tdb")
    for body in BODIES:
        position, velocity = get_body_barycentric_posvel(body, times)
        p = position.xyz.to_value("km")
        v = velocity.xyz.to_value("km/d")
        for i in range(len(times)):
            body_lines.append(f"{body} {text([times.jd1[i], times.jd2[i]])} {text(p[:, i])} "
                              + text(v[:, i]))
    for i in range(len(times)):
        pv, heliocentric = prepare_earth_position_vel(times[i])
        earth_lines.append(f"{text([times.jd1[i], times.jd2[i]])} {text(pv['p'])} "
                           + f"{text(pv['v'])} {text(heliocentric)}")
    return body_lines, earth_lines


def write(name, header, lines):
    """Write `lines` to the file `name` here, after a `#` line saying what they are."""
    with open(os.path.join(HERE, name), "w") as file:
        file.write(f"# {header}\n")
        for line in lines:
            file.write(line + "\n")


def main():
    random = numpy.random.default_rng(4247)
    kernel = SPK.open(KERNEL)
    write("segments.txt", "jplephem 2.24 compute_and_differentiate, km and km/day",
          segments(kernel, random))
    solar_system_ephemeris.set(KERNEL)
    body_lines, earth_lines = bodies(random)
    write("bodies.txt", "AstroPy 8.0.3 get_body_barycentric_posvel, km and km/day", body_lines)
    write("earth_pv.txt", "AstroPy 8.0.3 prepare_earth_position_vel: pv (au, au/day), helio (au)",
          earth_lines)


if __name__ == "__main__":
    main()
