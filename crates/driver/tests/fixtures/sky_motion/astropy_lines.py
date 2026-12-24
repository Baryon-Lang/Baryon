"""What `main.byn` prints, from AstroPy 8.0.3: `python astropy_lines.py > expected.txt`.

The functions are those of `main.byn`, line for line.
"""

import numpy as np
from astropy import units as u
from astropy.coordinates import FK5, LSR, LSRD, LSRK, SkyCoord
from astropy.time import Time

Array = np.array


def print_plain(*values):
    """Prints `values` as Baryon does, each number as Python's shortest text for it."""
    print(*[float(value) if isinstance(value, np.floating) else value for value in values])


def one(name: str, c: SkyCoord):
    """A coordinate's proper motion and radial velocity where it has right ascensions."""
    print_plain(name, c.ra.degree, c.dec.degree, c.pm_ra_cosdec.value, c.pm_dec.value,
          c.radial_velocity.value)


def galactic(name: str, c: SkyCoord):
    """The same in Galactic coordinates."""
    print_plain(name, c.l.degree, c.b.degree, c.pm_l_cosb.value, c.pm_b.value, c.radial_velocity.value)


def supergalactic(name: str, c: SkyCoord):
    """The same in supergalactic coordinates."""
    print_plain(name, c.sgl.degree, c.sgb.degree, c.pm_sgl_cossgb.value, c.pm_sgb.value,
          c.radial_velocity.value)


def stars() -> list[tuple[float, float, float, float, float, float]]:
    """Right ascension, declination, distance in pc, proper motion in mas/yr and radial velocity:
    Barnard's star, 61 Cygni, Sirius, Arcturus, stars near both poles, on the prime meridian and
    at 8 kpc, and one with no motion."""
    return [
        (269.452, 4.693, 1.828, -801.551, 10362.394, -110.11),
        (316.725, 38.749, 3.497, 4164.209, 3249.614, -65.82),
        (101.287, -16.716, 2.637, -546.01, -1223.07, -5.5),
        (213.915, 19.182, 11.26, -1093.39, -2000.06, -5.19),
        (37.95, 89.264, 132.6, 44.48, -11.85, -16.42),
        (317.2, -88.956, 90.0, 26.7, 4.2, 11.9),
        (0.0, 0.0, 10.0, 100.0, -50.0, 20.0),
        (266.4, -28.9, 8122.0, -3.151, -5.547, -20.4),
        (120.0, -45.0, 50.0, 0.0, 0.0, 0.0),
    ]


def turned() -> None:
    """Each star in every fixed frame, there and back, at two equinoxes."""
    for ra, dec, far, across, up, away in stars():
        c = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, distance=far * u.pc,
                     pm_ra_cosdec=across * u.mas / u.yr, pm_dec=up * u.mas / u.yr,
                     radial_velocity=away * u.km / u.s)
        one("made", c)
        galactic("galactic", c.galactic)
        supergalactic("supergalactic", c.supergalactic)
        one("fk5", c.fk5)
        one("fk5 2025", c.transform_to(FK5(equinox="J2025.5")))
        one("precessed", c.transform_to(FK5(equinox="J2025.5")).transform_to(FK5(equinox="J1975")))
        one("back", c.galactic.icrs)
        one("round", c.supergalactic.barycentricmeanecliptic.barycentrictrueecliptic.fk5.icrs)
        galactic("ecliptic to galactic", c.barycentricmeanecliptic.galactic)


def at_rest() -> None:
    """Each star in the local standards of rest, there, between them and back."""
    for ra, dec, far, across, up, away in stars():
        c = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, distance=far * u.pc,
                     pm_ra_cosdec=across * u.mas / u.yr, pm_dec=up * u.mas / u.yr,
                     radial_velocity=away * u.km / u.s)
        one("lsrk", c.lsrk)
        one("lsrd", c.transform_to(LSRD()))
        one("lsr", c.transform_to("lsr"))
        one("lsrk to lsr", c.transform_to(LSRK()).transform_to(LSR()))
        one("back", c.lsrk.icrs)
        galactic("lsrk to galactic", c.lsrk.galactic)
        one("galactic to lsrk", c.galactic.lsrk)
        one("itself", c.lsrk.lsrk)


