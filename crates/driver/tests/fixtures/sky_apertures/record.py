"""Record Photutils 3.1.1's sky apertures for the tests of `photutils.aperture` (roadmap 4.7.6).

Usage: python3 -I record.py

Writes `systems.fits` beside itself, 40 header-only HDUs each holding a random celestial system
of 1000 by 1000 pixels: TAN with a sheared `CD` matrix (ICRS), SIN in FK5 at J2000, Galactic
TAN, ZEA with unequal `CDELT` and a `PC` turn, and TAN-SIP, in turn. It reads them back as
`fits.getheader` does and writes `apertures.txt`, 16 lines per HDU, every float by `repr`:

- three 0-based pixels `x y`;
- the pixel sizes `r r_in r_out a_in a_out b_in b_out theta w_in w_out h_in h_out`, `theta` in
  radians;
- `to_sky` of the six pixel apertures at those pixels, in the order circle, circular annulus,
  ellipse, elliptical annulus, rectangle, rectangular annulus: the positions' longitudes and
  latitudes in degrees in the system's frame, then the sizes in arcseconds (`r`; `r_in r_out`;
  `a b`; `a_in a_out b_in b_out`; `w h`; `w_in w_out h_in h_out`), then for the last four the
  position angle in degrees;
- the sky frame, `icrs` or `galactic`, and three positions in it, degrees;
- the sky sizes, arcseconds, in the order of the pixel sizes, `theta` in degrees;
- `to_pixel` of the six sky apertures at those positions: the pixels, then the sizes in pixels,
  then for the last four the angle in radians.

It also writes `errors.txt`, the message of each error `errors.byn` raises, in its order.

Since 2026-12-23 it is recorded with Baryon's correctly rounded functions in place of the C
library's: `../rounded/README.md` gives the variables to set (roadmap 3.31.3).
"""

import warnings
from pathlib import Path

import astropy
import numpy as np
import photutils
from astropy import units as u
from astropy.coordinates import SkyCoord
from astropy.io import fits
from astropy.wcs import WCS
from photutils.aperture import (CircularAnnulus, CircularAperture, EllipticalAnnulus,
                                EllipticalAperture, RectangularAnnulus, RectangularAperture,
                                SkyCircularAnnulus, SkyCircularAperture, SkyEllipticalAnnulus,
                                SkyEllipticalAperture, SkyRectangularAnnulus,
                                SkyRectangularAperture)

HERE = Path(__file__).parent


def floats(values):
    """The floats of `values`, in C order, each by `repr`."""
    return " ".join(repr(float(v)) for v in np.ravel(values))


def header(rng, case):
    """A random celestial header of the kind `case` picks."""
    kind = case % 5
    cards = fits.Header()
    cards["NAXIS"] = 2
    cards["NAXIS1"] = 1000
    cards["NAXIS2"] = 1000
    lon, lat = ("GLON", "GLAT") if kind == 2 else ("RA--", "DEC-")
    code = {0: "TAN", 1: "SIN", 2: "TAN", 3: "ZEA", 4: "TAN"}[kind]
    cards["CTYPE1"] = f"{lon}-{code}" + ("-SIP" if kind == 4 else "")
    cards["CTYPE2"] = f"{lat}-{code}" + ("-SIP" if kind == 4 else "")
    cards["CRPIX1"] = float(rng.uniform(400, 600))
    cards["CRPIX2"] = float(rng.uniform(400, 600))
    cards["CRVAL1"] = float(rng.uniform(0, 360))
    cards["CRVAL2"] = float(rng.uniform(-85, 85))
    scale = rng.uniform(5e-5, 5e-4)
    angle = np.radians(rng.uniform(0, 360))
    if kind == 3:
        cards["CDELT1"] = float(-scale)
        cards["CDELT2"] = float(scale * rng.uniform(0.6, 1.4))
        cards["PC1_1"] = float(np.cos(angle))
        cards["PC1_2"] = float(-np.sin(angle))
        cards["PC2_1"] = float(np.sin(angle))
        cards["PC2_2"] = float(np.cos(angle))
    else:
        shear = rng.uniform(-0.2, 0.2) if kind == 0 else 0.0
        cards["CD1_1"] = float(-scale * np.cos(angle))
        cards["CD1_2"] = float(scale * (np.sin(angle) + shear))
        cards["CD2_1"] = float(scale * np.sin(angle))
        cards["CD2_2"] = float(scale * np.cos(angle))
    if kind == 1:
        cards["RADESYS"] = "FK5"
        cards["EQUINOX"] = 2000.0
    if kind == 4:
        for name in ("A", "B"):
            cards[f"{name}_ORDER"] = 2
            for p, q in ((2, 0), (1, 1), (0, 2)):
                cards[f"{name}_{p}_{q}"] = float(rng.uniform(-1e-6, 1e-6))
    return cards


