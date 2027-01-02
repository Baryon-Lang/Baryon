//! Tests of the columns read from a FITS table, against picking each byte by its place.

use super::*;
use std::path::PathBuf;

/// A file of `count` bytes that differ from their neighbours, and those bytes.
fn file(name: &str, count: usize) -> (PathBuf, Vec<u8>) {
    let bytes: Vec<u8> = (0..count)
        .map(|place| u8::try_from((place * 31 + place / 251) % 256).unwrap())
        .collect();
    let path = std::env::temp_dir().join(format!("baryon-cells-{name}-{}", std::process::id()));
    std::fs::write(&path, &bytes).unwrap();
    (path, bytes)
}

/// A column asked for: an offset in a row, a width and the size of a number.
type Asked = (usize, usize, usize);

/// The text that asks for `cells` of rows of `stride` bytes.
fn asking(stride: usize, cells: &[Asked], path: &str) -> String {
    let cells = cells
        .iter()
        .map(|(offset, width, size)| format!("{offset} {width} {size}"));
    let words: Vec<String> = std::iter::once(stride.to_string()).chain(cells).collect();
    words.join(" ") + "\0" + path
}

/// Narrow and wide rows, one and several columns, in any order, numbers of every size, text,
/// columns without bytes, and columns far apart in a row give the bytes at their places, each
/// number's turned around.
#[test]
fn columns_are_the_bytes_at_their_places() {
    let far = 200_000;
    let tables: [(usize, usize, &[Asked]); 8] = [
        (20, 30_000, &[(0, 8, 8), (16, 4, 4)]),
        (
            20,
            30_000,
            &[(16, 4, 4), (3, 5, 1), (8, 0, 1), (0, 2, 2), (0, 16, 16)],
        ),
        (800, 2_000, &[(8, 8, 8)]),
        (48, 7_000, &[(0, 48, 4)]),
        (far, 9, &[(0, 8, 8), (far - 12, 12, 4), (16, 2, 2)]),
        (far, 9, &[(100, 8, 8)]),
        (far, 9, &[(0, far, 2)]),
        (far, 1, &[(4, 120_000, 8), (150_000, 4, 4)]),
    ];
    for (index, (stride, rows, cells)) in tables.into_iter().enumerate() {
        let start = 77;
        let (path, bytes) = file(&format!("places-{index}"), start + stride * rows);
        let text = asking(stride, cells, path.to_str().unwrap());
        let wanted = Wanted::parse(&text).unwrap();
        let mut expected = Vec::new();
        for &(offset, width, size) in cells {
            for row in 0..rows {
                let cell = &bytes[start + row * stride + offset..][..width];
                cell.chunks(size)
                    .for_each(|number| expected.extend(number.iter().rev()));
            }
        }
        let mut read_back = vec![0; expected.len()];
        read(&wanted, start as u64, &mut read_back).unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(read_back == expected, "table {index}");
    }
}

/// A file that ends inside the last row is an error that says so, though the cells asked for are
/// whole, read in chunks or cell by cell; so are rows past any file's end, and a file that is not
/// there keeps its own error.
#[test]
fn a_file_cut_short_is_an_error() {
    for (index, stride) in [16_usize, 200_000].into_iter().enumerate() {
        let (path, _) = file(&format!("short-{index}"), stride * 10 - 1);
        let text = asking(stride, &[(0, 8, 8)], path.to_str().unwrap());
        let wanted = Wanted::parse(&text).unwrap();
        assert!(read(&wanted, 0, &mut [0; 72]).is_ok());
        let failure = read(&wanted, 0, &mut [0; 80]).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::InvalidData);
        assert_eq!(failure.strerror, SHORT);
        let failure = read(&wanted, u64::MAX - 9, &mut [0; 80]).unwrap_err();
        assert_eq!(failure.strerror, SHORT);
        std::fs::remove_file(path).unwrap();
        let failure = read(&wanted, 0, &mut [0; 80]).unwrap_err();
        assert_eq!(failure.kind, ErrorKind::FileNotFound);
    }
}

/// A text the library does not write is none: too few numbers, a cell past the end of its row, a
/// number that does not fill its cell.
#[test]
fn only_what_the_library_writes_is_read() {
    for text in [
        "",
        "8 0 8 8",
        "8 0 8\0a",
        "8 1 8 8\0a",
        "8 0 8 3\0a",
        "8 0 8 0\0a",
        "x\0a",
    ] {
        assert!(Wanted::parse(text).is_none(), "{text:?}");
    }
    let held = "8 0 8 8\0a";
    let wanted = Wanted::parse(held).unwrap();
    assert!(read(&wanted, 0, &mut [0; 12]).is_err());
    assert!(read(&wanted, 0, &mut []).is_ok());
}
