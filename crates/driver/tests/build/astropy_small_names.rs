//! Small names of `AstroPy` that everyday scripts use (roadmap 4.2.19.33): the text of a cosmology,
//! the largest of many angles, whether an image shows a position and how large its pixels are, the
//! covariance of a linear fit, and see-through error bars. The expected text is what `AstroPy`
//! 8.0.3 prints for the same program.

use super::examples::prints;
use super::{baryon_build, package, stderr};
use std::process::Command;
use std::{fs, io};

/// The program, whose `matrix` prints seven digits of a covariance, since `AstroPy` solves through
/// LAPACK.
const PROGRAM: &str = r#"import astrobaryon.units as u
import fits
from astrobaryon.coordinates import Angle, Latitude, Longitude, SkyCoord
from astrobaryon.cosmology import (
    Flatw0waCDM, FlatLambdaCDM, FlatwCDM, FLRW, LambdaCDM, Planck18, w0wzCDM, wpwaCDM, WMAP9, wCDM,
)
from astrobaryon.modeling.fitting import (
    DogBoxLSQFitter, LevMarLSQFitter, LinearLSQFitter, LMLSQFitter, NonFiniteValueError,
    TRFLSQFitter,
)
from astrobaryon.modeling.models import Linear1D, Planar2D, Polynomial1D
from astrobaryon.wcs import WCS
from linalg import LinAlgError


def matrix(found: Array[f64, 2] | None):
    if found is None:
        print("None")
        return
    for value in found.copy().reshape(found.size):
        print(f"{value:.6e}")


def found(fitter: LinearLSQFitter):
    match fitter.fit_info:
        case None:
            print("no fit")
        case info:
            matrix(info.param_cov)


def main() -> Raises[None, KeyError | LinAlgError | NonFiniteValueError | ValueError]:
    models: list[FLRW] = [
        Planck18(), WMAP9(), FlatLambdaCDM(H0=70.0, Om0=0.3),
        FlatLambdaCDM(70.0, 0.3, Tcmb0=2.7 * u.K, m_nu=0.1 * u.eV, Neff=3.9),
        LambdaCDM(70.5, 0.3, 0.7, Tcmb0=2.7 * u.K, m_nu=Array([0.0, 0.0123456789123, 1e-9]) * u.eV),
        wpwaCDM(70.0, 0.3, 0.7, wp=-0.9, wa=0.1, zp=0.5), w0wzCDM(70.0, 0.3, 0.7, w0=-0.9, wz=0.1),
        Flatw0waCDM(70.0, 0.3, w0=-0.9), wCDM(70.0, 0.3, 0.7, w0=-0.8), FlatwCDM(70.0, 0.3),
    ]
    for model in models:
        print(model)
        print(f"{model!r}")
    lat = Latitude(Array([10.0, 80.5, -20.0, 80.5]), "deg")
    print(lat.argmax(), lat.argmin(), lat.max(), lat.min())
    lon = Longitude(Array([1.5, 20.0, 23.0]), "hourangle")
    print(lon.argmax(), lon.argmin(), lon.max(), lon.min())
    ang = Angle(Array([1.5, -400.0, 23.0]), "deg")
    print(ang.argmax(), ang.argmin(), ang.max(), ang.min())
    w = WCS(naxis=2)
    w.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    w.wcs.crpix = Array([50.5, 40.5])
    w.wcs.crval = Array([150.1, 2.2])
    w.wcs.cdelt = Array([-0.0002, 0.0003])
    centre = SkyCoord(150.1, 2.2, unit="deg")
    print(w.footprint_contains(centre))
    w.pixel_shape = (100, 80)
    print(w.footprint_contains(centre), w.footprint_contains(SkyCoord(330.1, -2.2, unit="deg")))
    print(w.footprint_contains(centre.galactic))
    lons = Array([150.1, 150.109, 150.111, 330.1, 150.1])
    many = SkyCoord(lons, Array([2.2, 2.2, 2.2, -2.2, 2.2121]), unit="deg")
    print(w.footprint_contains(many))
    print(w.proj_plane_pixel_scales()[0].to(u.arcsec), w.proj_plane_pixel_scales()[1])
    print(w.proj_plane_pixel_area())
    x = Array([0.0, 1.0, 2.0, 3.0, 4.0, 5.5])
    y = Array([1.0, 3.1, 4.9, 7.2, 8.8, 12.4])
    e = Array([1.0, 2.0, 1.0, 0.5, 1.0, 3.0])
    fitter = LinearLSQFitter(calc_uncertainties=True)
    for weighted in [False, True]:
        how: Array[f64, 1] | None = e.copy() if weighted else None
        fit = fitter(Linear1D(), x, y, weights=how)
        found(fitter)
        poly = fitter(Polynomial1D(2), x, y, weights=how)
        found(fitter)
    held = Linear1D()
    held.intercept.value = 1.0
    held.intercept.fixed = True
    fitter(held, x, y)
    found(fitter)
    fitter(Planar2D(), x, y, e)
    found(fitter)
    fitter(Linear1D(), x[:2], y[:2])
    found(fitter)
    levmar = LevMarLSQFitter(calc_uncertainties=True)
    levmar(Linear1D(), x, y)
    match levmar.fit_info:
        case None:
            print("no fit")
        case info:
            matrix(info.param_cov)
    trf = TRFLSQFitter(calc_uncertainties=True)
    trf(Linear1D(), x, y)
    match trf.fit_info:
        case None:
            print("no fit")
        case trust:
            matrix(trust.param_cov)
    dogbox = DogBoxLSQFitter(calc_uncertainties=True)
    dogbox(Linear1D(), x, y)
    match dogbox.fit_info:
        case None:
            print("no fit")
        case dogleg:
            matrix(dogleg.param_cov)
    lm = LMLSQFitter(calc_uncertainties=True)
    lm(Linear1D(), x, y)
    match lm.fit_info:
        case None:
            print("no fit")
        case damped:
            matrix(damped.param_cov)
