//! Checking FITS files (decision 0044), end to end: programs that misuse the `fits` module and
//! a `Header` go through the parser, the syntax check, the resolver and the checker, and the
//! rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A program that uses the module and a header well has no diagnostics.
#[test]
fn images_and_headers_check() {
    let program = r#"
import fits

def main() -> Raises[None, OSError | KeyError]:
    image: Array[f32, 2] = fits.getdata("in.fits", ext=1)
    header = fits.getheader("in.fits")
    exposure: float = header["EXPTIME"]
    header["EXPTIME"] = (exposure * 2.0, "seconds")
    header["OBJECT"] = "M31"
    if "FILTER" not in header:
        header["FILTER"] = header.get("BAND", "V")
    fits.writeto("out.fits", image, header, overwrite=True)
    checked: Array[f32, 2] = fits.getdata("out.fits", 0, checksum=True)
    fits.writeto("sums.fits", checked, overwrite=True, checksum=len(header.keys()) > 1)
"#;
    assert_eq!(check_one(program), "");
}

/// `fits.getval` is typed by where its value goes, as `header[key]` is, and takes no other
/// arguments than its three.
#[test]
fn a_file_s_value_needs_a_type() {
    let program = r#"
import fits

def main() -> Raises[None, OSError | KeyError]:
    exposure: float = fits.getval("in.fits", "EXPTIME", ext=1)
    print(fits.getval("in.fits", "EXPTIME"))
    print(exposure)
"#;
    assert_eq!(
        check_one(program),
        r#"error: the type of a header value comes from where it goes
 --> main.byn:5:11
  |
5 |     print(fits.getval("in.fits", "EXPTIME"))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ type not known
  = note: give it a type, such as `exposure: float = header["EXPTIME"]`; a card holds a `str`, an `int`, a `float` or a `bool` (decision 0044)"#
    );
}

/// `header.pop` is typed by where its value goes and `header.set` by its value, and a read of a
/// header is one of a card's types, a `Header` or a `list[str]`.
#[test]
fn a_popped_value_needs_a_type() {
    let program = r#"
import fits

def main() -> Raises[None, OSError | KeyError | ValueError]:
    header = fits.getheader("in.fits")
    print(header.pop("EXPTIME"))
    header.pop("FILTER", [1])
    header.set("AXES", [1, 2])
    header.set("GAIN", 1.5, below="EXPTIME")
    counts: list[int] = header["HISTORY"]
    exposure: float = header.pop("EXPTIME")
    notes: list[str] = header["HISTORY"]
    places: fits.Header = header["CR*"]
    print(exposure, notes, len(places), counts)
"#;
    assert_eq!(
        check_one(program),
        r#"error: the type of a header value comes from where it goes
 --> main.byn:5:11
  |
5 |     print(header.pop("EXPTIME"))
  |           ^^^^^^^^^^^^^^^^^^^^^ type not known
  = note: give it a type, such as `exposure: float = header.pop("EXPTIME")`; to only take the card out, write `del header["EXPTIME"]`

error: a header value is a `str`, an `int`, a `float` or a `bool`, found `list[i64]`
 --> main.byn:6:26
  |
6 |     header.pop("FILTER", [1])
  |                          ^^^ not a card's type

error: a header value is a `str`, an `int`, a `float` or a `bool`, found `list[i64]`
 --> main.byn:7:24
  |
7 |     header.set("AXES", [1, 2])
  |                        ^^^^^^ not a card's type

error: `Header.set` has no parameter `below`
 --> main.byn:8:29
  |
8 |     header.set("GAIN", 1.5, below="EXPTIME")
  |                             ^^^^^ unknown parameter

error: the type of a header value comes from where it goes
 --> main.byn:9:25
  |
9 |     counts: list[int] = header["HISTORY"]
  |                         ^^^^^^^^^^^^^^^^^ type not known
  = note: give it a type, such as `exposure: float = header["EXPTIME"]`; a card holds a `str`, an `int`, a `float` or a `bool` (decision 0044)"#
    );
}

