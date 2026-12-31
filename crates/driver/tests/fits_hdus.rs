//! Checking the HDUs of FITS files (roadmap 4.2.19), end to end: programs that misuse `fits.open`,
//! an HDU's `data`, the HDUs a program makes, `fits.append` and `fits.update` go through the
//! parser, the syntax check, the resolver and the checker, and the rendered diagnostics are
//! compared in full.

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

/// An `HDU`'s `data` is a new array on each use, so changing it in place, in any spelling, is an
/// error: the file and the list would not change. Only `hdu.data = image` sets it.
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
   = note: an HDU's `data` is read on each use; change a named array, then set `hdu.data` to it"#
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
from datetime import timedelta
class Star(Struct):
    ra: f64
    phase: timedelta

def main():
    header = fits.Header()
    good = fits.HDUList([fits.PrimaryHDU(None, header), fits.ImageHDU(name="SCI", ver=2)])
    good.append(fits.PrimaryHDU(data=Array.zeros((2, 2)), header=None))
    stars = DataFrame([Star(1.0, timedelta(hours=1))])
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

error: `fits.BinTableHDU` cannot write the column `phase` of type `timedelta` to a table
  --> main.byn:17:5
   |
17 |     fits.BinTableHDU(stars)
   |     ^^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a column here holds no spans of time: make it one of numbers, `df.assign(hours=df.gap / timedelta(hours=1))`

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

