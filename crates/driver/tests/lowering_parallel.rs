//! End-to-end tests of lowering `prange` loops (roadmap 1.9.7): the body outlined into a body of
//! its own, run by `ParallelFor` with the shared variables in their modes and the reductions.
//! Each program is parsed, resolved and checked, then each named function is lowered and
//! compared by its full IR text.

use driver::Session;

/// The IR text of each function in `names`, from `program` after its first newline, joined by
/// blank lines. When the program has errors, or lowering gives some, it returns them instead,
/// rendered, so a failing test shows what went wrong.
fn lower(program: &str, names: &[&str]) -> String {
    let mut session = Session::new();
    let program = program.strip_prefix('\n').unwrap_or(program);
    if let Err(error) = session.add_file("main.byn", program) {
        return error.to_string();
    }
    let mut errors = session.check();
    if errors.is_empty() {
        let mut bodies = Vec::new();
        for name in names {
            match session.mir(name) {
                None => return format!("no function `{name}`"),
                Some(Ok(text)) => bodies.push(text),
                Some(Err(found)) => {
                    errors = found;
                    break;
                }
            }
        }
        if errors.is_empty() {
            return bodies.join("\n");
        }
    }
    errors
        .iter()
        .map(|error| diagnostics::render(error, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The lowered body of `scale` in `prange_bodies_are_outlined`.
const OUTLINED: &str = "\
fn(_1: Array[f64, 1], _2: InOut[Array[f64, 1]], _3: f64) -> f64 {
    let _0: f64; // return
    let _1: Array[f64, 1]; // parameter xs
    let _2: Array[f64, 1]; // parameter ys
    let _3: f64; // parameter factor
    let _4: f64; // total
    let _5: i64; // i
    let _6: f64; // y
    let _7: i64;
    let _8: i64;
    let _9: i64;
    let _10: i64;
    let _11: i64;
    let _12: i64;
    let _13: bool;
    let _14: i64;
    let _15: bool;
    let _16: u64;
    let _17: u64;
    let _18: u64;
    let _19: i64;
    let _20: bool;
    let _21: u64;
    let _22: u64;
    let _23: u64;
    let _24: u64;
    let _25: i64;

    bb0: {
        _4 = 0.0_f64;
        _7 = 0_i64;
        _9 = len(_1, 0);
        _8 = copy _9;
        _10 = copy _7;
        _11 = copy _8;
        _12 = 0_i64;
        _13 = Less(copy _10, copy _11);
        branch copy _13 -> [true: bb1, false: bb2];
    }

    bb1: {
        _14 = BitAnd(copy _10, 9223372036854775807_i64);
        _15 = Less(copy _10, 0_i64);
        _16 = u64(copy _14);
        _17 = u64(copy _15);
        _17 = ShiftLeft(copy _17, 63_u64);
        _18 = BitOr(copy _16, copy _17);
        _19 = BitAnd(copy _11, 9223372036854775807_i64);
        _20 = Less(copy _11, 0_i64);
        _21 = u64(copy _19);
        _22 = u64(copy _20);
        _22 = ShiftLeft(copy _22, 63_u64);
        _23 = BitOr(copy _21, copy _22);
        _24 = Subtract(copy _23, copy _18);
        _25 = i64(copy _24);
        _12 = copy _25;
        goto -> bb2;
    }

    bb2: {
        parallel_for body0(copy _12; _1, inout _2, _3, reduce Add _4) -> bb3;
    }

    bb3: {
        _0 = copy _4;
        return;
    }
}

body0: fn(_1: Owned[i64], _2: Array[f64, 1], _3: InOut[Array[f64, 1]], _4: f64, _5: InOut[f64], _6: Owned[i64]) -> None {
    let _0: None; // return
    let _1: i64; // parameter iteration
    let _2: Array[f64, 1]; // parameter xs
    let _3: Array[f64, 1]; // parameter ys
    let _4: f64; // parameter factor
    let _5: f64; // parameter total
    let _6: i64; // parameter last
    let _7: i64; // i
    let _8: f64; // y
    let _9: i64;
    let _10: bool;
    let _11: i64;
    let _12: i64;
    let _13: bool;
    let _14: bool;
    let _15: bool;
    let _16: i64;
    let _17: i64;
    let _18: bool;
    let _19: bool;
    let _20: bool;

    bb0: {
        _9 = copy _1;
        goto -> bb1;
    }

    bb1: {
        _10 = Less(copy _9, copy _6);
        branch copy _10 -> [true: bb2, false: bb4];
    }

    bb2: {
        _7 = copy _9;
        _11 = len(_2, 0);
        _12 = copy _7;
        _13 = GreaterEqual(copy _12, 0_i64);
        _14 = Less(copy _12, copy _11);
        _15 = BitAnd(copy _13, copy _14);
        assert(copy _15, index in bounds in dimension 0: copy _12 < copy _11) -> bb6;
    }

    bb3: {
        _9 = Add(copy _9, 1_i64);
        goto -> bb1;
    }

    bb4: {
        _0 = None;
        return;
    }

    bb5: {
        goto -> bb3;
    }

    bb6: {
        _8 = Multiply(copy _2[_12], copy _4);
        _16 = len(_3, 0);
        _17 = copy _7;
        _18 = GreaterEqual(copy _17, 0_i64);
        _19 = Less(copy _17, copy _16);
        _20 = BitAnd(copy _18, copy _19);
        assert(copy _20, index in bounds in dimension 0: copy _17 < copy _16) -> bb7;
    }

    bb7: {
        _3[_17] = copy _8;
        _5 = Add(copy _5, copy _8);
        goto -> bb5;
    }
}
";

/// The body of a `prange` loop becomes `body0`, which runs the iterations from its first parameter
/// up to its last, a chunk of them, in a loop of its own: it reads `xs` and
/// `factor` through borrows, writes `ys[i]` through an `InOut` borrow, and adds into a private
/// `total` that the loop reduces with `Add`. `y` is private to each iteration. The loop counts
/// `len(xs) - 0` iterations when `0 < len(xs)` and none otherwise, so the difference never
/// wraps (roadmap 1.9.908), and `i` is the iteration number itself.
#[test]
fn prange_bodies_are_outlined() {
    let program = "
def scale(xs: Array[f64, 1], ys: InOut[Array[f64, 1]], factor: f64) -> f64:
    total = 0.0
    for i in prange(len(xs)):
        y = xs[i] * factor
        ys[i] = y
        total += y
    return total
";
    assert_eq!(lower(program, &["scale"]), OUTLINED);
}

/// The lowered body of `odd` in `prange_with_a_start_and_a_step`.
const STEPPED: &str = "\
fn(_1: i64) -> i64 {
    let _0: i64; // return
    let _1: i64; // parameter n
    let _2: i64; // product
    let _3: i64; // i
    let _4: i64;
    let _5: i64;
    let _6: i64;
    let _7: i64;
    let _8: i64;
    let _9: bool;
    let _10: i64;
    let _11: bool;
    let _12: u64;
    let _13: u64;
    let _14: u64;
    let _15: i64;
    let _16: bool;
    let _17: u64;
    let _18: u64;
    let _19: u64;
    let _20: u64;
    let _21: i64;

    bb0: {
        _2 = 1_i64;
        _4 = 1_i64;
        _5 = copy _1;
        _6 = copy _4;
        _7 = copy _5;
        _8 = 0_i64;
        _9 = Less(copy _6, copy _7);
        branch copy _9 -> [true: bb1, false: bb2];
    }

    bb1: {
        _10 = BitAnd(copy _6, 9223372036854775807_i64);
        _11 = Less(copy _6, 0_i64);
        _12 = u64(copy _10);
        _13 = u64(copy _11);
        _13 = ShiftLeft(copy _13, 63_u64);
        _14 = BitOr(copy _12, copy _13);
        _15 = BitAnd(copy _7, 9223372036854775807_i64);
        _16 = Less(copy _7, 0_i64);
        _17 = u64(copy _15);
        _18 = u64(copy _16);
        _18 = ShiftLeft(copy _18, 63_u64);
        _19 = BitOr(copy _17, copy _18);
        _20 = Subtract(copy _19, copy _14);
        _20 = Subtract(copy _20, 1_u64);
        _20 = FloorDivide(copy _20, 2_u64);
        _20 = Add(copy _20, 1_u64);
        _21 = i64(copy _20);
        _8 = copy _21;
        goto -> bb2;
    }

    bb2: {
        parallel_for body0(copy _8; _4, reduce Multiply _2) -> bb3;
    }

    bb3: {
        _0 = copy _2;
        return;
    }
}

body0: fn(_1: Owned[i64], _2: i64, _3: InOut[i64], _4: Owned[i64]) -> None {
    let _0: None; // return
    let _1: i64; // parameter iteration
    let _2: i64; // parameter start
    let _3: i64; // parameter product
    let _4: i64; // parameter last
    let _5: i64; // i
    let _6: i64;
    let _7: bool;
    let _8: i64;
    let _9: bool;
    let _10: tuple[i64, bool];
    let _11: bool;

    bb0: {
        _6 = copy _1;
        goto -> bb1;
    }

    bb1: {
        _7 = Less(copy _6, copy _4);
        branch copy _7 -> [true: bb2, false: bb4];
    }

    bb2: {
        _8 = Multiply(copy _6, 2_i64);
        _5 = Add(copy _2, copy _8);
        _9 = Equal(copy _5, 5_i64);
        branch copy _9 -> [true: bb6, false: bb7];
    }

    bb3: {
        _6 = Add(copy _6, 1_i64);
        goto -> bb1;
    }

    bb4: {
        _0 = None;
        return;
    }

    bb5: {
        goto -> bb3;
    }

    bb6: {
        goto -> bb5;
    }

    bb7: {
        _10 = CheckedMultiply(copy _3, copy _5);
        _11 = Not(copy _10.1);
        assert(copy _11, no overflow: Multiply) -> bb8;
    }

    bb8: {
        _3 = copy _10.0;
        goto -> bb5;
    }
}
";

/// `prange(1, n, 2)` runs `(n // 2 - 1 // 2) + (n % 2 > 1 % 2)` iterations when `1 < n` and none
/// otherwise, a count that never wraps (roadmap 1.9.908), passes the start in, and computes
/// `i = start + iteration * 2`. `continue` ends the iteration, and `*=` reduces with `Multiply`.
#[test]
fn prange_with_a_start_and_a_step() {
    let program = "
def odd(n: i64) -> i64:
    product = 1
    for i in prange(1, n, 2):
        if i == 5:
            continue
        product *= i
    return product
";
    assert_eq!(lower(program, &["odd"]), STEPPED);
}

/// A `simd` loop lowers as the `range` loop inside it, with its header block marked.
#[test]
fn simd_loops_mark_their_header() {
    let program = r"
def axpy(a: f64, x: Array[f64, 1], y: InOut[Array[f64, 1]], n: i64):
    for i in simd(range(n)):
        y[i] = a * x[i] + y[i]
";
    assert_eq!(
        lower(program, &["axpy"]),
        "fn(_1: f64, _2: Array[f64, 1], _3: InOut[Array[f64, 1]], _4: i64) -> None {
    let _0: None; // return
    let _1: f64; // parameter a
    let _2: Array[f64, 1]; // parameter x
    let _3: Array[f64, 1]; // parameter y
    let _4: i64; // parameter n
    let _5: i64; // i
    let _6: i64;
    let _7: i64;
    let _8: bool;
    let _9: i64;
    let _10: i64;
    let _11: bool;
    let _12: bool;
    let _13: bool;
    let _14: f64;
    let _15: i64;
    let _16: i64;
    let _17: bool;
    let _18: bool;
    let _19: bool;
    let _20: i64;
    let _21: i64;
    let _22: bool;
    let _23: bool;
    let _24: bool;

    bb0: {
        _6 = 0_i64;
        _7 = copy _4;
        goto -> bb1;
    }

    bb1 (simd): {
        _8 = Less(copy _6, copy _7);
        branch copy _8 -> [true: bb2, false: bb4];
    }

    bb2: {
        _5 = copy _6;
        _9 = len(_3, 0);
        _10 = copy _5;
        _11 = GreaterEqual(copy _10, 0_i64);
        _12 = Less(copy _10, copy _9);
        _13 = BitAnd(copy _11, copy _12);
        assert(copy _13, index in bounds in dimension 0: copy _10 < copy _9) -> bb5;
    }

    bb3: {
        _6 = Add(copy _6, 1_i64);
        goto -> bb1;
    }

    bb4: {
        _0 = None;
        return;
    }

    bb5: {
        _15 = len(_2, 0);
        _16 = copy _5;
        _17 = GreaterEqual(copy _16, 0_i64);
        _18 = Less(copy _16, copy _15);
        _19 = BitAnd(copy _17, copy _18);
        assert(copy _19, index in bounds in dimension 0: copy _16 < copy _15) -> bb6;
    }

    bb6: {
        _14 = Multiply(copy _1, copy _2[_16]);
        _20 = len(_3, 0);
        _21 = copy _5;
        _22 = GreaterEqual(copy _21, 0_i64);
        _23 = Less(copy _21, copy _20);
        _24 = BitAnd(copy _22, copy _23);
        assert(copy _24, index in bounds in dimension 0: copy _21 < copy _20) -> bb7;
    }

    bb7: {
        _3[_10] = Add(copy _14, copy _3[_21]);
        goto -> bb3;
    }
}
"
    );
}

