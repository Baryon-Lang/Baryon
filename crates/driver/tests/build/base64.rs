//! The `base64` module (roadmap 3.29.1 and 3.29.2), built and run: `b64encode`, `b64decode` with
//! `altchars` and `validate`, and the `urlsafe_` and `standard_` pairs give Python 3.13.18's
//! bytes and `binascii.Error` messages, the messages raised as `ValueError`. The cases cover
//! every padding length, each of CPython's seven error messages, bytes outside the alphabet in
//! both modes, data after padding, which Python 3.13 reads on as part of the same group, and
//! `altchars` beside the `+` and `/` they replace. The expected lines were printed by this
//! script:
//!
//! ```text
//! import base64, binascii
//! def check(mode, alt, text):
//!     s, a = text.encode(), alt.encode()
//!     f = [lambda: base64.b64encode(s), lambda: base64.b64decode(s),
//!          lambda: base64.b64decode(s, validate=True), lambda: base64.b64encode(s, altchars=a),
//!          lambda: base64.b64decode(s, altchars=a),
//!          lambda: base64.b64decode(s, altchars=a, validate=True),
//!          lambda: base64.urlsafe_b64encode(s), lambda: base64.urlsafe_b64decode(s),
//!          lambda: base64.standard_b64encode(s), lambda: base64.standard_b64decode(s)][mode]
//!     try: r = f(); print(mode, r.hex() if mode in (1, 2, 4, 5, 7, 9) else r.decode())
//!     except binascii.Error as e: print(mode, e)
//! for t in ["", "f", "fo", "foo", "foob", "fooba", "foobar", "Baryon ✓ é"]:
//!     check(0, "", t)
//! for t in ["Zm9vYmFy", "Zm9v\nYmFy", "Zm9=", "Zm9", "Zm9vY", "Zm=9v", "Zg==Zg==", "Zg===",
//!           "Zm9v!!YmFy", "", "===="]: check(1, "", t)
//! for t in ["Zm9v YmFy", "=Zm9v", "Zm9vYmFy=", "Zg==Zg", "Zg=g", "Zm9vY=", "Zm9", "Zg=="]:
//!     check(2, "", t)
//! check(3, "-_", "ÿþ?"); check(3, "*.", "ÿþ?")
//! check(4, "-_", "w7_Dvj8="); check(4, "-_", "w7+Dvj8="); check(5, "-_", "w7+Dvj8=")
//! check(5, "*.", "w7.Dvj8=")
//! check(6, "", "ÿþ?"); check(7, "", "w7_Dvj8="); check(7, "", "w7_Dvj8")
//! check(8, "", "foobar"); check(9, "", "Zm9v YmFy")
//! ```
//!
//! Beyond these, the module was compared with Python on 120,000 random cases of every function
//! and mode, encoded data with bytes changed or inserted and random text from the alphabet,
//! `=`, `-`, `_`, space, newline, `*`, 0 and 255, and agreed on every one. Then the panic for
//! an `altchars` of the wrong length.

use super::examples::prints;
use super::{baryon_build, package, panic_report, stderr};
use std::process::Command;

/// The script's steps in Baryon.
const CASES: &str = r#"from base64 import b64decode, b64encode
from base64 import standard_b64decode, standard_b64encode, urlsafe_b64decode, urlsafe_b64encode


def hexed(data: Array[u8, 1]) -> str:
    text = ""
    for i in range(len(data)):
        text += f"{int(data[i]):02x}"
    return text


def run(mode: int, alt: Array[u8, 1], s: Array[u8, 1]) -> Raises[str, ValueError]:
    if mode == 0:
        return b64encode(s).decode()
    if mode == 1:
        return hexed(b64decode(s))
    if mode == 2:
        return hexed(b64decode(s, validate=True))
    if mode == 3:
        return b64encode(s, altchars=alt).decode()
    if mode == 4:
        return hexed(b64decode(s, altchars=alt))
    if mode == 5:
        return hexed(b64decode(s, altchars=alt, validate=True))
    if mode == 6:
        return urlsafe_b64encode(s).decode()
    if mode == 7:
        return hexed(urlsafe_b64decode(s))
    if mode == 8:
        return standard_b64encode(s).decode()
    return hexed(standard_b64decode(s))


def check(mode: int, alt: str, text: str):
    try:
        print(mode, run(mode, alt.encode(), text.encode()))
    except ValueError as error:
        print(mode, error.message)


