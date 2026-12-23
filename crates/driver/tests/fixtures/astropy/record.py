"""Record the reference data AstroBaryon's 0.5.0 prototype is checked against (roadmap 4.2.1.1).

Usage: python3 -I record.py <finals2000A.all>

The argument is the `finals2000A.all` file the release's Earth orientation table was written
from (see `../iers/make_finals.py`), so every value that needs UT1 or polar motion is recorded
with the same table Baryon carries. Writes the `.txt` files beside this script. Needs AstroPy
8.0.2, pyerfa 2.0.1.5, NumPy 2.5.3 and SciPy 1.18.1, and no network: automatic IERS downloads
are switched off. The cases are drawn from a seeded generator, so running the script again with
the same versions and file writes the same files.

Every file is text, one case to a line, fields separated by single spaces, floats written as
Python's `repr` writes them; lines starting with `#` say what the columns are.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import pathlib
import sys

import numpy as np

import astropy
import astropy.constants as const
import astropy.units as u
from astropy.coordinates import (
    CIRS,
    FK5,
    GCRS,
    ITRS,
    AltAz,
    Angle,
    BarycentricMeanEcliptic,
    EarthLocation,
    Galactic,
    GeocentricTrueEcliptic,
    SkyCoord,
    ICRS,
    get_body,
)
from astropy.cosmology import WMAP9, FlatLambdaCDM, Planck18, z_at_value
from astropy.time import Time, TimeDelta
from astropy.utils import iers

HERE = pathlib.Path(__file__).resolve().parent
RANDOM = np.random.default_rng(20261209)


def r(x):
    """A float as Python's `repr` writes it."""
    return repr(float(x))


def write(name, header, lines):
    """Write the file `name`: its `#` header lines, then the cases."""
    text = "".join(f"# {line}\n" for line in header) + "".join(line + "\n" for line in lines)
    (HERE / name).write_text(text)
    print(f"{name}: {len(lines)} cases")


def versions():
    """The header line naming the versions the values were recorded with."""
    import erfa
    import scipy

    return (
        f"recorded with AstroPy {astropy.__version__}, pyerfa {erfa.__version__},"
        f" NumPy {np.__version__}, SciPy {scipy.__version__}"
    )


def utc_times(count, first="1973-01-02", last="2024-12-31"):
    """`count` random UTC times inside the Earth orientation table, plus the days around the
    leap seconds of 2015-06-30 and 2016-12-31 and a time on a leap second itself. They end two
    years before the file was written, where every day holds Bulletin B's final values, so
    refreshing the release's table before a tag leaves every recorded value as it is."""
    low, high = Time(first, scale="utc").mjd, Time(last, scale="utc").mjd
    mjds = RANDOM.uniform(low, high, count)
    random = Time(mjds, format="mjd", scale="utc")
    special = Time(
        [
            "2015-06-30T12:00:00",
            "2015-06-30T23:59:59.5",
            "2015-06-30T23:59:60.5",
            "2015-07-01T00:00:00",
            "2016-12-31T23:59:60.25",
            "2017-01-01T00:00:00",
            "2017-01-01T06:00:00",
            "2000-01-01T12:00:00",
        ],
        scale="utc",
    )
    return Time([*special, *random])


def record_iers(table):
    """`iers.txt`: UT1-UTC and polar motion at UTC times, from `IERS_A`."""
    times = utc_times(400)
    lines = []
    for t in times:
        jd1, jd2 = t.jd1, t.jd2
        dut = table.ut1_utc(jd1, jd2).to_value(u.s)
        x, y = table.pm_xy(jd1, jd2)
        lines.append(
            " ".join(r(v) for v in (jd1, jd2, dut, x.to_value(u.arcsec), y.to_value(u.arcsec)))
        )
    write(
        "iers.txt",
        [
            versions(),
            "IERS_A.open(finals2000A.all): ut1_utc(jd1, jd2) in s, pm_xy(jd1, jd2) in arcsec",
            "utc_jd1 utc_jd2 ut1_utc pm_x pm_y",
        ],
        lines,
    )


