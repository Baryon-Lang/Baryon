//! `AstroBaryon`'s world coordinate systems, `astrobaryon.wcs` (roadmap 3.32.1), against the
//! systems and headers `AstroPy` 8.0.3 recorded in `tests/fixtures/wcs/`, its errors and the
//! reference page's example. The transformation is written from the FITS WCS papers rather
//! than from wcslib, so points agree within a few rounding errors, not to the bit.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;

/// How far, relative to the value, a pixel's area may stray from `AstroPy`'s: 0, every bit, on
/// every platform, since Baryon's maths functions are correctly rounded (roadmap 3.31.3).
const TOLERANCE: &str = "0";

/// Builds and runs the fixture program `program` in a package with the fixture files `files`,
/// and returns what it prints.
pub(super) fn fixture_output(name: &str, program: &str, files: &[&str]) -> io::Result<String> {
    let directory = package(name, &[("main.byn", program)])?;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/wcs");
    for file in files {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    fs::write(directory.join("tolerance.txt"), TOLERANCE)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// 180 random systems, 20 for each projection, map 40 pixels each to `AstroPy`'s world
/// coordinates within 1e-11 degrees and back within 1e-9 pixels, NaN where `AstroPy` gives
/// NaN, with `AstroPy`'s pixel scales and areas.
#[test]
fn systems_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/wcs.byn");
    let printed = fixture_output("astrobaryon-wcs", program, &["wcs.txt"])?;
    assert_eq!(printed, "done\n");
    Ok(())
}

/// 39 systems, every projection with equatorial and Galactic axes, `PC`, `CD` and `CROTA2`
/// matrices, frames and equinoxes given or defaulted, given poles, linear axes and SIP, write
/// the cards `AstroPy`'s `to_header` writes, in its order, with its values to 12 digits;
/// `relax=True` adds the SIP cards. The comments are Baryon's own (the chief designer, card
/// 203).
#[test]
fn headers_write_as_astropy_writes_them() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/to_header.byn");
    let printed = fixture_output("astrobaryon-wcs-to-header", program, &["to_header.fits"])?;
    assert_eq!(printed, include_str!("../fixtures/wcs/to_header.txt"));
    Ok(())
}

/// The date of an observation, given as `DATE-OBS` in 24 spellings, as `MJD-OBS` or as both, is
/// filled in and written by `to_header` as `AstroPy` does, and `calc_footprint` gives its corners
/// of four images, with and without SIP and to the pixels' centres and edges (roadmap 4.2.18.25).
#[test]
fn dates_and_footprints_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/dates.byn");
    let files = ["cd.fits", "crota.fits", "pc.fits", "sip.fits"];
    let printed = fixture_output("astrobaryon-wcs-dates", program, &files)?;
    assert_eq!(printed, include_str!("../fixtures/wcs/dates.txt"));
    Ok(())
}

/// Four FITS headers, with `CD`, `PC` and `CDELT`, `CROTA2` and `PV` cards, give `AstroPy`'s
/// world coordinates and pixels to nine decimals, and the header's image shape and frame.
#[test]
fn headers_read_as_astropy_reads_them() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/headers.byn");
    let files = ["cd.fits", "pc.fits", "crota.fits", "pv.fits"];
    let printed = fixture_output("astrobaryon-wcs-headers", program, &files)?;
    let expected = include_str!("../fixtures/wcs/headers.txt");
    assert_eq!(printed, format!("{expected}(10, 8) (8, 10) ICRS True\n"));
    Ok(())
}

/// Six headers with the plate solution of a Digitized Sky Survey image, alone or beside a system
/// near to it, give `AstroPy`'s reference pixels, frames and world coordinates to ten decimals of a
/// degree, 4e-7 arcseconds, and the pixels come back (issue #2862).
#[test]
fn survey_plates_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/plates.byn");
    let printed = fixture_output("astrobaryon-wcs-plates", program, &["plates.fits"])?;
    let expected = include_str!("../fixtures/wcs/plates.txt");
    assert_eq!(printed, format!("{expected}True\n"));
    Ok(())
}

/// 42 headers with older or unusual cards read as `AstroPy` reads them, world coordinates and
/// poles to nine decimals: `CROTAi` of either axis, `PC00i00j` and `CD00i00j`, one `CD` card,
/// `RADECSYS`, a `LATPOLE` as near to both poles, `LONPOLE` 999 and 90, `PVi_m` of the longitude,
/// spelled-out degrees, solar and bare axes, SIP beside SCAMP's distortion, a blank `RADESYS`,
/// and a frame given to axes that have none (roadmap 1.9.2017 to 1.9.2024, 1.9.2026, 1.9.2028,
/// 1.9.2030, 1.9.2031, 1.9.1362 and 1.9.1364).
#[test]
fn older_and_unusual_cards_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/cards.byn");
    let printed = fixture_output("astrobaryon-wcs-cards", program, &["cards.fits"])?;
    assert_eq!(printed, include_str!("../fixtures/wcs/cards.txt"));
    Ok(())
}

