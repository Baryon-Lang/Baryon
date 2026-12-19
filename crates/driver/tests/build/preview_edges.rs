//! Preview features at the edge of their inputs (Neon's after-tag issues): Photutils,
//! convolution, statistics, cosmology and `ndimage` refuse sizes and angles they cannot hold
//! with `ValueError`, where each panicked or hung; the FITS table reader and the catalogs
//! refuse damaged files and settings; and units and `SkyCoord` give `AstroPy`'s results where
//! a conversion or a motion was dropped.
use super::{baryon_build, package, panic_report, program_command, stderr};

/// The program of [`library_sizes_past_what_they_hold_raise`].
const LIBRARY_EDGES: &str = r#"from math import inf, nan
from astrobaryon import units as u
from astrobaryon.convolution import Gaussian1DKernel, Gaussian2DKernel
from astrobaryon.cosmology import CosmologyError, FlatLambdaCDM, Planck18
from astrobaryon.stats import sigma_clip
from ndimage import affine_transform, correlate1d, gaussian_filter1d
from photutils.aperture import BoundingBox, CircularAperture, EllipticalAperture
from photutils.datasets import make_noise_image
from photutils.detection import StarFinder


def photutils() -> None:
    try:
        far = CircularAperture((1e19, 1e19), 2.0)
        print(len(far.bbox))
    except ValueError as error:
        print(error.message)
    try:
        tilted = EllipticalAperture((1.0, 1.0), 2.0, 1.0, theta=nan)
        print(len(tilted.bbox))
    except ValueError as error:
        print(error.message)
    try:
        print(len(CircularAperture((2.0, 2.0), 1.0).to_mask("subpixel", subpixels=3037000500)))
    except ValueError as error:
        print(error.message)
    big = 4611686018427387904
    try:
        box = BoundingBox(-big, big, -big, big)
        print(box.shape)
    except ValueError as error:
        print(error.message)
    try:
        print(make_noise_image((-1, 5), distribution="gaussian", mean=0.0, stddev=1.0, seed=1))
    except ValueError as error:
        print(error.message)
    try:
        print(make_noise_image((2, 2), distribution="poisson", mean=-5.0, seed=1))
    except ValueError as error:
        print(error.message)
    try:
        finder = StarFinder(1.0, Array.zeros((0, 0)))
        print(finder.threshold)
    except ValueError as error:
        print(error.message)


def kernels() -> None:
    try:
        kernel = Gaussian2DKernel(1.0, mode="oversample", factor=0)
        print(kernel.array.shape)
    except ValueError as error:
        print(error.message)
    for width in [nan, inf]:
        try:
            line = Gaussian1DKernel(width)
            print(line.array.shape)
        except ValueError as error:
            print(error.message)
    try:
        print(sigma_clip(Array([1.0, 2.0, 3.0, 4.0]), sigma=0.1))
    except ValueError as error:
        print(error.message)


def cosmology() -> None:
    try:
        model = FlatLambdaCDM(H0=70.0 * u.km / u.s / u.Mpc, Om0=0.3, Neff=nan)
        print(model.Neff)
    except ValueError as error:
        print(error.message)
    try:
        planck = Planck18()
        print(planck.z_at_value("age", 5.0 * u.Gyr, zmin=nan, zmax=0.5))
    except ValueError as error:
        print(error.message)
    except CosmologyError as error:
        print(error.message)


def images() -> Raises[None, RuntimeError | ValueError]:
    print(correlate1d(Array.zeros(0), Array([1.0, 2.0]), mode="nearest"))
    try:
        print(gaussian_filter1d(Array([1.0, 2.0, 3.0]), inf))
    except ValueError as error:
        print(error.message)
    image = Array([[1.0, 2.0], [3.0, 4.0]])
    print(affine_transform(image, Array([0.0, 1.0]), offset=0.0, mode="nearest"))


def main() -> Raises[None, RuntimeError | ValueError]:
    photutils()
    kernels()
    cosmology()
    images()
"#;