def sizes(rng, unit):
    """Random sizes `r r_in r_out a_in a_out b_in b_out theta w_in w_out h_in h_out`."""
    r_in = rng.uniform(1, 5)
    a_in = rng.uniform(1, 5)
    b_in = a_in * rng.uniform(0.3, 1.0)
    w_in = rng.uniform(1, 5)
    h_in = w_in * rng.uniform(0.3, 1.5)
    theta = rng.uniform(0, 2 * np.pi) if unit == "rad" else rng.uniform(0, 360)
    return [rng.uniform(1, 8), r_in, r_in * rng.uniform(1.2, 2.5), a_in,
            a_in * rng.uniform(1.2, 2.0), b_in, b_in * rng.uniform(1.2, 2.0), theta, w_in,
            w_in * rng.uniform(1.2, 2.0), h_in, h_in * rng.uniform(1.2, 2.0)]


def sky_line(aperture, *names):
    """A sky aperture's positions in its own frame, then `names` in arcseconds or degrees."""
    position = aperture.positions
    lon, lat = position.spherical.lon.degree, position.spherical.lat.degree
    values = list(np.column_stack([lon, lat]).ravel())
    for name in names:
        value = getattr(aperture, name)
        values.append(value.to_value(u.deg if name == "theta" else u.arcsec))
    return floats(values)


def pixel_line(aperture, *names):
    """A pixel aperture's positions, then `names`, `theta` in radians."""
    values = list(np.ravel(aperture.positions))
    for name in names:
        value = getattr(aperture, name)
        values.append(value.to_value(u.rad) if name == "theta" else value)
    return floats(values)


def case(rng, number, cards):
    """One case's lines."""
    w = WCS(cards)
    pixels = rng.uniform(50, 950, (3, 2))
    r, r_in, r_out, a_in, a_out, b_in, b_out, theta, w_in, w_out, h_in, h_out = sizes(rng, "rad")
    lines = [floats(pixels), floats([r, r_in, r_out, a_in, a_out, b_in, b_out, theta, w_in,
                                     w_out, h_in, h_out])]
    lines.append(sky_line(CircularAperture(pixels, r).to_sky(w), "r"))
    lines.append(sky_line(CircularAnnulus(pixels, r_in, r_out).to_sky(w), "r_in", "r_out"))
    lines.append(sky_line(EllipticalAperture(pixels, a_out, b_out, theta).to_sky(w), "a", "b",
                          "theta"))
    lines.append(sky_line(EllipticalAnnulus(pixels, a_in, a_out, b_out, b_in, theta).to_sky(w),
                          "a_in", "a_out", "b_in", "b_out", "theta"))
    lines.append(sky_line(RectangularAperture(pixels, w_out, h_out, theta).to_sky(w), "w", "h",
                          "theta"))
    lines.append(sky_line(RectangularAnnulus(pixels, w_in, w_out, h_out, h_in, theta).to_sky(w),
                          "w_in", "w_out", "h_in", "h_out", "theta"))
    places = w.pixel_to_world(*rng.uniform(50, 950, (2, 3)))
    frame = "galactic" if number % 2 else "icrs"
    places = places.transform_to(frame)
    sphere = places.spherical
    lines.append(f"{frame} " + floats(np.column_stack([sphere.lon.degree, sphere.lat.degree])))
    if frame == "galactic":
        places = SkyCoord(l=sphere.lon, b=sphere.lat, frame="galactic")
    else:
        places = SkyCoord(ra=sphere.lon, dec=sphere.lat, frame="icrs")
    r, r_in, r_out, a_in, a_out, b_in, b_out, theta, w_in, w_out, h_in, h_out = sizes(rng, "deg")
    lines.append(floats([r, r_in, r_out, a_in, a_out, b_in, b_out, theta, w_in, w_out, h_in,
                         h_out]))
    arc = u.arcsec
    angle = theta * u.deg
    lines.append(pixel_line(SkyCircularAperture(places, r * arc).to_pixel(w), "r"))
    lines.append(pixel_line(SkyCircularAnnulus(places, r_in * arc, r_out * arc).to_pixel(w),
                            "r_in", "r_out"))
    lines.append(pixel_line(SkyEllipticalAperture(places, a_out * arc, b_out * arc,
                                                  angle).to_pixel(w), "a", "b", "theta"))
    lines.append(pixel_line(SkyEllipticalAnnulus(places, a_in * arc, a_out * arc, b_out * arc,
                                                 b_in * arc, angle).to_pixel(w),
                            "a_in", "a_out", "b_in", "b_out", "theta"))
    lines.append(pixel_line(SkyRectangularAperture(places, w_out * arc, h_out * arc,
                                                   angle).to_pixel(w), "w", "h", "theta"))
    lines.append(pixel_line(SkyRectangularAnnulus(places, w_in * arc, w_out * arc, h_out * arc,
                                                  h_in * arc, angle).to_pixel(w),
                            "w_in", "w_out", "h_in", "h_out", "theta"))
    return lines