UNIT_CASES = [
    ("km/s", "pc/Myr"),
    ("km/s", "AU/yr"),
    ("pc", "lyr"),
    ("pc", "m"),
    ("AU", "km"),
    ("Mpc", "cm"),
    ("deg", "rad"),
    ("arcsec", "mas"),
    ("hourangle", "deg"),
    ("arcmin", "deg"),
    ("Msun", "kg"),
    ("Lsun", "erg/s"),
    ("Rsun", "km"),
    ("Jy", "W/(m2 Hz)"),
    ("eV", "J"),
    ("erg", "J"),
    ("yr", "s"),
    ("d", "h"),
    ("Gyr", "s"),
    ("km/s/Mpc", "1/s"),
    ("g/cm3", "kg/m3"),
    ("mas/yr", "deg/s"),
    ("W/m2", "erg/(s cm2)"),
    ("Angstrom", "nm"),
    ("micron", "m"),
    ("K", "K"),
    ("bar", "Pa"),
    ("Gauss", "T"),
    ("cm2", "barn"),
    ("earthMass", "Msun"),
]


def record_units():
    """`units.txt`: a value in one unit, converted to another, as `Quantity.to` gives it."""
    lines = []
    for source, target in UNIT_CASES:
        for value in (1.0, 5.0, *RANDOM.uniform(-1e3, 1e3, 3)):
            converted = (value * u.Unit(source)).to_value(u.Unit(target))
            lines.append(
                f"{r(value)} {source.replace(' ', '.')} {target.replace(' ', '.')} {r(converted)}"
            )
    write(
        "units.txt",
        [
            versions(),
            "(value * u.Unit(unit)).to_value(u.Unit(target)); a `.` in a unit is a space",
            "value unit target converted",
        ],
        lines,
    )
    equivalencies = []
    for wavelength in (500.0, 656.28, 2.2e3):
        q = wavelength * u.nm
        equivalencies.append(f"spectral {r(wavelength)} nm Hz {r(q.to_value(u.Hz, u.spectral()))}")
        equivalencies.append(f"spectral {r(wavelength)} nm eV {r(q.to_value(u.eV, u.spectral()))}")
    for kelvin in (0.0, 273.15, 5772.0):
        equivalencies.append(
            f"temperature {r(kelvin)} K deg_C"
            f" {r((kelvin * u.K).to_value(u.deg_C, u.temperature()))}"
        )
    for parallax in (1.0, 10.0, 768.0):
        equivalencies.append(
            f"parallax {r(parallax)} mas pc {r((parallax * u.mas).to_value(u.pc, u.parallax()))}"
        )
    write(
        "unit_equivalencies.txt",
        [
            versions(),
            "(value * unit).to_value(target, u.<equivalency>())",
            "equivalency value unit target converted",
        ],
        equivalencies,
    )


CONSTANTS = [
    "G",
    "N_A",
    "R",
    "Ryd",
    "a0",
    "alpha",
    "atm",
    "b_wien",
    "c",
    "e",
    "eps0",
    "g0",
    "h",
    "hbar",
    "k_B",
    "m_e",
    "m_n",
    "m_p",
    "mu0",
    "muB",
    "sigma_T",
    "sigma_sb",
    "u",
    "GM_earth",
    "GM_jup",
    "GM_sun",
    "L_bol0",
    "L_sun",
    "M_earth",
    "M_jup",
    "M_sun",
    "R_earth",
    "R_jup",
    "R_sun",
    "au",
    "kpc",
    "pc",
]


def record_constants():
    """`constants.txt`: every constant `astropy.constants` gives by default."""
    lines = []
    for name in CONSTANTS:
        c = getattr(const, name)
        unit = c.unit.to_string().replace(" ", ".") or "1"
        lines.append(
            f"{name} {r(c.value)} {r(c.uncertainty)} {unit} {c.system or '-'}"
            f" {c.reference.replace(' ', '_')}"
        )
    write(
        "constants.txt",
        [
            versions(),
            "astropy.constants.<name>, SI; a `.` in a unit is a space, `_` in a reference",
            "name value uncertainty unit system reference",
        ],
        lines,
    )


SCALES = ["utc", "tai", "tt", "tdb", "tcg", "tcb", "ut1"]


