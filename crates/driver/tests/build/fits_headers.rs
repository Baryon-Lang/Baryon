//! FITS headers in full (roadmap 4.2.5.5), built and run: `fits.Header`'s methods make, change
//! and write cards as `AstroPy` 8.0.3's do, and `fits.getheader` reads every kind of card,
//! long strings on `CONTINUE` cards and HIERARCH keywords among them, as `AstroPy` reads it.
//! The programs and what they must print are in `tests/fixtures/fits_headers/`, written by its
//! `record.py`.

use super::examples::prints;
use super::{Scratch, baryon_build, package, stderr};
use std::fs;
use std::io;
use std::path::Path;
use std::process::{Command, Output};

/// Builds the fixture's program `program` as the package `name`, with the fixture's files
/// `files` beside it, and runs it there; returns what it printed, what `record.py` recorded in
/// `expected`, and the package's directory, which is removed when it is dropped.
///
/// # Errors
///
/// Fails when the package cannot be written or the program cannot be run.
fn run(
    name: &str,
    program: &str,
    files: &[&str],
    expected: &str,
) -> io::Result<(Output, String, Scratch)> {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fits_headers");
    let source = fs::read_to_string(fixtures.join(program))?;
    let directory = package(name, &[("main.byn", &source)])?;
    for file in files {
        fs::copy(fixtures.join(file), directory.join(file))?;
    }
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    let wanted = fs::read_to_string(fixtures.join(expected))?;
    Ok((ran, wanted, directory))
}

/// 137 edits in seven headers, appends, inserts, sets, renames and removals of every type of
/// value, with long strings, HIERARCH keywords, commentary and blank cards and the errors
/// `AstroPy` raises, print what they print in `AstroPy`, to the character.
#[test]
fn header_edits_match_astropy() -> io::Result<()> {
    let (ran, wanted, _directory) = run("fits-edits", "edits.byn", &["ops.txt"], "edits.txt")?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), wanted);
    Ok(())
}

/// Every kind of card in `cards.fits`, numbers, strings, logical values, no value, unparsable
/// text, commentary, HIERARCH and long strings on `CONTINUE` cards, reads as `AstroPy` reads
/// it, and the header writes as `AstroPy` writes it, its faulty cards fixed.
#[test]
fn headers_read_as_astropy_reads_them() -> io::Result<()> {
    let (ran, wanted, _directory) = run("fits-cards", "cards.byn", &["cards.fits"], "cards.txt")?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), wanted);
    Ok(())
}

/// Reads and writes by index, counted from the end when negative, comments read and set by
/// keyword and by index, `Card`s made of each type of value, appended, inserted, listed by
/// `header.cards` and read through `card.value`, and each card of `cards.fits` verified in
/// three modes, print what `AstroPy` prints, its errors' messages included (the chief
/// designer, card 206).
#[test]
fn header_access_matches_astropy() -> io::Result<()> {
    let (ran, wanted, _directory) =
        run("fits-access", "access.byn", &["cards.fits"], "access.txt")?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), wanted);
    Ok(())
}

/// Comments too long for their card are kept whole, and written whole once a value set later
/// gives them a card of their own, in the header, in a `Card` and beside a file that holds them
/// cut (roadmap 1.9.496, issue #1801); and a string after a HIERARCH keyword of 56 to 95
/// characters is cut into the text `AstroPy` writes, where 67 or more left its first card no
/// room and panicked (roadmap 1.9.1300, Neon's issue #1838).
#[test]
fn cut_comments_and_long_keywords_match_astropy() -> io::Result<()> {
    let (ran, wanted, _directory) = run("fits-cut", "cut.byn", &[], "cut.txt")?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), wanted);
    Ok(())
}

/// Prints the keywords and the values of the cards of `early.fits`.
const EARLY_KEYWORDS: &str = r#"import fits


def main() -> Raises[None, OSError]:
    header = fits.getheader("early.fits")
    for card in header.cards:
        print(f"[{card.keyword}]")
"#;

/// A keyword that starts after column 1, so that `= ` comes sooner than column 9, reads as in
/// `AstroPy` 8.0.3, whose `=` may stay in the keyword; the program stopped at it (issue #2980).
#[test]
fn a_keyword_after_spaces_reads_as_in_astropy() -> io::Result<()> {
    let cards = [
        "SIMPLE  =                    T",
        "BITPIX  =                    8",
        "NAXIS   =                    0",
        "  A=                    5",
        " = 5",
        "       = 5",
        "   = 5",
        "  AB  = 7",
        "END",
    ];
    let header = cards.map(|card| format!("{card:<80}")).concat();
    let directory = package("fits-early-keywords", &[("main.byn", EARLY_KEYWORDS)])?;
    fs::write(directory.join("early.fits"), format!("{header:<2880}"))?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[SIMPLE]\n[BITPIX]\n[NAXIS]\n[A=]\n[=]\n[=]\n[= 5]\n[AB  =]\n"
    );
    Ok(())
}

