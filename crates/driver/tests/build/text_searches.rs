//! The methods of `str` that cut text, look for one inside another and test its characters, built
//! and run (roadmap 1.7.91): each program prints what CPython 3.13 prints for the same source.

use super::examples::prints;
use super::{baryon_build, package, panic_report};
use std::process::Command;

/// Splitting at most so many times, partitioning, and taking off a prefix or a suffix.
#[test]
fn cuts_give_what_python_gives() {
    let program = r#"
def last(n: int) -> int:
    return n


def main() -> Raises[None, ValueError]:
    line = "  name = value = more  "
    print(line.split("=", 1), line.rsplit("=", 1), line.split(maxsplit=1), line.rsplit(maxsplit=1))
    print(line.split(None, 2), line.rsplit(None, last(2)), line.split(None), line.rsplit(), line.split("=", -1))
    print("aaa".rsplit("aa"), "aaa".split("aa"), "a,b,c".rsplit(","), "  ".split(maxsplit=0), "a b".split(maxsplit=0))
    print("a,b,c".split(sep=",", maxsplit=1), "a,b,c".split(maxsplit=1, sep=","), " x y ".rsplit(None, 0))
    print("k=v=w".partition("="), "k=v=w".rpartition("="), "kv".partition("="), "kv".rpartition("="))
    key, sep, value = "size: 12".partition(": ")
    print(key, sep, int(value) + 1)
    print("test_x".removeprefix("test_"), "x.py".removesuffix(".py"), "x".removeprefix("y"), "x".removesuffix(""))
    print("banana".replace("a", "o", 2), "abc".replace("", "-", 2), "aaa".replace("a", "b", -1), "aaa".replace("a", "b", 0))
"#;
    let expected = "['  name ', ' value = more  '] ['  name = value ', ' more  '] ['name', '= value = more  '] ['  name = value =', 'more']
['name', '=', 'value = more  '] ['  name = value', '=', 'more'] ['name', '=', 'value', '=', 'more'] ['name', '=', 'value', '=', 'more'] ['  name ', ' value ', ' more  ']
['a', ''] ['', 'a'] ['a', 'b', 'c'] [] ['a b']
['a', 'b,c'] ['a', 'b,c'] [' x y']
('k', '=', 'v=w') ('k=v', '=', 'w') ('kv', '', '') ('', '', 'kv')
size :  13
x x x x
bonona -a-bc bbb aaa
";
    prints("text-cuts", program, expected).unwrap();
}

/// Searches from either end and between two positions, `index` raising `ValueError`, and a tuple of
/// texts to start or end with, written out or in a variable.
#[test]
fn searches_give_what_python_gives() {
    let program = r#"
def where(text: str, sub: str) -> int:
    try:
        return text.index(sub)
    except ValueError as error:
        print("not there:", error)
        return -1


def main() -> Raises[None, ValueError]:
    print("Ångström öö".find("ö", 7), "Ångström öö".rfind("ö"), "abcabc".rfind("b", 0, 4), "abc".find("", 4), "abc".rfind(""))
    print("abcabc".rfind("c", -4, -1), "abc".find("c", 0, 2), "abc".find("a", -100, 100))
    print("banana".index("n"), "banana".rindex("n"), "banana".index("a", 2), "banana".rindex("a", 0, 5))
    print(where("abc", "c"), where("abc", "z"))
    images = (".png", ".jpg")
    names = ["a.png", "b.txt", "c.jpg", "d.gif"]
    for name in names:
        print(name.endswith(images), name.endswith((".txt", ".gif")), name.startswith(("a", "b")), name.startswith(("z",)))
    both = ("a.", "c.")
    print([n[0] + n[1:] for n in names if n.startswith(both)], "x".startswith(()))
"#;
    let expected = "9 10 1 -1 3
2 -1 0
2 4 3 3
not there: ValueError(message='substring not found')
2 -1
True False True False
False True True False
True False False False
False True False False
['a.png', 'c.jpg'] False
";
    prints("text-searches", program, expected).unwrap();
}

/// Changing case, filling with zeros, and every test of a text's characters.
#[test]
fn characters_and_case_give_what_python_gives() {
    let program = r#"
def main():
    print("hELLO wORLD".capitalize(), "Hello World".swapcase(), "ßx".capitalize(), "ΟΔΟΣ ΣΑΣ".capitalize(), "ΣΑΣ".swapcase(), "ßǅ".swapcase())
    print("42".zfill(5), "-42".zfill(5), "+7".zfill(1), "".zfill(3), "-".zfill(3), "é".zfill(3))
    for text in ["", "abc", "abc1", "é", "½", "²", "٣", "五", "Ⅷ", " \t", "\x1c", "a b", "Abc", "ABC", "ABC 1", "ǅ", "ः", "123", "1.5", "aǅ", "ª", "ー"]:
        print(text.isalpha(), text.isalnum(), text.isdigit(), text.isdecimal(), text.isnumeric(), text.isspace(), text.islower(), text.isupper())
    print(" ".join([w.capitalize() for w in "the quick fox".split()]))
"#;
    let expected = "Hello world hELLO wORLD Ssx Οδος σας σας SSǅ
00042 -0042 +7 000 -00 00é
False False False False False False False False
True True False False False False True False
False True False False False False True False
True True False False False False True False
False True False False True False False False
False True True False True False False False
False True True True True False False False
True True False False True False False False
False True False False True False False True
False False False False False True False False
False False False False False True False False
False False False False False False True False
True True False False False False False False
True True False False False False False True
False False False False False False False True
True True False False False False False False
False False False False False False False False
False True True True True False False False
False False False False False False False False
True True False False False False False False
True True False False False False True False
True True False False False False False False
The Quick Fox
";
    prints("text-characters", program, expected).unwrap();
}

/// The worked examples of the reference.
#[test]
fn the_reference_examples_build_and_run() {
    let program = r##"
def setting(line: str) -> tuple[str, str]:
    """`"exposure = 30.0  # seconds"` gives `("exposure", "30.0")`."""
    code, _, _ = line.partition("#")
    name, _, value = code.partition("=")
    return name.strip(), value.strip()


def pictures(names: list[str]) -> list[str]:
    """`["m31.fits", "m31.png"]` gives `["m31"]`."""
    return [name.removesuffix(".png") for name in names if name.endswith(".png")]


def main():
    print(setting("exposure = 30.0  # seconds"), pictures(["m31.fits", "m31.png"]))
"##;
    let expected = "('exposure', '30.0') ['m31']
";
    prints("text-search-examples", program, expected).unwrap();
}

/// An empty separator, for which Python raises `ValueError`, panics where the source calls it.
#[test]
fn empty_separators_panic() {
    for (name, call) in [
        ("partition-empty", "\"a\".partition(\"\")"),
        ("rsplit-empty", "\"a\".rsplit(\"\", 1)"),
    ] {
        let program = format!("def main():\n    print({call})\n");
        let directory = package(name, &[("main.byn", &program)]).unwrap();
        let (output, executable) = baryon_build(&directory).unwrap();
        assert!(output.status.success(), "{}", super::stderr(&output));
        let ran = Command::new(&executable).output().unwrap();
        let expected = "panic: empty separator\n  --> main.byn:2:11\n";
        assert_eq!(panic_report(&ran), expected);
    }
}