/// An image type FITS cannot hold, an untyped header value, a value of a type no card holds,
/// `AstroPy`'s keywords that are not built, a function that is not built, and an unhandled
/// `KeyError`.
#[test]
fn what_cannot_be_fits_is_explained() {
    let program = r#"
import fits

def main() -> Raises[None, OSError]:
    flags: Array[bool, 2] = fits.getdata("in.fits")
    mapped = fits.getheader("in.fits", memmap=True)
    header = fits.getheader("in.fits")
    print(header["OBJECT"])
    header["AXES"] = [1, 2]
    fits.writeto("out.fits", [1.0, 2.0])
    fits.register_hdu("in.fits")

def careless(header: fits.Header) -> None:
    name: str = header["OBJECT"]
"#;
    assert_eq!(
        check_one(program),
        r#"error: `fits.getdata` cannot read a FITS image into an `Array[bool, 2]`
 --> main.byn:4:29
  |
4 |     flags: Array[bool, 2] = fits.getdata("in.fits")
  |                             ^^^^^^^^^^^^^^^^^^^^^^^ not a type a FITS image holds
  = note: a FITS image holds integers or floats, such as `Array[f32, 2]`

error: `fits.getheader` does not take `memmap` yet
 --> main.byn:5:40
  |
5 |     mapped = fits.getheader("in.fits", memmap=True)
  |                                        ^^^^^^ not built yet
  = note: decision 0044 builds images and headers; memory maps, scaling options and `getheader`'s checksums come later

error: the type of a header value comes from where it goes
 --> main.byn:7:11
  |
7 |     print(header["OBJECT"])
  |           ^^^^^^^^^^^^^^^^ type not known
  = note: give it a type, such as `exposure: float = header["EXPTIME"]`; a card holds a `str`, an `int`, a `float` or a `bool` (decision 0044)

error: a header value is a `str`, an `int`, a `float` or a `bool`, found `list[i64]`
 --> main.byn:8:22
  |
8 |     header["AXES"] = [1, 2]
  |                      ^^^^^^ not a card's type

error: `fits.writeto` writes an `Array` of integers or floats, found `list[f64]`
 --> main.byn:9:30
  |
9 |     fits.writeto("out.fits", [1.0, 2.0])
  |                              ^^^^^^^^^^ cannot be written as a FITS image
  = note: a FITS image holds integers or floats, such as `Array[f32, 2]`

error: the `fits` module has no function `register_hdu` yet
  --> main.byn:10:5
   |
10 |     fits.register_hdu("in.fits")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: `fits.open`, `getdata`, `getheader`, `getval`, `setval`, `writeto`, `append` and `update` read and write files; the rest is roadmap 4.2.5's

error: reading a header value can fail with `KeyError`, which is not handled here
  --> main.byn:13:17
   |
13 |     name: str = header["OBJECT"]
   |                 ^^^^^^^^^^^^^^^^ can fail with `KeyError`
   = note: catch it with `try:` and `except KeyError:`, or let it pass on by declaring `-> Raises[None, KeyError]`"#
    );
}

/// A card's value and a header value read by index take their type from where they go, as a
/// value read by keyword does (decision 0044, amended for card 206). A caller that lets nothing
/// pass on is told that a card's value raises `KeyError` when the card holds another type, and a
/// read by index `IndexError` too, for an index past the end.
#[test]
fn index_reads_and_card_values_are_checked() {
    let program = r#"
import fits

def main() -> None:
    header = fits.Header()
    card = fits.Card("EXPTIME", 30.0)
    print(card.value)
    exposure: float = card.value
    print(exposure)
    first: int = header[0]
"#;
    assert_eq!(
        check_one(program),
        r"error: the type of a card's value comes from where it goes
 --> main.byn:6:11
  |
6 |     print(card.value)
  |           ^^^^^^^^^^ type not known
  = note: give it a type, such as `exposure: float = card.value`; a card holds a `str`, an `int`, a `float` or a `bool` (decision 0044)

error: reading a header value can fail with `KeyError`, which is not handled here
 --> main.byn:7:23
  |
7 |     exposure: float = card.value
  |                       ^^^^^^^^^^ can fail with `KeyError`
  = note: catch it with `try:` and `except KeyError:`, or let it pass on by declaring `-> Raises[None, KeyError | IndexError]`

error: reading a header value can fail with `IndexError`, which is not handled here
 --> main.byn:9:18
  |
9 |     first: int = header[0]
  |                  ^^^^^^^^^ can fail with `IndexError`
  = note: catch it with `try:` and `except IndexError:`, or let it pass on by declaring `-> Raises[None, KeyError | IndexError]`

error: reading a header value can fail with `KeyError`, which is not handled here
 --> main.byn:9:18
  |
9 |     first: int = header[0]
  |                  ^^^^^^^^^ can fail with `KeyError`
  = note: catch it with `try:` and `except KeyError:`, or let it pass on by declaring `-> Raises[None, KeyError | IndexError]`"
    );
}

