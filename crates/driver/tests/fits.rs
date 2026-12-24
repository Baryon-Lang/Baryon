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
    fits.append("in.fits")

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
  = note: decision 0044 builds images and headers; `(data, header)` pairs, memory maps, scaling options and `getheader`'s checksums come later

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

error: the `fits` module has no function `append` yet
  --> main.byn:10:5
   |
10 |     fits.append("in.fits")
   |     ^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: `fits.open`, `getdata`, `getheader`, `getval`, `setval` and `writeto` read and write files; the rest is roadmap 4.2.5's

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

class Star(Struct):
    NAME: str | None
    RA: f64
    HIP: i32 | None

class Pair(Struct):
    Z: complex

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
        r#"error: `fits.getdata` cannot read the column `Z` of type `complex128` from a table
  --> main.byn:16:30
   |
16 |     table: DataFrame[Pair] = fits.getdata("pairs.fits")
   |                              ^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column of floats, of whole numbers, of `bool` or of `str` is read, and one of those that may be `None`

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

class Star(Struct):
    NAME: str | None
    RA: f64

class Pair(Struct):
    Z: complex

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
        r#"error: `fits.writeto` cannot write the column `Z` of type `complex128` to a table
  --> main.byn:15:5
   |
15 |     fits.writeto("pairs.fits", table)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column of floats, of whole numbers, of `bool` or of `str` is written, and one of those that may be `None`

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

/// An `HDU`'s `data` is a new array on each use, so changing it in place, in any spelling, is an
/// error, as is assigning it: the file and the list would not change.
#[test]
fn an_hdu_s_data_is_not_changed_in_place() {
    let program = r#"
import fits

def double(image: InOut[Array[f64, 2]]):
    image *= 2.0

def main() -> Raises[None, OSError | KeyError | ValueError]:
    hdul = fits.open("in.fits")
    hdul[1].data[0, 0] = 5.0
    hdul["SCI"].data[0, :] += 5.0
    double(hdul[1].data)
    hdul[1].data *= 2.0
"#;
    assert_eq!(
        check_one(program),
        r#"error: `hdul[1].data` is a property, so a change to what it gives would be lost
 --> main.byn:8:5
  |
8 |     hdul[1].data[0, 0] = 5.0
  |     ^^^^^^^^^^^^^^^^^^ a new value on every read
  = note: name the value first, `value = hdul[1].data`, then change `value`

error: `hdul["SCI"].data` is a property, so a change to what it gives would be lost
 --> main.byn:9:5
  |
9 |     hdul["SCI"].data[0, :] += 5.0
  |     ^^^^^^^^^^^^^^^^^^^^^^ a new value on every read
  = note: name the value first, `value = hdul["SCI"].data`, then change `value`

error: `hdul[1].data` is a property, so a change to what it gives would be lost
  --> main.byn:10:12
   |
10 |     double(hdul[1].data)
   |            ^^^^^^^^^^^^ a new value on every read
   = note: name the value first, `value = hdul[1].data`, then change `value`

error: a property cannot be assigned
  --> main.byn:11:5
   |
11 |     hdul[1].data *= 2.0
   |     ^^^^^^^^^^^^ computed on every read
   = note: an HDU's `data` is read from the file; change a named array and write it with `fits.writeto`"#
    );
}

/// `hdu.data` in a loop, a `while` loop or a comprehension that reads the same HDU on every pass is
/// a warning, once, at the innermost loop that repeats it. One whose HDU the loop chooses, and
/// one that runs once, in a `return` or a loop's iterable, is not.
#[test]
fn an_hdu_read_again_on_every_pass_is_a_warning() {
    let program = r#"
import fits

def corner(hdul: fits.HDUList) -> Raises[float, OSError | ValueError]:
    for k in range(3):
        if k == 2:
            return hdul[0].data[0, 0]
    return 0.0

def main() -> Raises[None, OSError | KeyError | ValueError]:
    hdul = fits.open("in.fits")
    total = corner(hdul)
    for k in range(len(hdul)):
        total += hdul[k].data[0, 0]
        for x in range(9):
            total += hdul[k].data[0, x]
    for hdu in hdul:
        total += hdu.data[0, 0]
    for path in ["a.fits", "b.fits"]:
        with fits.open(path) as each:
            total += each[0].data.sum()
    for value in hdul[0].data[0, :]:
        total += value
    while total < 1.0:
        image: Array[f64, 2] = hdul["SCI"].data
        total += image[0, 0]
    print([hdul[1].data[0, x] for x in range(3)])
"#;
    assert_eq!(
        check_one(program),
        r#"warning: `hdul[k].data` reads the file on every pass of the loop
  --> main.byn:15:22
   |
15 |             total += hdul[k].data[0, x]
   |                      ^^^^^^^^^^^^ read again here
   = note: name it before the loop, `data = hdul[k].data`, and use `data` in the loop

warning: `hdul["SCI"].data` reads the file on every pass of the loop
  --> main.byn:24:32
   |
24 |         image: Array[f64, 2] = hdul["SCI"].data
   |                                ^^^^^^^^^^^^^^^^ read again here
   = note: name it before the loop, `data = hdul["SCI"].data`, and use `data` in the loop

warning: `hdul[1].data` reads the file on every pass of the loop
  --> main.byn:26:12
   |
26 |     print([hdul[1].data[0, x] for x in range(3)])
   |            ^^^^^^^^^^^^ read again here
   = note: name it before the loop, `data = hdul[1].data`, and use `data` in the loop"#
    );
}

