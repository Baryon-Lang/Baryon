//! The everyday methods of `str`, `chr` and `ord` built and run (roadmap 1.7.71 and 1.7.74):
//! each program prints what CPython 3.13 prints for the same source.

use super::examples::prints;
use super::{baryon_build, package, panic_report};
use std::process::Command;

/// Counting, padding, title case, digits and lines, with each argument Python lets a call leave
/// out given and left out.
#[test]
fn everyday_methods_give_what_python_gives() {
    let program = r#"
def last(n: int) -> int:
    return n


def main():
    s = "banana split"
    print(s.count("a"), s.count("an", 2), s.count("a", -9, last(4)), s.count(""))
    print("ab".count("", 3), "aaaa".count("aa"), "Ångström".count("ö", 6))
    print("7".rjust(3, "0"), "x".ljust(4) + "|", "ab".center(5, "*"), "ab".center(7) + "|")
    print("abc".rjust(2), "é".center(4, "→"), "a".ljust(-1))
    print("a\nb\r\nc".splitlines(), "a\n\n".splitlines(True), "".splitlines())
    print("they're BILL's ßa ΟΔΟΣ".title(), "x\u2028y\n".splitlines(keepends=False))
    print("42".isdigit(), "4.2".isdigit(), "".isdigit(), "²٣".isdigit(), "½".isdigit())
    for name in ["neon", "ar"]:
        print(name.title().ljust(6, ".") + str_of(len(name.center(9))))


def str_of(n: int) -> str:
    return f"{n}"
"#;
    prints(
        "everyday-text",
        program,
        "3 1 1 13\n\
         0 2 1\n\
         007 x   | **ab*    ab  |\n\
         abc →é→→ a\n\
         ['a', 'b', 'c'] ['a\\n', '\\n'] []\n\
         They'Re Bill'S Ssa Οδος ['x', 'y']\n\
         True False False True False\n\
         Neon..9\n\
         Ar....9\n",
    )
    .unwrap();
}

/// The worked example of the reference: a table with padded columns.
#[test]
fn the_reference_table_builds_and_runs() {
    let program = r#"
def table(names: list[str], masses: list[f64]) -> str:
    lines = [
        name.title().ljust(8, ".") + f"{mass}".rjust(7) for name, mass in zip(names, masses)
    ]
    return "\n".join(lines)


def main():
    print(table(["ar", "neon"], [39.95, 20.18]))
"#;
    let table = "Ar......  39.95\nNeon....  20.18\n";
    prints("everyday-text-table", program, table).unwrap();
}

/// `chr` and `ord` are each other's inverse, up to the last code point.
#[test]
fn characters_and_code_points() {
    let program = r#"
def shift(text: str, by: int) -> str:
    result = ""
    for c in text:
        if "a" <= c and c <= "z":
            result += chr((ord(c) - ord("a") + by) % 26 + ord("a"))
        else:
            result += c
    return result


def main():
    print(shift("hello, wörld", 3), chr(8364), ord("€"), ord(chr(0)), ord(chr(0x10FFFF)))
    word = "neon"
    print([ord(c) for c in word], ord(word[-1]), "".join([chr(n) for n in range(65, 70)]))
"#;
    prints(
        "characters",
        program,
        "khoor, zöuog € 8364 0 1114111\n[110, 101, 111, 110] 110 ABCDE\n",
    )
    .unwrap();
}

/// What Python raises an error for panics where the source calls it.
#[test]
fn wrong_characters_panic() {
    for (name, call, message) in [
        (
            "pad-fill",
            "\"x\".rjust(3, \"ab\")",
            "the fill character must be exactly one character long",
        ),
        (
            "chr-range",
            "chr(1114112)",
            "`chr` of a number that is not in range(0x110000)",
        ),
        (
            "chr-surrogate",
            "chr(0xD800)",
            "`chr` of a surrogate, 0xd800 to 0xdfff, which is no character",
        ),
        (
            "ord-length",
            "ord(\"\")",
            "`ord` of a `str` that is not one character long",
        ),
    ] {
        let program = format!("def main():\n    print({call})\n");
        let directory = package(name, &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", super::stderr(&output));
        let expected = format!("panic: {message}\n  --> main.byn:2:11\n");
        let ran = Command::new(&executable).output().unwrap();
        assert_eq!(panic_report(&ran), expected);
    }
}
