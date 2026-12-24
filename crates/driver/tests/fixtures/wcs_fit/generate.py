"""Write `main.byn` and `expected.txt`, the test of `fit_wcs_from_points`,
`celestial_frame_to_wcs`, `pixel_to_pixel`, `is_proj_plane_distorted`,
`non_celestial_pixel_scales` and `local_partial_pixel_derivatives` in
`../../build/wcs_fit.rs` (roadmap 4.2.18.5), from AstroPy 8.0.3 and SciPy.

Usage: python3 generate.py

Each line starts with how far its numbers may be from AstroPy's: a fit stops when a step gains
less than one part in 1e8, so its last digits depend on rounding, more with a distortion's many
terms.
"""

import warnings
from pathlib import Path

import numpy as np
from astropy import units as u
from astropy.coordinates import FK4, FK5, ICRS, FK4NoETerms, Galactic, SkyCoord
from astropy.wcs import WCS, Sip
from astropy.wcs import utils

warnings.simplefilter("ignore")
HERE = Path(__file__).parent
RANDOM = np.random.default_rng(421805)
CHECKED = [(0.0, 0.0), (511.5, 300.0), (1000.0, 700.0)]

HEAD = '''"""Written by `generate.py`: fits of world coordinate systems to stars, and the other functions of
`astrobaryon.wcs.utils` on them."""

from math import nan

from astrobaryon import units as u
from astrobaryon.coordinates import FK4, FK4NoETerms, FK5, Galactic, ICRS, SkyCoord
from astrobaryon.wcs import NoConvergence, WCS
from astrobaryon.wcs.utils import (
    celestial_frame_to_wcs, fit_wcs_from_points, is_proj_plane_distorted,
    local_partial_pixel_derivatives, non_celestial_pixel_scales, pixel_to_pixel,
    skycoord_to_pixel,
)


def show(bound: str, w: WCS) -> Raises[None, ValueError]:
    """Prints the keywords of `w` and where it puts three pixels."""
    print("0", w.wcs.ctype[0], w.wcs.ctype[1], f"'{w.wcs.radesys}'", w.wcs.equinox, w.pixel_shape)
    print("1e-11", w.wcs.crval[0], w.wcs.crval[1])
    for x, y in [(0.0, 0.0), (511.5, 300.0), (1000.0, 700.0)]:
        lon, lat = w.pixel_to_world_values(x, y)
        print(bound, lon, lat)


def between(first: WCS, second: WCS) -> Raises[None, ValueError]:
    """Prints the pixels of `second` that show what three pixels of `first` show."""
    for x, y in [(0.0, 0.0), (511.5, 300.0), (1000.0, 700.0)]:
        ours_x, ours_y = pixel_to_pixel(first, second, x, y)
        print("1e-5", ours_x, ours_y)
    ours_xs, ours_ys = pixel_to_pixel(first, second, Array([3.0, 900.0]), Array([5.0, 20.0]))
    print("1e-5", ours_xs[0], ours_xs[1], ours_ys[0], ours_ys[1])


def shape(w: WCS) -> Raises[None, ValueError]:
    """Prints whether `w`'s pixels are square, and how the sky changes over one."""
    print("0", is_proj_plane_distorted(w), is_proj_plane_distorted(w, maxerr=0.5))
    changes = local_partial_pixel_derivatives(w, 20.0, 30.0)
    shares = local_partial_pixel_derivatives(w, 20.0, 30.0, normalize_by_world=True)
    print("1e-7", changes[0, 0], changes[0, 1], changes[1, 0], changes[1, 1])
    print("1e-3", shares[0, 0], shares[0, 1], shares[1, 0], shares[1, 1])
'''