def main():
    for t in ["", "f", "fo", "foo", "foob", "fooba", "foobar", "Baryon ✓ é"]:
        check(0, "", t)
    for t in ["Zm9vYmFy", "Zm9v\nYmFy", "Zm9=", "Zm9", "Zm9vY", "Zm=9v", "Zg==Zg==", "Zg===",
              "Zm9v!!YmFy", "", "===="]:
        check(1, "", t)
    for t in ["Zm9v YmFy", "=Zm9v", "Zm9vYmFy=", "Zg==Zg", "Zg=g", "Zm9vY=", "Zm9", "Zg=="]:
        check(2, "", t)
    check(3, "-_", "ÿþ?")
    check(3, "*.", "ÿþ?")
    check(4, "-_", "w7_Dvj8=")
    check(4, "-_", "w7+Dvj8=")
    check(5, "-_", "w7+Dvj8=")
    check(5, "*.", "w7.Dvj8=")
    check(6, "", "ÿþ?")
    check(7, "", "w7_Dvj8=")
    check(7, "", "w7_Dvj8")
    check(8, "", "foobar")
    check(9, "", "Zm9v YmFy")
"#;

/// [`CASES`] prints what Python prints.
#[test]
fn base64_gives_pythons_bytes_and_messages() {
    let expected = concat!(
        "0 \n0 Zg==\n0 Zm8=\n0 Zm9v\n0 Zm9vYg==\n0 Zm9vYmE=\n0 Zm9vYmFy\n",
        "0 QmFyeW9uIOKckyDDqQ==\n",
        "1 666f6f626172\n1 666f6f626172\n1 666f\n1 Incorrect padding\n",
        "1 Invalid base64-encoded string: number of data characters (5) cannot be 1 more than \
         a multiple of 4\n",
        "1 666f6f\n1 660660\n1 66\n1 666f6f626172\n1 \n1 \n",
        "2 Only base64 data is allowed\n2 Leading padding not allowed\n",
        "2 Excess padding not allowed\n2 Excess data after padding\n",
        "2 Discontinuous padding not allowed\n",
        "2 Invalid base64-encoded string: number of data characters (5) cannot be 1 more than \
         a multiple of 4\n",
        "2 Incorrect padding\n2 66\n",
        "3 w7_Dvj8=\n3 w7.Dvj8=\n4 c3bfc3be3f\n4 c3bf83be3f\n5 c3bf83be3f\n5 c3bfc3be3f\n",
        "6 w7_Dvj8=\n7 c3bfc3be3f\n7 Incorrect padding\n8 Zm9vYmFy\n9 666f6f626172\n",
    );
    prints("base64", CASES, expected).unwrap();
}