"#;

/// What `AstroPy` prints for the same calls.
const EXPECTED: &str = r#"FlatLambdaCDM(name="Planck18", H0=67.66 km / (Mpc s), Om0=0.30966, Tcmb0=2.7255 K, Neff=3.046, m_nu=[0.   0.   0.06] eV, Ob0=0.04897)
FlatLambdaCDM(name='Planck18', H0=<Quantity 67.66 km / (Mpc s)>, Om0=0.30966, Tcmb0=<Quantity 2.7255 K>, Neff=3.046, m_nu=<Quantity [0.  , 0.  , 0.06] eV>, Ob0=0.04897)
FlatLambdaCDM(name="WMAP9", H0=69.32 km / (Mpc s), Om0=0.2865, Tcmb0=2.725 K, Neff=3.04, m_nu=[0. 0. 0.] eV, Ob0=0.04628)
FlatLambdaCDM(name='WMAP9', H0=<Quantity 69.32 km / (Mpc s)>, Om0=0.2865, Tcmb0=<Quantity 2.725 K>, Neff=3.04, m_nu=<Quantity [0., 0., 0.] eV>, Ob0=0.04628)
FlatLambdaCDM(H0=70.0 km / (Mpc s), Om0=0.3, Tcmb0=0.0 K, Neff=3.04, m_nu=None, Ob0=0.0)
FlatLambdaCDM(name=None, H0=<Quantity 70. km / (Mpc s)>, Om0=0.3, Tcmb0=<Quantity 0. K>, Neff=3.04, m_nu=None, Ob0=0.0)
FlatLambdaCDM(H0=70.0 km / (Mpc s), Om0=0.3, Tcmb0=2.7 K, Neff=3.9, m_nu=[0.1 0.1 0.1] eV, Ob0=0.0)
FlatLambdaCDM(name=None, H0=<Quantity 70. km / (Mpc s)>, Om0=0.3, Tcmb0=<Quantity 2.7 K>, Neff=3.9, m_nu=<Quantity [0.1, 0.1, 0.1] eV>, Ob0=0.0)
LambdaCDM(H0=70.5 km / (Mpc s), Om0=0.3, Ode0=0.7, Tcmb0=2.7 K, Neff=3.04, m_nu=[0.00000000e+00 1.23456789e-02 1.00000000e-09] eV, Ob0=0.0)
LambdaCDM(name=None, H0=<Quantity 70.5 km / (Mpc s)>, Om0=0.3, Ode0=0.7, Tcmb0=<Quantity 2.7 K>, Neff=3.04, m_nu=<Quantity [0.00000000e+00, 1.23456789e-02, 1.00000000e-09] eV>, Ob0=0.0)
wpwaCDM(H0=70.0 km / (Mpc s), Om0=0.3, Ode0=0.7, Tcmb0=0.0 K, Neff=3.04, m_nu=None, Ob0=0.0, wp=-0.9, wa=0.1, zp=0.5 redshift)
wpwaCDM(name=None, H0=<Quantity 70. km / (Mpc s)>, Om0=0.3, Ode0=0.7, Tcmb0=<Quantity 0. K>, Neff=3.04, m_nu=None, Ob0=0.0, wp=-0.9, wa=0.1, zp=<Quantity 0.5 redshift>)
w0wzCDM(H0=70.0 km / (Mpc s), Om0=0.3, Ode0=0.7, Tcmb0=0.0 K, Neff=3.04, m_nu=None, Ob0=0.0, w0=-0.9, wz=0.1)
w0wzCDM(name=None, H0=<Quantity 70. km / (Mpc s)>, Om0=0.3, Ode0=0.7, Tcmb0=<Quantity 0. K>, Neff=3.04, m_nu=None, Ob0=0.0, w0=-0.9, wz=0.1)
Flatw0waCDM(H0=70.0 km / (Mpc s), Om0=0.3, Tcmb0=0.0 K, Neff=3.04, m_nu=None, Ob0=0.0, w0=-0.9, wa=0.0)
Flatw0waCDM(name=None, H0=<Quantity 70. km / (Mpc s)>, Om0=0.3, Tcmb0=<Quantity 0. K>, Neff=3.04, m_nu=None, Ob0=0.0, w0=-0.9, wa=0.0)
wCDM(H0=70.0 km / (Mpc s), Om0=0.3, Ode0=0.7, Tcmb0=0.0 K, Neff=3.04, m_nu=None, Ob0=0.0, w0=-0.8)
wCDM(name=None, H0=<Quantity 70. km / (Mpc s)>, Om0=0.3, Ode0=0.7, Tcmb0=<Quantity 0. K>, Neff=3.04, m_nu=None, Ob0=0.0, w0=-0.8)
FlatwCDM(H0=70.0 km / (Mpc s), Om0=0.3, Tcmb0=0.0 K, Neff=3.04, m_nu=None, Ob0=0.0, w0=-1.0)
FlatwCDM(name=None, H0=<Quantity 70. km / (Mpc s)>, Om0=0.3, Tcmb0=<Quantity 0. K>, Neff=3.04, m_nu=None, Ob0=0.0, w0=-1.0)
1 2 80d30m00s -20d00m00s
2 0 23h00m00s 1h30m00s
2 1 23d00m00s -400d00m00s
False
True False
True
[ True  True False False  True]
0.7200000000000001 arcsec 0.0003 deg
5.999999999999986e-08 deg2
2.426783e-03
-6.269189e-03
-6.269189e-03
2.436894e-02
3.948686e-02
-2.597402e-02
3.577244e-03
-2.597402e-02
2.857716e-02
-4.765176e-03
3.577244e-03
-4.765176e-03
8.696559e-04
9.310424e-04
-3.452019e-03
-3.452019e-03
1.710253e-02
3.075438e-02
-2.608952e-02
3.755887e-03
-2.608952e-02
3.050114e-02
-4.736143e-03
3.755887e-03
-4.736143e-03
7.514890e-04
6.641759e-04
1.650020e+01
-8.058159e+00
7.603688e+00
-8.058159e+00
3.944497e+00
-3.770451e+00
7.603688e+00
-3.770451e+00
3.988577e+00
None
2.426783e-03
-6.269189e-03
-6.269189e-03
2.436894e-02
2.426783e-03
-6.269189e-03
-6.269189e-03
2.436894e-02
2.426783e-03
-6.269189e-03
-6.269189e-03
2.436894e-02
2.426783e-03
-6.269189e-03
-6.269189e-03
2.436894e-02
"#;