/// A binary table read into a frame checks (decision 0079); a column of a type the reader has
/// not got is an error at the call, and a caller that lets only `OSError` pass on is told
/// that the read can fail with `ValueError` too.
#[test]
fn tables_read_into_frames_are_checked() {
    let program = r#"
import fits
from datetime import datetime
class Star(Struct):
    NAME: str | None
    RA: f64
    HIP: i32 | None

class Pair(Struct):
    Z: datetime

def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = fits.getdata("hip.fits", ext=1)
    print(stars)

def pairs() -> Raises[None, OSError | ValueError]:
    table: DataFrame[Pair] = fits.getdata("pairs.fits")
    print(table)

def careless() -> Raises[None, OSError]:
    stars: DataFrame[Star] = fits.getdata("hip.fits")
    print(stars)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `fits.getdata` cannot read the column `Z` of type `datetime` from a table
  --> main.byn:16:30
   |
16 |     table: DataFrame[Pair] = fits.getdata("pairs.fits")
   |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column of `datetime`s is written by `to_csv` and read by `read_csv` today; here make it text first, `df.assign(when=[str(t) for t in df.when])`

error: `fits.getdata` can fail with `ValueError`, which is not handled here
  --> main.byn:20:30
   |
20 |     stars: DataFrame[Star] = fits.getdata("hip.fits")
   |                              ^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError]`"#
    );
}

/// A frame written as a binary table checks (roadmap 4.2.5.2); a column of a type the writer has
/// not got and a `header` are errors at the call, and a caller that lets only `OSError` pass
/// on is told that writing can fail with `ValueError` too.
#[test]
fn tables_written_from_frames_are_checked() {
    let program = r#"
import fits
from datetime import datetime
class Star(Struct):
    NAME: str | None
    RA: f64

class Pair(Struct):
    Z: datetime

def main() -> Raises[None, OSError | ValueError]:
    stars: DataFrame[Star] = fits.getdata("hip.fits", ext=1)
    fits.writeto("out.fits", stars, overwrite=True)

def pairs(table: DataFrame[Pair]) -> Raises[None, OSError | ValueError]:
    fits.writeto("pairs.fits", table)

def headed(stars: DataFrame[Star]) -> Raises[None, OSError | ValueError]:
    header = fits.getheader("hip.fits")
    fits.writeto("out.fits", stars, header)

def careless(stars: DataFrame[Star]) -> Raises[None, OSError]:
    fits.writeto("out.fits", stars)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `fits.writeto` cannot write the column `Z` of type `datetime` to a table
  --> main.byn:15:5
   |
15 |     fits.writeto("pairs.fits", table)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column of `datetime`s is written by `to_csv` and read by `read_csv` today; here make it text first, `df.assign(when=[str(t) for t in df.when])`

error: `fits.writeto` of a table does not take a `header` yet
  --> main.byn:19:37
   |
19 |     fits.writeto("out.fits", stars, header)
   |                                     ^^^^^^ not built yet
   = note: the table's header is made from the frame's columns

error: `fits.writeto` can fail with `ValueError`, which is not handled here
  --> main.byn:22:5
   |
22 |     fits.writeto("out.fits", stars)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError]`"#
    );
}