/// 22 headers with axes in arcseconds, arcminutes, milliarcseconds, radians or turns, with `CDELT`,
/// `CD` and `CROTA2` cards, are read in degrees as `AstroPy` reads them: reference value, unit,
/// pixel scales and world coordinates. Linear axes keep their unit, and a celestial axis in a
/// unit that is not an angle raises `ValueError` (roadmap 4.2.19.25).
#[test]
fn angles_are_read_in_degrees() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/units.byn");
    let printed = fixture_output("astrobaryon-wcs-units", program, &["units.fits"])?;
    let expected = include_str!("../fixtures/wcs/units.txt");
    let refused = ["m", "Arcsec", "hour"]
        .map(|unit| format!("CUNIT2: a celestial axis needs an angle, not '{unit}'\n"));
    assert_eq!(printed, format!("{expected}{}", refused.concat()));
    Ok(())
}

/// Each system that cannot map raises `ValueError` that says why, as do each SIP distortion that
/// cannot be made or used and each frame `AstroPy` finds none for or that is not built; points
/// outside a projection's domain give NaN.
#[test]
fn bad_systems_raise_their_errors() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-errors",
        include_str!("../fixtures/wcs/errors.byn"),
        "a TPV distortion without PV1_1 is not built: the convention takes it as 1, AstroPy as 0\n\
         CTYPE1 is RA---TAN, so CTYPE2 must be DEC--TAN, not GLAT-TAN\n\
         CTYPE1 is RA---TAN, so CTYPE2 must be DEC--TAN, not DEC--SIN\n\
         the matrix has no inverse: no CDELTi may be 0, and no row of PCi_j or CDi_j all 0, \
         not a number, or a multiple of another\n\
         no map has its reference point at latitude 10.0, in CRVALi, with LONPOLE 90.0: change \
         one of them, or delete LONPOLE\n\
         celestial axes in Hz are not built; use deg\n\
         CEA takes a PVi_1 above 0 and up to 1, the squared cosine of the latitude with true \
         scale, not 1.5\n\
         a system of 3 axes takes a coordinate for each, or an array with a row for each point\n\
         each point needs both coordinates, and there are 2 of the first and 1 of the second\n\
         the reference latitude, in CRVALi, is 95.0, not from -90 to 90\n\
         the reference latitude, in CRVALi, is -90.5, not from -90 to 90\n\
         the reference latitude, in CRVALi, is 350.5, not from -90 to 90\n\
         the reference latitude, in CRVALi, is 90.000000001, not from -90 to 90\n\
         the reference latitude, in CRVALi, is -90.000000001, not from -90 to 90\n\
         the reference latitude, in CRVALi, is nan, not from -90 to 90\n\
         a SIP polynomial has as many rows as columns, its order plus 1\n\
         `crpix` has the reference pixel's two numbers, not 1\n\
         `a` and `b` go together: give zeros for an axis that stays\n\
         `ap` and `bp` go together: give zeros for an axis that stays\n\
         `pix2foc` needs the polynomials `a` and `b`, and there are none\n\
         `foc2pix` needs the polynomials `ap` and `bp`, and there are none\n\
         fk4\n\
         no frame built here has the axes SLON-TAN and SLAT-TAN: it knows those of RA, GLON, \
         ELON and HLON\n\
         fk5\n\
         the system has no longitude and latitude: set CTYPEi, such as 'RA---TAN' and \
         'DEC--TAN'\n\
         `mode` is 'all', with the distortion, or 'wcs', without, not 'every'\n\
         (nan, nan) (nan, nan)\n\
         nan nan\n\
         (8.0, 11.0) False\n\
         True\n",
    )
}

/// At the edges of the all-sky maps, the poles and the antimeridian come back from their own
/// pixels, and points past an edge by a last bit are on the map while farther ones are not, as in
/// `AstroPy`; Galactic axes are Galactic whatever `RADESYS` says; and a matrix without an inverse
/// has celestial axes and a pixel area of 0 (roadmap 1.9.1293 to 1.9.1295).
#[test]
fn map_edges_and_frames_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/edges.byn");
    let printed = fixture_output("astrobaryon-wcs-edges", program, &[])?;
    assert_eq!(printed, include_str!("../fixtures/wcs/edges.txt"));
    Ok(())
}

