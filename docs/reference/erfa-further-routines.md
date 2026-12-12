# More of ERFA

Routines of the `erfa` module that the AstroBaryon prototype does not call: the second tranche
of ERFA (roadmap 3.31.2). They are ported from ERFA 2.0.1, the Essential Routines for
Fundamental Astronomy, and keep `pyerfa`'s names, argument order and result order, so a program
moved from Python changes `import erfa` to `from erfa import ...` and little else. The types,
the constants, the errors and the routines of the first tranche (time scales, Earth rotation,
precession and nutation, astrometry) are in [Fundamental astronomy](erfa.md), roadmap row 3.31.1.
[What builds today](status.md) says which parts the compiler builds into programs yet.

Every angle is an `f64` in radians. A vector is a `Vec3`, `Fixed[f64, (3,)]`; a rotation matrix a
`Mat3`, `Fixed[f64, (3, 3)]`; and a position-velocity vector a `PV`, `Fixed[f64, (2, 3)]`, the
position in row 0 and the velocity in row 1. All three are values, so each routine returns a new
one, as `pyerfa` does, where ERFA writes into an array the caller passes. Several results come
back as a tuple. These routines take single values; arrays wait, as tranche 1's do.

Each routine does ERFA's arithmetic line for line, in the same order, and passes ERFA's own tests
from `t_erfa_c.c`, with its tolerances
([the test programs](../../crates/driver/tests/fixtures/erfa/generate_tranche_two.py)). On macOS
a result can differ from Linux's in its last bit or two, as tranche 1's do
([Accuracy](erfa.md#accuracy)).

## Gnomonic projections

A gnomonic projection maps the sky onto the plane that touches the celestial sphere at one point,
the tangent point, along lines from the sphere's centre. It is how a photographic plate or a CCD
sees the sky. A star's position on the plane is its pair of standard coordinates ξ (xi) and η
(eta), in radians at the tangent point, ξ towards larger longitude and η towards the pole.

| Routine | Result | ERFA |
| --- | --- | --- |
| `tpxes(a, b, a0, b0)` | `(xi, eta)` of the star at (`a`, `b`) on the plane at (`a0`, `b0`) | `eraTpxes` |
| `tpxev(v, v0)` | The same, for a star and tangent point given as unit vectors | `eraTpxev` |
| `tpsts(xi, eta, a0, b0)` | `(a, b)` of the star at (`xi`, `eta`) on the plane at (`a0`, `b0`); `a` from 0 to 2π | `eraTpsts` |
| `tpstv(xi, eta, v0)` | The same, as a unit vector | `eraTpstv` |
| `tpors(xi, eta, a, b)` | `(a01, b01, a02, b02)`: the tangent points from which the star at (`a`, `b`) is at (`xi`, `eta`) | `eraTpors` |
| `tporv(xi, eta, v)` | `(v01, v02)`: the same, as unit vectors | `eraTporv` |

```python
from erfa import tpsts, tpxes


def main():
    xi, eta = tpxes(1.3, 1.55, 2.3, 1.5)
    print(f"{xi:.6f} {eta:.6f}")  # -0.017532 0.059629
    a, b = tpsts(xi, eta, 2.3, 1.5)
    print(f"{a:.6f} {b:.6f}")  # 1.300000 1.550000, back where it started
```

**Stars 90° or more from the tangent point.** ERFA's `eraTpxes` and `eraTpxev` return a status for a
star too far from the tangent point to project soundly. `pyerfa` turns it into a warning and returns
ξ and η alone. So do these, without the warning for now: a status that `pyerfa` turns into a warning
gives its result silently in `erfa`, and the reference says when it happens. Once Python's
`warnings` module is built, `erfa` will warn as `pyerfa` does, with the same results (the chief
designer, 2026-12-09). ξ and η are still ERFA's numbers: computed with the distance to the plane
clamped to ±1e-6 near 90°, and at the mirrored point for a star on the far side.

**Solutions that are not useful are NaN.** Finding the tangent point has two solutions, one or
none. Usually only the first is useful; near a pole there can be two, or none. ERFA says which
with a count and leaves numbers in the solutions it does not count. `tpors` and `tporv` return
NaN for those instead, in every component, so a missing solution cannot pass for a real one: the
second solution is NaN in the usual case, and both are NaN when there is none. Test a solution
with `isnan` before using it. `pyerfa` 2.0's `tpors` and `tporv` raise `KeyError` whenever ERFA's
count is not 0, so a program moved from Python never relied on those numbers.

## Horizon coordinates

| Routine | Result | ERFA |
| --- | --- | --- |
| `hd2ae(ha, dec, phi)` | `(az, el)`: azimuth, from 0 to 2π north through east, and elevation of the point at hour angle `ha` and declination `dec` seen from latitude `phi` | `eraHd2ae` |
| `hd2pa(ha, dec, phi)` | The parallactic angle, from −π to π: the angle at the point from the direction of the pole to the direction of the zenith | `eraHd2pa` |

Their partner `ae2hd`, from azimuth and elevation to hour angle and declination, is in tranche 1.
They are geometry only: refraction, diurnal aberration and the tilt of the local vertical are left
out, as ERFA leaves them out.

```python
from erfa import hd2ae, hd2pa


def main():
    az, el = hd2ae(1.1, 1.2, 0.3)
    print(f"{az:.6f} {el:.6f}")  # 5.916889 0.447219
    print(f"{hd2pa(1.1, 1.2, 0.3):.6f}")  # 1.906227
```

## Catalogue frames

| Routine | Result | ERFA |
| --- | --- | --- |
| `icrs2g(dr, dd)` | `(dl, db)`: Galactic longitude, from 0 to 2π, and latitude of the ICRS position | `eraIcrs2g` |
| `g2icrs(dl, db)` | `(dr, dd)`: the ICRS position of a Galactic one; undoes `icrs2g` | `eraG2icrs` |
| `fk425(r1950, d1950, dr1950, dd1950, p1950, v1950)` | The star in FK5 at J2000.0: `(r2000, d2000, dr2000, dd2000, p2000, v2000)` | `eraFk425` |
| `fk524(r2000, d2000, dr2000, dd2000, p2000, v2000)` | The star in FK4 at B1950.0: `(r1950, d1950, dr1950, dd1950, p1950, v1950)` | `eraFk524` |
| `fk45z(r1950, d1950, bepoch)` | `(r2000, d2000)`: an FK4 position at Besselian epoch `bepoch` in FK5, taking the star to have no proper motion in FK5 | `eraFk45z` |
| `fk54z(r2000, d2000, bepoch)` | `(r1950, d1950, dr1950, dd1950)`: the reverse, with the fictitious FK4 proper motion | `eraFk54z` |
| `fk5hip()` | `(r5h, s5h)`: the FK5 to Hipparcos rotation matrix and the spin of Hipparcos against FK5, in radians per year | `eraFk5hip` |
| `fk52h(r5, d5, dr5, dd5, px5, rv5)` | `(rh, dh, drh, ddh, pxh, rvh)`: a star's Hipparcos coordinates from its FK5 J2000.0 ones, spin included | `eraFk52h` |
| `h2fk5(rh, dh, drh, ddh, pxh, rvh)` | `(r5, d5, dr5, dd5, px5, rv5)`: the reverse | `eraH2fk5` |
| `fk5hz(r5, d5, date1, date2)` | `(rh, dh)`: the Hipparcos position at TDB `date1 + date2` of an FK5 J2000.0 position with no proper motion in Hipparcos | `eraFk5hz` |
| `hfk5z(rh, dh, date1, date2)` | `(r5, d5, dr5, dd5)`: the reverse, with the fictitious FK5 proper motion | `eraHfk5z` |

Galactic coordinates are the IAU 1958 system as the Hipparcos catalogue states it: a fixed
rotation of the ICRS. FK4 is the frame of the Fourth Fundamental Catalogue and of most catalogues
before 1984, equinox B1950.0, with the E-terms of aberration in its positions; FK5 is its
successor at J2000.0. `fk425` and `fk524` follow the Explanatory Supplement (Seidelmann 1992,
3.59). The Hipparcos frame, to which the ICRS was aligned, is rotated from FK5 by tens of
milliarcseconds and spins against it by under a milliarcsecond a year.

The units are ERFA's: proper motions in radians per year (tropical years in FK4, Julian years in
FK5) as dα/dt, not cos δ dα/dt; parallaxes in arcseconds; radial velocities in km/s, positive
receding. A parallax of 0 means the distance is unknown, and the radial velocity passes through
unchanged.

```python
from erfa import fk45z, g2icrs


def main():
    dr, dd = g2icrs(0.0, 0.0)
    print(f"{dr:.6f} {dd:.6f}")  # 4.649644 -0.505032: towards the Galactic centre
    r, d = fk45z(0.01602284975382960982, -0.1164347929099906024, 1954.677617625256806)
    print(f"{r:.6f} {d:.6f}")  # 0.027193 -0.111577
```

## Long-term precession

The IAU 2006 precession of tranche 1 is a polynomial in time, good for a few centuries around
2000. The model of Vondrák, Capitaine and Wallace (2011, A&A 534, A22, with the erratum in A&A
541, C1) fits the motion of the two poles with a short polynomial and long-period terms instead,
and stays within a few arcseconds of the full theory for ±200,000 years: what a study of ancient
observations or of the climate's astronomical cycles needs. Each routine takes a Julian epoch,
such as 2000.0, or −1500.0 for 1501 BC.

| Routine | Result | ERFA |
| --- | --- | --- |
| `ltpecl(epj)` | The pole of the ecliptic, a unit `Vec3` in the GCRS | `eraLtpecl` |
| `ltpequ(epj)` | The pole of the equator, a unit `Vec3` in the GCRS | `eraLtpequ` |
| `ltp(epj)` | The precession matrix from the J2000.0 mean equator and equinox to those of date, without the frame bias | `eraLtp` |
| `ltpb(epj)` | The same with the IERS 2010 frame bias: from the GCRS to the mean equator and equinox of date | `eraLtpb` |
| `ltecm(epj)` | The matrix from the GCRS to ecliptic coordinates of date | `eraLtecm` |
| `lteqec(epj, dr, dd)` | `(dl, db)`: ecliptic longitude, from 0 to 2π, and latitude of the ICRS position (`dr`, `dd`) | `eraLteqec` |
| `lteceq(epj, dl, db)` | `(dr, dd)`: the ICRS right ascension and declination of ecliptic (`dl`, `db`); undoes `lteqec` | `eraLteceq` |

A matrix multiplies a GCRS vector from the left, as `rxp(m, v)` does. The conversions apply the
rotation alone: no aberration and no light deflection.

```python
from erfa import lteqec, ltpequ


def main():
    pole = ltpequ(-11000.0)
    print(f"{pole[2]:.4f}")  # 0.6550: 13,000 years ago, half a precession cycle, 49° away
    dl, db = lteqec(-1500.0, 1.234, 0.987)
    print(f"{dl:.6f} {db:.6f}")  # 0.503948 0.584853
```

## IAU 1976 and 1980 models

The precession, nutation and sidereal time that the IAU adopted in 1976 to 1982 and that the
FK5 catalogue, older star catalogues and many observatory programs still use. The IAU 2006
and 2000 models of [Fundamental astronomy](erfa.md) replace them for new work; these are here to
match results computed with the old ones. Dates are two-part Julian dates: TT for precession and
nutation, UT1 for sidereal time.

| Routine | Result | ERFA |
| --- | --- | --- |
| `prec76(date01, date02, date11, date12)` | `(zeta, z, theta)`: Lieske's 1977 precession angles from the first date to the second | `eraPrec76` |
| `pmat76(date1, date2)` | The IAU 1976 precession matrix from J2000.0 to the date | `eraPmat76` |
| `nut80(date1, date2)` | `(dpsi, deps)`: the IAU 1980 nutation in longitude and obliquity, 106 terms | `eraNut80` |
| `numat(epsa, dpsi, deps)` | The nutation matrix from a mean obliquity and the two nutation angles | `eraNumat` |
| `nutm80(date1, date2)` | The IAU 1980 nutation matrix, from mean to true equator and equinox of date | `eraNutm80` |
| `pnm80(date1, date2)` | Precession times nutation: from the J2000.0 mean frame to the true equator and equinox of date | `eraPnm80` |
| `eqeq94(date1, date2)` | The equation of the equinoxes of 1994, in radians | `eraEqeq94` |
| `gmst82(dj1, dj2)` | The Greenwich mean sidereal time of 1982, from 0 to 2π | `eraGmst82` |
| `gst94(uta, utb)` | The Greenwich apparent sidereal time of 1994, `gmst82` plus `eqeq94`, from 0 to 2π | `eraGst94` |

`gst94` passes its UT1 date to `eqeq94` as TT, as ERFA does: the difference, about a minute, moves
the equation of the equinoxes by less than a tenth of a milliarcsecond.

```python
from erfa import gmst82, gst94, prec76


def main():
    print(f"{gmst82(2400000.5, 53736.0):.6f}")  # 1.754175
    print(f"{gst94(2400000.5, 53736.0):.6f}")  # 1.754166
    zeta, z, theta = prec76(2451545.0, 0.0, 2400000.5, 53736.0)
    print(f"{zeta:.9f} {z:.9f} {theta:.9f}")  # 0.000670857 0.000670871 0.000583023
```

## IAU 2000 and 2006 models

Tranche 1 ports what AstroPy calls of the current models: IAU 2006 precession with IAU 2000A
nutation through `pnm06a`, `c2i06a` and their parts. These routines are the rest: the IAU 2000
precession-nutation, which the IAU 2006 precession replaced but which older results and
software use, the abridged nutation IAU 2000B, and the IAU 2006 routines tranche 1 does not
need. Dates are two-part TT Julian dates.

| Routine | Result | ERFA |
| --- | --- | --- |
| `bi00()` | `(dpsibi, depsbi, dra)`: the frame bias, as offsets in longitude and obliquity and the right ascension of the J2000.0 equinox | `eraBi00` |
| `pr00(date1, date2)` | `(dpsipr, depspr)`: the IAU 2000 corrections to the IAU 1976 precession | `eraPr00` |
| `bp00(date1, date2)` | `(rb, rp, rbp)`: the IAU 2000 bias, precession, and their product | `eraBp00` |
| `pmat00(date1, date2)` | The IAU 2000 bias-precession matrix, GCRS to mean of date | `eraPmat00` |
| `nut00b(date1, date2)` | `(dpsi, deps)`: IAU 2000B nutation, 77 terms, within 1 milliarcsecond of 2000A from 1995 to 2050 | `eraNut00b` |
| `pn00(date1, date2, dpsi, deps)` | `(epsa, rb, rp, rbp, rn, rbpn)`: the IAU 2000 matrices for a nutation the caller gives | `eraPn00` |
| `pn00a(date1, date2)`, `pn00b(date1, date2)` | `(dpsi, deps, epsa, rb, rp, rbp, rn, rbpn)`: the same with IAU 2000A or 2000B nutation | `eraPn00a`, `eraPn00b` |
| `pnm00a(date1, date2)`, `pnm00b(date1, date2)` | The bias-precession-nutation matrix, GCRS to true of date | `eraPnm00a`, `eraPnm00b` |
| `num00a(date1, date2)`, `num00b(date1, date2)` | The nutation matrix, mean to true of date | `eraNum00a`, `eraNum00b` |
| `pn06(date1, date2, dpsi, deps)` | `(epsa, rb, rp, rbp, rn, rbpn)`: the IAU 2006 matrices for a nutation the caller gives | `eraPn06` |
| `pn06a(date1, date2)` | `(dpsi, deps, epsa, rb, rp, rbp, rn, rbpn)`: the same with IAU 2006/2000A nutation | `eraPn06a` |
| `num06a(date1, date2)` | The IAU 2006/2000A nutation matrix | `eraNum06a` |
| `fw2xy(gamb, phib, psi, eps)` | `(x, y)`: the CIP coordinates of four Fukushima-Williams angles | `eraFw2xy` |
| `p06e(date1, date2)` | Every IAU 2006 precession angle at once, sixteen of them, from the J2000.0 obliquity to the Fukushima-Williams angles | `eraP06e` |
| `pb06(date1, date2)` | `(bzeta, bz, btheta)`: the IAU 2006 precession, bias included, as the three angles of the IAU 1976 form | `eraPb06` |

In the eight-part results, `epsa` is the mean obliquity of date, `rb` the frame bias (GCRS to
mean J2000.0), `rp` the precession (mean J2000.0 to mean of date), `rbp` their product, `rn` the
nutation (mean to true of date) and `rbpn` all three (GCRS to true of date). `fane03(t)`
(`eraFane03`) is the mean longitude of Neptune at `t` TDB centuries from J2000.0, the one
fundamental argument of the IERS Conventions 2003 that tranche 1 does not need.

```python
from erfa import DR2AS, nut00a, nut00b


def main():
    dpsi_a, deps_a = nut00a(2400000.5, 53736.0)
    dpsi_b, deps_b = nut00b(2400000.5, 53736.0)
    print(f"{(dpsi_b - dpsi_a) * DR2AS * 1e3:.3f} mas")  # -0.339 mas: 2000B against 2000A
```

## Star places in one call

Tranche 1 ports ERFA's astrometry as AstroPy uses it: a context builder (`apci13`, `apco13`,
`apio`) puts everything that does not depend on the star into an `Astrom`, and a quick routine
(`atciqz`, `aticq`, `atioq`, `atoiq`) applies it to one star. These are the rest: context
builders for other observers, the quick routines with proper motion and parallax, and the `*13`
routines that do both steps in one call, with the Earth from `epv00` and IAU 2006/2000A
precession-nutation. One call is simplest for one star; for many stars at one instant, build
the `Astrom` once and call the quick routine for each.