/// The program of `keywords_are_found_among_odd_cards`: where each keyword is among the cards.
const ODD_CARDS: &str = r#"import fits


def main():
    cards = [
        "KEY1    = 1", "key2    = 2", " KEY3   = 3", "KEY4= 4", "KEY10   = 10", "KEY1X",
        "HIERARCH ESO DET = 5", "Hierarch eso gain = 6", "HISTORY KEY5 = 7", "A-B_C   = 8", "H",
    ]
    header = fits.Header(cards)
    wanted = [
        "KEY1", "key1", "KEY2", "KEY3", "KEY4", "KEY10", "KEY1X", "KEY", "KEY5", "ESO DET",
        "eso gain", "HIERARCH ESO DET", "HISTORY", "A-B_C", "A", "H", "HIERARCH",
    ]
    for keyword in wanted:
        try:
            print(keyword, header.index(keyword))
        except ValueError:
            print(keyword, "none")
"#;

/// Keywords are found where `AstroPy` 8.0.3 finds them among cards that start with a space, are
/// in lower case, end their keyword early, need HIERARCH or are shorter than a keyword, though
/// most cards are told apart by their first letters alone (roadmap 4.2.14.18).
#[test]
fn keywords_are_found_among_odd_cards() -> io::Result<()> {
    let places = [
        "KEY1 0",
        "key1 0",
        "KEY2 1",
        "KEY3 2",
        "KEY4 3",
        "KEY10 4",
        "KEY1X 5",
        "KEY none",
        "KEY5 none",
        "ESO DET 6",
        "eso gain 7",
        "HIERARCH ESO DET 6",
        "HISTORY 8",
        "A-B_C 9",
        "A none",
        "H 10",
        "HIERARCH none",
    ];
    prints(
        "fits-odd-cards",
        ODD_CARDS,
        &format!("{}\n", places.join("\n")),
    )
}

/// The program of `a_value_no_card_can_hold_panics`: each case, named by the first argument,
/// writes one value, keyword or comment that no FITS card can hold.
const BAD_VALUES: &str = r#"import sys
import fits


def main() -> Raises[None, ValueError]:
    which = sys.argv[1].copy()
    header = fits.Header()
    if which == "nan":
        header["BAD"] = float("nan")
    elif which == "inf":
        header["BAD"] = (float("-inf"), "minus")
    elif which == "text":
        header["BAD"] = "café"
    elif which == "comment":
        header["BADC"] = (1, "café")
    elif which == "keyword":
        header["KEY=BAD"] = 1
    elif which == "append":
        header.append(("KEY=BAD", 1))
    elif which == "insert":
        header.insert(0, ("END", 1))
    elif which == "history":
        header.add_history("café")
    print(header.tostring())
"#;

/// A NaN or infinite float, text or a comment that is not printable ASCII, and a keyword no card
/// can hold stop the program with `AstroPy`'s message, as `header[key] = value`, `append`,
/// `insert` or `add_history` writes them: a bug in the program, where `AstroPy` raises
/// `ValueError` (the chief designer, card 207).
#[test]
fn a_value_no_card_can_hold_panics() -> io::Result<()> {
    let directory = package("fits-bad-values", &[("main.byn", BAD_VALUES)])?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let printable = |what: &str, text: &str| {
        format!(
            "FITS header {what} must contain standard printable ASCII characters; {text} \
             contains characters not representable in ASCII or non-printable characters."
        )
    };
    let illegal = "Illegal keyword name: 'KEY=BAD'.".to_owned();
    let cases = [
        (
            "nan",
            "Floating point nan values are not allowed in FITS headers.".to_owned(),
        ),
        (
            "inf",
            "Floating point -inf values are not allowed in FITS headers.".to_owned(),
        ),
        ("text", printable("values", "'café'")),
        ("comment", printable("comments", "'café'")),
        ("keyword", illegal.clone()),
        ("append", illegal),
        ("insert", "Keyword 'END' not allowed.".to_owned()),
        ("history", printable("values", "'café'")),
    ];
    for (case, message) in cases {
        let ran = Command::new(&executable)
            .arg(case)
            .current_dir(&directory)
            .output()?;
        assert_eq!(ran.status.code(), Some(101), "{case}: {}", stderr(&ran));
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "", "{case}");
        let report = stderr(&ran);
        assert!(
            report.contains(&format!("panic: assertion failed: {message}")),
            "{case}: {report}"
        );
    }
    Ok(())
}

