//! Frames with columns of sky positions, built and run (roadmap 4.2.6.5, decision 0100, rule 7):
//! what each operation on a frame does to such a column.

use super::time_columns::run;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Every operation that keeps the rows or chooses among them, on stars with and without a distance.
const STARS: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import SkyCoord
from astrobaryon.time import Time


class Star(Struct):
    name: str
    place: SkyCoord
    flux: Quantity[u.Jy]


class Flag(Struct):
    name: str
    good: bool


class Seen(Struct):
    place: SkyCoord


def main() -> Raises[None, ValueError]:
    stars = DataFrame([
        Star("a", SkyCoord(ra=10.5 * u.deg, dec=-5.0 * u.deg), 1.5 * u.Jy),
        Star("b", SkyCoord("00h42m44.3s", "+41d16m09s"), 0.5 * u.Jy),
        Star("a", SkyCoord(ra=20.25 * u.deg, dec=41.2 * u.deg, distance=3.0 * u.pc), 2.5 * u.Jy),
    ])
    print(stars)
    m31 = SkyCoord(ra=10.68 * u.deg, dec=41.27 * u.deg)
    print(stars[stars.place.dec.degree > 41.25])
    print(stars.sort_values("flux").place.ra.degree)
    print(stars[1:].place.galactic.l.degree)
    print(stars.head(1), len(stars.place), stars.place[1].separation(m31).degree)
    for star in stars.itertuples():
        print(star.name, star.place.ra.degree, star.flux)
    for name, group in stars.groupby("name"):
        print(name, group.place.dec.degree)
    print(concat([stars, stars[:1]]).place.distance)
    print(stars.merge(DataFrame([Flag("a", True)]), on="name"))
    print(stars.copy().assign(near=m31)[["name", "near"]])
    moved = stars.copy()
    moved.place = stars.place.galactic
    print(moved)
    print(moved.assign(l=stars.place.galactic.l.degree).drop(columns=["place", "flux"]))
    # A position in degrees beside one a transform left in radians.
    mixed = DataFrame([Seen(stars.place[0]), Seen(moved_back(stars.place[1]))])
    print(mixed, mixed[0:0])
    print(concat([mixed, DataFrame([Seen(stars.place[2])])]).place.ra.degree)
    # Motions and times of observation stay with their rows.
    seen = Time(["2025-01-01", "2025-01-02"], scale="tt")
    fast = SkyCoord(
        ra=Array([1.0, 2.0]) * u.deg, dec=Array([3.0, 4.0]) * u.deg,
        pm_ra_cosdec=Array([5.0, 6.0]) * u.mas / u.yr, pm_dec=Array([7.0, 8.0]) * u.mas / u.yr,
        obstime=seen,
    )
    twice = concat([DataFrame({"place": fast[1:]}), DataFrame({"place": fast[:1]})])
    last = twice.place[0]
    when = last.obstime
    if when is not None:
        print(last.pm_dec, when.iso, len(twice))
    print(DataFrame({"place": stars.place[2:].galactocentric}))


def moved_back(place: SkyCoord) -> SkyCoord:
    """`place`, held as a transform holds it."""
    return place.galactic.icrs
"#;

/// What [`STARS`] prints.
const STARS_PRINTED: &str = r"  name                                    place  flux
                                     deg,deg,pc    Jy
0    a                            10.5,-5.0,nan   1.5
1    b 10.684583333333332,41.26916666666666,nan   0.5
2    a                           20.25,41.2,3.0   2.5
  name                                place  flux
                                    deg,deg    Jy
0    b 10.684583333333332,41.26916666666666   0.5
[10.68458333 10.5        20.25      ]
[121.17424437 128.89576962]
  name     place  flux
         deg,deg    Jy
0    a 10.5,-5.0   1.5 3 0.0035442595790711163
a 10.5 1.5 Jy
b 10.684583333333332 0.5 Jy
a 20.25 2.5 Jy
a [-5.  41.2]
b [41.26916667]
[nan nan  3. nan] pc
  name          place  flux  good
           deg,deg,pc    Jy      
0    a  10.5,-5.0,nan   1.5  True
1    a 20.25,41.2,3.0   2.5  True
  name        near
           deg,deg
0    a 10.68,41.27
1    b 10.68,41.27
2    a 10.68,41.27
  name                                                   place  flux
                                                    deg,deg,pc    Jy
0    a               116.71183085219594,-67.75769346313785,nan   1.5
1    b              121.17424437341866,-21.572888994556944,nan   0.5
2    a 128.8957696200598,-21.329168327899588,2.999999999999998   2.5
  name           l
0    a  116.711831
1    b  121.174244
2    a  128.895770
                                 place
                               deg,deg
0                            10.5,-5.0
1 10.684583333333332,41.26916666666672 Empty DataFrame
Columns: [place]
Index: []
[10.5        10.68458333 20.25      ]
8.0 mas / yr 2025-01-02 00:00:00.000 2
                                                    place
                                                 pc,pc,pc
0 -8123.730845055174,2.1749477082538213,19.71332145191726
";

/// Filtering, sorting by another column, grouping, stacking, joining and replacing keep each
/// position with its row, its distance, its motion and its time, and leave no memory behind.
#[test]
fn a_frame_keeps_its_positions() -> io::Result<()> {
    let (printed, _) = run("position-columns", STARS, &[], &[])?;
    assert_eq!(printed, STARS_PRINTED);
    Ok(())
}

/// Stacks two frames of reference, two equinoxes, or a position with a time of observation and one
/// without, whichever `CASE` says.
const TWO_FRAMES: &str = r#"
from astrobaryon import units as u
from astrobaryon.coordinates import FK5, SkyCoord
from astrobaryon.time import Time


class Star(Struct):
    place: SkyCoord


def main() -> Raises[None, ValueError]:
    one = SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg)
    old = SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg, frame="fk5", equinox="J1975")
    new = SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg, frame="fk5")
    seen = SkyCoord(ra=1.0 * u.deg, dec=2.0 * u.deg, obstime=Time("2025-01-01"))
    CASE
"#;

/// One column never holds two frames of reference (decision 0100, rule 7): the program stops and
/// says why, where `AstroPy` raises "Input coords are inconsistent."
#[test]
fn two_frames_of_reference_stop_the_program() -> io::Result<()> {
    let stacked = "print(concat([DataFrame([Star(one)]), DataFrame([Star(one.galactic)])]))";
    let cases = [
        (
            stacked,
            "has one frame: use `transform_to` on the others first",
        ),
        (
            "print(DataFrame([Star(new), Star(old)]))",
            "different equinoxes",
        ),
        (
            "print(DataFrame([Star(one), Star(seen)]))",
            "for all of them or for none",
        ),
    ];
    for (number, (case, message)) in cases.into_iter().enumerate() {
        let program = TWO_FRAMES.replace("CASE", case);
        let name = format!("position-columns-frames-{number}");
        let directory = package(&name, &[("main.byn", program.trim_start())])?;
        let (output, executable) = baryon_build(&directory)?;
        assert!(output.status.success(), "{}", stderr(&output));
        let ran = Command::new(&executable).output()?;
        assert!(!ran.status.success());
        assert!(stderr(&ran).contains(message), "{}", stderr(&ran));
    }
    Ok(())
}
