//! A name a block ends, read after the block was left early (roadmap 1.9.368, issue #1114,
//! found by the pre-tag re-scan as S33). A loop variable that borrows its element holds none
//! once its loop is left, and a `with` target whose `__exit__` takes it as `Owned` is gone
//! once its block is left. The checker marked them only where the loop ended or a `break`
//! left it, so an error caught in a handler, or a `break` out of a `with` block, let the name
//! be read: a stale value, or memory already freed. Every way out now leaves the mark.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// What every program here shares: a struct that owns memory, an error, a call that fails,
/// and context managers whose `__exit__` takes the value, or borrows it.
const PRELUDE: &str = r#"
class Cat(Struct):
    name: str


class Bad(Exception):
    what: str


class Probe(Struct):
    label: str

    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self: Owned[Self]) -> None:
        print("exit")


class Keeper(Struct):
    label: str

    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self) -> None:
        print("exit")


def check(c: Cat) -> Raises[i64, Bad]:
    if len(c.name) == 0:
        raise Bad(f"bad {c.name}")
    return 1


def adopt(c: Owned[Cat]) -> None:
    pass
"#;

/// A handler that reads a loop variable whose loop the error left, whether the variable held
/// a value before the loop or that value was moved, and one that reads a `with` target whose
/// `__exit__` took it: each is a read after its block.
#[test]
fn a_handler_reads_no_name_its_try_body_ended() {
    let program = format!(
        "{PRELUDE}{}",
        r#"

def stale(cats: list[Cat]) -> None:
    cat = Cat(f"none{0}")
    try:
        for cat in cats:
            print(check(cat))
    except Bad as error:
        print(cat.name)


def moved(cats: list[Cat]) -> None:
    cat = Cat(f"none{0}")
    try:
        adopt(cat)
        for cat in cats:
            print(check(cat))
    except Bad as error:
        print(cat.name)


def held() -> None:
    try:
        with Probe(f"p{1}") as probe:
            print(check(Cat("")))
    except Bad as error:
        print(probe.label)
"#
    );
    let found = check_one(&program);
    assert_eq!(
        found.matches("is read after its loop ended").count(),
        2,
        "{found}"
    );
    assert_eq!(
        found
            .matches("is read after its `with` block ended")
            .count(),
        1,
        "{found}"
    );
    assert_eq!(found.matches("error:").count(), 3, "{found}");
}

/// A `break` or `continue` out of a `with` block whose `__exit__` takes its value leaves the
/// name without one; a block whose `__exit__` borrows the value leaves it whole.
#[test]
fn a_jump_out_of_a_with_block_ends_what_its_exit_takes() {
    let program = format!(
        "{PRELUDE}{}",
        r#"

def taken() -> None:
    probe = Probe(f"start{0}")
    for k in range(2):
        with Probe(f"p{k}") as probe:
            break
    print(probe.label)


def kept() -> None:
    keeper = Keeper(f"start{0}")
    for k in range(2):
        with Keeper(f"k{k}") as keeper:
            break
    print(keeper.label)
"#
    );
    let found = check_one(&program);
    assert_eq!(found.matches("error:").count(), 1, "{found}");
    assert!(
        found.contains("`probe` is read after its `with` block ended"),
        "{found}"
    );
}