def record_time():
    """`time_scales.txt` and `time_formats.txt`: a UTC time in every scale, and as text."""
    times = utc_times(300)
    lines = []
    for t in times:
        fields = []
        for scale in SCALES:
            s = getattr(t, scale)
            fields += [r(s.jd1), r(s.jd2)]
        lines.append(" ".join(fields))
    write(
        "time_scales.txt",
        [
            versions(),
            "Time(utc).<scale>.jd1, .jd2 for each scale; UT1 from the release's table",
            " ".join(f"{s}_jd1 {s}_jd2" for s in SCALES),
        ],
        lines,
    )
    lines = []
    for t in times:
        lines.append(f"{r(t.jd1)} {r(t.jd2)} {t.isot} {r(t.mjd)} {r(t.jd)} {t.tt.isot}")
    write(
        "time_formats.txt",
        [
            versions(),
            "Time(utc): its isot text, mjd and jd, and the same instant as TT text",
            "utc_jd1 utc_jd2 isot mjd jd tt_isot",
        ],
        lines,
    )
    lines = []
    for text in [
        "2000-01-01T12:00:00",
        "1999-12-31T23:59:60.5",
        "2024-02-29T06:30:15.123456789",
        "1980-01-06",
        "2016-12-31T23:59:60",
        "2030-06-01T00:00:00.5",
    ]:
        t = Time(text, scale="utc")
        lines.append(f"{text} {r(t.jd1)} {r(t.jd2)}")
    for value in (2451545.0, 2460000.25, 2400000.5):
        t = Time(value, format="jd", scale="utc")
        lines.append(f"jd:{r(value)} {r(t.jd1)} {r(t.jd2)}")
    for value in (51544.5, 60000.0, 61000.75):
        t = Time(value, format="mjd", scale="utc")
        lines.append(f"mjd:{r(value)} {r(t.jd1)} {r(t.jd2)}")
    write(
        "time_parsing.txt",
        [
            versions(),
            "Time(text, scale='utc') for ISO text, or Time(value, format=jd|mjd): its jd1 and jd2",
            "input utc_jd1 utc_jd2",
        ],
        lines,
    )
    lines = []
    for t in times[:60]:
        for days in (1.0, -0.5, 365.25):
            later = t + TimeDelta(days, format="jd")
            lines.append(
                f"{r(t.jd1)} {r(t.jd2)} {r(days)} {r(later.jd1)} {r(later.jd2)} {later.isot}"
            )
    write(
        "time_deltas.txt",
        [
            versions(),
            "Time(utc) + TimeDelta(days, format='jd'): jd1, jd2 and isot of the sum, in UTC",
            "utc_jd1 utc_jd2 days sum_jd1 sum_jd2 sum_isot",
        ],
        lines,
    )


SITES = [
    # name, longitude (deg, east), latitude (deg), height (m): published coordinates, not
    # AstroPy's site list; each is only a place to compute at.
    ("greenwich", -0.0014, 51.4778, 46.0),
    ("mauna_kea", -155.4681, 19.8207, 4160.0),
    ("paranal", -70.4045, -24.6272, 2635.0),
    ("equator", 0.0, 0.0, 0.0),
]


def random_positions(count):
    """`count` random ICRS positions spread over the sphere, with a few at the poles and zero."""
    ra = RANDOM.uniform(0.0, 360.0, count)
    dec = np.degrees(np.arcsin(RANDOM.uniform(-1.0, 1.0, count)))
    ra = np.concatenate([[0.0, 0.0, 180.0, 359.9999], ra])
    dec = np.concatenate([[0.0, 90.0, -90.0, -89.9999], dec])
    return ra, dec