| Routine | Result | ERFA |
| --- | --- | --- |
| `apcg13(date1, date2)` | The `Astrom` for a geocentric observer, ICRS to GCRS | `eraApcg13` |
| `apcs13(date1, date2, pv)` | The `Astrom` for an observer at geocentric `pv` (metres, m/s), such as a spacecraft | `eraApcs13` |
| `apio13(utc1, utc2, dut1, elong, phi, hm, xp, yp, phpa, tc, rh, wl)` | The `Astrom` for CIRS to observed places at a site and weather | `eraApio13` |
| `aper(theta, astrom)`, `aper13(ut11, ut12, astrom)` | `astrom` with its local Earth rotation angle refreshed for a new time | `eraAper`, `eraAper13` |
| `atciq(rc, dc, pr, pd, px, rv, astrom)` | `(ri, di)`: ICRS to CIRS with proper motion and parallax | `eraAtciq` |
| `atccq(rc, dc, pr, pd, px, rv, astrom)` | `(ra, da)`: ICRS to astrometric, proper motion and parallax only | `eraAtccq` |
| `atci13(rc, dc, pr, pd, px, rv, date1, date2)` | `(ri, di, eo)`: ICRS to CIRS in one call | `eraAtci13` |
| `atic13(ri, di, date1, date2)` | `(rc, dc, eo)`: CIRS to ICRS in one call | `eraAtic13` |
| `atcc13(rc, dc, pr, pd, px, rv, date1, date2)` | `(ra, da)`: ICRS to astrometric in one call | `eraAtcc13` |
| `atco13(rc, dc, pr, pd, px, rv, utc1, ..., wl)` | `(aob, zob, hob, dob, rob, eo)`: ICRS to observed in one call | `eraAtco13` |
| `atio13(ri, di, utc1, ..., wl)` | `(aob, zob, hob, dob, rob)`: CIRS to observed | `eraAtio13` |
| `atoc13(type, ob1, ob2, utc1, ..., wl)`, `atoi13(...)` | `(rc, dc)` or `(ri, di)`: observed to ICRS or CIRS | `eraAtoc13`, `eraAtoi13` |

