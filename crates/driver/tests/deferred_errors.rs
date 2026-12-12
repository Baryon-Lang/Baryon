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

/// The ways an error leaves a `with` block from inside its body, each before the body's own
/// end, and whether the block is left: the error is a `Gone`, which no handler in `walk`
/// catches, so only the end's error reaches the handler (roadmap 1.9.401, issue #1153, S37).
const LEAVING: [(&str, bool); 5] = [
    ("raise Gone(f\"g{k}\")", true),
    ("print(gone(k + 1))", true),
    ("with Sour(f\"i{k}\"):\n{deeper}print(k)", true),
    ("for n in Drip(0):\n{deeper}print(n)", true),
    (
        "try:\n{deeper}raise Gone(f\"g{k}\")\n{same}except Gone as g:\n{deeper}print(g.what)",
        false,
    ),
];

/// The classes that raise `Gone`: from a block's end, from a loop's second value and from a
/// call.
const GONE: &str = r#"class Gone(Exception):
    what: str


class Sour(Struct):
    label: str

    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self) -> Raises[None, Gone]:
        raise Gone(f"sour {self.label}")


class Drip(Struct):
    at: i64

    def __iter__(self: Owned[Self]) -> Self:
        return self

    def __next__(self: InOut[Self]) -> Raises[i64, StopIteration | Gone]:
        if self.at > 0:
            raise Gone(f"drip {self.at}")
        self.at += 1
        return self.at


def gone(k: i64) -> Raises[i64, Gone]:
    if k > 0:
        raise Gone(f"gone {k}")
    return k


class Balky(Struct):
    label: str

    def __enter__(self: Owned[Self]) -> Raises[Self, Gone]:
        raise Gone(f"enter {self.label}")

    def __exit__(self) -> None:
        print("never")


"#;

/// An error that leaves a `with` block runs the block's end, and when that end fails, its
/// handler sees what the body consumed before the first error. An error caught inside the
/// block does not leave it, and the end that runs later sees the same, so both are refused;
/// the control is that the leaving forms are refused for the right reason.
#[test]
fn an_error_leaving_a_block_runs_its_end() {
    let mut wrong = Vec::new();
    for (operation, header, _, error) in OPERATIONS.iter().take(2) {
        for (leave, _) in LEAVING {
            let body = "            ";
            let leave = leave
                .replace("{deeper}", &format!("{body}    "))
                .replace("{same}", body);
            let text = format!(
                "{PRELUDE}{GONE}def walk(path: str) -> Raises[i64, Gone]:\n    k = 0\n    \
                 probe = Taking(f\"first{{0}}\")\n    try:\n        {header}\n{body}\
                 with Taking(f\"in{{k}}\") as probe:\n{body}    print(probe.label)\n\
                 {body}{leave}\n    except {error} as e:\n        print(probe.label)\n    \
                 return 0\n"
            );
            let rendered = check_one(&text);
            let refused = rendered.contains("`probe` is read after its `with` block ended");
            let other = rendered
                .lines()
                .filter(|line| line.starts_with("error:"))
                .any(|line| !line.contains("`probe` is read after its `with` block ended"));
            if !refused || other {
                wrong.push(format!("{operation} + {leave}:\n{rendered}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
}

/// A program whose `walk` runs `block` in a `try` that handles `Bad` and reads `cat`.
fn reads_cat(block: &str) -> String {
    format!(
        "{PRELUDE}{GONE}class Cat(Struct):\n    name: str\n\n\n\
         def keep(cat: Owned[Cat]) -> i64:\n    return len(cat.name)\n\n\n\
         def walk() -> Raises[i64, Gone]:\n    cat = Cat(f\"first{{0}}\")\n    \
         try:\n{block}    except Bad as e:\n        print(cat.name)\n    return 0\n"
    )
}

/// A later item that fails to enter runs the ends of the items before it. `cat` is moved
/// where the error starts and whole again where the block falls through, so only that edge
/// can hand the end's handler a moved `cat`.
#[test]
fn a_failing_entry_runs_the_ends_of_the_items_before_it() {
    let entering = check_one(&reads_cat(
        "        with Shaky(f\"s{1}\"), Balky(f\"b{keep(cat)}\"):\n            \
         cat = Cat(f\"new{1}\")\n",
    ));
    assert!(entering.contains("error: `cat` was moved"), "{entering}");
}

/// An end that fails runs the ends of the blocks around it, as the edge above.
#[test]
fn a_failing_end_runs_the_ends_around_it() {
    let nested = check_one(&reads_cat(
        "        with Shaky(f\"s{1}\"):\n            with Sour(f\"i{1}\"):\n                \
         print(keep(cat))\n            cat = Cat(f\"new{1}\")\n",
    ));
    assert!(nested.contains("error: `cat` was moved"), "{nested}");
}

/// The place an assignment stores into runs after its value, as in Python, though it is
/// checked first: a call in the place that fails sees what the value moved, so its handler
/// cannot read it (roadmap 1.9.402, issue #1155, S38). A value that moves nothing leaves the
/// handler free to read.
#[test]
fn a_failing_place_sees_what_the_value_moved() {
    let program = |statement: &str| {
        format!(
            "{PRELUDE}class Cat(Struct):\n    name: str\n\n\nclass Pt(Struct):\n    a: i64\n\n\n\
             def keep(cat: Owned[Cat]) -> i64:\n    return len(cat.name)\n\n\n\
             def box(k: i64) -> Pt:\n    return Pt(k)\n\n\n\
             def risky(k: i64) -> Raises[i64, Bad]:\n    if k > 0:\n        \
             raise Bad(f\"bad {{k}}\")\n    return k\n\n\n\
             def walk() -> None:\n    cat = Cat(f\"first{{0}}\")\n    xs = [1, 2]\n    \
             grid = [[1], [2]]\n    d: dict[i64, i64] = {{0: 0}}\n    try:\n        \
             {statement}\n    except Bad as e:\n        print(cat.name)\n"
        )
    };
    let mut wrong = Vec::new();
    for statement in [
        "xs[risky(1)] = keep(cat)",
        "d[risky(1)] = keep(cat)",
        "grid[risky(1)][0] = keep(cat)",
        "box(risky(1)).a = keep(cat)",
    ] {
        let rendered = check_one(&program(statement));
        if !rendered.contains("error: `cat` was moved") {
            wrong.push(format!("{statement}:\n{rendered}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    assert_eq!(check_one(&program("xs[risky(1)] = len(cat.name)")), "");
}