def record_frames():
    """The frame files: ICRS positions transformed to every frame of the prototype."""
    ra, dec = random_positions(200)
    icrs = SkyCoord(ra=ra * u.deg, dec=dec * u.deg, frame="icrs")
    lines = []
    fk5 = icrs.transform_to(FK5(equinox="J2000"))
    fk5_2025 = icrs.transform_to(FK5(equinox="J2025.5"))
    gal = icrs.galactic
    bme = icrs.transform_to(BarycentricMeanEcliptic())
    for i in range(len(ra)):
        lines.append(
            " ".join(
                r(v)
                for v in (
                    ra[i],
                    dec[i],
                    fk5.ra.deg[i],
                    fk5.dec.deg[i],
                    fk5_2025.ra.deg[i],
                    fk5_2025.dec.deg[i],
                    gal.l.deg[i],
                    gal.b.deg[i],
                    bme.lon.deg[i],
                    bme.lat.deg[i],
                )
            )
        )
    write(
        "frames_fixed.txt",
        [
            versions(),
            "ICRS (deg) to FK5 J2000, FK5 J2025.5, Galactic and BarycentricMeanEcliptic, in deg",
            "ra dec fk5_ra fk5_dec fk5_2025_ra fk5_2025_dec l b ecl_lon ecl_lat",
        ],
        lines,
    )
    times = utc_times(40, first="1990-01-01")
    lines = []
    for k, t in enumerate(times):
        i = k % len(ra)
        c = icrs[i]
        gcrs = c.transform_to(GCRS(obstime=t))
        cirs = c.transform_to(CIRS(obstime=t))
        gte = c.transform_to(GeocentricTrueEcliptic(equinox=t))
        lines.append(
            " ".join(
                r(v)
                for v in (
                    ra[i],
                    dec[i],
                    t.jd1,
                    t.jd2,
                    gcrs.ra.deg,
                    gcrs.dec.deg,
                    cirs.ra.deg,
                    cirs.dec.deg,
                    gte.lon.deg,
                    gte.lat.deg,
                )
            )
        )
    write(
        "frames_dated.txt",
        [
            versions(),
            "ICRS (deg), with no distance, to GCRS and CIRS at obstime and GeocentricTrueEcliptic"
            " of"
            " that equinox, in deg; the time is UTC",
            "ra dec utc_jd1 utc_jd2 gcrs_ra gcrs_dec cirs_ra cirs_dec gte_lon gte_lat",
        ],
        lines,
    )
    lines = []
    for k, t in enumerate(times):
        for name, lon, lat, height in SITES:
            i = (k * 7 + len(name)) % len(ra)
            location = EarthLocation.from_geodetic(lon * u.deg, lat * u.deg, height * u.m)
            c = icrs[i]
            plain = c.transform_to(AltAz(obstime=t, location=location))
            refracted = c.transform_to(
                AltAz(
                    obstime=t,
                    location=location,
                    pressure=1013.25 * u.hPa,
                    temperature=10 * u.deg_C,
                    relative_humidity=0.5,
                    obswl=0.55 * u.micron,
                )
            )
            x, y, z = location.to_value(u.m)
            lines.append(
                " ".join(
                    [name]
                    + [
                        r(v)
                        for v in (
                            lon,
                            lat,
                            height,
                            x,
                            y,
                            z,
                            ra[i],
                            dec[i],
                            t.jd1,
                            t.jd2,
                            plain.az.deg,
                            plain.alt.deg,
                            refracted.az.deg,
                            refracted.alt.deg,
                            plain.secz,
                        )
                    ]
                )
            )
    write(
        "frames_altaz.txt",
        [
            versions(),
            "EarthLocation.from_geodetic(lon, lat, height): its geocentric x, y, z in m; ICRS (deg)"
            " to AltAz at that place and UTC time, without refraction and with 1013.25 hPa, 10 C,"
            " 50% humidity at 0.55 micron, and secz without refraction",
            "site lon lat height x y z ra dec utc_jd1 utc_jd2 az alt az_refracted alt_refracted"
            " secz",
        ],
        lines,
    )
    lines = []
    for k, t in enumerate(times[:20]):
        c = icrs[k]
        itrs = c.transform_to(ITRS(obstime=t))
        lines.append(
            " ".join(r(v) for v in (ra[k], dec[k], t.jd1, t.jd2, *itrs.cartesian.xyz.value))
        )
    write(
        "frames_itrs.txt",
        [
            versions(),
            "ICRS (deg), unit distance, to ITRS at a UTC time: the unit vector x, y, z",
            "ra dec utc_jd1 utc_jd2 x y z",
        ],
        lines,
    )


