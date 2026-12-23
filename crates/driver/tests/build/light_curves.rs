//! `TimeSeries.read` of `astrobaryon.timeseries`: light curves of the TESS and Kepler telescopes
//! read into a frame with a column of times (roadmap 4.2.6.10, decision 0100, rule 8), as
//! `AstroPy` 8.0.3 reads them.
//!
//! The files are those of `tests/fixtures/light_curves`, which `generate.py` there wrote.

use super::time_columns::run;
use std::io;

/// Reads a light curve of each telescope, uses the frame, keeps it in an ECSV file, then reads one
/// without its times.
const CURVES: &str = r#"
from astrobaryon import units as u
from astrobaryon.table import Table
from astrobaryon.time import Time
from astrobaryon.timeseries import TimeSeries, fold


class Light(Struct):
    time: Time
    flux: Quantity[f32, u.electron / u.s]
    quality: i32
    pos_corr1: Quantity[u.pix]
    mom_centr1: Quantity[u.pix]


class Flag(Struct):
    quality: i64 | None


def main() -> Raises[None, OSError | ValueError]:
    for name in ["tess.fits", "kepler.fits"]:
        curve: DataFrame[Light] = TimeSeries.read(name, format=name, columns={"flux": "sap_flux"})
        print(curve[["time", "flux", "quality", "pos_corr1"]])
        print(curve.mom_centr1)
        print(curve.time.jd1, curve.time.jd2, curve.time.scale)
        good = curve[(curve.quality == 0) & (curve.time > curve.time[0])]
        print(good.flux.to(u.electron / u.min))
        print(fold(good.time, period=0.05 * u.day))
        Table.write(good, "good.ecsv", overwrite=True)
        again: DataFrame[Light] = Table.read("good.ecsv")
        print(again.time.isot)
    flags: DataFrame[Flag] = TimeSeries.read("tess.fits", format="tess.fits")
    print(flags)
"#;

/// What [`CURVES`] prints. The dates are those `generate.py` prints for `AstroPy`.
const CURVES_PRINTED: &str = r"
                     time          flux  quality  pos_corr1
                           electron / s                 pix
0 2018-07-25T18:00:00.000   1000.628662        0   0.606636
1 2018-07-25T18:58:45.120           NaN        0   0.543625
2 2018-07-25T19:28:07.680   1000.524475      128   0.935072
3 2018-07-25T20:26:52.800   1001.807983        0   0.002739
[100.29971189 100.02831967 100.12428328 100.64718951] pix
[2458325. 2458325. 2458325. 2458325.] [0.25   0.2908 0.3112 0.352 ] tdb
[     nan 60108.48] electron / min
[  0.         967.68000001] s
['2018-07-25T18:58:45.120' '2018-07-25T20:26:52.800']
                     time          flux  quality  pos_corr1
                           electron / s                 pix
0 2009-05-13T00:00:00.000   1001.727905        0   0.827703
1 2009-05-13T00:58:45.120           NaN        0   0.549594
2 2009-05-13T01:28:07.680    993.484192      128   0.027559
3 2009-05-13T02:26:52.800   1002.231873        0   0.538143
[100.20345524 100.75036467 100.28040876 100.9807372 ] pix
[2454964. 2454965. 2454965. 2454965.] [ 0.5    -0.4592 -0.4388 -0.398 ] tdb
[      nan 60133.914] electron / min
[  0.   967.68] s
['2009-05-13T00:58:45.120' '2009-05-13T02:26:52.800']
   quality
0        0
1        0
2      128
3        0
";

/// The rows without a time are dropped from every column, the names are in small letters, the units
/// `e-/s` and `pixels` are read, and the times have `AstroPy`'s bits.
#[test]
fn light_curves_have_the_times_astropy_gives() -> io::Result<()> {
    let files = ["light_curves/tess.fits", "light_curves/kepler.fits"];
    let (printed, _) = run("light-curves", CURVES, &files, &[])?;
    assert_eq!(printed, CURVES_PRINTED.trim_start_matches('\n'));
    Ok(())
}

/// Reads what cannot be read, and prints why.
const REFUSED: &str = r#"
from astrobaryon.time import Time
from astrobaryon.timeseries import TimeSeries


class Plain(Struct):
    time: f64


class Late(Struct):
    quality: Time


class Bare(Struct):
    sap_flux: f64


class Lost(Struct):
    flux: f64


def plain(path: str, format: str) -> Raises[None, OSError]:
    try:
        frame: DataFrame[Plain] = TimeSeries.read(path, format=format)
    except ValueError as error:
        print(error.message)


def main() -> Raises[None, OSError]:
    plain("tess.fits", "tess.fits")
    plain("tess.fits", "fits")
    plain("pixels.fits", "tess.fits")
    plain("stars.fits", "kepler.fits")
    try:
        late: DataFrame[Late] = TimeSeries.read("tess.fits", format="tess.fits")
    except ValueError as error:
        print(error.message)
    try:
        bare: DataFrame[Bare] = TimeSeries.read("tess.fits", format="tess.fits")
    except ValueError as error:
        print(error.message)
    try:
        lost: DataFrame[Lost] = TimeSeries.read("tess.fits", format="tess.fits")
    except ValueError as error:
        print(error.message)
"#;

/// What [`REFUSED`] prints, one line for each file or column.
const REFUSED_PRINTED: &str = r"tess.fits: the column 'time' holds times; declare the field as a `Time`
tess.fits: `TimeSeries.read` reads the formats 'tess.fits' and 'kepler.fits', not 'fits'; `Table.read` reads other tables
pixels.fits: Extension 'LIGHTCURVE' not found.
stars.fits: Keyword 'TELESCOP' not found.
tess.fits: the column 'quality' holds int32, not times; read it as that type and make a `Time` of it
tess.fits: the column 'sap_flux' has the unit 'electron/s', which its field would lose; declare the field as a `Quantity`
tess.fits: the table has no column 'flux'; it has time, timecorr, sap_flux, quality, pos_corr1, mom_centr1
";

/// A file that is not a light curve, a format of another kind, and a field that does not fit its
/// column are errors that name the file.
#[test]
fn what_is_not_a_light_curve_is_named() -> io::Result<()> {
    let files = [
        "light_curves/tess.fits",
        "light_curves/pixels.fits",
        "fits_units/stars.fits",
    ];
    let (printed, _) = run("light-curves-refused", REFUSED, &files, &[])?;
    assert_eq!(printed, REFUSED_PRINTED.trim_start_matches('\n'));
    Ok(())
}