/// `fits.append`, `fits.update` and `hdu.data = image` take what an HDU can hold, `fits.update` an
/// HDU told by number, name or both, and each error they raise must be handled: `KeyError` for a
/// name, `IndexError` for a number, and `ValueError` for a table's text.
#[test]
fn changes_of_a_file_are_checked() {
    let program = r#"
import fits

def main() -> Raises[None, OSError | fits.VerifyError]:
    image = Array.zeros((2, 2))
    header = fits.Header()
    fits.append("a.fits", image, None, checksum=True)
    fits.append("a.fits", "image")
    fits.append("a.fits")
    fits.update("a.fits", image)
    fits.update("a.fits", image, 1.5)
    fits.update("a.fits", image, header, 1, 2)
    fits.update("a.fits", image, header, "SCI")
    fits.update("a.fits", image, ext=1)
    hdul = fits.open("a.fits")
    hdul[0].data = [1.0]
    hdul[0].data = image
"#;
    assert_eq!(
        check_one(program),
        r#"error: `fits.append` takes an `Array` of integers or floats, found `str`
 --> main.byn:7:27
  |
7 |     fits.append("a.fits", "image")
  |                           ^^^^^^^ cannot be a FITS image
  = note: a FITS image holds integers or floats, such as `Array[f32, 2]`

error: `fits.append` takes `filename`, `data`, `header`, `checksum`
 --> main.byn:8:5
  |
8 |     fits.append("a.fits")
  |     ^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `fits.append("image.fits", image, header)`

error: `fits.update` takes `filename`, `data`, `header` and `ext`, the HDU to replace
 --> main.byn:9:5
  |
9 |     fits.update("a.fits", image)
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: for example `fits.update("image.fits", image, header, "SCI")`

error: an HDU is told by an `int`, a `str` or a name and version, found `f64`
  --> main.byn:10:34
   |
10 |     fits.update("a.fits", image, 1.5)
   |                                  ^^^ names no HDU
   = note: for example `1`, `"SCI"` or `("SCI", 2)`

error: a version follows an HDU's name
  --> main.byn:11:45
   |
11 |     fits.update("a.fits", image, header, 1, 2)
   |                                             ^ no name before it
   = note: write `"SCI", 2`, a name and then its version

error: `fits.update` can fail with `KeyError`, which is not handled here
  --> main.byn:12:5
   |
12 |     fits.update("a.fits", image, header, "SCI")
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `KeyError`
   = note: catch it with `try:` and `except KeyError:`, or let it pass on by declaring `-> Raises[None, OSError | VerifyError | KeyError | IndexError | ValueError]`

error: `fits.update` can fail with `IndexError`, which is not handled here
  --> main.byn:13:5
   |
13 |     fits.update("a.fits", image, ext=1)
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `IndexError`
   = note: catch it with `try:` and `except IndexError:`, or let it pass on by declaring `-> Raises[None, OSError | VerifyError | KeyError | IndexError | ValueError]`

error: an HDU's `data` takes an `Array` of integers or floats, found `list[f64]`
  --> main.byn:15:20
   |
15 |     hdul[0].data = [1.0]
   |                    ^^^^^ cannot be a FITS image
   = note: a FITS image holds integers or floats, such as `Array[f32, 2]`

error: setting an HDU's `data` can fail with `ValueError`, which is not handled here
  --> main.byn:16:5
   |
16 |     hdul[0].data = image
   |     ^^^^^^^^^^^^ can fail with `ValueError`
   = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, OSError | VerifyError | KeyError | IndexError | ValueError]`"#
    );
}

/// `fits.BinTableHDU.from_columns` is `AstroPy`'s one class method here: its errors name it, and
/// another method, of another class or without a call, is not in Baryon.
#[test]
fn a_table_of_columns_names_its_errors() {
    let program = r#"
import fits
from fits import BinTableHDU

def main() -> Raises[None, OSError]:
    fits.BinTableHDU.from_rows([1])
    fits.ImageHDU.from_columns([1])
    BinTableHDU.from_columns([1])
    BinTableHDU.from_columns([fits.Column("x", "D")])
"#;
    assert_eq!(
        check_one(program),
        r#"error: `fits.BinTableHDU` is not a value in Baryon
 --> main.byn:5:10
  |
5 |     fits.BinTableHDU.from_rows([1])
  |          ^^^^^^^^^^^ not a constant
  = note: only a module's constants, such as `math.pi`, and most functions of `math` are read without a call; the language reference lists what `fits` has

error: `fits.ImageHDU` is not a value in Baryon
 --> main.byn:6:10
  |
6 |     fits.ImageHDU.from_columns([1])
  |          ^^^^^^^^ not a constant
  = note: only a module's constants, such as `math.pi`, and most functions of `math` are read without a call; the language reference lists what `fits` has

error: no overload of `fits.BinTableHDU.from_columns` takes these arguments
 --> main.byn:7:5
  |
7 |     BinTableHDU.from_columns([1])
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ no overload fits
  = note: the overloads are `def from_columns(columns: list[Column], header: Header | None = None, name: str | None = None, *, ver: int | None = None) -> Raises[HDU, OSError | ValueError]`, `def from_columns(columns: ColDefs, header: Header | None = None, name: str | None = None, *, ver: int | None = None) -> Raises[HDU, OSError | ValueError]`

error: `fits.Column` can fail with `ValueError`, which is not handled here
 --> main.byn:8:31
  |
8 |     BinTableHDU.from_columns([fits.Column("x", "D")])
  |                               ^^^^^^^^^^^^^^^^^^^^^ can fail with `ValueError`
  = note: catch it with `try:` and `except ValueError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError | VerifyError]`

error: `fits.Column` can fail with `VerifyError`, which is not handled here
 --> main.byn:8:31
  |
8 |     BinTableHDU.from_columns([fits.Column("x", "D")])
  |                               ^^^^^^^^^^^^^^^^^^^^^ can fail with `VerifyError`
  = note: write `from fits import VerifyError`, then catch it with `try:` and `except VerifyError:`, or let it pass on by declaring `-> Raises[None, OSError | ValueError | VerifyError]`"#
    );
}

/// `ccd.header` gives a copy of the cards, so each way to change it is one error that names
/// `ccd.meta`; reading a card or a comment through it is none (roadmap 4.2.19.30).
#[test]
fn a_change_to_ccd_header_names_meta() {
    let program = r#"
from astrobaryon.nddata import CCDData
import fits

def main() -> Raises[None, KeyError | OSError | ValueError]:
    ccd = CCDData.read("a.fits")
    exposure: float = ccd.header["EXPTIME"]
    print(exposure, ccd.header.comments["EXPTIME"], "FILTER" in ccd.header)
    ccd.header["A"] = 2.0
    ccd.header.comments["A"] = "a note"
    ccd.header.add_history("read")
    del ccd.header["A"]
    ccd.header = fits.Header()
"#;
    assert_eq!(
        check_one(program),
        r#"error: `ccd.header` is a property, so a change to what it gives would be lost
 --> main.byn:8:5
  |
8 |     ccd.header["A"] = 2.0
  |     ^^^^^^^^^^ a new value on every read
  = note: change `ccd.meta`, which it copies

error: `ccd.header` is a property, so a change to what it gives would be lost
 --> main.byn:9:5
  |
9 |     ccd.header.comments["A"] = "a note"
  |     ^^^^^^^^^^ a new value on every read
  = note: change `ccd.meta`, which it copies

error: `ccd.header` is a property, so a change to what it gives would be lost
  --> main.byn:10:5
   |
10 |     ccd.header.add_history("read")
   |     ^^^^^^^^^^ a new value on every read
   = note: change `ccd.meta`, which it copies

error: `ccd.header` is a property, so a change to what it gives would be lost
  --> main.byn:11:9
   |
11 |     del ccd.header["A"]
   |         ^^^^^^^^^^ a new value on every read
   = note: change `ccd.meta`, which it copies

error: a property cannot be assigned
  --> main.byn:12:5
   |
12 |     ccd.header = fits.Header()
   |     ^^^^^^^^^^ computed on every read
   = note: assign `ccd.meta`, which it copies"#
    );
}

/// An ASCII table is made of columns, not of a frame.
#[test]
fn an_ascii_table_is_made_of_columns() {
    let program = r"
import fits

def main():
    print(fits.TableHDU([1.0]))
";
    assert_eq!(
        check_one(program),
        r"error: `fits.TableHDU` is made of columns
 --> main.byn:4:11
  |
4 |     print(fits.TableHDU([1.0]))
  |           ^^^^^^^^^^^^^^^^^^^^ not made this way
  = note: write `fits.TableHDU.from_columns(columns)`, of a list of `fits.Column`s or of `hdu.columns`"
    );
}