The site is the longitude `elong`, geodetic latitude `phi` and height `hm` in metres on WGS84,
with the polar motion `xp`, `yp`; the weather is pressure `phpa` in hPa, temperature `tc` in °C,
relative humidity `rh` from 0 to 1 and wavelength `wl` in μm, as `refco` takes them. `dut1` is
UT1 − UTC in seconds. An observed place is azimuth `aob` (north through east), zenith distance
`zob`, hour angle `hob`, declination `dob` and CIO-based right ascension `rob`; `type` is `"R"`,
`"H"` or `"A"` for which pair `ob1`, `ob2` is. **A UTC date the leap-second table cannot take**
raises `ErfaError` naming the routine called, as `pyerfa` does; a dubious year gives the result
without a warning for now. `pyerfa`'s `aper` changes `astrom` in place; this one returns the
changed copy, since an `Astrom` is a value.

```python
from erfa import ErfaError, atco13


def main() -> Raises[None, ErfaError]:
    aob, zob, hob, dob, rob, eo = atco13(2.71, 0.174, 1e-5, 5e-6, 0.1, 55.0, 2456384.5,
                                         0.969254051, 0.1550675, -0.527800806, -1.2345856,
                                         2738.0, 2.47230737e-7, 1.82640464e-6, 731.0, 12.8,
                                         0.59, 0.55)
    print(f"{aob:.9f} {zob:.9f}")  # 0.092517745 1.407661405
```