def record_angles():
    """`angles.txt`, `separations.txt` and `space_motion.txt`."""
    lines = []
    for text, unit in [
        ("10h21m0.5s", "hourangle"),
        ("-41d23m4.21s", "deg"),
        ("12 30 45.6", "hourangle"),
        ("-0 30 0", "deg"),
        ("+89:59:59.999", "deg"),
        ("1.5d", "deg"),
        ("3h", "hourangle"),
        ("359d59m59.9999s", "deg"),
        ("-12h", "hourangle"),
        ("0.25", "deg"),
    ]:
        a = Angle(text, unit=unit)
        lines.append(
            f"{text.replace(' ', '_')} {unit} {r(a.deg)}"
            f" {a.to_string(unit=u.hourangle, sep=':', precision=4)}"
            f" {a.to_string(unit=u.deg, sep=':', precision=3, alwayssign=True)}"
        )
    write(
        "angles.txt",
        [
            versions(),
            "Angle(text, unit): degrees, and to_string in hours (sep ':', precision 4) and degrees"
            " (sep ':', precision 3, signed); `_` in the text is a space",
            "text unit degrees hours_text degrees_text",
        ],
        lines,
    )
    ra, dec = random_positions(150)
    lines = []
    for i in range(0, len(ra) - 1):
        a = SkyCoord(ra[i] * u.deg, dec[i] * u.deg)
        b = SkyCoord(ra[i + 1] * u.deg, dec[i + 1] * u.deg)
        lines.append(
            " ".join(
                r(v)
                for v in (
                    ra[i],
                    dec[i],
                    ra[i + 1],
                    dec[i + 1],
                    a.separation(b).deg,
                    a.position_angle(b).deg,
                )
            )
        )
    near = SkyCoord(10.0 * u.deg, 20.0 * u.deg)
    for step in (1e-9, 1e-6, 1e-3):
        b = SkyCoord((10.0 + step) * u.deg, (20.0 + step) * u.deg)
        lines.append(
            " ".join(
                r(v)
                for v in (
                    10.0,
                    20.0,
                    10.0 + step,
                    20.0 + step,
                    near.separation(b).deg,
                    near.position_angle(b).deg,
                )
            )
        )
    write(
        "separations.txt",
        [
            versions(),
            "ICRS a and b (deg): a.separation(b) and a.position_angle(b), in deg",
            "ra_a dec_a ra_b dec_b separation position_angle",
        ],
        lines,
    )
    lines = []
    for i in range(60):
        pm_ra_cosdec, pm_dec = RANDOM.uniform(-2000.0, 2000.0, 2)
        parallax = RANDOM.uniform(1.0, 800.0)
        rv = RANDOM.uniform(-100.0, 100.0)
        start = Time(2000.0, format="jyear", scale="tdb")
        c = SkyCoord(
            ra=ra[i] * u.deg,
            dec=dec[i] * u.deg,
            pm_ra_cosdec=pm_ra_cosdec * u.mas / u.yr,
            pm_dec=pm_dec * u.mas / u.yr,
            distance=(1000.0 / parallax) * u.pc,
            radial_velocity=rv * u.km / u.s,
            obstime=start,
        )
        for years in (-50.0, 16.0, 25.5):
            moved = c.apply_space_motion(
                new_obstime=Time(2000.0 + years, format="jyear", scale="tdb")
            )
            lines.append(
                " ".join(
                    r(v)
                    for v in (
                        ra[i],
                        dec[i],
                        pm_ra_cosdec,
                        pm_dec,
                        parallax,
                        rv,
                        years,
                        moved.ra.deg,
                        moved.dec.deg,
                        moved.distance.to_value(u.pc),
                    )
                )
            )
    write(
        "space_motion.txt",
        [
            versions(),
            "SkyCoord at J2000.0 (TDB) with pm (mas/yr), parallax (mas, distance 1000/parallax pc)"
            " and radial velocity (km/s), apply_space_motion to J2000.0 + years: ra, dec (deg),"
            " distance (pc)",
            "ra dec pm_ra_cosdec pm_dec parallax rv years new_ra new_dec new_distance",
        ],
        lines,
    )