/// Every name gives what `AstroPy`'s gives.
#[test]
fn small_names_give_what_astropy_gives() -> io::Result<()> {
    prints("astropy-small-names", PROGRAM, EXPECTED)
}

/// `alpha` of `errorbar` is the opacity of the bars, the caps and the points, as matplotlib's.
#[test]
fn error_bars_are_see_through() -> io::Result<()> {
    let program = r#"
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    x = Array([1.0, 2.0, 3.0])
    ax.errorbar(x, x, yerr=0.3, xerr=0.2, fmt="o", capsize=4.0, alpha=0.4)
    ax.errorbar(x, 2.0 * x, 0.1 * x, fmt="-", alpha=0.7)
    ax.savefig("bars.svg")
"#;
    let directory = package("see-through-error-bars", &[("main.byn", program)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    let svg = fs::read_to_string(directory.join("bars.svg"))?;
    // Two sets of bars, two of caps and one of points; then bars and a line.
    assert_eq!(svg.matches("opacity=\"0.4\"").count(), 5, "{svg}");
    assert_eq!(svg.matches("stroke-opacity=\"0.7\"").count(), 2, "{svg}");
    Ok(())
}

/// The scales of a cube's pixels, the frequency axis first or last, of systems of one to three axes
/// off the sky, and of an image whose axes are in arcseconds, whose scales are degrees still, as
/// `AstroPy` gives them; and a cube shows the positions its image does, where `AstroPy` raises.
#[test]
fn a_cubes_pixels_have_the_scales_astropy_gives() -> io::Result<()> {
    let program = r#"
import fits

from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.wcs import WCS
from astrobaryon.wcs.utils import is_proj_plane_distorted, non_celestial_pixel_scales
from astrobaryon.wcs.utils import proj_plane_pixel_area, proj_plane_pixel_scales


def main() -> Raises[None, KeyError | ValueError]:
    for names in [["RA---TAN", "DEC--TAN", "FREQ"], ["FREQ", "RA---TAN", "DEC--TAN"]]:
        w = WCS(naxis=3)
        w.wcs.ctype = names.copy()
        w.wcs.crpix = Array([50.0, 40.0, 30.0])
        w.wcs.crval = Array([150.0, 2.0, 3.0])
        w.wcs.cdelt = Array([-0.001, 0.002, 0.004])
        print(proj_plane_pixel_scales(w), f"{proj_plane_pixel_area(w):.12e}")
        print(f"{w.proj_plane_pixel_area():.12e}", is_proj_plane_distorted(w))
    for n in [1, 2, 3]:
        line = WCS(naxis=n)
        steps: Array[f64, 1] = Array.zeros(n)
        for i in range(n):
            steps[i] = -2.0 * f64(i + 1)
        line.wcs.cdelt = steps.copy()
        print(proj_plane_pixel_scales(line), non_celestial_pixel_scales(line))
    sun = WCS(naxis=2)
    sun.wcs.ctype = ["RA---TAN", "DEC--TAN"]
    sun.wcs.cunit = ["arcsec", "arcsec"]
    sun.wcs.cdelt = Array([0.6, 0.6])
    print(sun.proj_plane_pixel_scales()[0], f"{sun.proj_plane_pixel_area():.12e}")
    header = fits.Header()
    header["NAXIS"] = 3
    for axis, name in enumerate(["FREQ", "RA---TAN", "DEC--TAN"]):
        header[f"NAXIS{axis + 1}"] = 100
        header[f"CTYPE{axis + 1}"] = name
        header[f"CRPIX{axis + 1}"] = 50.0
        header[f"CRVAL{axis + 1}"] = 2.0
        header[f"CDELT{axis + 1}"] = 0.001
    cube = WCS(header)
    print(cube.footprint_contains(SkyCoord(2.0, 2.0, unit="deg")))
    print(cube.footprint_contains(SkyCoord(Array([2.0, 3.0]), Array([2.0, 2.0]), unit="deg")))
    try:
        print(cube.proj_plane_pixel_scales())
    except ValueError as error:
        print(error)
"#;
    let expected = "\
[0.001 0.002 0.004] 2.000000000000e-06
2.000000000000e-06 deg2 True
[0.001 0.002 0.004] 8.000000000000e-06
8.000000000000e-06 deg2 True
[2.] [2.] deg
[2. 4.] [2. 4.] deg
[2. 4. 6.] [2. 4. 6.] deg
0.00016666666666666666 deg 2.777777777778e-08 deg2
True
[ True False]
the axes of a cube have units of their own: take `celestial` first
";
    prints("astropy-cube-scales", program, expected)
}