## Light deflection by several bodies

`atciq` and its relatives deflect light by the Sun alone, which bends it by up to 1.75″ at the
limb. Jupiter bends it by up to 16 milliarcseconds and Saturn by 6, which work at the
microarcsecond level must include. These routines take a list of bodies, each an `LdBody`
(ERFA's `eraLDBODY`, with `pyerfa`'s field names): its mass `bm` in solar masses, a deflection
limiter `dl` that keeps the result finite for a star seen near the body (ERFA suggests 6e-6 for
the Sun, 3e-9 for Jupiter, 3e-10 for Saturn), and its barycentric `pv` in au and au a day.

| Routine | Result | ERFA |
| --- | --- | --- |
| `ldn(b, ob, sc)` | The direction `sc` from the observer at barycentric `ob` with each body's deflection applied; list the Sun last | `eraLdn` |
| `atciqn(rc, dc, pr, pd, px, rv, astrom, b)` | `(ri, di)`: `atciq` with the bodies `b` in place of the Sun | `eraAtciqn` |
| `aticqn(ri, di, astrom, b)` | `(rc, dc)`: `aticq` with the bodies `b` | `eraAticqn` |

`pyerfa` takes the bodies as a NumPy array of its `dt_eraLDBODY`; here they are a
`list[LdBody]`.