/// An `altchars` of three bytes stops the program with status 101 and the assertion's report,
/// where Python's `assert` raises `AssertionError`.
#[test]
fn altchars_of_the_wrong_length_panic() {
    let program = "from base64 import b64encode\n\n\ndef main():\n    \
                   print(len(b64encode(\"abc\".encode(), altchars=\"-_.\".encode())))\n";
    let directory = package("base64-altchars", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert_eq!(run.status.code(), Some(101));
    assert_eq!(
        panic_report(&run),
        "panic: assertion failed: len(altchars) == 2, \"altchars must be two bytes\"\n  --> \
         <std>/base64.byn:190:9\n"
    );
}

/// `b32encode`, `b32decode` with `casefold` and `map01`, `b32hexencode`, `b32hexdecode`,
/// `b16encode` and `b16decode` (roadmap 3.29.2) in the steps of this Python 3.13.18 script, which
/// printed the expected lines:
///
/// ```text
/// import base64, binascii
/// def check(mode, m, text):
///     s = text.encode()
///     f = [lambda: base64.b32encode(s), lambda: base64.b32decode(s),
///          lambda: base64.b32decode(s, casefold=True),
///          lambda: base64.b32decode(s, map01=m.encode()),
///          lambda: base64.b32hexencode(s), lambda: base64.b32hexdecode(s),
///          lambda: base64.b16encode(s), lambda: base64.b16decode(s),
///          lambda: base64.b16decode(s, casefold=True)][mode]
///     try: r = f(); print(mode, r.decode() if mode in (0, 4, 6) else r.hex())
///     except binascii.Error as e: print(mode, e)
/// for t in ["", "f", "fo", "foo", "foob", "fooba", "foobar"]: check(0, "", t)
/// for t in ["MZXW6YTBOI======", "MZXW6YQ=", "MZXW6===", "MZXQ====", "MY======", "MZXW6YQ",
///           "MZXW6Y==", "MZXW6YQ1", "mzxw6yq=", "========", ""]: check(1, "", t)
/// check(2, "", "mzxw6yq="); check(3, "L", "0O1L0O1L"); check(3, "I", "0O1L0O1L")
/// for t in ["", "f", "foobar"]: check(4, "", t)
/// check(5, "", "CPNMUOJ1"); check(5, "", "cpnmuoj1"); check(5, "", "CPNMUOW1")
/// check(6, "", "fooÿ")
/// for t in ["666F6F", "666f6f", "666F6", "66 6F"]: check(7, "", t)
/// check(8, "", "666f6f")
/// ```
///
/// Beyond these, the six functions agreed with Python on 120,000 random cases: encoded data,
/// in either case, with bytes changed or inserted, and random text.
#[test]
fn base32_and_base16_give_pythons_bytes_and_messages() {
    let program = r#"from base64 import b16decode, b16encode, b32decode, b32encode, b32hexdecode
from base64 import b32hexencode


def hexed(data: Array[u8, 1]) -> str:
    text = ""
    for i in range(len(data)):
        text += f"{int(data[i]):02x}"
    return text


def run(mode: int, m: Array[u8, 1], s: Array[u8, 1]) -> Raises[str, ValueError]:
    if mode == 0:
        return b32encode(s).decode()
    if mode == 1:
        return hexed(b32decode(s))
    if mode == 2:
        return hexed(b32decode(s, casefold=True))
    if mode == 3:
        return hexed(b32decode(s, map01=m))
    if mode == 4:
        return b32hexencode(s).decode()
    if mode == 5:
        return hexed(b32hexdecode(s))
    if mode == 6:
        return b16encode(s).decode()
    if mode == 7:
        return hexed(b16decode(s))
    return hexed(b16decode(s, casefold=True))


def check(mode: int, m: str, text: str):
    try:
        print(mode, run(mode, m.encode(), text.encode()))
    except ValueError as error:
        print(mode, error.message)


def main():
    for t in ["", "f", "fo", "foo", "foob", "fooba", "foobar"]:
        check(0, "", t)
    for t in ["MZXW6YTBOI======", "MZXW6YQ=", "MZXW6===", "MZXQ====", "MY======", "MZXW6YQ",
              "MZXW6Y==", "MZXW6YQ1", "mzxw6yq=", "========", ""]:
        check(1, "", t)
    check(2, "", "mzxw6yq=")
    check(3, "L", "0O1L0O1L")
    check(3, "I", "0O1L0O1L")
    for t in ["", "f", "foobar"]:
        check(4, "", t)
    check(5, "", "CPNMUOJ1")
    check(5, "", "cpnmuoj1")
    check(5, "", "CPNMUOW1")
    check(6, "", "fooÿ")
    for t in ["666F6F", "666f6f", "666F6", "66 6F"]:
        check(7, "", t)
    check(8, "", "666f6f")
"#;
    let expected = concat!(
        "0 \n0 MY======\n0 MZXQ====\n0 MZXW6===\n0 MZXW6YQ=\n0 MZXW6YTB\n0 MZXW6YTBOI======\n",
        "1 666f6f626172\n1 666f6f62\n1 666f6f\n1 666f\n1 66\n1 Incorrect padding\n",
        "1 Incorrect padding\n1 Non-base32 digit found\n1 Non-base32 digit found\n",
        "1 Incorrect padding\n1 \n",
        "2 666f6f62\n3 7396b7396b\n3 7390b7390b\n",
        "4 \n4 CO======\n4 CPNMUOJ1E8======\n",
        "5 666f6f6261\n5 Non-base32 digit found\n5 Non-base32 digit found\n",
        "6 666F6FC3BF\n",
        "7 666f6f\n7 Non-base16 digit found\n7 Odd-length string\n7 Non-base16 digit found\n",
        "8 666f6f\n",
    );
    prints("base32", program, expected).unwrap();
}

/// A `map01` of two bytes stops the program with status 101 and the assertion's report, where
/// Python's `assert` raises `AssertionError`.
#[test]
fn map01_of_the_wrong_length_panics() {
    let program = "from base64 import b32decode\n\n\ndef main() -> Raises[None, ValueError]:\n    \
                   print(len(b32decode(\"MZXW6YQ=\".encode(), map01=\"LI\".encode())))\n";
    let directory = package("base32-map01", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = Command::new(&executable).output().unwrap();
    assert_eq!(run.status.code(), Some(101));
    assert_eq!(
        panic_report(&run),
        "panic: assertion failed: len(map01) == 1, \"map01 must be one byte\"\n  --> \
         <std>/base64_base32.byn:79:9\n"
    );
}
