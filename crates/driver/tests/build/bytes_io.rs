//! `io.BytesIO`, a file in memory (roadmap 4.8.61), pictures read from it and written to it, and
//! `io.StringIO`, a text file in memory (roadmap 1.7.163).

use super::examples::prints;
use super::images_maths::printed_beside;
use std::io;

/// Fixed calls and 3000 random ones give what Python 3.13 gives, errors included.
#[test]
fn a_file_in_memory_gives_what_python_gives() {
    prints(
        "io-bytes-io",
        include_str!("../fixtures/io/bytes_io.byn"),
        include_str!("../fixtures/io/bytes_io.txt"),
    )
    .unwrap();
}

/// Every method of a text file in memory, and 3000 steps over characters of one to four bytes, give
/// what Python 3.13 gives.
#[test]
fn a_text_file_in_memory_gives_what_python_gives() {
    prints(
        "io-string-io",
        include_str!("../fixtures/io/string_io.byn"),
        include_str!("../fixtures/io/string_io.txt"),
    )
    .unwrap();
}

/// Each format writes the bytes of a file on disk, and reads them back.
#[test]
fn pictures_go_to_memory_and_back() -> io::Result<()> {
    let found = printed_beside(
        "io-pictures",
        include_str!("../fixtures/images/memory.byn"),
        &[],
        &[],
    )?;
    assert_eq!(found, include_str!("../fixtures/images/memory.txt"));
    Ok(())
}