def with_parts() -> None:
    """A proper motion or a radial velocity alone, with a distance and without, positions made in
    a frame at rest, and a position with no velocity."""
    pm = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, pm_ra_cosdec=5.0 * u.mas / u.yr,
                  pm_dec=-3.0 * u.mas / u.yr)
    print_plain("pm", pm.galactic.pm_l_cosb.value, pm.galactic.pm_b.value)
    print_plain("pm", pm.galactic.fk5.pm_ra_cosdec.value, pm.galactic.fk5.pm_dec.value)
    near = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, distance=3.0 * u.kpc,
                    pm_ra_cosdec=5.0 * u.mas / u.yr, pm_dec=-3.0 * u.mas / u.yr)
    print_plain("pm at 3 kpc", near.galactic.pm_l_cosb.value, near.galactic.pm_b.value)
    away = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, radial_velocity=42.0 * u.km / u.s)
    print_plain("rv", away.galactic.radial_velocity.value)
    both = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, pm_ra_cosdec=5.0 * u.mas / u.yr,
                    pm_dec=-3.0 * u.mas / u.yr, radial_velocity=42.0 * u.km / u.s)
    galactic("both", both.galactic)
    made = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, distance=1.0 * u.kpc,
                    pm_ra_cosdec=0.0 * u.mas / u.yr, pm_dec=0.0 * u.mas / u.yr,
                    radial_velocity=0.0 * u.km / u.s, frame="lsrk")
    one("made at rest", made)
    one("made at rest", made.icrs)
    still = SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, distance=1.0 * u.kpc)
    print_plain("still", still.lsrk.ra.degree, still.lsrk.dec.degree, still.lsrk.distance.to(u.pc).value)
    print_plain("still", still.lsrd.galactic.l.degree, still.lsr.galactic.b.degree)
    print_plain("names", still.lsrk.frame.name, still.lsrd.frame.name, still.lsr.frame.name)


def many() -> None:
    """All the stars as one coordinate."""
    ra = Array([star[0] for star in stars()])
    dec = Array([star[1] for star in stars()])
    far = Array([star[2] for star in stars()])
    across = Array([star[3] for star in stars()])
    up = Array([star[4] for star in stars()])
    away = Array([star[5] for star in stars()])
    c = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, distance=far * u.pc,
                 pm_ra_cosdec=across * (u.mas / u.yr), pm_dec=up * (u.mas / u.yr),
                 radial_velocity=away * (u.km / u.s))
    g = c.galactic
    s = c.supergalactic
    rest = c.lsrk
    back = rest.fk5.icrs
    pm = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, pm_ra_cosdec=across * (u.mas / u.yr),
                  pm_dec=up * (u.mas / u.yr)).galactic
    for i in range(len(c)):
        print_plain("many", g.pm_l_cosb.value[i], g.pm_b.value[i], g.radial_velocity.value[i])
        print_plain("many", s.pm_sgl_cossgb.value[i], s.pm_sgb.value[i], s.radial_velocity.value[i])
        print_plain("many", rest.pm_ra_cosdec.value[i], rest.pm_dec.value[i],
              rest.radial_velocity.value[i])
        print_plain("many", back.pm_ra_cosdec.value[i], back.pm_dec.value[i],
              back.radial_velocity.value[i])
        print_plain("many", pm.pm_l_cosb.value[i], pm.pm_b.value[i])
        one("one of many", rest[i])
        print_plain("many", c.transform_to(LSRD()).pm_dec.value[i], c.lsr.pm_ra_cosdec.value[i])


def moved_later() -> None:
    """A velocity that went to Galactic coordinates and back still moves its star."""
    c = SkyCoord(ra=269.452 * u.deg, dec=4.693 * u.deg, distance=1.828 * u.pc,
                 pm_ra_cosdec=-801.551 * u.mas / u.yr, pm_dec=10362.394 * u.mas / u.yr,
                 radial_velocity=-110.11 * u.km / u.s, obstime=Time("J2016.0"))
    one("moved", c.galactic.icrs.apply_space_motion(new_obstime=Time("J2050.0")))


def main() -> None:
    """Prints every section."""
    turned()
    at_rest()
    with_parts()
    many()
    moved_later()


main()
