//! Text read by position (roadmap 1.13.39), `text[i]` and `text[i:j]`, built and run: the same
//! characters as Python gives for plain and accented text on both sides of the 64 bytes from
//! which a text is marked, and in time that does not depend on the position.

use super::class_aliases::valgrind;
use super::{baryon_build, package, stderr};
use std::io;
use std::process::Command;

/// Characters, slices, comparisons and lengths of texts made in every way that marks one: a
/// literal, a method, an f-string, a text that grew and a join.
const PROGRAM: &str = r#"
def probe(text: str, start: int) -> int:
    total = len(text)
    n = len(text)
    seed = start
    for _ in range(30):
        seed = (seed * 1103515245 + 12345) % 2147483648
        i = seed // 7 % n
        j = i + seed // 1000 % (n - i + 1)
        c = text[i].copy()
        piece = text[i:j]
        total += ord(c) + 3 * len(piece) + len(text[i:j:3])
        if c == "a" or c < "é":
            total += 7
        if c in "xyz é":
            total += 13
        if piece < text:
            total += 5
        if text[::-1][n - 1 - i] == c:
            total += 17
        kept = c.copy()
        kept += piece
        kept += c
        total += len(kept) + ord(kept[-1]) + len(kept.encode())
    return total


def main():
    long = "abcdefghij" * 6
    seeds = ["a", "é", "Ångström", long + "abc", long + "abcd", long + "abcé"]
    seeds.append("z" * 90 + "日本")
    counts: dict[str, int] = {}
    texts: list[str] = []
    for seed in seeds:
        grown = ""
        for c in seed:
            grown += c
        forms = [seed.copy(), seed.upper(), seed.replace("a", "é"), seed.replace("é", "e"), grown]
        total = 0
        for form in forms:
            total += probe(form, 5)
            total += probe(f"<{form}>", 6)
            counts[form] = counts.get(form, 0) + 1
            texts.append(form.copy())
        print(total)
    texts.sort()
    joined = "|".join(texts)
    print(len(counts), len(joined), probe(joined, 7), counts[long + "abcd"])
    # Two million characters read by position: a search from the start for each takes hours.
    many = "acgt" * 500000
    matches = 0
    for i in range(len(many)):
        if many[i] == "g" and many[i:i + 2] == "gt":
            matches += 1
    print(matches)
"#;

/// The program prints what `CPython` prints, and ends in seconds.
#[test]
fn text_is_read_by_position() -> io::Result<()> {
    let directory = package("text-positions", &[("main.byn", PROGRAM)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "68443\n\
         99675\n\
         90306\n\
         93340\n\
         94105\n\
         95225\n\
         1176388\n\
         19 1499 77040 3\n\
         500000\n"
    );
    Ok(())
}

/// Every way to make or change a text, for a long one with an accented letter nowhere, first, in
/// the middle and last. `wrong` reads each by position and compares it with a walk from the
/// start, which never uses the mark, so a text marked plain by mistake is counted.
const MAKERS: &str = r#"
import sys


def wrong(text: str) -> int:
    count = 0
    i = 0
    for c in text:
        if text[i] != c or text[i:i + 1] != c:
            count += 1
        i += 1
    if len(text) != i or text[:i] != text:
        count += 1
    return count


def made(text: str, path: str) -> Raises[list[str], OSError | ValueError]:
    half = len(text) // 2
    grown = text[:half]
    grown += text[half:]
    doubled = text.copy()
    doubled += doubled
    late = "abcdefgh" * 9
    late += text
    late += "z"
    with open(path, "w") as f:
        f.write(text + "\n" + text)
    with open(path) as f:
        whole = f.read()
    lines: list[str] = []
    with open(path) as f:
        for line in f:
            lines.append(line.copy())
    makers = [
        text.copy(), text + "!", "!" + text, f"<{text}>", f"{text:>99}", text * 2, text[1:],
        text[:half], text[half:], text[::-1], text[::2], text.upper(), text.lower(), text.title(),
        text.strip("ab"), text.replace("b", "é"), text.replace("é", "e"), text.center(120),
        "é".join([text.copy(), text.copy()]), text.encode().decode(), text.removeprefix("a"),
        text.zfill(120), text.capitalize(), text.swapcase(), grown, doubled, late,
    ]
    makers.append(whole.copy())
    for part in [text.split("c"), text.split(), whole.splitlines(), lines]:
        for piece in part:
            makers.append(piece.copy())
    makers.sort()
    return makers


def main() -> Raises[None, OSError | ValueError]:
    long = "abdefghij " * 8
    total = 0
    for text in [long.copy(), "é" + long, long + "é" + long, long + "é", "é" * 70]:
        for maker in made(text, sys.argv[1]):
            if wrong(maker) > 0:
                print("wrong:", maker)
            total += len(maker)
    print(total)
"#;

/// No way of making a text marks one that holds an accented letter as plain.
#[test]
fn no_text_is_marked_plain_by_mistake() -> io::Result<()> {
    let directory = package("text-makers", &[("main.byn", MAKERS)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program)
        .arg(directory.join("text.txt"))
        .output()?;
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), "18032\n");
    Ok(())
}