/// 60 SIP distortions read from FITS headers move pixels to `AstroPy`'s focal plane to the bit,
/// map them to the sky within 1e-11 degrees, and back through `AstroPy`'s iteration within
/// 1e-8 pixels, failing to converge for the same points after the same iterations.
#[test]
fn sip_distortions_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/sip.byn");
    let printed = fixture_output("astrobaryon-wcs-sip", program, &["sip.txt", "sip.fits"])?;
    assert_eq!(printed, "done\n");
    Ok(())
}

/// Five FITS headers and an FK5 system made by hand give `AstroPy`'s `SkyCoord`s and pixels
/// to nine decimals: frames, positions, pixels from three frames, and the `utils` functions.
#[test]
fn sky_coordinates_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/wcs/skycoords.byn");
    let files = ["cd.fits", "pc.fits", "crota.fits", "pv.fits", "sip.fits"];
    let printed = fixture_output("astrobaryon-wcs-sky", program, &files)?;
    assert_eq!(printed, include_str!("../fixtures/wcs/skycoords.txt"));
    Ok(())
}

/// The reference page's example runs and prints the output the page shows.
#[test]
fn the_reference_s_wcs_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/astrobaryon-wcs.md");
    let block = page.split("```python\n").nth(1).unwrap_or_default();
    let program = &block[..block.find("```").unwrap_or_default()];
    let shown = page.split("```text\n").nth(1).unwrap_or_default();
    let shown = &shown[..shown.find("```").unwrap_or_default()];
    prints("astrobaryon-wcs-page", program, shown)
}

/// Systems whose native pole is a celestial pole, about right ascension 0.
const ZERO_LONGITUDE: &str = "\
from astrobaryon.wcs import WCS


