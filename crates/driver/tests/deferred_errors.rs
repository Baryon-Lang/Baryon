//! Errors raised by an operation that runs after the code that precedes it in the source: the
//! end of a `with` block (`__exit__` or a file's close) and the next value of a loop (a
//! class's `__next__`, a file's next line, a `while` condition). Each runs where the block is
//! left or a pass ends, so a handler around it sees what the body did by then (roadmap
//! 1.9.391 and 1.9.392, issues #1141 and #1142, found by the pre-tag re-scan as S35 and S36).
//! Before, the checker recorded the error where the statement began, and a handler could read
//! a `with` target or a value the body had consumed: freed memory.
//!
//! The test crosses every such operation with every way a body hands control to it: falling
//! through, `continue`, `break` and `return`. The body consumes a `with` target, and the
//! handler reads it.

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The classes and functions every program uses.
const PRELUDE: &str = r#"class Bad(Exception):
    what: str


class Taking(Struct):
    label: str

    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self: Owned[Self]) -> None:
        print("exit")


class Shaky(Struct):
    label: str

    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self) -> Raises[None, Bad]:
        raise Bad(f"exit {self.label}")


class Counter(Struct):
    at: i64

    def __iter__(self: Owned[Self]) -> Self:
        return self

    def __next__(self: InOut[Self]) -> Raises[i64, StopIteration | Bad]:
        if self.at > 0:
            raise Bad(f"next {self.at}")
        self.at += 1
        return self.at


def more(k: i64) -> Raises[bool, Bad]:
    if k > 0:
        raise Bad(f"more {k}")
    return True


"#;

/// Each deferred operation: its name, its header lines with `{indent}` where the body goes
/// deeper, whether it is a loop of its own, and the error its handler catches.
const OPERATIONS: [(&str, &str, bool, &str); 5] = [
    ("exit", "with Shaky(f\"s{k}\"):", false, "Bad"),
    ("close", "with open(path, \"w\") as out:", false, "OSError"),
    ("next", "for n in Counter(0):", true, "Bad"),
    (
        "lines",
        "with open(path) as f:\n{indent}    for line in f:",
        true,
        "OSError",
    ),
    ("while", "while more(k):", true, "Bad"),
];

/// One program: `operation` around a body that consumes `probe` and then does `action`, all
/// in a `try` whose handler reads `probe`.
fn program(header: &str, own_loop: bool, error: &str, action: &str) -> String {
    let (outer, indent) = if own_loop {
        (String::new(), "        ")
    } else {
        ("        for k in range(1):\n".to_owned(), "            ")
    };
    let header = header.replace("{indent}", indent);
    let lines_deep = header.contains("for line");
    let body_indent = if lines_deep {
        format!("{indent}        ")
    } else {
        format!("{indent}    ")
    };
    format!(
        "{PRELUDE}def walk(path: str) -> i64:\n    k = 0\n    probe = Taking(f\"first{{0}}\")\n    \
         try:\n{outer}{indent}{header}\n{body_indent}with Taking(f\"in{{k}}\") as probe:\n\
         {body_indent}    print(probe.label)\n{body_indent}k += 1\n{body_indent}{action}\n    \
         except {error} as e:\n        print(probe.label)\n    return 0\n"
    )
}

/// Whether the handler can see `probe` consumed: always for a `with` block's end, which every
/// way out runs; for a loop's next value, only when the body falls through or continues, and
/// for a file's lines also on the close of the file around the loop.
fn reaches(operation: &str, action: &str) -> bool {
    !matches!(
        (operation, action),
        ("next" | "while", "break" | "return 1")
    )
}

#[test]
fn every_deferred_error_sees_what_the_body_consumed() {
    let mut wrong = Vec::new();
    for (operation, header, own_loop, error) in OPERATIONS {
        for action in ["pass", "continue", "break", "return 1"] {
            let rendered = check_one(&program(header, own_loop, error, action));
            let refused = rendered.contains("`probe` is read after its `with` block ended");
            let other = rendered
                .lines()
                .filter(|line| line.starts_with("error:"))
                .any(|line| !line.contains("`probe` is read after its `with` block ended"));
            if refused != reaches(operation, action) || other {
                wrong.push(format!("{operation} + {action}:\n{rendered}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// A call that fails on a later pass of a loop hands its handler what the earlier passes
/// moved: a value moved after the call in the first pass is moved when the second pass fails.
/// A value assigned again before the call is whole there, so reading it is accepted.
#[test]
fn an_error_on_a_later_pass_sees_what_earlier_passes_moved() {
    let late = |body: &str| {
        format!(
            "{PRELUDE}class Cat(Struct):\n    name: str\n\n\ndef keep(cat: Owned[Cat]) -> i64:\n    \
             return len(cat.name)\n\n\ndef walk() -> None:\n    cat = Cat(f\"first{{0}}\")\n    \
             try:\n        for k in range(3):\n{body}    except Bad as e:\n        \
             print(cat.name)\n"
        )
    };
    let moved = check_one(&late(
        "            print(more(k))\n            cat = Cat(f\"new{k}\")\n            \
         print(keep(cat))\n",
    ));
    assert!(moved.contains("error: `cat` was moved"), "{moved}");
    let whole = check_one(&late(
        "            cat = Cat(f\"new{k}\")\n            print(more(k))\n            \
         print(keep(cat))\n",
    ));
    assert_eq!(whole, "");
}