/// The program of [`damaged_tables_and_catalogs_are_refused`].
const TABLE_EDGES: &str = r#"import fits
from math import inf
from astrobaryon.coordinates import Catalog, Catalogs, NameResolveError, SkyCoord


class Row(Struct):
    x: f64


class Star(Struct):
    ID: f64
    RA: f64
    DEC: f64


def block(cards: list[str]) -> Array[u8, 1]:
    """One header block of `cards`, then `END`, padded with spaces."""
    out = Array.fill((2880,), u8(32))
    at = 0
    for card in cards:
        raw = card.encode()
        out[at : at + len(raw)] = raw
        at += 80
    end = "END".encode()
    out[at : at + 3] = end
    return out


def table(rows: str, width: str, form: str, axes: str) -> Raises[str, OSError | ValueError]:
    """What reading a table whose header gives `rows`, `width`, `form` and the primary HDU's
    `axes` raises."""
    whole = Array.fill((8640,), u8(0))
    whole[0:2880] = block(["SIMPLE  =                    T", "BITPIX  =                    8",
                           f"NAXIS   = {axes:>20}", "NAXIS1  =                    1"])
    whole[2880:5760] = block([
        "XTENSION= 'BINTABLE'", "BITPIX  =                    8", "NAXIS   =                    2",
        f"NAXIS1  = {width:>20}", f"NAXIS2  = {rows:>20}", "PCOUNT  =                    0",
        "GCOUNT  =                    1", "TFIELDS =                    1", "TTYPE1  = 'x'",
        f"TFORM1  = '{form}'",
    ])
    whole.tofile("table.fits")
    try:
        frame: DataFrame[Row] = fits.getdata("table.fits", ext=1)
        return f"{len(frame)} rows"
    except OSError as error:
        return error.strerror


def lookup(catalog: Owned[Catalog], name: str) -> Raises[str, OSError | NameResolveError]:
    """Where `catalog` puts `name`, or the `ValueError` it raises."""
    catalogs = Catalogs()
    catalogs.add(catalog)
    try:
        found = SkyCoord.from_name(name, catalogs)
        return f"{found.ra.degree} {found.dec.degree}"
    except ValueError as error:
        return error.message


def main() -> Raises[None, OSError | ValueError | NameResolveError]:
    print(table("2305843009213693952", "8", "1D", "0"))
    print(table("9223372036854775807", "8", "1D", "0"))
    print(table("1", "8", "2305843009213693952D", "0"))
    print(table("9223372036854775807", "0", "0D", "0"))
    print(table("0", "8", "1D", "2000000000"))
    fixed = Catalog(
        "fw.dat", col_names=["name", "ra", "dec"], col_starts=[-1, 7, 13], col_ends=[5, 11, 17],
        names=["name"], ra="ra", dec="dec",
    )
    print(lookup(fixed, "Vega"))
    print(lookup(Catalog("tab.ecsv", names=["name"], ra="ra", dec="dec"), "Vega"))
    stars: DataFrame[Star] = DataFrame({
        "ID": Array([1e25, inf, 42.0]), "RA": Array([10.0, 20.0, 30.0]),
        "DEC": Array([1.0, 2.0, 3.0]),
    })
    fits.writeto("numbers.fits", stars)
    print(lookup(Catalog("numbers.fits", names=["ID"], ra="RA", dec="DEC"), "42"))
"#;

/// The program of [`unit_conversions_and_space_motions_match_astropy`].
const UNIT_EDGES: &str = r#"from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.time import Time

D: Final = 2.0 * u.kpc


class C(Struct):
    def __init__(self):
        pass

    def check(self, b: bool) -> str:
        return f"bool:{b}"

    def check(self, n: i64) -> str:
        return f"i64:{n}"


def optional_array() -> Quantity[Array[f64, 1], u.pc] | None:
    return Array([3.0, 4.0]) * u.kpc


def owned(x: Owned[Quantity[Array[f64, 1], u.pc] | None]) -> f64:
    return -1.0 if x is None else x.value[0]


def defaulted(x: Quantity[u.pc] | None = D) -> f64:
    return -1.0 if x is None else x.value