```python
from erfa import PV, LdBody, Vec3, ldn


def main():
    sun = LdBody(1.0, 6e-6, PV((-0.000712174377, -0.00230478303, -0.00105865966),
                               (6.29235213e-6, -3.30888387e-7, -2.96486623e-7)))
    sn = ldn([sun], Vec3(-0.974170437, -0.2115201, -0.0917583114),
             Vec3(-0.763276255, -0.608633767, -0.216735543))
    print(f"{sn[0]:.12f}")  # -0.763276258073
```

## Earth rotation of IAU 2000 and 2006

The routines that take the GCRS to the Earth-fixed ITRS, beyond the IAU 2006/2000A chain of
tranche 1 (`c2i06a`, `era00`, `pom00`, `c2tcio`, `gst06a`). The **CIO-based** way rotates by the
Earth rotation angle about the celestial intermediate pole (CIP), from the celestial intermediate
origin (CIO) that the CIO locator s places; the **equinox-based** way rotates by Greenwich
apparent sidereal time from the equinox. The equation of the origins is the distance between
the two origins. UT1 dates give the Earth's rotation and TT dates the precession and nutation;
`xp` and `yp` are the IERS pole coordinates.

| Routine | Result | ERFA |
| --- | --- | --- |
| `s00(date1, date2, x, y)` | The CIO locator s of IAU 2000 for CIP coordinates `x`, `y` | `eraS00` |
| `s00a`, `s00b`, `s06a` `(date1, date2)` | s with X and Y from IAU 2000A, 2000B or 2006/2000A | `eraS00a`, `eraS00b`, `eraS06a` |
| `xys00a`, `xys00b`, `xys06a` `(date1, date2)` | `(x, y, s)`: the CIP coordinates and s together | `eraXys00a`, `eraXys00b`, `eraXys06a` |
| `xy06(date1, date2)` | `(x, y)`: the IAU 2006/2000A CIP coordinates summed from the series of 1309 frequencies, without the angles; within about 1 microarcsecond of `xys06a`'s, but do not mix the two in one program | `eraXy06` |
| `c2ixy(date1, date2, x, y)` | The celestial-to-intermediate matrix (GCRS to CIRS) of given CIP coordinates, s from `s00` | `eraC2ixy` |
| `c2ibpn(date1, date2, rbpn)` | The same from a bias-precession-nutation matrix | `eraC2ibpn` |
| `c2i00a`, `c2i00b` `(date1, date2)` | The same with IAU 2000A or 2000B | `eraC2i00a`, `eraC2i00b` |
| `eo06a(date1, date2)` | The equation of the origins, IAU 2006/2000A | `eraEo06a` |
| `eect00(date1, date2)` | The complementary terms of the equation of the equinoxes | `eraEect00` |
| `ee00(date1, date2, epsa, dpsi)` | The equation of the equinoxes from a mean obliquity and nutation | `eraEe00` |
| `ee00a`, `ee00b`, `ee06a` `(date1, date2)` | The equation of the equinoxes of IAU 2000A, 2000B or 2006/2000A | `eraEe00a`, `eraEe00b`, `eraEe06a` |
| `gmst00(uta, utb, tta, ttb)` | Greenwich mean sidereal time of IAU 2000 | `eraGmst00` |
| `gst00a(uta, utb, tta, ttb)`, `gst00b(uta, utb)` | Greenwich apparent sidereal time of IAU 2000A or 2000B | `eraGst00a`, `eraGst00b` |
| `c2t00a`, `c2t00b`, `c2t06a` `(tta, ttb, uta, utb, xp, yp)` | The celestial-to-terrestrial matrix (GCRS to ITRS), CIO-based | `eraC2t00a`, `eraC2t00b`, `eraC2t06a` |
| `c2txy(tta, ttb, uta, utb, x, y, xp, yp)` | The same from given CIP coordinates | `eraC2txy` |
| `c2teqx(rbpn, gst, rpom)` | The celestial-to-terrestrial matrix, equinox-based, from its parts | `eraC2teqx` |
| `c2tpe(tta, ttb, uta, utb, dpsi, deps, xp, yp)` | The same, IAU 2000, from a given nutation | `eraC2tpe` |