/// A `simd` loop that sums floats adds into 8 lanes, a `Fixed[f64, (8,)]` that starts at
/// `-0.0`: one marked loop runs whole blocks of 8 iterations and one the rest, into a copy of the
/// lanes, which then combine in the pairwise tree (roadmap 1.9.14). One that sums integers is the
/// plain marked loop.
#[test]
fn simd_float_sums_add_into_eight_lanes() {
    let program = r"
def floats(x: Array[f64, 1], n: i64) -> f64:
    s = 0.0
    for i in simd(range(n)):
        s += x[i]
    return s


def integers(n: i64) -> i64:
    s = 0
    for i in simd(range(n)):
        s += i
    return s
";
    let text = lower(program, &["floats", "integers"]);
    let integers = text.find("fn(_1: i64) -> i64").unwrap();
    let (floats, integers) = text.split_at(integers);
    assert_eq!(floats.matches(" (simd): {").count(), 2, "{text}");
    assert_eq!(integers.matches(" (simd): {").count(), 1, "{text}");
    assert_eq!(floats.matches(": Fixed[f64, (8,)];").count(), 2, "{text}");
    let identity = format!("Fixed[f64, (8,)]({});", ["-0.0_f64"; 8].join(", "));
    assert!(floats.contains(&identity), "{text}");
    assert!(!integers.contains("Fixed"), "{text}");
}