/// A header of one card and then only blank ones keeps them when a card is appended, since
/// `AstroPy`'s count of the blank cards at the end never reaches the first card; `insert` uses one
/// up all the same (roadmap 1.9.2012, issue #1903). `AstroPy` 8.0.3 prints the same lists.
#[test]
fn blank_cards_after_one_card_are_kept() {
    prints(
        "fits-only-blanks",
        r#"import fits


def main() -> Raises[None, ValueError]:
    header = fits.Header()
    header.add_blank("")
    header.append(("EXPTIME", False, "x/y"))
    print(header.keys())
    header.insert(-1, ("DATE", 1.5))
    print(header.keys())
    header.append(("FLAG", 1.5))
    print(header.keys())
    second = fits.Header()
    second.add_blank("")
    second.add_blank("")
    second["A"] = 1
    print(second.keys())
    second["B"] = 2
    print(second.keys())
    third = fits.Header()
    third.add_blank("")
    third.add_blank("")
    third.insert(0, ("A", 1))
    print(third.keys())
"#,
        "['EXPTIME', '']\n['EXPTIME', 'DATE']\n['EXPTIME', 'DATE', 'FLAG']\n['A', '', '']\n\
         ['A', 'B', '']\n['A', '']\n",
    )
    .unwrap();
}

/// A header held in a struct field, a longer path, an embedded struct or a list element takes
/// `in`, a new card and a comment as a variable does, and the index of a list is worked out once
/// (roadmap 1.9.2034, issue #1935).
#[test]
fn headers_in_fields_and_lists_are_tested_and_changed() {
    prints(
        "fits-header-places",
        r#"import fits


class Box(Struct):
    bag: fits.Header


class Shelf(Struct):
    box: Box
    bags: list[fits.Header]


class Night(Struct):
    shelf: Embed[Shelf]

    def mark(self: InOut[Self]):
        self.bags[0]["OBSERVER"] = "Hubble"
        self.shelf.box.bag["OBSERVER"] = ("Hubble", "who observed")


def next_index(calls: InOut[list[int]]) -> int:
    calls.append(1)
    return len(calls) - 1


def main() -> Raises[None, KeyError | ValueError]:
    box = Box(fits.Header())
    box.bag["A"] = 1
    box.bag["A"] = (2, "a count")
    print("A" in box.bag, "B" not in box.bag, box.bag.comments["A"])
    box.bag.comments["A"] = "changed"
    night = Night(Shelf(box, [fits.Header(), fits.Header()]))
    night.shelf.box.bag["C"] = "text"
    night.mark()
    calls: list[int] = []
    night.bags[next_index(calls)]["D"] = True
    night.bags[next_index(calls)]["D"] = 2.5
    night.bags[-1].comments["D"] = "a number"
    print(len(calls), "D" in night.bags[0], "OBSERVER" in night.shelf.bags[1])
    for name in ["A", "C", "OBSERVER"]:
        print(name in night.shelf.box.bag, night.box.bag.comments[name])
    for bag in night.bags:
        print(bag.keys(), bag.comments["D"])
"#,
        "True True a count\n2 True False\nTrue changed\nTrue \nTrue who observed\n\
         ['OBSERVER', 'D'] \n['D'] a number\n",
    )
    .unwrap();
}

/// A header that is a dict's value or a tuple's item takes `in`, a new card and a comment as a
/// variable does, and `in` tests the header a call returns, after its key is computed (roadmap
/// 1.9.2055, issue #1972).
#[test]
fn headers_in_dicts_tuples_and_results_are_tested_and_changed() {
    prints(
        "fits-header-values",
        r#"import fits


class Shelf(Struct):
    named: dict[str, fits.Header]
    pair: tuple[fits.Header, int]


def made(value: float) -> fits.Header:
    header = fits.Header()
    header["A"] = value
    return header


def key() -> str:
    print("key")
    return "A"


def main() -> Raises[None, KeyError | ValueError]:
    named: dict[str, fits.Header] = {}
    named["k"] = fits.Header()
    named["k"]["B"] = 2.5
    named["k"]["C"] = (3, "a count")
    named["k"].comments["B"] = "half"
    value: f64 = named["k"]["B"]
    print(value, "B" in named["k"], "Z" in named["k"], named["k"].comments["B"])
    pair = (fits.Header(), 1)
    print("A" in pair[0], "A" not in pair[0])
    pair[0]["A"] = 1.5
    print("A" in pair[0])
    shelf = Shelf({}, (made(5.0), 2))
    shelf.named["x"] = made(6.0)
    shelf.named["x"]["N"] = "text"
    print("N" in shelf.named["x"], "A" in shelf.pair[-2])
    print(key() in made(1.0), "B" not in made(1.0))
"#,
        "2.5 True False half\nFalse True\nTrue\nTrue True\nkey\nTrue True\n",
    )
    .unwrap();
}