/// Characters kept in every way a program can keep a value: a variable, a list, a dict, a field, an
/// element, a tuple, a comprehension, a result and the text's own name.
const KEEPERS: &str = r#"
class Token(Struct):
    kind: str
    parts: list[str]


class Reader(Struct):
    text: str
    place: int

    def next(self: InOut[Self]) -> str:
        c = self.text[self.place]
        self.place += 1
        return c


def doubled(text: Owned[str]) -> str:
    text += text.copy()
    return text


def last(text: str) -> str | None:
    if len(text) == 0:
        return None
    return text[-1]


def main() -> None:
    for text in ["hello, world " * 6 + "end", "Ångström é " * 8]:
        c = text[3]
        c += c[0]
        seen: list[str] = []
        counts: dict[str, int] = {}
        for i in range(len(text)):
            d = text[i]
            seen.append(text[i])
            counts[text[i]] = counts.get(d, 0) + 1
        token = Token(text[1], ["one", "two"])
        token.parts[0] = token.parts[1][2]
        token.kind = token.parts[1][0]
        reader = Reader(text.copy(), 0)
        first = reader.next()
        pair = (text[0], text[1])
        either = text[0] if len(seen) > 500 else text[1]
        made = [text[k] for k in range(5)]
        table = {text[0]: text[1]}
        whole = text.copy()
        whole = whole[4]
        left, right = text[0], text[-2]
        left, right = right, left
        again = text.copy()
        again = again[6].copy()
        written = [text[k].copy() for k in range(3)]
        print(c, len(seen), counts[text[1]], token.kind, token.parts, first, reader.next())
        print(pair, either, made, table, whole, last(text), last(""), text)
        print(left, right, again, written, doubled(text[0]), doubled(text[4].copy()))
"#;

/// What Python prints for `KEEPERS`, written as a Python program.
const KEPT: &str = "\
ll 81 7 t ['o', 'two'] h e
('h', 'e') e ['h', 'e', 'l', 'l', 'o'] {'h': 'e'} o d None hello, world hello, world hello, world hello, world hello, world hello, world end
n h   ['h', 'e', 'l'] hh oo
ss 88 8 t ['o', 'two'] Å n
('Å', 'n') n ['Å', 'n', 'g', 's', 't'] {'Å': 'n'} t   None Ångström é Ångström é Ångström é Ångström é Ångström é Ångström é Ångström é Ångström é 
é Å ö ['Å', 'n', 'g'] ÅÅ tt
";

/// `c = text[i]` keeps the new text that `text[i]` makes, with no `.copy()`. It runs under
/// Valgrind where there is one, since a text kept twice would be freed twice.
#[test]
fn a_character_is_kept_without_a_copy() -> io::Result<()> {
    let directory = package("text-keepers", &[("main.byn", KEEPERS)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = match valgrind() {
        Some(mut valgrind) => valgrind.arg(&program).output()?,
        None => Command::new(&program).output()?,
    };
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), KEPT);
    Ok(())
}

/// Copied characters and slices of texts that calls make, where running a call twice shows: one
/// that prints, one that takes an item out, and one that moves its default (issue #3179).
const COPIED_ONCE: &str = r#"
def loud(n: int) -> str:
    print("called", n)
    return "word " + str(n) * 8


def main() -> None:
    print(loud(3)[1:9].copy(), loud(4)[-1].copy())
    joined = (loud(5) + " end")[3:].copy()
    texts = [loud(0), loud(1), loud(2)]
    last = texts.pop()[1:7].copy()
    print(joined, last, texts)
    table = {"key": "a long value of the key"}
    taken = table.pop("key", "nothing at all")[2:6].copy()
    print(taken, len(table))
    default = loud(6)
    got = table.get("key", default)[1:9].copy()
    either = (table.get("key", loud(7)) + "!").copy() if len(got) > 3 else ""
    print(got, either)
"#;

/// What Python prints for `COPIED_ONCE`, with `text + ""` for `text.copy()`.
const COPIED: &str = "\
called 3
called 4
ord 3333 4
called 5
called 0
called 1
called 2
d 55555555 end ord 22 ['word 00000000', 'word 11111111']
long 0
called 6
called 7
ord 6666 word 77777777!
";

/// `call()[i:j].copy()` runs the call once. It runs under Valgrind where there is one, since a
/// default moved twice was freed twice.
#[test]
fn a_copied_slice_runs_its_call_once() -> io::Result<()> {
    let directory = package("text-copied-once", &[("main.byn", COPIED_ONCE)])?;
    let (output, program) = baryon_build(&directory)?;
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = match valgrind() {
        Some(mut valgrind) => valgrind.arg(&program).output()?,
        None => Command::new(&program).output()?,
    };
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(String::from_utf8_lossy(&ran.stdout), COPIED);
    Ok(())
}
