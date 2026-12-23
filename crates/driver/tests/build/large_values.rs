//! Lists and texts of more than 4 MiB (roadmap 2.27). From that size on the runtime starts a value
//! at a place of its choosing inside a larger block of memory, and must find the block again to
//! free it.

use super::examples::prints;

/// A list that grows past 4 MiB one element at a time, moves its elements into a larger block each
/// time it is full, and is freed; the same for a text, for its slice and for its bytes; and a list
/// of texts, some of them large. Each is made several times, so that the memory of one is used
/// again by the next. A block freed at the wrong address stops the program.
#[test]
fn large_lists_and_texts_are_kept_and_freed() {
    let program = r#"def numbers(count: int) -> list[int]:
    grown: list[int] = []
    for i in range(count):
        grown.append(3 * i)
    return grown


def main():
    for turn in range(4):
        grown = numbers(700000 + turn)
        total = 0
        for value in grown:
            total += value
        text = "Baryon! " * (600000 + turn)
        part = text[8:]
        held = [text.copy(), "short", part + "end"]
        data = text.encode()
        print(len(grown), total, len(text), len(part), len(held[2]), len(data), held[2][-7:])
"#;
    let printed = "\
700000 734998950000 4800000 4799992 4799995 4800000 on! end
700001 735001050000 4800008 4800000 4800003 4800008 on! end
700002 735003150003 4800016 4800008 4800011 4800016 on! end
700003 735005250009 4800024 4800016 4800019 4800024 on! end
";
    prints("large-values", program, printed).unwrap();
}