/// Prints a header with bytes past ASCII, the image under it and the table that follows.
const PAST_ASCII: &str = r#"
import fits


class Row(Struct):
    x: u8


def main() -> Raises[None, OSError | ValueError | KeyError]:
    header = fits.getheader("past.fits")
    observer: str = header["OBSERVER"]
    gain: float = header["GAIN"]
    print(observer, header.comments["OBSERVER"], gain)
    image: Array[u8, 1] = fits.getdata("past.fits")
    print(image)
    rows: DataFrame[Row] = fits.getdata("past.fits", 1)
    print(rows.x)
"#;

/// Adds the header `cards` to `file`, each filled to 80 bytes, and `data`, both to whole blocks.
fn add_hdu(file: &mut Vec<u8>, cards: &[&str], data: &[u8]) {
    for card in cards {
        let mut card = card.as_bytes().to_vec();
        card.resize(80, b' ');
        file.extend(card);
    }
    file.resize(file.len().next_multiple_of(2880), b' ');
    file.extend(data);
    file.resize(file.len().next_multiple_of(2880), 0);
}

/// A header that holds a character of several bytes, which the standard does not allow and some
/// cameras write, reads with a `?` for each byte, as in `AstroPy`, and its other cards read as
/// they are. A table's stopped the program (roadmap 1.9.2190, issue #2464).
#[test]
fn a_header_with_bytes_past_ascii_is_read() -> io::Result<()> {
    let program = PAST_ASCII.trim_start();
    let directory = package("fits-past-ascii", &[("main.byn", program)])?;
    let mut file = Vec::new();
    let image = [
        "SIMPLE  =                    T",
        "BITPIX  =                    8",
        "NAXIS   =                    1",
        "NAXIS1  =                    3",
        "OBSERVER= 'Zoé     '           / café",
        "GAIN    =                  1.5",
        "END",
    ];
    let table = [
        "XTENSION= 'BINTABLE'",
        "BITPIX  =                    8",
        "NAXIS   =                    2",
        "NAXIS1  =                    1",
        "NAXIS2  =                    2",
        "PCOUNT  =                    0",
        "GCOUNT  =                    1",
        "TFIELDS =                    1",
        "TTYPE1  = 'x       '           / é",
        "TFORM1  = 'B       '",
        "END",
    ];
    add_hdu(&mut file, &image, &[7, 8, 9]);
    add_hdu(&mut file, &table, &[4, 5]);
    fs::write(directory.join("past.fits"), file)?;
    let (output, executable) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&executable).current_dir(&directory).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "Zo?? caf?? 1.5\n[7 8 9]\n[4 5]\n"
    );
    Ok(())
}

/// A search finds a keyword in lower case, after a space, cut short, after `HIERARCH`
/// in any case, and after a `CONTINUE`.
#[test]
fn a_search_finds_every_way_a_keyword_is_written() -> io::Result<()> {
    let program = r#"import fits


def main() -> Raises[None, KeyError | ValueError]:
    header = fits.Header([
        "HISTORY of the file",
        "NAME    = 'one&'",
        "CONTINUE  ' two'",
        "exptime =                 30.0",
        " GAIN   =                  1.5",
        "HIERARCH ESO DET ID = 7",
        "hierarch eso det no = 8",
        "HIER    =                    9",
        "Ünit    =                   10",
        "CRPIX1  =                 11.0",
        "END9",
        "HDU",
    ])
    for key in ["EXPTIME", "exptime", "GAIN", "ESO DET ID", "HIER", "CRPIX1"]:
        value: float = header[key]
        print(key, value, header.index(key))
    print(header.index("eso det no"))
    print("CRPIX" in header, "CRPIX12" in header, "HIERARCH" in header, "END9" in header)
    print("HISTORY" in header, "H" in header, "Ünit" in header, "" in header)
"#;
    let shown = "EXPTIME 30.0 2\nexptime 30.0 2\nGAIN 1.5 3\nESO DET ID 7.0 4\nHIER 9.0 6\n\
                 CRPIX1 11.0 8\n5\nFalse False False True\nTrue False True False\n";
    prints("fits-headers-search", program, shown)
}