def record_sun_moon():
    """`sun_moon.txt`: the Sun and the Moon from the built-in ephemeris, in GCRS and AltAz."""
    times = utc_times(40, first="1990-01-01")
    _, lon, lat, height = SITES[1]
    location = EarthLocation.from_geodetic(lon * u.deg, lat * u.deg, height * u.m)
    lines = []
    for t in times:
        for body in ("sun", "moon"):
            b = get_body(body, t, location, ephemeris="builtin")
            altaz = b.transform_to(AltAz(obstime=t, location=location))
            lines.append(
                " ".join(
                    [body]
                    + [
                        r(v)
                        for v in (
                            t.jd1,
                            t.jd2,
                            b.ra.deg,
                            b.dec.deg,
                            b.distance.to_value(u.km),
                            altaz.az.deg,
                            altaz.alt.deg,
                        )
                    ]
                )
            )
    write(
        "sun_moon.txt",
        [
            versions(),
            f"get_body(body, utc time, location, ephemeris='builtin') seen from {SITES[1][0]}"
            f" (lon {lon}, lat {lat} deg, {height} m): GCRS ra, dec (deg), distance (km), and AltAz"
            " az, alt (deg)",
            "body utc_jd1 utc_jd2 ra dec distance az alt",
        ],
        lines,
    )


def record_catalog():
    """`catalog.csv` and `catalog_lookup.txt`: a small catalog in the column layouts the lookup
    maps, and the position AstroPy builds from each row at J2000.0 and J2025.0."""
    rows = []
    lines = []
    ra, dec = random_positions(30)
    for i in range(len(ra)):
        c = SkyCoord(ra[i] * u.deg, dec[i] * u.deg)
        hms = c.ra.to_string(unit=u.hourangle, sep=" ", precision=3, pad=True)
        dms = c.dec.to_string(unit=u.deg, sep=" ", precision=2, alwayssign=True, pad=True)
        pm_ra, pm_dec = RANDOM.uniform(-500.0, 500.0, 2)
        parallax = RANDOM.uniform(1.0, 300.0)
        name = f"TEST {i + 1}"
        rows.append(f"{name},{hms},{dms},{r(pm_ra)},{r(pm_dec)},{r(parallax)}")
        parsed = SkyCoord(hms, dms, unit=(u.hourangle, u.deg))
        moving = SkyCoord(
            ra=parsed.ra,
            dec=parsed.dec,
            pm_ra_cosdec=pm_ra * u.mas / u.yr,
            pm_dec=pm_dec * u.mas / u.yr,
            distance=(1000.0 / parallax) * u.pc,
            radial_velocity=0.0 * u.km / u.s,
            obstime=Time(2000.0, format="jyear", scale="tdb"),
        )
        moved = moving.apply_space_motion(new_obstime=Time(2025.0, format="jyear", scale="tdb"))
        lines.append(
            " ".join(
                [name.replace(" ", "_")]
                + [r(v) for v in (parsed.ra.deg, parsed.dec.deg, moved.ra.deg, moved.dec.deg)]
            )
        )
    (HERE / "catalog.csv").write_text(
        "name,ra_hms,dec_dms,pm_ra_cosdec,pm_dec,parallax\n" + "\n".join(rows) + "\n"
    )
    write(
        "catalog_lookup.txt",
        [
            versions(),
            "each row of catalog.csv: SkyCoord(ra_hms, dec_dms, unit=(hourangle, deg)) in deg, and"
            " that"
            " position at J2000.0 (TDB) moved with its pm (mas/yr), parallax (mas) and zero radial"
            " velocity"
            " to J2025.0; `_` in the name is a space",
            "name ra dec ra_2025 dec_2025",
        ],
        lines,
    )


def record_cosmology():
    """`z_at_value.txt`; the cosmology row (4.2.8.1) records the models' functions itself, in
    `tests/fixtures/cosmology`."""
    models = {
        "Planck18": Planck18,
        "WMAP9": WMAP9,
        "FlatLambdaCDM(70,0.3)": FlatLambdaCDM(H0=70, Om0=0.3),
    }
    lines = []
    for name in ("Planck18", "WMAP9", "FlatLambdaCDM(70,0.3)"):
        m = models[name]
        for gyr in (1.0, 5.0, 12.0):
            lines.append(f"{name} age {r(gyr)} Gyr {r(z_at_value(m.age, gyr * u.Gyr).value)}")
        for mpc in (100.0, 1000.0, 1500.0):
            lines.append(
                f"{name} angular_diameter_distance {r(mpc)} Mpc"
                f" {r(z_at_value(m.angular_diameter_distance, mpc * u.Mpc, zmax=1.5).value)}"
            )
        for mag in (35.0, 40.0, 45.0):
            lines.append(
                f"{name} distmod {r(mag)} mag {r(z_at_value(m.distmod, mag * u.mag).value)}"
            )
    write(
        "z_at_value.txt",
        [
            versions(),
            "z_at_value(model.function, value) with AstroPy's defaults (zmax 1.5 for the angular"
            " diameter distance, which turns over)",
            "model function value unit z",
        ],
        lines,
    )


