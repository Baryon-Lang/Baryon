//! Pictures in a format that `images` does not read (roadmap 4.8.291): `Image.open` names the
//! format, and says what to do.

use super::images::printed;
use std::io;

/// Writes the first bytes of files of each kind and opens them.
const PROGRAM: &str = r#"
from images import Image


def main() -> Raises[None, OSError]:
    box = [0, 0, 0, 24]
    files = [
        ("avif", box + codes("ftypavif") + [0, 0, 0, 0] + codes("mif1miaf")),
        ("avif, second", box + codes("ftypmif1") + [0, 0, 0, 0] + codes("miafavif")),
        ("animation", box + codes("ftypavis") + [0, 0, 0, 0] + codes("msf1iso8")),
        ("heic", box + codes("ftypheic") + [0, 0, 0, 0] + codes("mif1heic")),
        ("heic, second", box + codes("ftypmif1") + [0, 0, 0, 0] + codes("mif1heix")),
        ("jxl code", [255, 10, 250, 31]),
        ("jxl boxes", [0, 0, 0, 12] + codes("JXL ") + [13, 10, 135, 10, 0, 0, 0, 20]),
        ("video", box + codes("ftypisom") + [0, 0, 0, 0] + codes("iso2mp41")),
        ("brand in the version", box + codes("ftypisom") + codes("avif") + codes("iso2mp41")),
        ("brand after the box", [0, 0, 0, 16] + codes("ftypisom") + [0, 0, 0, 0] + codes("avif")),
        ("cut short", box + codes("ftypav")),
        ("a box without an end", [255, 255, 255, 255] + codes("ftypisom") + [0, 0, 0, 0, 97]),
    ]
    for name, held in files:
        with open("picture.png", "wb") as file:
            file.write(bytes(held))
        try:
            print(name, Image.open("picture.png").size)
        except OSError as error:
            print(f"{name}: {error.strerror}")


def codes(text: str) -> list[int]:
    return [ord(letter) for letter in text]
"#;

/// The three formats are told by their first bytes, whatever the file's name, and by any of the
/// brands a file lists. Other files of boxes, such as videos, and damaged ones are not.
#[test]
fn a_format_that_is_not_read_is_named() -> io::Result<()> {
    let advice = "files are not read: save the picture as PNG or JPEG in another program first";
    let found = printed("images-unread", PROGRAM, &[])?;
    let expected = [
        ("avif", "AVIF"),
        ("avif, second", "AVIF"),
        ("animation", "AVIF"),
        ("heic", "HEIC"),
        ("heic, second", "HEIC"),
        ("jxl code", "JPEG XL"),
        ("jxl boxes", "JPEG XL"),
    ]
    .iter()
    .map(|(name, format)| format!("{name}: {format} {advice}\n"))
    .chain(
        [
            "video",
            "brand in the version",
            "brand after the box",
            "cut short",
            "a box without an end",
        ]
        .iter()
        .map(|name| format!("{name}: cannot identify image file\n")),
    )
    .collect::<String>();
    assert_eq!(found, expected);
    Ok(())
}