/// A built-in method that changes its receiver, such as `pop`, `append`, `setdefault` or
/// `clear`, writes the shared value it starts from, so the body takes `xss` and `ds` `InOut`
/// (roadmap 1.9.470, issue #1624). Before, they arrived read-only, and the backend marked the
/// pointer `readonly` while the body wrote through it, which optimisation may miscompile.
#[test]
fn a_changing_built_in_method_writes_its_receiver() {
    let program = "
def change(xss: InOut[list[list[int]]], ds: InOut[list[dict[int, int]]]):
    for i in prange(len(xss)):
        xss[i].pop()
        xss[i].append(9)
        ds[i].setdefault(7, 7)
        ds[i].clear()
";
    let lowered = lower(program, &["change"]);
    let body = lowered.lines().find(|line| line.starts_with("body0:"));
    assert_eq!(
        body,
        Some(
            "body0: fn(_1: Owned[i64], _2: InOut[list[list[i64]]], \
             _3: InOut[list[dict[i64, i64]]], _4: Owned[i64]) -> None {"
        ),
        "{lowered}"
    );
}

/// `remove` changes its receiver as `pop` does, so a body that only removes takes the list
/// `InOut` too.
#[test]
fn a_list_remove_writes_its_receiver() {
    let program = "
def change(xss: InOut[list[list[int]]]):
    for i in prange(len(xss)):
        xss[i].remove(9)
";
    let lowered = lower(program, &["change"]);
    let body = lowered.lines().find(|line| line.starts_with("body0:"));
    assert_eq!(
        body,
        Some("body0: fn(_1: Owned[i64], _2: InOut[list[list[i64]]], _3: Owned[i64]) -> None {"),
        "{lowered}"
    );
}
