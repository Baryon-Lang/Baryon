//! What eighteen everyday jobs of an astronomer missed (roadmap 4.2.19.43): velocity corrections at
//! many times without `kind`, `mas` of an angle, the sum of two FITS headers, and `where` and
//! `elinewidth` in plots. The expected numbers and headers are `AstroPy` 8.0.3's.

use super::examples::prints;
use std::io;

/// Corrections at many times, angles and headers, as `AstroPy` has them.
#[test]
fn corrections_angles_and_headers_match_astropy() -> io::Result<()> {
    let program = r#"
import fits
from astrobaryon import units as u
from astrobaryon.coordinates import Angle, EarthLocation, SkyCoord
from astrobaryon.time import Time
from astrobaryon.utils.iers import IERSRangeError


def main() -> Raises[None, OSError | ValueError | IERSRangeError]:
    star = SkyCoord(ra=150.0 * u.deg, dec=2.0 * u.deg)
    site = EarthLocation(lon=-155.0 * u.deg, lat=20.0 * u.deg, height=4000.0 * u.m)
    times = Time(Array([60000.0, 60100.0]), format="mjd", scale="utc")
    for speed in star.radial_velocity_correction(obstime=times, location=site).value:
        print(f"{speed:.2f}")
    print(f"{Angle(0.5 * u.arcsec).mas:.9f} {star.ra.mas:.3f} {star.dec.mas:.3f}")
    many = SkyCoord(ra=Array([1.0, 2.0]) * u.deg, dec=Array([-1.0, 2.0]) * u.deg)
    print(f"{many.ra.mas[1]:.3f} {many.dec.mas[0]:.3f} {Angle(Array([0.5]), 'arcsec').mas[0]:.9f}")
    first = fits.Header()
    first["OBJECT"] = "M31"
    first["EXPTIME"] = 30.0
    second = fits.Header()
    second["OBJECT"] = "M33"
    second["FILTER"] = "r"
    for card in (first + second).cards:
        print(card.keyword, len(first), len(second))
"#;
    let expected = "\
-1697.29
-27969.18
500.000000000 540000000.000 7200000.000
7200000.000 -3600000.000 500.000000000
OBJECT 2 2
EXPTIME 2 2
OBJECT 2 2
FILTER 2 2
";
    prints("astropy-everyday-gaps", program, expected)
}

/// `where` fills the runs of points for which it is true and no other, between curves and between
/// heights, and `elinewidth` changes the bars alone.
#[test]
fn filled_runs_and_bars_have_their_ends_and_widths() -> io::Result<()> {
    let program = r##"
import byplot as plt


def paths(name: str, sign: str) -> Raises[list[str], OSError | ValueError]:
    with open(name) as file:
        return [line.strip() for line in file.read().split("\n") if sign in line]


def main() -> Raises[None, OSError | ValueError]:
    x = Array.linspace(0.0, 10.0, 11)
    ax = plt.axes()
    ax.set_xlim(0.0, 10.0)
    ax.set_ylim(0.0, 10.0)
    seen = (x > 1.5) & (x < 4.5) | (x > 7.5)
    ax.fill_between(x, 2.0, 4.0, color="#123456", where=seen)
    ax.fill_between(x, x, 0.0, color="#654321", where=x < 2.5)
    ax.savefig("filled.svg")
    for line in paths("filled.svg", "#123456") + paths("filled.svg", "#654321"):
        print(line)
    bars = plt.axes()
    bars.errorbar(x, x, yerr=0.5, color="#123456", linewidth=3.0, elinewidth=0.5)
    bars.errorbar(x, x, yerr=0.5, color="#654321", linewidth=2.0)
    bars.savefig("bars.svg")
    for line in paths("bars.svg", "#123456") + paths("bars.svg", "#654321"):
        print(line)
"##;
    let expected = r##"<path d="M129.024 254.362L164.736 254.362L200.448 254.362L200.448 201.139L164.736 201.139L129.024 201.139ZM343.296 254.362L379.008 254.362L414.720 254.362L414.720 201.139L379.008 201.139L343.296 201.139Z" clip-path="url(#axes)" fill="#123456"/>
<path d="M57.600 307.584L93.312 280.973L129.024 254.362L129.024 307.584L93.312 307.584L57.600 307.584Z" clip-path="url(#axes)" fill="#654321"/>
<path d="M73.833 295.488L73.833 273.495M106.298 273.495L106.298 251.503M138.764 251.503L138.764 229.510M171.229 229.510L171.229 207.517M203.695 207.517L203.695 185.524M236.160 185.524L236.160 163.532M268.625 163.532L268.625 141.539M301.091 141.539L301.091 119.546M333.556 119.546L333.556 97.553M366.022 97.553L366.022 75.561M398.487 75.561L398.487 53.568" clip-path="url(#axes)" fill="none" stroke="#123456" stroke-width="0.5" stroke-linecap="butt" stroke-linejoin="round"/>
<path d="M73.833 284.492L106.298 262.499L138.764 240.506L171.229 218.513L203.695 196.521L236.160 174.528L268.625 152.535L301.091 130.543L333.556 108.550L366.022 86.557L398.487 64.564" clip-path="url(#axes)" fill="none" stroke="#123456" stroke-width="3.0" stroke-linecap="square" stroke-linejoin="round"/>
<path d="M73.833 295.488L73.833 273.495M106.298 273.495L106.298 251.503M138.764 251.503L138.764 229.510M171.229 229.510L171.229 207.517M203.695 207.517L203.695 185.524M236.160 185.524L236.160 163.532M268.625 163.532L268.625 141.539M301.091 141.539L301.091 119.546M333.556 119.546L333.556 97.553M366.022 97.553L366.022 75.561M398.487 75.561L398.487 53.568" clip-path="url(#axes)" fill="none" stroke="#654321" stroke-width="2.0" stroke-linecap="butt" stroke-linejoin="round"/>
<path d="M73.833 284.492L106.298 262.499L138.764 240.506L171.229 218.513L203.695 196.521L236.160 174.528L268.625 152.535L301.091 130.543L333.556 108.550L366.022 86.557L398.487 64.564" clip-path="url(#axes)" fill="none" stroke="#654321" stroke-width="2.0" stroke-linecap="square" stroke-linejoin="round"/>
"##;
    prints("plot-everyday-gaps", program, expected)
}
