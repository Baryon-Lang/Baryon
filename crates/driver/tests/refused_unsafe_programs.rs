//! Programs Neon found that compiled and then used freed memory, now refused by the checker
//! with the full rendered error (roadmap 1.9.456 to 1.9.1000). Each test is the issue's own
//! reproducer, cut down, and fails without its fix.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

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

/// A bare `raise` hands the caught error on, so the error is moved after it (roadmap 1.9.887,
/// Neon's issue #1344): the checker did not count the move, and `saved = e` read the freed
/// error. The note says to read what is needed first.
#[test]
fn a_bare_raise_moves_the_caught_error() {
    let program = r#"class MyErr(Exception):
    xs: list[int]

def fail() -> Raises[None, MyErr]:
    raise MyErr([10, 20, 30])

def main():
    try:
        fail()
    except MyErr as e:
        try:
            raise
        except MyErr as e2:
            print("caught inner:", e2.xs)
        saved = e
        print("saved:", saved.xs)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `e` was moved
  --> main.byn:15:17
   |
15 |         saved = e
   |                 ^ read after the move
  ::: main.byn:12:13
   |
12 |             raise
   |             ----- `e` moved here
   = note: a bare `raise` hands the error to the next handler; read what you need from it first"
    );
}

/// A bare `raise` in an `except` that names no variable moves the error too (roadmap
/// 1.9.1129, Neon's issue #1547): a second one on the same path raised the freed error again.
/// A loop around the whole `try` catches a new error on each pass, so its one bare `raise`
/// stays fine.
#[test]
fn a_bare_raise_in_an_unnamed_except_moves_the_error() {
    let program = r#"class E(Exception):
    msg: str

def fail(n: int) -> Raises[None, E]:
    raise E(f"payload_{n}")

def main():
    try:
        fail(1)
    except E:
        try:
            raise
        except E as a:
            print("first:", a.msg)
        try:
            raise
        except E as b:
            print("second:", b.msg)
    for i in range(3):
        try:
            try:
                fail(i)
            except E:
                raise
        except E as c:
            print(c.msg)
"#;
    assert_eq!(
        check_one(program),
        "error: the error this `except` caught was already raised
  --> main.byn:16:13
   |
16 |             raise
   |             ^^^^^ `raise` raises it again after the move
  ::: main.byn:12:13
   |
12 |             raise
   |             ----- it is raised here
   = note: a bare `raise` moves the error caught, so one can run on each path; raise a new \
error the second time"
    );
}

/// A conditional expression cannot lend a value yet, also when its other branch is `None`
/// (roadmap 1.9.456, Neon's issue #1365): the conditional's value was freed after the call,
/// and with it the lent `xs`, so the second call read freed memory.
#[test]
fn a_conditional_that_moves_a_branch_is_checked_each_time() {
    let program = r"def f(x: list[i64] | None) -> i64:
    if x is None:
        return 0
    return len(x)

def main():
    xs = [1, 2, 3, 4]
    c = False
    print(f(None if c else xs))
    print(f(None if c else xs))
";
    assert_eq!(
        check_one(program),
        "\
error: a conditional expression cannot lend `xs` yet
 --> main.byn:9:28
  |
9 |     print(f(None if c else xs))
  |                            ^^ freed with the conditional's value
  = note: lend a copy, `xs.copy()`, or choose with an `if` statement and pass `xs` itself

error: a conditional expression cannot lend `xs` yet
  --> main.byn:10:28
   |
10 |     print(f(None if c else xs))
   |                            ^^ freed with the conditional's value
   = note: lend a copy, `xs.copy()`, or choose with an `if` statement and pass `xs` itself"
    );
}

/// The same when the other branch is another member of a union parameter, `f(A(1) if c else
/// b)` (roadmap 1.9.456, issue #1365).
#[test]
fn a_conditional_that_moves_into_a_union_is_checked() {
    let program = r"class A(Struct, Copy):
    n: i64

class B(Struct):
    xs: list[i64]

def f(u: A | B) -> i64:
    match u:
        case A(n=n):
            return n
        case B(xs=xs):
            return len(xs)

def main():
    b = B([1, 2, 3, 4])
    c = False
    print(f(A(1) if c else b))
    print(b.xs)
";
    assert_eq!(
        check_one(program),
        "\
error: a conditional expression cannot lend `b` yet
  --> main.byn:17:28
   |
17 |     print(f(A(1) if c else b))
   |                            ^ freed with the conditional's value
   = note: lend a copy, `b.copy()`, or choose with an `if` statement and pass `b` itself"
    );
}