def units() -> None:
    x: Quantity[Array[f64, 1], u.pc] | None = Array([1.0, 2.0]) * u.kpc
    if x is not None:
        print(x)
    y = optional_array()
    if y is not None:
        print(y)
    a1 = Array([1.0, 2.0]) * u.kpc
    a2 = Array([3.0, 4.0]) * u.kpc
    print(owned(a1 if True else a2), defaulted())
    print(C().check(1.0 * u.km > 1500.0 * u.m))
    print(((1.0 * u.mag / u.mmag) ** 0.5).to(u.dimensionless_unscaled))


def sky() -> Raises[None, ValueError]:
    t0 = Time("2016-01-01 12:00:00", scale="tdb")
    t1 = Time("2026-01-01 12:00:00", scale="tdb")
    t2 = Time("2050-01-01 12:00:00", scale="tdb")
    barnard = SkyCoord(
        ra=269.4520769 * u.deg, dec=4.6933649 * u.deg, distance=1.8282 * u.pc,
        pm_ra_cosdec=-801.551 * u.mas / u.yr, pm_dec=10362.394 * u.mas / u.yr,
        radial_velocity=-110.11 * u.km / u.s, obstime=t0,
    )
    later = barnard.apply_space_motion(t1)
    latest = later.apply_space_motion(t2)
    print(later.pm_ra_cosdec.value, later.radial_velocity.value)
    print(latest.ra.degree, latest.dec.degree, latest.distance.value)
    here = SkyCoord(
        ra=269.45 * u.deg, dec=4.69 * u.deg, distance=0.0 * u.pc,
        pm_ra_cosdec=-800.0 * u.mas / u.yr, pm_dec=10300.0 * u.mas / u.yr,
        radial_velocity=-110.0 * u.km / u.s, obstime=t0,
    )
    through = here.apply_space_motion(t1)
    print(through.ra.degree, through.dec.degree, through.distance.value)
    try:
        print(SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, distance=-5.0 * u.pc).ra.degree)
    except ValueError as error:
        print(error.message)
    try:
        print(SkyCoord(ra=10.0 * u.deg, dec=20.0 * u.deg, frame="galactic").ra.degree)
    except ValueError as error:
        print(error.message)
    try:
        print(SkyCoord(ra=10.0 * u.deg, l=20.0 * u.deg, dec=30.0 * u.deg).ra.degree)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, ValueError]:
    units()
    sky()
"#;

/// Sizes, angles and counts past what an image, a kernel or a model can hold raise
/// `ValueError` with the reference library's message (roadmap 1.9.1017 to 1.9.1019,
/// 1.9.1023, 1.9.1024, 1.9.1041, 1.9.1042, 1.9.1044, 1.9.1049, 1.9.1084 and 1.9.1194); an
/// empty or NaN input gives what the reference gives (roadmap 1.9.1043, 1.9.1048 and
/// 1.9.1051).
#[test]
fn library_sizes_past_what_they_hold_raise() {
    let program = LIBRARY_EDGES;
    let directory = package("preview-library-edges", &[("main.byn", program)]).unwrap();
    let (built, executable) = baryon_build(&directory).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = program_command(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
'positions' must be within 2**52 pixels of the origin
'theta' must be a finite angle
subpixels must be at most 3037000499, whose square fits an int
the box must span at most 2**63 - 1 pixels on each side
negative dimensions are not allowed
lam < 0 or lam is NaN
zero-size array to reduction operation maximum which has no identity
factor must be a positive integer, got 0
cannot convert float NaN to integer
cannot convert float infinity to integer
[nan nan nan nan]
cannot convert float NaN to integer
zmin and zmax must be finite, got nan and 0.5
[]
cannot convert float infinity to integer
[[nan nan]
 [nan nan]]
"
    );
}