/// `checksum` is a `bool` given by keyword, as `AstroPy` takes it, and only for an image: a
/// table's checksums are not built yet.
#[test]
fn checksums_are_keywords_for_images() {
    let program = r#"
import fits

class Row(Struct):
    X: f64

def main() -> Raises[None, OSError | ValueError]:
    image: Array[f32, 2] = fits.getdata("in.fits", 0, 1)
    fits.writeto("out.fits", image, checksum=1)
    rows: DataFrame[Row] = fits.getdata("table.fits", checksum=True)
    fits.writeto("table.fits", rows, checksum=True)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `fits.getdata` takes `filename`, `ext`, `checksum`
 --> main.byn:7:28
  |
7 |     image: Array[f32, 2] = fits.getdata("in.fits", 0, 1)
  |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `fits.getdata("image.fits")`

error: expected `bool`, found `i64`
 --> main.byn:8:46
  |
8 |     fits.writeto("out.fits", image, checksum=1)
  |                                              ^ `checksum` is `bool`

error: `fits.getdata` does not take `checksum` for a table yet
 --> main.byn:9:64
  |
9 |     rows: DataFrame[Row] = fits.getdata("table.fits", checksum=True)
  |                                                                ^^^^ not built yet
  = note: `checksum` applies to images; a table's checksums come later

error: `fits.writeto` does not take `checksum` for a table yet
  --> main.byn:10:47
   |
10 |     fits.writeto("table.fits", rows, checksum=True)
   |                                               ^^^^ not built yet
   = note: `checksum` applies to images; a table's checksums come later"#
    );
}

/// A section is of a type an image holds, is indexed by integers and slices, and can fail.
#[test]
fn sections_of_an_image_are_checked() {
    assert_eq!(
        check_one(
            r#"
import fits


def main() -> Raises[None, OSError]:
    hdul = fits.open("a.fits")
    flags: Array[bool, 2] = hdul[0].section[0:2, 0:2]
    named: Array[f32, 2] = hdul[0].section["x", 0:2]
    part: Array[f32, 2] = hdul[0].section[0:2, 0:2]
"#
        ),
        r#"error: `section` cannot read a FITS image into an `Array[bool, 2]`
 --> main.byn:6:29
  |
6 |     flags: Array[bool, 2] = hdul[0].section[0:2, 0:2]
  |                             ^^^^^^^^^^^^^^^^^^^^^^^^^ not a type a FITS image holds
  = note: a FITS image holds integers or floats, such as `Array[f32, 2]`

error: a section of an image is indexed by integers and slices, found `str`
 --> main.byn:7:44
  |
7 |     named: Array[f32, 2] = hdul[0].section["x", 0:2]
  |                                            ^^^ not an integer
  = note: for example `hdu.section[1000:1100, ::4]` or `hdu.section[0, ...]`

error: reading a section can fail with `IndexError`, which is not handled here
 --> main.byn:8:27
  |
8 |     part: Array[f32, 2] = hdul[0].section[0:2, 0:2]
  |                           ^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `IndexError`
  = note: catch it with `try:` and `except IndexError:`, or let it pass on by declaring `-> Raises[None, OSError | IndexError]`"#
    );
}

/// `header` of `fits.getdata` decides the type of its result, so it is written out, and a table with
/// its header is read in two calls (roadmap 4.2.5.10).
#[test]
fn a_header_beside_the_image_is_asked_for_with_true() {
    let program = r#"
import fits

class Star(Struct):
    flux: f64

def main(wanted: bool) -> Raises[None, OSError]:
    pair = fits.getdata("in.fits", header=wanted)
    both: tuple[DataFrame[Star], fits.Header] = fits.getdata("in.fits", 1, header=True)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `header` of `fits.getdata` must be written `True` or `False`
 --> main.byn:7:43
  |
7 |     pair = fits.getdata("in.fits", header=wanted)
  |                                           ^^^^^^ not `True` or `False`
  = note: it decides the type of the result, which the compiler must know

error: `fits.getdata` with `header=True` does not read a table yet
 --> main.byn:8:49
  |
8 |     both: tuple[DataFrame[Star], fits.Header] = fits.getdata("in.fits", 1, header=True)
  |                                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
  = note: read the two apart: `fits.getdata(path, 1)`, then `fits.getheader(path, 1)`"#
    );
}