# Each fit: the frame, the projection, the centre, the turn of the image in degrees, the degree of
# the distortion, the projection point (`c` for the centre, `i` for a point in ICRS).
FITS = [
    ("icrs", None, "TAN", (150.1, 2.2), 0.0, None, "c"),
    ("icrs", None, "STG", (0.01, -45.0), 30.0, None, "c"),
    ("icrs", None, "TAN", (359.99, 60.0), -100.0, None, "i"),
    ("fk5", "J1975.0", "STG", (83.8, -5.4), 10.0, None, "i"),
    ("fk4", "B1950.0", "TAN", (201.0, 47.0), 200.0, None, "c"),
    ("galactic", None, "TAN", (121.2, -21.6), 45.0, None, "i"),
    ("icrs", None, "TAN", (10.7, 41.3), 5.0, 2, "c"),
    ("fk5", None, "STG", (266.4, -29.0), 95.0, 3, "i"),
]
FRAMES = [
    ("ICRS()", ICRS()), ("FK5()", FK5()), ('FK5(equinox="J2015.5")', FK5(equinox="J2015.5")),
    ("FK4()", FK4()), ('FK4(equinox="B1975")', FK4(equinox="B1975")),
    ("FK4NoETerms()", FK4NoETerms()), ("Galactic()", Galactic()),
]


def number(value):
    """`value` as Baryon prints it."""
    return repr(float(value))


def array(values):
    """`values` as a Baryon array, a few to a line."""
    words = [number(value) for value in values]
    rows = [", ".join(words[k:k + 4]) for k in range(0, len(words), 4)]
    return "Array([\n        " + ",\n        ".join(rows) + ",\n    ])"


def image(case):
    """The system an image of `case` really has, its distortion too."""
    frame, equinox, projection, centre, turn, degree, _ = case
    made = WCS(naxis=2)
    names = ("GLON-", "GLAT-") if frame == "galactic" else ("RA---", "DEC--")
    suffix = "-SIP" if degree else ""
    made.wcs.ctype = [names[0] + projection + suffix, names[1] + projection + suffix]
    made.wcs.crval = centre
    made.wcs.crpix = 480.0, 420.0
    angle, scale = np.radians(turn), 0.0002
    made.wcs.cd = scale * np.array(
        [[-np.cos(angle), np.sin(angle)], [np.sin(angle), np.cos(angle)]]
    )
    if degree:
        a, b = np.zeros((degree + 1, degree + 1)), np.zeros((degree + 1, degree + 1))
        a[2, 0], a[1, 1], b[0, 2], b[1, 1] = 3e-6, -2e-6, 4e-6, 1e-6
        if degree > 2:
            a[3, 0], b[1, 2] = 2e-9, -3e-9
        made.sip = Sip(a, b, None, None, made.wcs.crpix)
    return made


def shown(out, bound, made):
    """The lines `show` prints."""
    ctype = made.wcs.ctype
    spans = f"({made.pixel_shape[0]}, {made.pixel_shape[1]})" if made.pixel_shape else "None"
    equinox = number(made.wcs.equinox)
    out.append(f"0 {ctype[0]} {ctype[1]} '{made.wcs.radesys}' {equinox} {spans}")
    out.append(f"1e-11 {number(made.wcs.crval[0])} {number(made.wcs.crval[1])}")
    for x, y in CHECKED:
        lon, lat = made.pixel_to_world_values(x, y)
        out.append(f"{bound} {number(lon)} {number(lat)}")


def between(out, first, second):
    """The lines `between` prints."""
    for x, y in CHECKED:
        ours = utils.pixel_to_pixel(first, second, x, y)
        out.append("1e-5 " + " ".join(number(value) for value in ours))
    ours = utils.pixel_to_pixel(first, second, np.array([3.0, 900.0]), np.array([5.0, 20.0]))
    out.append("1e-5 " + " ".join(number(value) for value in np.concatenate(ours)))