`gst00b`, like `gst94`, uses its UT1 date as TT, as ERFA does; the difference is far below
IAU 2000B's own error. `c2t00b` takes the TIO locator s′ as 0.

```python
from erfa import era00, eo06a, gst06a


def main():
    # Apparent sidereal time is the Earth rotation angle minus the equation of the origins.
    gst = gst06a(2400000.5, 53736.0, 2400000.5, 53736.0)
    era = era00(2400000.5, 53736.0)
    print(abs(gst - (era - eo06a(2400000.5, 53736.0))) < 1e-12)  # True
```

## Approximate planets

`plan94(date1, date2, np)` (`eraPlan94`) gives the heliocentric position and velocity of a major
planet at a TDB date, as a `PV` in au and au a day, in the ICRS-aligned J2000.0 frame. `np` is 1
for Mercury, 2 Venus, 3 the Earth-Moon barycentre, 4 Mars, 5 Jupiter, 6 Saturn, 7 Uranus and 8
Neptune. It sums the mean elements and periodic terms of Simon et al. (1994), so it is good to
arcseconds, an arcminute or so for the giant planets: enough for a finder chart or a rise time,
not for pointing a telescope. ERFA's notes give the largest error in heliocentric longitude
against JPL's DE200 from 1800 to 2100 as 7″ for Mercury and Venus, 9″ for the Earth-Moon
barycentre, 26″ for Mars and up to 87″ for the giant planets, and at most 1.5 times that from
1000 to 3000. A date further than that, or Kepler's equation not converging, still gives the
result, where `pyerfa` warns; an `np` outside 1 to 8 raises `ErfaError` with `pyerfa`'s message.
The Earth's own ephemeris `epv00` and the Moon's `moon98` are in [Fundamental astronomy](erfa.md).