def errors():
    """The messages of the errors `errors.byn` raises, in its order."""
    w = WCS(fits.getheader(HERE / "systems.fits", 1))
    far = SkyCoord((w.wcs.crval[0] + 180.0) % 360.0, -w.wcs.crval[1], unit="deg", frame="fk5")
    near = SkyCoord(w.wcs.crval[0], w.wcs.crval[1], unit="deg", frame="fk5")
    arc = u.arcsec
    attempts = [
        lambda: SkyCircularAperture(near, 0.0 * arc),
        lambda: SkyCircularAperture(near, float("nan") * arc),
        lambda: SkyCircularAnnulus(near, 2.0 * arc, 1.0 * arc),
        lambda: SkyEllipticalAperture(near, -1.0 * arc, 1.0 * arc),
        lambda: SkyEllipticalAnnulus(near, 1.0 * arc, 2.0 * arc, 1.0 * arc, b_in=3.0 * arc),
        lambda: SkyRectangularAperture(near, 1.0 * arc, 0.0 * arc),
        lambda: SkyRectangularAnnulus(near, 1.0 * arc, 2.0 * arc, 1.0 * arc, h_in=3.0 * arc),
        lambda: SkyCircularAperture(far, 1.0 * arc).to_pixel(w),
        lambda: SkyEllipticalAperture(far, 2.0 * arc, 1.0 * arc).to_pixel(w),
        lambda: CircularAperture((1e7, 1e7), 2.0).to_sky(w),
        lambda: EllipticalAperture((1e7, 1e7), 2.0, 1.0).to_sky(w),
    ]
    lines = []
    for attempt in attempts:
        try:
            attempt()
        except ValueError as error:
            lines.append(str(error))
    return lines


def main():
    """Writes `systems.fits`, `apertures.txt` and `errors.txt`."""
    assert astropy.__version__ == "8.0.3", astropy.__version__
    assert photutils.__version__ == "3.1.1", photutils.__version__
    warnings.simplefilter("ignore")
    rng = np.random.default_rng(20261219)
    hdus = fits.HDUList([fits.PrimaryHDU(header=header(rng, 0))])
    for number in range(1, 40):
        hdus.append(fits.ImageHDU(header=header(rng, number)))
    hdus.writeto(HERE / "systems.fits", overwrite=True)
    lines = []
    for number in range(40):
        cards = fits.getheader(HERE / "systems.fits", number)
        lines.extend(case(rng, number, cards))
    (HERE / "apertures.txt").write_text("\n".join(lines) + "\n")
    (HERE / "errors.txt").write_text("\n".join(errors()) + "\n")


if __name__ == "__main__":
    main()
