//! The `hashlib` module (roadmap 1.13.22 and 1.7.138), built and run: MD5, SHA-1, SHA-256 and
//! SHA-512 of data of 101 lengths, about the places where a block and its length field fill, and of
//! 5,000 bytes added in pieces of nine sizes, give Python 3.13's digests, and a copy goes on by itself.
//! `digests.txt` was printed by this script:
//!
//! ```text
//! from hashlib import md5,sha1,sha256,sha512
//! def data(n):
//!     x=17;o=bytearray()
//!     for i in range(n):
//!         x=(x*1103515245+12345)%2147483648;o.append(x>>16&255)
//!     return bytes(o)
//! def show(*t):
//!     print(*[f(*t).hexdigest() for f in (md5,sha1)])
//!     print(*[f(*t).hexdigest() for f in (sha256,sha512)])
//! show()
//! for a in [1,54,110,182,238]:
//!   for n in range(a,a+20): show(data(n))
//! t=data(5000)
//! for step in [1,7,63,64,65,128,129,1000,6000]:
//!     for f in (md5,sha1,sha256,sha512):
//!         h=f(t);print(h.name,h.digest_size,h.block_size,h.hexdigest())
//!     o=h.copy();o.update(t);print(h.hexdigest(),o.hexdigest())
//! ```

use super::examples::prints;
use super::{BARYON, build_runtime, package, stderr};
use std::io;
use std::process::Command;

/// The program that prints the digests.
const DIGESTS: &str = include_str!("../fixtures/hashlib/digests.byn");

/// What Python prints for them.
const PRINTED: &str = include_str!("../fixtures/hashlib/digests.txt");

/// Every digest is Python's in a debug build, where a sum past an integer's range panics.
#[test]
fn digests_match_python() -> io::Result<()> {
    prints("hashlib-digests", DIGESTS, PRINTED)
}

/// Every digest is Python's in an optimized build, where such a sum wraps.
#[test]
fn digests_match_python_optimized() -> io::Result<()> {
    build_runtime();
    let directory = package("hashlib-optimized", &[("main.byn", DIGESTS)])?;
    let ran = Command::new(BARYON)
        .args(["run", "--release"])
        .arg(directory.join("package"))
        .output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
    Ok(())
}

/// SHA-1, SHA-256 and SHA-512 are the same by the runtime and by the rounds in Baryon, for every
/// length to 300. On a processor without instructions for the first two, both sides of those are the
/// rounds in Baryon.
#[test]
fn both_ways_agree() -> io::Result<()> {
    build_runtime();
    let directory = package(
        "hashlib-both-ways",
        &[
            (
                "main.byn",
                include_str!("../fixtures/hashlib/both_ways.byn"),
            ),
            (
                "rounds.byn",
                include_str!("../../library/hashlib_rounds.byn"),
            ),
        ],
    )?;
    let ran = Command::new(BARYON)
        .arg("run")
        .arg(directory.join("package"))
        .output()?;
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "0\n");
    Ok(())
}

/// The reference page's example prints what the page says.
#[test]
fn the_reference_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/hashlib.md");
    let example = page.split("```python\n").nth(1).unwrap_or_default();
    prints(
        "hashlib-example",
        example.split("```").next().unwrap_or_default(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad\nTrue 32\n",
    )
}