```python
from erfa import ErfaError, plan94


def main() -> Raises[None, ErfaError]:
    pv = plan94(2400000.5, 43999.9, 1)
    print(f"{pv[0, 0]:.9f} {pv[1, 0]:.9f}")  # 0.294529396 0.014138679
```

## Calendar dates for display

`jd2cal` of [Fundamental astronomy](erfa.md) gives the fraction of the day as an `f64`.
`jdcalf(ndp, dj1, dj2)` (`eraJdcalf`) rounds it to `ndp` decimal places first and lets the
rounding carry into the date, so 1996 February 10 at 0.99999 of a day, rounded to three places,
is February 11 and not February 10 at 1.000. It returns `(iy, im, id, f)`, with `f` in units of
10^−`ndp` day. An `ndp` outside 0 to 9 counts as 0, where `pyerfa` warns, and a date outside
`jd2cal`'s range raises `ErfaError` with `pyerfa`'s message.

```python
from erfa import ErfaError, jdcalf


def main() -> Raises[None, ErfaError]:
    print(jdcalf(4, 2400000.5, 50123.9999))  # (1996, 2, 10, 9999)
    print(jdcalf(3, 2400000.5, 50123.9999))  # (1996, 2, 11, 0)
```

## Ecliptic coordinates

Ecliptic longitude and latitude are measured along and from the plane of the Earth's orbit, the
natural frame for planets, asteroids and comets. These two routines use the mean ecliptic and
equinox of a TT date in the IAU 2006 precession model, through tranche 1's `ecm06`. They rotate
a direction only: no aberration, light deflection or parallax.

| Routine | Result | ERFA |
| --- | --- | --- |
| `eqec06(date1, date2, dr, dd)` | `(dl, db)`: the ecliptic longitude, from 0 to 2π, and latitude of ICRS (`dr`, `dd`) | `eraEqec06` |
| `eceq06(date1, date2, dl, db)` | `(dr, dd)`: the ICRS right ascension, from 0 to 2π, and declination; undoes `eqec06` | `eraEceq06` |

```python
from erfa import eceq06, eqec06


def main():
    dl, db = eqec06(2451545.0, 0.0, 1.234, 0.987)
    dr, dd = eceq06(2451545.0, 0.0, dl, db)
    print(f"{dr:.12f} {dd:.12f}")  # 1.234000000000 0.987000000000
```

## Sexagesimal angles

Astronomers write an angle as degrees, arcminutes and arcseconds (45° 13′ 27.2″) and a right
ascension or hour angle as hours, minutes and seconds of time (4h 58m 20.2s), 24 hours to a
full turn. These routines turn radians into those parts and back. The sign travels apart from
the parts, as text, so −0° 30′ keeps it; tranche 1's `d2tf` does the same for days.