/// A conditional expression cannot lend a value a loop changes, an iterator or a file, yet
/// (roadmap 1.9.1000, Neon's issue #1370): the loop advanced a temporary copy and both freed
/// the same buffers.
#[test]
fn a_conditional_iterator_is_refused() {
    let program = r#"class Counter(Struct):
    cur: int
    end: int
    items: list[str]

    def __next__(self: InOut[Self]) -> Raises[str, StopIteration]:
        if self.cur >= self.end:
            raise StopIteration()
        val = self.items[self.cur].copy()
        self.cur += 1
        return val

def iter_borrow(it1: Counter, it2: Counter, cond: bool) -> None:
    for s in (it1 if cond else it2):
        print(s)

def main():
    a = Counter(0, 2, [f"a-{1}-heap-0123456789", f"b-{1}-heap-0123456789"])
    b = Counter(0, 2, [f"c-{1}-heap-0123456789", f"d-{1}-heap-0123456789"])
    iter_borrow(a, b, True)
    print(a.items[0])
"#;
    assert_eq!(
        check_one(program),
        "\
error: a conditional expression cannot lend `it1` yet
  --> main.byn:14:15
   |
14 |     for s in (it1 if cond else it2):
   |               ^^^ freed with the conditional's value
   = note: lend a copy, `it1.copy()`, or choose with an `if` statement and pass `it1` itself"
    );
}

/// A loop over, a read from and a `print(file=...)` to a conditional file are the same error
/// (roadmap 1.9.1000, issue #1370). The note gives no `.copy()`, which a file does not have.
#[test]
fn a_conditional_file_is_refused_for_loops_reads_and_prints() {
    let program = r#"def loop_cond(f1: File, f2: File, cond: bool) -> Raises[None, OSError]:
    for line in (f1 if cond else f2):
        print(line)

def loop_or_read(f1: File, f2: File, cond: bool) -> Raises[str, OSError]:
    print("x", file=(f1 if cond else f2))
    return (f1 if cond else f2).read()


def run() -> Raises[None, OSError]:
    with open("data_l1.txt", "w") as f:
        f.write("one\ntwo\n")
    with open("data_l2.txt", "w") as f:
        f.write("three\n")
    f1 = open("data_l1.txt", "r")
    f2 = open("data_l2.txt", "r")
    loop_cond(f1, f2, True)
    f1.close()
    f2.close()

def main():
    try:
        run()
    except OSError as e:
        print("oserror")
"#;
    assert_eq!(
        check_one(program),
        "\
error: a conditional expression cannot lend `f1` yet
 --> main.byn:2:18
  |
2 |     for line in (f1 if cond else f2):
  |                  ^^ freed with the conditional's value
  = note: choose with an `if` statement and pass `f1` itself

error: a conditional expression cannot lend `f1` yet
 --> main.byn:6:22
  |
6 |     print(\"x\", file=(f1 if cond else f2))
  |                      ^^ freed with the conditional's value
  = note: choose with an `if` statement and pass `f1` itself

error: a conditional expression cannot lend `f1` yet
 --> main.byn:7:13
  |
7 |     return (f1 if cond else f2).read()
  |             ^^ freed with the conditional's value
  = note: choose with an `if` statement and pass `f1` itself"
    );
}

/// A field of a narrowed value moved in a call whose later argument raises is moved in the
/// handler too (roadmap 1.9.458, Neon's issue #1367): the checker saw no move, and the handler
/// read the freed field.
#[test]
fn a_field_moved_before_a_raise_is_moved_in_the_handler() {
    let program = r#"class Boom(Exception):
    msg: str

class Single(Struct):
    s: str

def may_raise(flag: bool) -> Raises[int, Boom]:
    if flag:
        raise Boom("boom")
    return 1

def take_str(s: Owned[str], k: int) -> int:
    return len(s) + k

def main():
    ob: Single | None = Single(f"heap_single_{123456}")
    if ob is not None:
        try:
            print(take_str(ob.s, may_raise(True)))
        except Boom:
            x = ob.s
            print(x)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `ob` was moved
  --> main.byn:21:17
   |
21 |             x = ob.s
   |                 ^^ read after the move
  ::: main.byn:19:28
   |
19 |             print(take_str(ob.s, may_raise(True)))
   |                            ---- `ob` moved here
   = note: to keep both, move a copy: `ob.s.copy()`"
    );
}