def main() -> Raises[None, ValueError]:
    for projection in [\"CAR\", \"CEA\", \"MER\", \"AIT\"]:
        w = WCS(naxis=2)
        w.wcs.ctype = [f\"RA---{projection}\", f\"DEC--{projection}\"]
        w.wcs.crpix = Array([5.0, 5.0])
        w.wcs.crval = Array([0.0, 0.0])
        w.wcs.cdelt = Array([-0.5, 0.5])
        ra, dec = w.pixel_to_world_values(Array([4.0, 3.0, 5.0]), Array([4.0, 4.0, 4.0]))
        print(f\"{ra[0]} {ra[1]:.6f} {ra[2]:.6f} {dec[0]}\")
";

/// The reference pixel of an all-sky map about right ascension 0 is at 0, as wcslib gives it,
/// where it was at 360 (roadmap 1.9.2001, issue #1858).
#[test]
fn a_reference_at_zero_longitude_stays_at_zero() -> io::Result<()> {
    let line = "0.0 0.500000 359.500000 0.0\n";
    prints("astrobaryon-wcs-zero", ZERO_LONGITUDE, &line.repeat(4))
}

/// Coordinate systems whose header holds an angle no sky has, each about a pole or turned by
/// `LONPOLE`, read there and back.
const DAMAGED_ANGLES: &str = "\
from math import inf, isnan

from astrobaryon.wcs import WCS


def show(ra: f64, dec: f64, lonpole: f64) -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = [\"RA---TAN\", \"DEC--TAN\"]
    w.wcs.crval = Array([ra, dec])
    w.wcs.crpix = Array([1.0, 1.0])
    w.wcs.cdelt = Array([-0.01, 0.01])
    w.wcs.lonpole = lonpole
    lng, lat = w.pixel_to_world_values(Array([3.0]), Array([4.0]))
    x, y = w.world_to_pixel_values(Array([12.0]), Array([45.0]))
    print(f\"{lng[0]:.6f} {lat[0]:.6f} {isnan(x[0])} {isnan(y[0])}\")


def main() -> Raises[None, ValueError]:
    show(1e20, 90.0, 180.0)
    show(-1e20, 90.0, 180.0)
    show(inf, 90.0, 180.0)
    show(-inf, 90.0, 180.0)
    show(10.0, 45.0, 1e20)
    show(10.0, 45.0, -1e20)
    show(10.0, 45.0, inf)
    show(10.0, 45.0, 1e300)
";

/// A damaged header's huge or infinite `CRVAL` or `LONPOLE` gives an answer at once, where
/// turning it into range a turn at a time never ended. The first seven lines are `AstroPy`
/// 8.0.3's; the last angle is past the whole numbers an `int` holds.
#[test]
fn a_damaged_angle_never_hangs() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-damaged-angles",
        DAMAGED_ANGLES,
        "136.869898 89.950000 False False\n\
         -63.130102 89.950000 False False\n\
         nan 89.950000 True True\n\
         nan 89.950000 True True\n\
         10.021627 44.952398 False False\n\
         9.978373 44.952398 False False\n\
         nan nan True True\n\
         10.000000 45.050000 False False\n",
    )
}

/// Systems `AstroPy` maps and Baryon does not build yet, then types and parameters
/// wcslib does not know, and grism axes.
const REFUSED_CARDS: &str = "\
from astrobaryon.wcs import WCS


def shown(first: str, second: str, pv: list[tuple[int, int, f64]]) -> None:
    w = WCS(naxis=2)
    w.wcs.ctype = [first.copy(), second.copy()]
    w.wcs.cdelt = Array([0.5, 0.5])
    w.wcs.set_pv(pv.copy())
    try:
        print(w.pixel_to_world_values(0.0, 0.0), w.has_celestial)
    except ValueError as error:
        print(error.message, w.has_celestial)


def main() -> None:
    shown(\"RA---TAN\", \"DEC--TAN\", [(1, 1, 1.0), (1, 5, 0.1)])
    shown(\"RA---TPV\", \"DEC--TPV\", [(1, 1, 1.0), (2, 1, 1.0)])
    shown(\"DEC--TPV\", \"RA---TPV\", [(1, 1, 1.0), (2, 1, 1.0)])
    shown(\"RA---TAN\", \"DEC--TAN\", [(1, 1, 30.0)])
    shown(\"WAVE-LOG\", \"X\", [(1, 1, 1.0)])
    shown(\"ra---tan\", \"dec--tan\", [(1, 1, 1.0)])
    shown(\"XXXX-TAN\", \"YYYY-TAN\", [(1, 1, 1.0)])
    shown(\"RA---TAN\", \"DEC--TAN\", [(1, 40, 0.0)])
    shown(\"RA---SIN\", \"DEC--SIN\", [(1, 40, 0.0)])
    shown(\"WAVE-GRA\", \"X\", [(1, 1, 1.0)])
    shown(\"X\", \"FREQ-GRI\", [(1, 1, 1.0)])
    shown(\"XXXX-GRA\", \"X\", [(1, 1, 1.0)])
";

/// A header whose cards give a system that is not built raises `ValueError` saying so, where its
/// cards were left out of the result, and an axis type wcslib refuses raises too
/// (roadmap 1.9.2016, 1.9.2022, 1.9.2025, 1.9.2029, 1.9.1363 and 1.9.1365).
#[test]
fn cards_that_change_the_map_are_never_left_out() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-refused-cards",
        REFUSED_CARDS,
        "a TPV distortion without PV2_1 is not built: the convention takes it as 1, AstroPy as 0 \
         True\n\
         a TPV distortion with CDELTi other than 1 is not built: write the matrix as CDi_j, in \
         degrees True\n\
         a TPV distortion with the latitude first is not built yet True\n\
         a projection's own reference point, PVi_1 and PVi_2 of the longitude, is not built yet \
         True\n\
         the axis type WAVE-LOG is not built yet False\n\
         CTYPE1 is 'ra---tan', and no projection has the code 'tan': write a code such as \
         'TAN', in capitals False\n\
         CTYPE1 is 'XXXX-TAN', a TAN map of no longitude or latitude: start it with one, such \
         as 'RA---' or 'GLAT-' False\n\
         a TPV distortion has the terms PV1_0 to PV1_39: delete the card PV1_40 True\n\
         RA---SIN has no parameter PV1_40: delete its card True\n\
         the axis type WAVE-GRA is not built yet False\n\
         the axis type FREQ-GRI is not built yet False\n\
         CTYPE1 is 'XXXX-GRA', and no projection has the code 'GRA': write a code such as \
         'TAN', in capitals False\n",
    )
}

/// Systems whose reference point is a tenth of a millionth of a degree from a celestial pole, a
/// thousandth, or on it, one with a `LONPOLE` of its own, and a NaN pixel of an AIT map.
const NEAR_A_POLE: &str = "\
from math import nan

from astrobaryon.wcs import WCS


def shown(name: str, dec: f64, lonpole: f64) -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = [f\"RA---{name}\", f\"DEC--{name}\"]
    w.wcs.crval = Array([180.0, dec])
    w.wcs.crpix = Array([50.5, 50.5])
    w.wcs.cdelt = Array([-0.01, 0.01])
    w.wcs.lonpole = lonpole
    lng, lat = w.pixel_to_world_values(0.0, 10.0)
    x, y = w.world_to_pixel_values(lng, lat)
    print(f\"{name} {lng:.9f} {lat:.9f} {abs(x):.7f} {y:.7f}\")


def main() -> Raises[None, ValueError]:
    for name in [\"CAR\", \"MER\", \"CEA\", \"AIT\"]:
        shown(name, 89.9999999, nan)
    for dec in [89.999, 90.0, -89.9999999, -90.0]:
        shown(\"CAR\", dec, nan)
    shown(\"CAR\", 59.9999, 30.0)
    w = WCS(naxis=2)
    w.wcs.ctype = [\"RA---AIT\", \"DEC--AIT\"]
    print(w.pixel_to_world_values(nan, nan))
";

/// A map centred next to a celestial pole keeps its longitudes, which were 180 degrees out, and
/// a NaN pixel stays NaN. Every line is `AstroPy`'s but the one at -89.9999999, where wcslib
/// loses its digits (it gives 218.589950018): there the values are a 40-digit calculation's.
#[test]
fn a_map_next_to_a_pole_keeps_its_longitudes() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-near-a-pole",
        NEAR_A_POLE,
        "CAR 231.410042911 89.366717917 0.0000000 10.0000000\n\
         MER 231.410264188 89.366719868 0.0000000 10.0000000\n\
         CEA 231.409821627 89.366715965 0.0000000 10.0000000\n\
         AIT 231.410572322 89.366710807 0.0000000 10.0000000\n\
         CAR 231.339405023 89.366093755 0.0000000 10.0000000\n\
         CAR 51.410049982 89.366717979 0.0000000 10.0000000\n\
         CAR 308.589942947 -89.366718041 0.0000000 10.0000000\n\
         CAR 308.589950018 -89.366717979 0.0000000 10.0000000\n\
         CAR 180.804811177 60.491353531 0.0000000 10.0000000\n\
         (nan, nan)\n",
    )
}

/// Prints the pixels of two longitudes at each pole on maps centred on the equator.
const AT_THE_POLES: &str = "\
from astrobaryon.wcs import WCS


def show(name: str, longitude: f64, lonpole: f64) -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = [f\"GLON-{name}\", f\"GLAT-{name}\"]
    w.wcs.crval = Array([longitude, 0.0])
    w.wcs.crpix = Array([180.5, 90.5])
    w.wcs.cdelt = Array([-1.0, 1.0])
    w.wcs.lonpole = lonpole
    line = name.copy()
    for latitude in [90.0, -90.0]:
        for lng in [120.0, -75.0]:
            x, y = w.world_to_pixel_values(lng, latitude)
            line += f\" {x:.6f} {y:.6f}\"
    print(line)


def main() -> Raises[None, ValueError]:
    show(\"CAR\", 0.0, 180.0)
    show(\"CEA\", 266.4, 180.0)
    show(\"CAR\", -120.0, 0.0)
    show(\"AIT\", 0.0, 180.0)
";

/// A position at a pole of the sky keeps its longitude on a map that draws the pole as a line,
/// where every one got the pixel of longitude 0 (issue #2236). The values are `AstroPy`'s.
#[test]
fn the_poles_of_an_all_sky_map_keep_their_longitudes() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-at-the-poles",
        AT_THE_POLES,
        "CAR 59.500000 179.500000 254.500000 179.500000 59.500000 -0.500000 254.500000 -0.500000\n\
         CEA 325.900000 146.795780 160.900000 146.795780 325.900000 32.204220 160.900000 32.204220\n\
         CAR 299.500000 179.500000 134.500000 179.500000 299.500000 -0.500000 134.500000 -0.500000\n\
         AIT 179.500000 170.528468 179.500000 170.528468 179.500000 8.471532 179.500000 8.471532\n",
    )
}

/// Writes the header of three pairs of axes named `H`, and prints the comments of their types.
const SOLAR_COMMENTS: &str = "\
from astrobaryon.wcs import WCS


def main() -> Raises[None, KeyError | ValueError]:
    for head, name in [(\"HL\", \"ON-CAR\"), (\"HPL\", \"N-TAN\"), (\"HGL\", \"N-CAR\")]:
        w = WCS(naxis=2)
        w.wcs.ctype = [head + name, head + name.replace(\"N-\", \"T-\").replace(\"O\", \"A\")]
        for card in w.to_header().cards:
            if card.keyword.startswith(\"CTYPE\"):
                print(card.comment)
";

/// `to_header` names helioprojective and heliographic axes as what they are, not helioecliptic
/// (roadmap 1.9.1364).
#[test]
fn solar_axes_are_named_in_their_comments() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-solar-comments",
        SOLAR_COMMENTS,
        "Helioecliptic longitude, CAR projection\n\
         Helioecliptic latitude, CAR projection\n\
         Helioprojective longitude, TAN projection\n\
         Helioprojective latitude, TAN projection\n\
         Heliographic longitude, CAR projection\n\
         Heliographic latitude, CAR projection\n",
    )
}

/// Asks a cube for a point, for its system without a partner on the sky and for a distortion.
const CUBE_ERRORS: &str = "\
import fits
from astrobaryon.wcs import WCS


def main() -> None:
    header = fits.Header()
    header[\"NAXIS\"] = 3
    header[\"CTYPE1\"] = \"RA---SIN\"
    header[\"CTYPE2\"] = \"DEC--SIN\"
    header[\"CTYPE3\"] = \"FREQ\"
    for case in range(6):
        try:
            w = WCS(header)
            if case == 0:
                print(w.pixel_to_world_values(1.0, 2.0))
            elif case == 1:
                print(w.sub([1, 3]).naxis)
            elif case == 2:
                print(w.sub(4).naxis)
            elif case == 3:
                print(WCS(naxis=2).celestial.naxis)
            elif case == 4:
                w.wcs.pc[0, 2] = 0.5
                print(w.celestial.naxis)
            else:
                header[\"A_ORDER\"] = 2
                header[\"B_ORDER\"] = 2
                print(WCS(header).naxis)
        except KeyError as missing:
            print(missing)
        except ValueError as error:
            print(error)
    print(WCS(naxis=3).has_celestial)
";

/// A system of more than two axes says how to take out the image's, and `sub` says why it cannot
/// (roadmap 4.2.18.48).
#[test]
fn a_cube_says_what_it_cannot_do() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-cube-errors",
        CUBE_ERRORS,
        "a system of 3 axes takes a coordinate for each, or an array with a row for each point\n\
         a longitude or a latitude is alone: the CTYPEi need one of each, such as 'RA---TAN' \
         and 'DEC--TAN'\n\
         [1, 2, 3, 4] are not axes of the system: give numbers from 1 to 3, each once, or 0 for \
         a new axis\n\
         a system without a longitude and a latitude has no celestial part\n\
         the matrix joins axis 1 to axis 3, which would be left out: keep both\n\
         a SIP distortion is of two axes, and the header has 3: take the image's with `naxis=2`\n\
         False\n",
    )
}

/// Asks spectra for points they cannot give.
const SPECTRUM_ERRORS: &str = "\
import fits
from astrobaryon.wcs import WCS


def spectrum(kind: str, unit: str) -> fits.Header:
    header = fits.Header()
    header[\"NAXIS\"] = 1
    header[\"CTYPE1\"] = kind
    header[\"CUNIT1\"] = unit
    return header


def main() -> Raises[None, KeyError | ValueError]:
    cases = [
        (\"WAVE\", \"furlong\"), (\"FREQ\", \"mHz\"), (\"VRAD\", \"KM/S\"), (\"WAVE-LOG\", \"m\"),
        (\"RA---TAN\", \"deg\"),
    ]
    for kind, unit in cases:
        try:
            print(WCS(spectrum(kind, unit)).pixel_to_world_values(1.0))
        except ValueError as error:
            print(error)
    w = WCS(spectrum(\"WAVE\", \"nm\"))
    try:
        print(w.pixel_to_world_values(1.0, 2.0, 3.0))
    except ValueError as error:
        print(error)
    try:
        print(WCS(naxis=2).spectral.naxis)
    except ValueError as error:
        print(error)
    cube = WCS(naxis=3)
    cube.wcs.pc[2, 2] = 0.0
    try:
        print(cube.pixel_to_world_values(1.0, 2.0, 3.0))
    except ValueError as error:
        print(error)
    cube.wcs.pc[2, 2] = 1.0
    cube.wcs.ctype = [\"RA---TPV\", \"DEC--TPV\", \"FREQ\"]
    cube.wcs.set_pv([(1, 1, 1.0), (2, 1, 1.0)])
    try:
        print(cube.pixel_to_world_values(1.0, 2.0, 3.0))
    except ValueError as error:
        print(error)
";

/// A spectral axis in a unit that is not its kind's, a type that is not built and the wrong number
/// of coordinates each say so (roadmap 4.2.18.49).
#[test]
fn a_spectrum_says_what_it_cannot_do() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-spectrum-errors",
        SPECTRUM_ERRORS,
        "CUNIT1: 'furlong' is not a unit of WAVE that is read\n\
         CUNIT1: 'mHz' is not a unit of FREQ that is read\n\
         CUNIT1: 'KM/S' is not a unit of VRAD that is read\n\
         the axis type WAVE-LOG is not built yet\n\
         a longitude or a latitude is alone: the CTYPEi need one of each, such as 'RA---TAN' \
         and 'DEC--TAN'\n\
         a row of points has a coordinate for each of the 1 axes, not 3\n\
         a system without a frequency, wavelength or velocity has no spectrum\n\
         the matrix has no inverse: no CDELTi may be 0, and no row of PCi_j or CDi_j all 0, \
         not a number, or a multiple of another\n\
         a TPV distortion of a cube is not built: `celestial` gives the two axes it bends\n",
    )
}

/// Sets up projections without the parameters they need, or with ones no map has.
const PARAMETER_ERRORS: &str = "\
from astrobaryon.wcs import WCS


def tried(name: str, values: list[tuple[int, int, f64]]) -> Raises[None, ValueError]:
    w = WCS(naxis=2)
    w.wcs.ctype = [\"RA---\" + name, \"DEC--\" + name]
    w.wcs.set_pv(values)
    print(name, w.pixel_to_world_values(0.0, 0.0))


def main():
    for name in [\"COP\", \"COE\", \"COD\", \"COO\", \"BON\", \"ZPN\", \"NCP\", \"AZP\", \"GLS\"]:
        try:
            tried(name, [])
        except ValueError as error:
            print(name, error)
    for name, first, second in [(\"CYP\", 1.0, 0.0), (\"HPX\", 0.0, 3.0), (\"COE\", 0.0, 10.0)]:
        try:
            tried(name, [(2, 1, first), (2, 2, second)])
        except ValueError as error:
            print(name, error)
";

/// A projection without a parameter that has no default says so, and so do parameters that give no
/// map (roadmap 4.2.18.50).
#[test]
fn projections_say_which_parameters_they_cannot_take() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-parameters",
        PARAMETER_ERRORS,
        "COP COP has no cone with PVi_1 nan and PVi_2 0.0: PVi_1 of the latitude axis, halfway \
         between its two standard latitudes, must be given, not be 0, and keep both of them \
         between the poles\n\
         COE COE has no cone with PVi_1 nan and PVi_2 0.0: PVi_1 of the latitude axis, halfway \
         between its two standard latitudes, must be given, not be 0, and keep both of them \
         between the poles\n\
         COD COD has no cone with PVi_1 nan and PVi_2 0.0: PVi_1 of the latitude axis, halfway \
         between its two standard latitudes, must be given, not be 0, and keep both of them \
         between the poles\n\
         COO COO has no cone with PVi_1 nan and PVi_2 0.0: PVi_1 of the latitude axis, halfway \
         between its two standard latitudes, must be given, not be 0, and keep both of them \
         between the poles\n\
         BON BON needs its standard latitude, PVi_1 of the latitude axis\n\
         ZPN ZPN needs its polynomial: a PVi_m of the latitude axis that is not 0, with m \
         above 0\n\
         NCP an NCP map cannot touch the sky on the equator: its reference latitude, in \
         CRVALi, must not be 0\n\
         AZP the AZP projection is not built yet\n\
         GLS the GLS projection is not built yet\n\
         CYP CYP takes a PVi_2 that is not 0 and not PVi_1 with the sign changed; here PVi_1 \
         is 1.0 and PVi_2 0.0\n\
         HPX HPX takes a PVi_1 and a PVi_2 above 0, its facets around and its rows, not 0.0 \
         and 3.0\n\
         COE COE has no cone with PVi_1 0.0 and PVi_2 10.0: PVi_1 of the latitude axis, \
         halfway between its two standard latitudes, must be given, not be 0, and keep both of \
         them between the poles\n",
    )
}

/// More points than one core takes alone, both ways, each beside the same point sent alone.
const MANY_POINTS: &str = "\
from astrobaryon.wcs import WCS, NoConvergence, Sip


def main() -> Raises[None, ValueError | NoConvergence]:
    checked = 0
    for declination in [90.0, 2.5]:
        w = WCS(naxis=2)
        w.wcs.ctype = [\"RA---TAN-SIP\", \"DEC--TAN-SIP\"]
        w.wcs.crpix = Array([512.5, 512.5])
        w.wcs.crval = Array([150.0, declination])
        w.wcs.cdelt = Array([-0.0002, 0.0002])
        a, b = Array.zeros((3, 3)), Array.zeros((3, 3))
        a[2, 0] = 1.3e-6
        b[1, 1] = -2.3e-6
        w.sip = Sip(a, b, None, None, Array([500.0, 520.0]))
        x, y = Array.zeros(700), Array.zeros(700)
        for k in range(700):
            x[k] = float((k * 37) % 1024) + 0.25
            y[k] = float((k * 101) % 1024)
        ra, dec = w.all_pix2world(x, y, 0)
        plain_ra, plain_dec = w.wcs_pix2world(x, y, 0)
        plain_x, plain_y = w.wcs_world2pix(ra, dec, 0)
        focal_x, focal_y = w.pix2foc(x, y, 0)
        for k in range(700):
            one_x, one_y = Array([x[k]]), Array([y[k]])
            one_ra, one_dec = w.all_pix2world(one_x, one_y, 0)
            assert one_ra[0] == ra[k] and one_dec[0] == dec[k]
            one_ra, one_dec = w.wcs_pix2world(one_x, one_y, 0)
            assert one_ra[0] == plain_ra[k] and one_dec[0] == plain_dec[k]
            first, second = w.wcs_world2pix(ra[k:k + 1], dec[k:k + 1], 0)
            assert first[0] == plain_x[k] and second[0] == plain_y[k]
            first, second = w.pix2foc(one_x, one_y, 0)
            assert first[0] == focal_x[k] and second[0] == focal_y[k]
            checked += 1
        back_x, back_y = w.all_world2pix(ra, dec, 0)
        assert abs(back_x - x).max() < 1.0e-4 and abs(back_y - y).max() < 1.0e-4
    print(checked)
";

/// Points mapped on every core come out as each does alone, bit for bit, with and without a SIP
/// distortion, about a pole and away from it (roadmap 4.2.14.13).
#[test]
fn many_points_map_as_each_does_alone() -> io::Result<()> {
    prints("astrobaryon-wcs-many", MANY_POINTS, "1400\n")
}

/// Points through the projections that need no parameters and the TPV distortion, in both orders of
/// the axes, about both celestial poles and elsewhere, on pixels and angles whole and not, past the
/// maps' edges too; each beside the same point sent alone.
const MANY_PROJECTIONS: &str = "\
from astrobaryon.wcs import WCS


def same(a: f64, b: f64) -> bool:
    return a == b or (a != a and b != b)


def main() -> Raises[None, ValueError]:
    checked, outside = 0, 0
    zenithal = [\"TAN\", \"SIN\", \"ARC\", \"ZEA\", \"STG\", \"TPV\"]
    others = [\"CAR\", \"CEA\", \"MER\", \"AIT\", \"SFL\", \"PAR\"]
    newer = [\"MOL\", \"CYP\", \"PCO\", \"HPX\"]
    for code in zenithal + others + newer:
        for case in range(4):
            w = WCS(naxis=2)
            swapped = case % 2 == 1 and code != \"TPV\"
            w.wcs.ctype = [\"RA---\" + code, \"DEC--\" + code]
            lon = [0.0, 150.1, 210.0, -30.0][case]
            lat = [0.0, 2.2, 90.0, -90.0][case]
            if code not in zenithal:
                lat = 0.0
            w.wcs.crval = Array([lon, lat])
            if swapped:
                w.wcs.ctype = [\"DEC--\" + code, \"RA---\" + code]
                w.wcs.crval = Array([lat, lon])
            w.wcs.crpix = Array([9.0, 9.0])
            w.wcs.cdelt = Array([-9.0, 5.0])
            if code == \"TPV\":
                w.wcs.cdelt = Array([1.0, 1.0])
                w.wcs.cd = Array([[-9.0, 0.1], [0.2, 5.0]])
                w.wcs.set_pv([(1, 1, 1.01), (1, 7, 1.0e-5), (2, 1, 0.99), (2, 4, 1.0e-4)])
            for count in [15, 16, 300]:
                x, y = Array.zeros(count), Array.zeros(count)
                first, second = Array.zeros(count), Array.zeros(count)
                for k in range(count):
                    x[k] = float(k % 17) + (0.3 if k % 3 == 0 else 0.0)
                    y[k] = float(k // 17)
                    first[k] = float((k * 45) % 720 - 360) + (0.7 if k % 5 == 0 else 0.0)
                    second[k] = float((k * 15) % 195 - 90)
                if swapped:
                    first, second = second.copy(), first.copy()
                a, b = w.wcs_pix2world(x, y, 0)
                c, d = w.wcs_world2pix(first, second, 0)
                for k in range(count):
                    e, f = w.pixel_to_world_values(x[k], y[k])
                    assert same(a[k], e) and same(b[k], f)
                    e, f = w.world_to_pixel_values(first[k], second[k])
                    assert same(c[k], e) and same(d[k], f)
                    checked += 1
                    outside += int(a[k] != a[k]) + int(c[k] != c[k])
    print(checked, outside > 1000)
    none = Array.zeros(0)
    a, b = WCS(naxis=2).wcs_pix2world(none, none, 0)
    print(len(a), len(b))
";

/// Points mapped a block at a time come out as each does alone, bit for bit (roadmap 4.2.14.14).
#[test]
fn blocks_of_points_map_as_each_does_alone() -> io::Result<()> {
    prints(
        "astrobaryon-wcs-blocks",
        MANY_PROJECTIONS,
        "21184 True\n0 0\n",
    )
}