def record_frames_back():
    """The files of transforms back to ICRS: from each frame of the prototype, with positions
    and times of their own, written last so every other file's random values stay as they
    are."""
    lon, lat = random_positions(100)
    lines = []
    for i in range(len(lon)):
        values = [lon[i], lat[i]]
        for frame in (
            FK5(equinox="J2000"),
            FK5(equinox="J2025.5"),
            Galactic(),
            BarycentricMeanEcliptic(),
        ):
            c = SkyCoord(lon[i] * u.deg, lat[i] * u.deg, frame=frame).transform_to(ICRS())
            values += [c.ra.deg, c.dec.deg]
        g = SkyCoord(l=lon[i] * u.deg, b=lat[i] * u.deg, frame="galactic")
        f = g.transform_to(FK5(equinox="J2025.5"))
        values += [f.ra.deg, f.dec.deg]
        lines.append(" ".join(r(v) for v in values))
    write(
        "frames_fixed_back.txt",
        [
            versions(),
            "lon lat (deg) in FK5 J2000, FK5 J2025.5, Galactic and BarycentricMeanEcliptic, each"
            " to ICRS, and Galactic to FK5 J2025.5, in deg",
            "lon lat fk5_ra fk5_dec fk5_2025_ra fk5_2025_dec gal_ra gal_dec ecl_ra ecl_dec"
            " gal_fk5_2025_ra gal_fk5_2025_dec",
        ],
        lines,
    )
    times = utc_times(30, first="1990-01-01")
    _, site_lon, site_lat, height = SITES[2]
    location = EarthLocation.from_geodetic(site_lon * u.deg, site_lat * u.deg, height * u.m)
    lines = []
    for k, t in enumerate(times):
        i = (k * 3) % len(lon)
        values = [lon[i], lat[i], t.jd1, t.jd2]
        for frame in (
            GCRS(obstime=t),
            CIRS(obstime=t),
            GeocentricTrueEcliptic(equinox=t),
            AltAz(obstime=t, location=location),
            AltAz(
                obstime=t,
                location=location,
                pressure=1013.25 * u.hPa,
                temperature=10 * u.deg_C,
                relative_humidity=0.5,
                obswl=0.55 * u.micron,
            ),
        ):
            # An AltAz altitude near the horizon refracts far, so keep it above 10 degrees.
            b = lat[i] if not isinstance(frame, AltAz) else 10.0 + abs(lat[i]) * 80.0 / 90.0
            c = SkyCoord(lon[i] * u.deg, b * u.deg, frame=frame).transform_to(ICRS())
            values += [b, c.ra.deg, c.dec.deg]
        lines.append(" ".join(r(v) for v in values))
    write(
        "frames_dated_back.txt",
        [
            versions(),
            f"lon lat (deg) in GCRS and CIRS at a UTC time, the geocentric true ecliptic of that"
            f" equinox, and AltAz at {SITES[2][0]} without and with refraction (1013.25 hPa,"
            f" 10 C, 50% humidity, 0.55 micron), each to ICRS, in deg; each frame's latitude"
            f" comes first",
            "lon lat utc_jd1 utc_jd2 gcrs_lat gcrs_ra gcrs_dec cirs_lat cirs_ra cirs_dec gte_lat"
            " gte_ra gte_dec alt altaz_ra altaz_dec alt_refracted refracted_ra refracted_dec",
        ],
        lines,
    )