/// The HDUs a program makes take `AstroPy`'s arguments; `ver` is given by keyword, a frame goes to
/// `BinTableHDU` and an array of numbers to the others, and a table can fail to be made.
#[test]
fn made_hdus_are_checked() {
    let program = r#"
import fits

class Star(Struct):
    ra: f64
    phase: complex

def main():
    header = fits.Header()
    good = fits.HDUList([fits.PrimaryHDU(None, header), fits.ImageHDU(name="SCI", ver=2)])
    good.append(fits.PrimaryHDU(data=Array.zeros((2, 2)), header=None))
    stars = DataFrame([Star(1.0, 1j)])
    fits.ImageHDU(Array.zeros((2, 2)) > 1.0)
    fits.PrimaryHDU(stars)
    fits.BinTableHDU(Array.zeros((2, 2)))
    fits.BinTableHDU()
    fits.BinTableHDU(None)
    fits.BinTableHDU(stars)
    fits.ImageHDU(None, None, "SCI", 2)
    fits.PrimaryHDU(name="SCI")
"#;
    assert_eq!(
        check_one(program),
        r#"error: `fits.ImageHDU` takes an `Array` of integers or floats, found `Array[bool, 2]`
  --> main.byn:12:19
   |
12 |     fits.ImageHDU(Array.zeros((2, 2)) > 1.0)
   |                   ^^^^^^^^^^^^^^^^^^^^^^^^^ cannot be a FITS image
   = note: a FITS image holds integers or floats, such as `Array[f32, 2]`

error: `fits.PrimaryHDU` takes an `Array` of integers or floats, found `DataFrame[Star]`
  --> main.byn:13:21
   |
13 |     fits.PrimaryHDU(stars)
   |                     ^^^^^ cannot be a FITS image
   = note: a table is a `fits.BinTableHDU(frame)`

error: `fits.BinTableHDU` takes a `DataFrame`, found `Array[f64, 2]`
  --> main.byn:14:22
   |
14 |     fits.BinTableHDU(Array.zeros((2, 2)))
   |                      ^^^^^^^^^^^^^^^^^^^ cannot be a FITS table
   = note: an array is a `fits.ImageHDU(image)`

error: `fits.BinTableHDU` takes `data`, `header`, `name`, `ver`
  --> main.byn:15:5
   |
15 |     fits.BinTableHDU()
   |     ^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `fits.BinTableHDU(data)`

error: `fits.BinTableHDU` needs a frame: a table without columns is not built yet
  --> main.byn:16:5
   |
16 |     fits.BinTableHDU(None)
   |     ^^^^^^^^^^^^^^^^^^^^^^ no `data`
   = note: for example `fits.BinTableHDU(stars, name="STARS")`

error: `fits.BinTableHDU` cannot write the column `phase` of type `complex128` to a table
  --> main.byn:17:5
   |
17 |     fits.BinTableHDU(stars)
   |     ^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column of floats, of whole numbers, of `bool` or of `str` is written, and one of those that may be `None`

error: `fits.ImageHDU` takes `data`, `header`, `name`, `ver`
  --> main.byn:18:5
   |
18 |     fits.ImageHDU(None, None, "SCI", 2)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `fits.ImageHDU(data)`

error: `fits.PrimaryHDU` takes `data`, `header`
  --> main.byn:19:5
   |
19 |     fits.PrimaryHDU(name="SCI")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
   = note: for example `fits.PrimaryHDU(data)`"#
    );
}
