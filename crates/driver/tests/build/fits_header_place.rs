//! `header.set`, `pop`, `extend`, `clear`, `del header[key]`, wildcards, `header["HISTORY"]` as a
//! list and `for keyword in header` (roadmap 4.2.19.10), against `AstroPy` 8.0.3 on random edits
//! recorded in `tests/fixtures/fits_header_place/` by its `record.py`. The programs run under
//! Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// 600 random edits, each on what those before left, give `AstroPy`'s results, errors, order of
/// the cards and text of the header.
#[test]
fn random_edits_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/fits_header_place/edits.byn");
    let files = ["fits_header_place/ops.txt"];
    let (shown, _) = run("fits-header-place", program, &files, &[])?;
    assert_eq!(
        shown,
        include_str!("../fixtures/fits_header_place/edits.txt")
    );
    Ok(())
}

/// What the random edits leave out: headers in other places, cards from a list, a comment set
/// again and again, `header.update` of a string with spaces at its end, and an empty header.
const PLACES: &str = r#"
import fits


def main() -> Raises[None, KeyError | IndexError | ValueError]:
    held = [fits.Header(), fits.Header()]
    held[0].set("OBJECT", "M31", "the target")
    held[0].extend([fits.Card("FILTER", "V"), fits.Card("EXPTIME", 30.0, "seconds")])
    held[1].extend(held[0].copy())
    del held[0]["OBJECT"]
    del held[1][-1]
    exposure: float = held[0].pop("EXPTIME")
    gain = held[1].pop("GAIN", 1.5)
    print(held[0].keys(), held[1].keys(), exposure, gain)
    for index in range(2):
        for keyword in held[index]:
            print(index, keyword)
    empty = fits.Header()
    for keyword in empty:
        print(keyword)
    none: fits.Header = empty["*"]
    print(len(none))
    try:
        del empty[0]
    except IndexError as error:
        print(error.message)
    header = fits.Header([fits.Card("HIERARCH ESO GAIN", 0.1)])
    for text in ["one", "two", "three"]:
        header.comments["ESO GAIN"] = text
    print(header.tostring(sep="\n", endcard=False, padding=False).rstrip())
    long = "word " * 20
    header["NOTE"] = "short"
    other = fits.Header([fits.Card("NOTE", long)])
    header.update(other)
    note: str = header["NOTE"]
    print(len(long), len(note))
    try:
        wrong: list[str] = header["NOTE"]
        print(wrong)
    except KeyError as error:
        print(error.message)
"#;

/// The edits in the places `PLACES` lists.
#[test]
fn headers_in_every_place_are_edited() -> io::Result<()> {
    let (shown, _) = run("fits-header-lookups", PLACES, &[], &[])?;
    assert_eq!(
        shown,
        "['FILTER'] ['OBJECT', 'FILTER'] 30.0 1.5\n\
         0 FILTER\n\
         1 OBJECT\n\
         1 FILTER\n\
         0\n\
         Header index out of range.\n\
         HIERARCH ESO GAIN =                 0.1  / three\n\
         100 99\n\
         Keyword 'NOTE' is not COMMENT, HISTORY or blank: read its value.\n"
    );
    Ok(())
}
