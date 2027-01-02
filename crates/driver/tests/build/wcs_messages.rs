//! What the errors of `astrobaryon.wcs` say where no other test prints them (roadmap 3.32.10): what
//! is wrong, in Baryon's own words, and what to do about it.

use super::examples::prints;
use std::io;

/// Projections without a code or with a parameter there is not, arrays of two lengths, headers with
/// half a distortion, and points the iteration cannot find.
const MISTAKES: &str = "\
import fits
from astrobaryon.wcs import WCS, NoConvergence, Prjprm
from math import nan


def parts(case: int) -> Raises[None, ValueError]:
    prj = Prjprm()
    if case == 0:
        prj.set()
    elif case == 1:
        prj.code = \"tan\"
        prj.set()
    elif case == 2:
        print(prj.get_pvi(30))
    elif case == 3:
        prj.set_pvi(-1, 1.0)
    else:
        prj.code = \"TAN\"
        prj.prjx2s(Array([1.0, 2.0]), Array([1.0]))


def headers(case: int) -> Raises[None, KeyError | ValueError]:
    header = fits.Header([\"CTYPE1  = 'RA---TAN-SIP'\", \"CTYPE2  = 'DEC--TAN-SIP'\"])
    if case == 0:
        header[\"A_ORDER\"] = 2
    elif case == 1:
        header[\"BP_ORDER\"] = 2
    elif case == 2:
        header[\"A_ORDER\"] = 2
        header[\"B_ORDER\"] = 2
    else:
        cube = WCS(naxis=3)
        cube.pixel_to_world_values(Array([1.0, 2.0]), Array([1.0, 2.0]), Array([1.0]))
    print(WCS(header).naxis)


def unpaired() -> Raises[None, KeyError | ValueError]:
    cube = WCS(naxis=3)
    cube.wcs.ctype = [\"FREQ\", \"RA---TAN\", \"DEC--SIN\"]
    cube.pixel_to_world_values(Array([1.0]), Array([1.0]), Array([1.0]))


def iterated(maxiter: int, far: f64, adaptive: bool) -> Raises[None, KeyError | ValueError]:
    header = fits.Header([\"CTYPE1  = 'RA---TAN-SIP'\", \"CTYPE2  = 'DEC--TAN-SIP'\"])
    for name in [\"CRPIX1\", \"CRPIX2\"]:
        header[name] = 50.0
    for name in [\"A_ORDER\", \"B_ORDER\"]:
        header[name] = 2
    header[\"CDELT1\"] = -0.001
    header[\"CDELT2\"] = 0.001
    header[\"A_2_0\"] = 1e-2
    w = WCS(header)
    ra, dec = w.wcs_pix2world(Array([49.0, 49.0 + far]), Array([49.0, 49.0]), 0)
    try:
        w.all_world2pix(ra, dec, 0, tolerance=1e-9, maxiter=maxiter, adaptive=adaptive)
    except NoConvergence as error:
        print(error.message)


def main() -> Raises[None, KeyError | ValueError]:
    for case in range(5):
        try:
            parts(case)
        except ValueError as error:
            print(error)
    for case in range(4):
        try:
            headers(case)
        except ValueError as error:
            print(error)
    try:
        unpaired()
    except ValueError as error:
        print(error)
    iterated(2, 3.0, True)
    iterated(20, 400.0, False)
";

/// What `MISTAKES` prints.
const SAID: &str = "\
no projection has the code '   ': set `code` to one such as 'TAN', in capitals
no projection has the code 'tan': set `code` to one such as 'TAN', in capitals
the parameters of a projection are PVi_0 to PVi_29, not PVi_30
the parameters of a projection are PVi_0 to PVi_29, not PVi_-1
each point needs both coordinates, and there are 2 of the first and 1 of the second
the SIP distortion has a card A_ORDER and no B_ORDER: it needs both
the SIP distortion has a card BP_ORDER and no AP_ORDER: it needs both
a SIP distortion is counted from the reference pixel: add the cards CRPIX1 and CRPIX2
each point needs all three coordinates, and there are 2, 2 and 1 of them
RA---TAN goes with DEC--TAN, not DEC--SIN
1 of 2 points are not yet within `tolerance` after 2 steps: raise `maxiter` or `tolerance`
1 of 2 points did not settle on a pixel within 2 steps: raise `maxiter`, try `adaptive=True`, or \
leave out those in `divergent`, mostly far from the image
";

/// Each of `MISTAKES` says what is wrong and what to do.
#[test]
fn mistakes_say_what_to_do() -> io::Result<()> {
    prints("astrobaryon-wcs-messages", MISTAKES, SAID)
}