/// `with f as g:` on an HDF5 file or a netCDF dataset closes it at the block's end, so `f` is
/// moved after the block and inside it (roadmap 1.9.802, Neon's issue #1368): using it there
/// used a freed handle.
#[test]
fn a_data_file_a_with_block_closes_is_moved() {
    let program = r#"import h5by

def run(p: str) -> Raises[None, OSError | ValueError]:
    f = h5by.File(p, "w")
    with f as g:
        g.create_dataset("a", data=Array([1.0]))
    f.create_dataset("b", data=Array([2.0]))

def main() -> None:
    try:
        run("data_h5_df.h5")
    except (OSError, ValueError):
        print("err")
"#;
    assert_eq!(
        check_one(program),
        "\
error: `f` was moved
 --> main.byn:7:5
  |
7 |     f.create_dataset(\"b\", data=Array([2.0]))
  |     ^ read after the move
 ::: main.byn:5:10
  |
5 |     with f as g:
  |          - `f` moved here
  = note: a copy of `File` is not built yet, as `.copy()` on a struct is not; restructure so the value has one owner"
    );
}

/// Inside the block, the file is `g`; `f` is moved (roadmap 1.9.802, issue #1368).
#[test]
fn a_data_file_is_moved_inside_its_with_block() {
    let program = r#"import h5by

def run(p: str) -> Raises[None, OSError | ValueError]:
    f = h5by.File(p, "w")
    with f as g:
        g.create_dataset("a", data=Array([1.0]))
        f.create_dataset("b", data=Array([2.0]))

def main() -> None:
    try:
        run("data_h5_in.h5")
    except (OSError, ValueError):
        print("err")
"#;
    assert_eq!(
        check_one(program),
        "\
error: `f` was moved
 --> main.byn:7:9
  |
7 |         f.create_dataset(\"b\", data=Array([2.0]))
  |         ^ read after the move
 ::: main.byn:5:10
  |
5 |     with f as g:
  |          - `f` moved here
  = note: a copy of `File` is not built yet, as `.copy()` on a struct is not; restructure so the value has one owner"
    );
}

/// The same for a netCDF dataset (roadmap 1.9.802, issue #1368).
#[test]
fn a_net_cdf_dataset_a_with_block_closes_is_moved() {
    let program = r#"import netCDF4

def run(p: str) -> Raises[None, OSError]:
    ds = netCDF4.Dataset(p, "w", format="NETCDF3_CLASSIC")
    with ds as g:
        _d1 = g.createDimension("x", 2)
    _d2 = ds.createDimension("y", 2)

def main() -> None:
    try:
        run("data_nc_uaf.nc")
    except OSError:
        print("err")
"#;
    assert_eq!(
        check_one(program),
        "\
error: `ds` was moved
 --> main.byn:7:11
  |
7 |     _d2 = ds.createDimension(\"y\", 2)
  |           ^^ read after the move
 ::: main.byn:5:10
  |
5 |     with ds as g:
  |          -- `ds` moved here
  = note: a copy of `Dataset` is not built yet, as `.copy()` on a struct is not; restructure so the value has one owner"
    );
}

/// A slice or a transpose is not a target of unpacking yet (roadmap 1.9.879, Neon's issue
/// #1336): lowering rebound the view to the new array, which the array then freed beneath it.
#[test]
fn a_view_is_not_a_target_of_unpacking() {
    let program = r"def main():
    xs = Array([1.0, 2.0, 3.0, 4.0])
    b = 0
    xs[0:2], b = (Array([10.0, 20.0]), 1)
    print(xs[0], xs[1], b)

def transposed():
    a = Array([[1.0, 2.0], [3.0, 4.0]])
    b = 0
    a.T, b = (Array([[10.0, 20.0], [30.0, 40.0]]), 1)
    print(a[0, 1], b)
";
    assert_eq!(
        check_one(program),
        "\
error: `xs[0:2]` cannot be a target of unpacking or of a loop yet
 --> main.byn:4:5
  |
4 |     xs[0:2], b = (Array([10.0, 20.0]), 1)
  |     ^^^^^^^ a view of an array
  = note: assign it in a statement of its own: `xs[0:2] = value`

error: `a.T` cannot be a target of unpacking or of a loop yet
  --> main.byn:10:5
   |
10 |     a.T, b = (Array([[10.0, 20.0], [30.0, 40.0]]), 1)
   |     ^^^ a view of an array
   = note: assign into `a.T` in a statement of its own, through a subscript: `a.T[...] = value`"
    );
}

/// A frame's column is not a target of unpacking yet (roadmap 1.9.880, Neon's issue #1337):
/// the frame kept its row count and read past the new, longer column.
#[test]
fn a_frame_column_is_not_a_target_of_unpacking() {
    let program = r#"class Row(Struct):
    a: i64
    b: i64

def main():
    df: DataFrame[Row] = DataFrame({"a": Array([1, 2]), "b": Array([10, 20])})
    x = 0
    df["a"], x = (Array([100, 200, 300, 400, 500]), 1)
    r = df[4]
    print(r.a, r.b)
"#;
    assert_eq!(
        check_one(program),
        "\
error: `df[\"a\"]` cannot be a target of unpacking or of a loop yet
 --> main.byn:8:5
  |
8 |     df[\"a\"], x = (Array([100, 200, 300, 400, 500]), 1)
  |     ^^^^^^^ a frame's column
  = note: assign it in a statement of its own: `df[\"a\"] = value`"
    );
}