def record_catalog_frames():
    """The files of the paths a catalog takes, written after every other file so their random
    values stay as they are: a `SkyCoord` with a distance, with and without proper motion, to
    Galactic; proper motion without a radial velocity, with and without a distance; longitudes
    just outside 0 to 360; and AltAz for a `Time` that carries the observatory's location."""
    lon, lat = random_positions(96)
    lon[:4] = [360.0001, -0.0002, 359.99999999999994, 720.5]
    count = len(lon)
    pm_ra_cosdec = RANDOM.normal(0.0, 50.0, count)
    pm_dec = RANDOM.normal(0.0, 50.0, count)
    distance = 1000.0 / (np.abs(RANDOM.normal(1.0, 0.5, count)) + 0.05)
    start, end = Time("J2016.0"), Time("J2000.0")
    lines = []
    for i in range(count):
        values = [lon[i], lat[i], pm_ra_cosdec[i], pm_dec[i], distance[i]]
        moving = SkyCoord(
            ra=lon[i] * u.deg,
            dec=lat[i] * u.deg,
            pm_ra_cosdec=pm_ra_cosdec[i] * u.mas / u.yr,
            pm_dec=pm_dec[i] * u.mas / u.yr,
            distance=distance[i] * u.pc,
            obstime=start,
        )
        still = SkyCoord(ra=lon[i] * u.deg, dec=lat[i] * u.deg, distance=distance[i] * u.pc)
        for c in (moving.galactic, still.galactic):
            values += [c.l.deg, c.b.deg, c.distance.to_value(u.pc)]
        moved = moving.apply_space_motion(new_obstime=end)
        values += [moved.ra.deg, moved.dec.deg, moved.distance.to_value(u.pc)]
        bare = SkyCoord(
            ra=lon[i] * u.deg,
            dec=lat[i] * u.deg,
            pm_ra_cosdec=pm_ra_cosdec[i] * u.mas / u.yr,
            pm_dec=pm_dec[i] * u.mas / u.yr,
            obstime=start,
        )
        moved = bare.apply_space_motion(new_obstime=end)
        values += [moved.ra.deg, moved.dec.deg]
        values += [start.tdb.jd1, start.tdb.jd2, end.tdb.jd1, end.tdb.jd2]
        lines.append(" ".join(r(v) for v in values))
    write(
        "frames_catalog.txt",
        [
            versions(),
            "ICRS ra dec (deg), pm (mas/yr) and distance (pc) at J2016.0: Galactic of the moving"
            " star, Galactic without its motion, apply_space_motion to J2000.0 with no radial"
            " velocity, the same with no distance, and the two epochs in TDB",
            "ra dec pm_ra_cosdec pm_dec distance gal_l gal_b gal_distance still_l still_b"
            " still_distance new_ra new_dec new_distance bare_ra bare_dec start_tdb1 start_tdb2"
            " end_tdb1 end_tdb2",
        ],
        lines,
    )
    times = utc_times(40, first="1990-01-01")
    _, site_lon, site_lat, height = SITES[2]
    location = EarthLocation.from_geodetic(site_lon * u.deg, site_lat * u.deg, height * u.m)
    lines = []
    for k, t in enumerate(times):
        i = (k * 5) % count
        located = Time(t, location=location)
        c = SkyCoord(lon[i] * u.deg, lat[i] * u.deg).transform_to(
            AltAz(obstime=located, location=location)
        )
        lines.append(" ".join(r(v) for v in (lon[i], lat[i], t.jd1, t.jd2, c.az.deg, c.alt.deg)))
    write(
        "frames_altaz_located.txt",
        [
            versions(),
            f"ICRS ra dec (deg) to AltAz at {SITES[2][0]} for a UTC Time whose location is the"
            " observatory, so TDB is the observatory's: az, alt in deg",
            "ra dec utc_jd1 utc_jd2 az alt",
        ],
        lines,
    )


def main():
    finals = sys.argv[1]
    iers.conf.auto_download = False
    iers.conf.auto_max_age = None
    table = iers.IERS_A.open(finals)
    iers.earth_orientation_table.set(table)
    record_iers(table)
    record_units()
    record_constants()
    record_time()
    record_angles()
    record_frames()
    record_sun_moon()
    record_catalog()
    record_cosmology()
    record_frames_back()
    record_catalog_frames()


if __name__ == "__main__":
    main()