| Routine | Result | ERFA |
| --- | --- | --- |
| `a2af(ndp, angle)` | `(sign, (d, m, s, f))`: degrees, arcminutes, arcseconds and the fraction in units of 10^−`ndp` arcseconds | `eraA2af` |
| `a2tf(ndp, angle)` | `(sign, (h, m, s, f))`: hours, minutes, seconds and fraction of time | `eraA2tf` |
| `af2a(s, ideg, iamin, asec)` | The angle in radians | `eraAf2a` |
| `tf2a(s, ihour, imin, sec)` | The angle in radians, 24 hours to 2π | `eraTf2a` |
| `tf2d(s, ihour, imin, sec)` | The interval in days | `eraTf2d` |

`ndp` is the number of decimal places of the second; a negative `ndp` rounds to 10 s, a
minute, 10 minutes, an hour or 10 hours (−1 to −5). Degrees and hours are not reduced: 2π gives
360° or 24 hours. Going the other way, the sign `s` is negative only when it is `"-"`, and the
signs of the parts are ignored. **Parts out of range,** such as 70 arcminutes, give the angle
they add up to without complaint: ERFA returns a status that `pyerfa` turns into a warning, and
`erfa` will warn the same way once Baryon has a `warnings` module.

```python
from erfa import a2tf, af2a


def main():
    sign, (h, m, s, f) = a2tf(1, 1.2)
    print(f"{sign}{h}h {m}m {s}.{f}s")  # +4h 35m 1.2s
    print(f"{af2a('-', 0, 30, 0.0):.9f}")  # -0.008726646
```

## Vector helpers

The vector and matrix routines of ERFA that tranche 1 does not need. The rest, such as `pdp`,
`pxp`, `rxp` and `s2c`, are tranche 1's.

| Routine | Result | ERFA |
| --- | --- | --- |
| `cpv(pv)` | A copy of `pv`; plain assignment copies too, since a `PV` is a value | `eraCpv` |
| `zpv()`, `zr()` | The null `PV` and the null `Mat3` | `eraZpv`, `eraZr` |
| `p2pv(p)` | The `PV` of position `p` and zero velocity | `eraP2pv` |
| `pv2p(pv)` | The position of `pv` | `eraPv2p` |
| `p2s(p)` | `(theta, phi, r)`: longitude, latitude and length of `p` | `eraP2s` |
| `s2p(theta, phi, r)` | The vector of longitude `theta`, latitude `phi` and length `r` | `eraS2p` |
| `pap(a, b)` | The position angle of direction `b` seen from direction `a`, north through east | `eraPap` |
| `pas(al, ap, bl, bp)` | The same for two points given by longitude and latitude | `eraPas` |
| `pvdpv(a, b)` | `Fixed[f64, (2,)]`: a · b and its rate of change | `eraPvdpv` |
| `pvxpv(a, b)` | A `PV`: a × b and its rate of change | `eraPvxpv` |
| `pvm(pv)` | `(r, s)`: the distance and the speed | `eraPvm` |
| `pvup(dt, pv)` | The position after time `dt` at constant velocity | `eraPvup` |
| `sxpv(s, pv)`, `s2xpv(s1, s2, pv)` | `pv` scaled, both rows by `s`, or the position by `s1` and the velocity by `s2` | `eraSxpv`, `eraS2xpv` |
| `rv2m(w)` | The rotation matrix of the rotation vector `w`, whose direction is the axis and whose length is the angle | `eraRv2m` |
| `rm2v(r)` | The rotation vector of the rotation matrix `r`, an angle from 0 to π | `eraRm2v` |

```python
from erfa import PV, Vec3, pas, pvm, rm2v, rv2m


def main():
    r, s = pvm(PV((3.0, 4.0, 0.0), (0.0, 0.0, 2.0)))
    print(r, s)  # 5.0 2.0
    print(f"{pas(0.0, 0.0, 0.1, 0.0):.6f}")  # 1.570796: due east
    w = rm2v(rv2m(Vec3(0.1, -0.2, 0.3)))
    print(f"{w[2]:.12f}")  # 0.300000000000
```

## Licence

ERFA is distributed under the BSD-3-Clause licence, copyright (C) 2013-2023 NumFOCUS
Foundation, derived with permission from the IAU's SOFA library. Its notice is in
[`THIRD-PARTY-NOTICES.md`](../../THIRD-PARTY-NOTICES.md).