def shape(out, made):
    """The lines `shape` prints."""
    judged = [utils.is_proj_plane_distorted(made), utils.is_proj_plane_distorted(made, maxerr=0.5)]
    out.append("0 " + " ".join(str(bool(value)) for value in judged))
    for bound, normalize in (("1e-7", False), ("1e-3", True)):
        changes = utils.local_partial_pixel_derivatives(
            made, 20.0, 30.0, normalize_by_world=normalize
        )
        out.append(bound + " " + " ".join(number(value) for value in changes.flatten()))


def fits(code, out):
    """Every fit of `FITS`, as functions in `code` and lines in `out`; the calls of `main`."""
    names = []
    for index, case in enumerate(FITS):
        frame, equinox, projection, centre, _, degree, point = case
        real = image(case)
        count = 40 if degree else 12
        x, y = RANDOM.uniform(0, 1000, count).round(3), RANDOM.uniform(0, 800, count).round(3)
        lon, lat = (np.round(angle, 7) for angle in real.pixel_to_world_values(x, y))
        given = {"equinox": equinox} if equinox else {}
        stars = SkyCoord(lon * u.deg, lat * u.deg, frame=frame, **given)
        options, words = {}, ""
        if point == "i":
            near = SkyCoord(*centre, unit="deg", frame=frame, **given).icrs
            ra, dec = round(near.ra.deg, 3), round(near.dec.deg, 3)
            options["proj_point"] = SkyCoord(ra * u.deg, dec * u.deg)
            words += f", proj_point=SkyCoord({ra} * u.deg, {dec} * u.deg)"
        if degree:
            options["sip_degree"] = degree
            words += f", sip_degree={degree}"
        extra = f', frame="{frame}"' + (f', equinox="{equinox}"' if equinox else "")
        first, second = ("l", "b") if frame == "galactic" else ("ra", "dec")
        code.append(f'''
def stars{index}() -> Raises[WCS, ValueError]:
    """The system fitted to the stars of image {index}."""
    x = {array(x)}
    y = {array(y)}
    lon = {array(lon)}
    lat = {array(lat)}
    stars = SkyCoord({first}=lon * u.deg, {second}=lat * u.deg{extra})
    return fit_wcs_from_points(
        (x, y), stars, projection="{projection}"{words},
    )
''')
        made = utils.fit_wcs_from_points((x, y), stars, projection=projection, **options)
        shown(out, "1e-7" if degree else "1e-9", made)
        shape(out, made)
        names.append(f"    w{index} = stars{index}()\n    show(\"{'1e-7' if degree else '1e-9'}\","
                     f" w{index})\n    shape(w{index})")
    return names