/// A FITS table header whose sizes pass `2**63 - 1` bytes, or whose `NAXIS` passes the
/// standard's 999, raises `OSError` as a damaged file does, where the reader overflowed or
/// hung (roadmap 1.9.1052 to 1.9.1054); a fixed-width catalog with a negative column bound and
/// an ECSV file with another delimiter raise `ValueError` (roadmap 1.9.1120, 1.9.1123); and a
/// numeric name column holding infinity and `1e25` is read (roadmap 1.9.1121).
#[test]
fn damaged_tables_and_catalogs_are_refused() {
    let program = TABLE_EDGES;
    let files = [
        ("main.byn", program),
        (
            "fw.dat",
            "Vega   10.0  20.0
",
        ),
        (
            "tab.ecsv",
            "# %ECSV 1.0
# ---
# datatype:
# - {name: name, datatype: string}
# - {name: ra, datatype: float64}
# - {name: dec, datatype: float64}
# delimiter: \";\"
name;ra;dec
Vega;279.234;38.783
",
        ),
    ];
    let directory = package("preview-table-edges", &files).unwrap();
    let (built, executable) = baryon_build(&directory).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = program_command(&executable)
        .current_dir(directory.join("package"))
        .output()
        .unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
table.fits: the data's size does not fit in 2**63 - 1 bytes
table.fits: the data's size does not fit in 2**63 - 1 bytes
table.fits: the card TFORM1 does not hold a column's type
table.fits: the card NAXIS2 must be below 2**63 - 1, to count a frame's rows
table.fits: the card NAXIS must be between 0 and 999
fw.dat: col_starts and col_ends must be 0 or more
tab.ecsv: only space and comma are allowed for delimiter in ECSV format
30.0 3.0
"
    );
}

/// A quantity converted into an optional array quantity builds (roadmap 1.9.463); a
/// conditional `Owned` argument and a `Final` default are converted (roadmap 1.9.461,
/// 1.9.462); an overloaded call converts its argument once (roadmap 1.9.984); and
/// `(u.mag / u.mmag) ** 0.5` is a unit (roadmap 1.9.1113). `apply_space_motion` keeps the
/// motion at the new time and takes a distance of zero as a distance (roadmap 1.9.459,
/// 1.9.460), and `SkyCoord` refuses a negative distance and names its frame does not use
/// (roadmap 1.9.464, 1.9.465), each as `AstroPy` 8.0.3 does.
#[test]
fn unit_conversions_and_space_motions_match_astropy() {
    let program = UNIT_EDGES;
    let directory = package("preview-unit-edges", &[("main.byn", program)]).unwrap();
    let (built, executable) = baryon_build(&directory).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = program_command(&executable).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
[1000. 2000.] pc
[3000. 4000.] pc
1000.0 2000.0
bool:False
31.622776601683793
-802.572710129312 -110.06454817132973
269.44446390608516 4.791441202702105 1.82437259348327
89.44999999999997 -4.6899999999999995 0.0011247246231444988
Distance must be >= 0. To allow negative distance values, you must explicitly \
pass in a `Distance` object with the argument 'allow_negative=True'.
Unrecognized keyword argument(s) 'ra', 'dec'
Unrecognized keyword argument(s) 'l'
"
    );
}

/// `RectBivariateSpline` with no points and a degree outside 1 to 5 stops with `SciPy`'s
/// message before it reads a point (roadmap 1.9.1110).
#[test]
fn a_spline_with_a_bad_degree_and_no_points_names_the_degree() {
    let program = r"from interpolate import RectBivariateSpline


def main():
    spline = RectBivariateSpline(
        Array.zeros(0), Array([0.0, 1.0, 2.0, 3.0]), Array.zeros((0, 4)),
        bbox=[0.0, 1.0, 0.0, 3.0], kx=-1,
    )
    print(spline.fp)
";
    let directory = package("preview-spline-degree", &[("main.byn", program)]).unwrap();
    let (built, executable) = baryon_build(&directory).unwrap();
    assert!(built.status.success(), "{}", stderr(&built));
    let ran = program_command(&executable).output().unwrap();
    assert!(!ran.status.success());
    assert!(
        panic_report(&ran).starts_with(
            "panic: assertion failed: degrees_ok, \"Error on entry, no approximation returned.\""
        ),
        "{}",
        stderr(&ran)
    );
}