/// The end of a `with` block that fails, an `__exit__` that raises or a file's close, runs
/// with what the block moved by then, on every way out: falling through, `break` and `return`.
/// A handler around the block reads neither a value the block moved nor a target an `Owned`
/// `__exit__` took, and reads a value the block left alone (roadmap 1.9.391, issue #1141,
/// found by the pre-tag re-scan as S35). Before, the end's error was recorded before the body
/// ran, and the handler read freed memory.
#[test]
fn a_failing_block_end_hands_its_handler_what_the_block_moved() {
    let program = format!(
        "{PRELUDE}{}",
        r#"

class Shaky(Struct):
    label: str

    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self) -> Raises[None, Bad]:
        raise Bad(f"exit {self.label}")


class Taking(Struct):
    label: str

    def __enter__(self: Owned[Self]) -> Self:
        return self

    def __exit__(self: Owned[Self]) -> Raises[None, Bad]:
        raise Bad(f"exit {self.label}")


def falls() -> None:
    cat = Cat(f"Tom{1}")
    try:
        with Shaky(f"s{1}"):
            adopt(cat)
    except Bad as error:
        print(cat.name)


def breaks() -> None:
    cat = Cat(f"Tom{1}")
    try:
        for k in range(2):
            with Shaky(f"s{k}"):
                adopt(cat)
                break
    except Bad as error:
        print(cat.name)


def returns() -> i64:
    cat = Cat(f"Tom{1}")
    try:
        with Shaky(f"s{1}"):
            adopt(cat)
            return 1
    except Bad as error:
        print(cat.name)
    return 0


def taken() -> None:
    probe = Taking(f"first{0}")
    try:
        with Taking(f"second{1}") as probe:
            print(probe.label)
    except Bad as error:
        print(probe.label)


def closed(path: str) -> None:
    cat = Cat(f"Tom{1}")
    try:
        with open(path, "w") as f:
            adopt(cat)
    except OSError as error:
        print(cat.name)


def untouched() -> None:
    cat = Cat(f"Tom{1}")
    try:
        with Shaky(f"s{1}"):
            print("body")
    except Bad as error:
        print(error.what, cat.name)
"#
    );
    let found = check_one(&program);
    assert_eq!(found.matches("` was moved").count(), 4, "{found}");
    assert!(
        found.contains("`probe` is read after its `with` block ended"),
        "{found}"
    );
    assert_eq!(found.matches("error:").count(), 5, "{found}");
}

/// A `with` target whose variable was declared wider holds the value inside a union, where
/// `__exit__` would read it as its own type; it is refused as not built yet rather than
/// stopping at `build` (roadmap 1.9.390, issue #1140, found by the pre-tag data re-scan as
/// R34).
#[test]
fn a_with_target_declared_wider_is_not_built_yet() {
    let program = format!(
        "{PRELUDE}{}",
        r#"

def wider() -> None:
    probe: Probe | None = None
    with Probe(f"p{1}") as probe:
        print(probe.label)
"#
    );
    let found = check_one(&program);
    assert!(
        found.contains(
            "error: `probe` has type `Probe | None`; binding a `with` value of type `Probe` to \
             it is not built yet"
        ),
        "{found}"
    );
    assert_eq!(found.matches("error:").count(), 1, "{found}");
}

/// A `with` block may not bind its value to an `InOut` parameter when the block's end consumes
/// it: a manager whose `__exit__` takes `Owned[Self]`, or a file, which the block closes
/// (roadmap 1.9.1170, Neon's issue #1599). The end of the block freed the value, and the
/// caller then read and freed it again. A manager that only borrows is still allowed.
#[test]
fn a_with_block_does_not_consume_an_in_out_parameter() {
    let program = format!(
        "{PRELUDE}{}",
        r#"

def taken(probe: InOut[Probe]) -> None:
    with Probe(f"p{1}") as probe:
        print(probe.label)


def closed(f: InOut[File]) -> Raises[None, OSError]:
    with open("main.byn") as f:
        pass


def kept(keeper: InOut[Keeper]) -> None:
    with Keeper(f"k{1}") as keeper:
        print(keeper.label)
"#
    );
    let error = |name: &str, line: usize, column: usize, statement: &str| {
        let pad = " ".repeat(column - 1);
        let marks = "^".repeat(name.len());
        format!(
            "error: `{name}` is borrowed from the caller as `InOut`, so the end of the `with` \
             block cannot consume it\n  --> main.byn:{line}:{column}\n   |\n{line} | \
             {statement}\n   | {pad}{marks} consumed when the block ends\n   = note: bind the \
             block's value to a name of its own: `with ... as other:`"
        )
    };
    let expected = [
        error("probe", 40, 28, r#"    with Probe(f"p{1}") as probe:"#),
        error("f", 45, 30, r#"    with open("main.byn") as f:"#),
    ];
    assert_eq!(check_one(&program), expected.join("\n\n"));
}
