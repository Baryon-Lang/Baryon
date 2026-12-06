//! The `base64` module (roadmap 3.29.1), built and run: `b64encode`, `b64decode` with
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
         <std>/base64.byn:182:9\n"
    );
}
