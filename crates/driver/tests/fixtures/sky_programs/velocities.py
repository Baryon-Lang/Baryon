"""What `velocities.byn` prints, from AstroPy 8.0.3: `python velocities.py > velocities.txt`.

AstroPy finds a velocity through FK4's E-terms from two positions a second apart, which leaves up to
0.05 mas/yr of rounding. Here the two are 10⁸ seconds apart, where its numbers settle to 2e-9 of the
motion, so that they can be compared with the derivative Baryon uses.
"""

import numpy as np
from astropy import units as u
from astropy.coordinates import FK4, FK5, SkyCoord, frame_transform_graph
from astropy.time import Time

for targets in frame_transform_graph._graph.values():
    for step in targets.values():
        if hasattr(step, "finite_difference_dt"):
            step.finite_difference_dt = 1e8 * u.s

STARS = [
    (269.452, 4.693, 1.828, -801.551, 10362.394, -110.11),
    (316.725, 38.749, 3.497, 4164.209, 3249.614, -65.82),
    (101.287, -16.716, 2.637, -546.01, -1223.07, -5.5),
    (37.95, 89.264, 132.6, 44.48, -11.85, -16.42),
    (317.2, -88.956, 90.0, 26.7, 4.2, 11.9),
    (266.4, -28.9, 8122.0, -3.151, -5.547, -20.4),
    (120.0, -45.0, 50.0, 0.0, 0.0, 0.0),
]


def motion(name, c):
    """A coordinate's place and velocity where it has right ascensions."""
    print(name, *(float(v) for v in (c.ra.degree, c.dec.degree, c.pm_ra_cosdec.value,
                                     c.pm_dec.value, c.radial_velocity.value)))


def speeds(name, c):
    """A Galactocentric velocity in km/s."""
    print(name, *(float(v.to_value(u.km / u.s)) for v in (c.v_x, c.v_y, c.v_z)))


for star in STARS:
    ra, dec, far, across, up, away = star
    c = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, distance=far * u.pc,
                 pm_ra_cosdec=across * u.mas / u.yr, pm_dec=up * u.mas / u.yr,
                 radial_velocity=away * u.km / u.s, obstime=Time("J2000"))
    motion("fk4", c.fk4)
    motion("fk4 B1975", c.transform_to(FK4(equinox="B1975")))
    motion("without", c.fk4noeterms)
    motion("fk5", c.fk4.fk5)
    motion("back", c.fk4.icrs)
    speeds("centre", c.galactocentric)
    speeds("fk5 centre", c.fk5.galactocentric)
    motion("out", c.galactocentric.icrs)
    motion("fk4 out", c.galactocentric.fk4)

columns = np.array(STARS).T
c = SkyCoord(ra=columns[0] * u.deg, dec=columns[1] * u.deg, distance=columns[2] * u.pc,
             pm_ra_cosdec=columns[3] * u.mas / u.yr, pm_dec=columns[4] * u.mas / u.yr,
             radial_velocity=columns[5] * u.km / u.s,
             obstime=Time(["J2000", "J2010", "J1990", "J2000", "J2026", "J1950", "J2000"]))
old = c.fk4
centre = c.galactocentric
back = centre.icrs
for i in range(len(c)):
    motion("many fk4", old[i])
    speeds("many centre", centre[i])
    motion("many out", back[i])
only = SkyCoord(ra=269.452 * u.deg, dec=4.693 * u.deg, pm_ra_cosdec=-801.551 * u.mas / u.yr,
                pm_dec=10362.394 * u.mas / u.yr, obstime=Time("J2000")).fk4
print("motion alone", float(only.pm_ra_cosdec.value), float(only.pm_dec.value))
