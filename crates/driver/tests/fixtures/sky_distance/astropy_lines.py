"""What `main.byn` prints, from AstroPy 8.0.3: `python astropy_lines.py > expected.txt`.

Each line here is the line of the same place in `main.byn`, written the same way.
"""

import numpy as np
from astropy import units as u
from astropy.coordinates import Distance, FK5, GCRS, SkyCoord, concatenate
from astropy.cosmology import WMAP5
from astropy.time import Time


def show(*values):
    """Prints `values` with one space between, numbers as Python's shortest text for them."""
    print(*[float(v) if isinstance(v, np.floating) else v for v in values])


def shown(d):
    """A distance in its own unit and each other, and its modulus."""
    show(d.value, d.unit, d.pc, d.kpc, d.Mpc, d.lyr, d.AU, d.km, d.m)
    show(d.distmod.value)


def one():
    """One distance, from each thing it is made from."""
    for d in [
        Distance(10.0, "kpc"),
        Distance(10, unit="Mpc"),
        Distance(1.5 * u.pc),
        Distance(3.25 * u.kpc),
        Distance(12.5 * u.Mpc),
        Distance(4.2465 * u.lyr),
        Distance(39.5 * u.AU),
        Distance(384400.0 * u.km),
        Distance(149597870700.0 * u.m),
        Distance(40.0 * u.pc, unit="kpc"),
        Distance(z=0.23),
        Distance(z=0.23, cosmology=WMAP5),
        Distance(z=1.1, unit="lyr"),
        Distance(z=1),
        Distance(distmod=24.47),
        Distance(distmod=24.47 * u.mag),
        Distance(distmod=5.0),
        Distance(distmod=-26.0),
        Distance(distmod=40.0),
        Distance(distmod=24.47, unit="pc"),
        Distance(parallax=21.34 * u.mas),
        Distance(parallax=0.7687 * u.arcsec),
        Distance(parallax=21.34 * u.mas, unit="kpc"),
        Distance(parallax=-1.0 * u.mas, allow_negative=True),
        Distance(-1.0, "pc", allow_negative=True),
    ]:
        shown(d)
    show(*map(bool, (abs(Distance(z=0.23).z - 0.23) < 1.0e-9, abs(Distance(z=2.0).z - 2.0) < 1.0e-9)))
    show(*map(bool, (abs(Distance(z=0.5, cosmology=WMAP5).compute_z(WMAP5) - 0.5) < 1.0e-9,)))
    show(bool(Distance(z=0.5).compute_z() == Distance(z=0.5).z))
    shifts = np.array([0.1, 0.5, 2.0])
    far = Distance(z=shifts, cosmology=WMAP5)
    near = abs(far.compute_z(WMAP5).value - shifts) < 1.0e-9
    show(bool(near.all()), bool((far.compute_z() == far.z).all()))


def many():
    """An array of distances, from each thing they are made from."""
    for d in [
        Distance(np.array([10.0, 20.5]), "kpc"),
        Distance(np.array([10.0, 20.5]) * u.Mpc),
        Distance(np.array([10.0, 20.5]) * u.pc, unit="lyr"),
        Distance(z=np.array([0.1, 0.5])),
        Distance(distmod=np.array([24.47, 3.0])),
        Distance(distmod=np.array([24.47, 33.0]) * u.mag),
        Distance(parallax=np.array([21.34, 1.5]) * u.mas),
        Distance(parallax=np.array([21.34, -1.5]) * u.mas, allow_negative=True),
    ]:
        show(d.unit, len(d), d.value[0], d.value[1], d.pc[0], d.pc[1], d.lyr[0], d.lyr[1])
        show(d.distmod.value[0], d.distmod.value[1], d[1].kpc, d[-1].km)


def positions():
    """`SkyCoord` at a `Distance`, and several joined into one."""
    ra, dec = 101.287 * u.deg, -16.716 * u.deg
    near = Distance(parallax=379.21 * u.mas)
    c = SkyCoord(ra=ra, dec=dec, distance=near)
    show(c.ra.degree, c.dec.degree, c.distance.pc)
    moving = SkyCoord(
        ra, dec, near, pm_ra_cosdec=-546.01 * u.mas / u.yr, pm_dec=-1223.07 * u.mas / u.yr,
        radial_velocity=-5.5 * u.km / u.s,
    )
    show(moving.pm_ra_cosdec.value, moving.pm_dec.value, moving.radial_velocity.value)
    ras, decs = np.array([10.0, 11.0]) * u.deg, np.array([41.0, 41.5]) * u.deg
    stars = SkyCoord(ras, decs, Distance(np.array([1.0, 2.0]), "kpc"), frame="fk5")
    show(stars.distance.pc[0], stars.distance.pc[1], stars.frame.name)
    joined = concatenate([c, c, SkyCoord(ra=ra, dec=5.0 * u.deg, distance=1.0 * u.kpc)])
    show(len(joined), joined.dec.degree[2], joined.distance.pc[1], joined.distance.pc[2])
    both = concatenate([moving, moving])
    show(len(both), both[1].pm_ra_cosdec.value, both[0].pm_dec.value, both[1].radial_velocity.value)
    fields = concatenate([
        SkyCoord(ra=ras, dec=decs), SkyCoord(ra=np.array([83.0]) * u.deg, dec=np.array([-5.0]) * u.deg),
    ])
    show(len(fields), fields.ra.degree[0], fields.ra.degree[2], fields.dec.degree[2])
    frame = FK5(equinox="J2010")
    turned = concatenate([
        SkyCoord(ra=ras, dec=decs).transform_to(frame),
        SkyCoord(ra=ras, dec=decs, frame="fk5", equinox="J2010"),
    ])
    for i in range(4):
        show(turned.ra.degree[i], turned.dec.degree[i], turned.icrs.ra.degree[i])
    when = GCRS(obstime=Time("2025-03-01 03:00:00"))
    dated = concatenate([
        SkyCoord(ra=ras, dec=decs).transform_to(when), SkyCoord(ra=decs, dec=ras).transform_to(when),
    ])
    for i in range(4):
        show(dated.ra.degree[i], dated.dec.degree[i], dated.icrs.ra.degree[i])


def main():
    """Prints every line."""
    one()
    many()
    positions()


main()