def main():
    """Write the two files."""
    code, out = [HEAD], []
    calls = fits(code, out)
    for text, frame in FRAMES:
        made = utils.celestial_frame_to_wcs(frame, projection="CAR")
        calls.append(f'    show("1e-9", celestial_frame_to_wcs({text}, projection="CAR"))')
        shown(out, "1e-9", made)
    # The same field in five frames, the pixels of one image in the others.
    centres = [(202.47, 47.2), (202.47, 47.2), (201.9, 47.45), (201.9, 47.45), (104.85, 68.56)]
    chosen = [FRAMES[0], FRAMES[2], FRAMES[4], FRAMES[5], FRAMES[6]]
    made = []
    for index, ((text, frame), centre) in enumerate(zip(chosen, centres, strict=True)):
        w = utils.celestial_frame_to_wcs(frame)
        w.wcs.crval, w.wcs.crpix, w.wcs.cdelt = centre, (500.0, 400.0), (-0.0003, 0.0003)
        made.append(w)
        calls.append(f'''    f{index} = celestial_frame_to_wcs({text})
    f{index}.wcs.crval = Array([{centre[0]}, {centre[1]}])
    f{index}.wcs.crpix = Array([500.0, 400.0])
    f{index}.wcs.cdelt = Array([-0.0003, 0.0003])''')
    for index in range(5):
        for other in range(5):
            between(out, made[index], made[other])
            calls.append(f"    between(f{index}, f{other})")
    # FK4 with no equinox of its own, from a position and back.
    made[2].wcs.equinox = np.nan
    seen = made[2].pixel_to_world(3.0, 4.0)
    out.append(f"1e-10 {seen.frame.name} {number(seen.ra.deg)} {number(seen.dec.deg)}")
    many = SkyCoord([202.4, 202.5] * u.deg, [47.1, 47.3] * u.deg)
    back = np.concatenate(utils.skycoord_to_pixel(many, made[2]))
    out.append("1e-5 " + " ".join(number(value) for value in back))
    calls.append('''    f2.wcs.equinox = nan
    seen = f2.pixel_to_world(3.0, 4.0)
    print("1e-10", seen.frame_name, seen.ra.degree, seen.dec.degree)
    many = SkyCoord(ra=Array([202.4, 202.5]) * u.deg, dec=Array([47.1, 47.3]) * u.deg)
    xs, ys = skycoord_to_pixel(many, f2)
    print("1e-5", xs[0], xs[1], ys[0], ys[1])''')
    # A fit from a system: its projection and matrix are the start.
    given = image(("icrs", None, "SIN", (0.01, -45.0), 30.0, None, "c"))
    x, y = np.array([10.0, 900.0, 40.0, 700.0, 350.0]), np.array([20.0, 60.0, 750.0, 500.0, 333.0])
    lon, lat = (np.round(angle, 7) for angle in given.pixel_to_world_values(x, y))
    given.wcs.cd = given.wcs.cd * 1.01
    fitted = utils.fit_wcs_from_points((x, y), SkyCoord(lon * u.deg, lat * u.deg), projection=given)
    shown(out, "1e-9", fitted)
    matrix = [[number(value) for value in row] for row in given.wcs.cd]
    calls.append(f'''    start = WCS(naxis=2)
    start.wcs.ctype = ["RA---SIN", "DEC--SIN"]
    start.wcs.radesys = "ICRS"
    start.wcs.cd = Array([
        [{", ".join(matrix[0])}],
        [{", ".join(matrix[1])}],
    ])
    known = SkyCoord(
        ra=Array([{", ".join(number(value) for value in lon)}]) * u.deg,
        dec=Array([{", ".join(number(value) for value in lat)}]) * u.deg,
    )
    x = Array([10.0, 900.0, 40.0, 700.0, 350.0])
    y = Array([20.0, 60.0, 750.0, 500.0, 333.0])
    show("1e-9", fit_wcs_from_points((x.copy(), y.copy()), known, projection=start))
    centre = SkyCoord(0.01 * u.deg, -45.0 * u.deg)
    show("1e-9", fit_wcs_from_points((x, y), known, centre, start))''')
    fitted = utils.fit_wcs_from_points(
        (x, y), SkyCoord(lon * u.deg, lat * u.deg), SkyCoord(0.01 * u.deg, -45.0 * u.deg), given
    )
    shown(out, "1e-9", fitted)
    # Linear axes.
    plain = WCS(naxis=2)
    plain.wcs.cdelt = -2.5, 0.125
    scales = utils.non_celestial_pixel_scales(plain)
    out.append(f"0 {number(scales[0].value)} {number(scales[1].value)} {scales.unit}")
    calls.append('''    plain = WCS(naxis=2)
    plain.wcs.cdelt = Array([-2.5, 0.125])
    scales = non_celestial_pixel_scales(plain)
    print("0", scales.value[0], scales.value[1], scales.unit)''')
    code.append('\n\ndef main() -> Raises[None, ValueError | NoConvergence]:\n'
                '    """Prints every value, in the order of `expected.txt`."""\n' + "\n".join(calls)
                + "\n")
    text = "\n".join(code).replace("\n\n\n\n", "\n\n\n")
    (HERE / "main.byn").write_text(text)
    (HERE / "expected.txt").write_text("\n".join(out) + "\n")


main()
