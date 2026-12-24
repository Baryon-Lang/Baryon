//! End-to-end tests of lowering the reductions of `prange` loops (roadmap 1.9.7): `accumulate`
//! adding through `Accumulate` statements, into a variable or a field, and `min` as a
//! reduction. Each program is parsed, resolved and checked, then each named function is lowered
//! and compared by its full IR text.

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

/// The lowered body in `accumulate_adds_with_accumulate_statements`.
const ACCUMULATED: &str = "\
fn(_1: InOut[Array[i64, 1]], _2: Array[i64, 1]) -> None {
    let _0: None; // return
    let _1: Array[i64, 1]; // parameter bins
    let _2: Array[i64, 1]; // parameter values
    let _3: i64; // i
    let _4: i64;
    let _5: i64;
    let _6: i64;
    let _7: i64;
    let _8: i64;
    let _9: i64;
    let _10: bool;
    let _11: i64;
    let _12: bool;
    let _13: u64;
    let _14: u64;
    let _15: u64;
    let _16: i64;
    let _17: bool;
    let _18: u64;
    let _19: u64;
    let _20: u64;
    let _21: u64;
    let _22: i64;

    bb0: {
        _4 = 0_i64;
        _6 = len(_2, 0);
        _5 = copy _6;
        _7 = copy _4;
        _8 = copy _5;
        _9 = 0_i64;
        _10 = Less(copy _7, copy _8);
        branch copy _10 -> [true: bb1, false: bb2];
    }

    bb1: {
        _11 = BitAnd(copy _7, 9223372036854775807_i64);
        _12 = Less(copy _7, 0_i64);
        _13 = u64(copy _11);
        _14 = u64(copy _12);
        _14 = ShiftLeft(copy _14, 63_u64);
        _15 = BitOr(copy _13, copy _14);
        _16 = BitAnd(copy _8, 9223372036854775807_i64);
        _17 = Less(copy _8, 0_i64);
        _18 = u64(copy _16);
        _19 = u64(copy _17);
        _19 = ShiftLeft(copy _19, 63_u64);
        _20 = BitOr(copy _18, copy _19);
        _21 = Subtract(copy _20, copy _15);
        _22 = i64(copy _21);
        _9 = copy _22;
        goto -> bb2;
    }

    bb2: {
        parallel_for body0(copy _9; _2, accumulate _1) -> bb3;
    }

    bb3: {
        _0 = None;
        return;
    }
}

body0: fn(_1: Owned[i64], _2: Array[i64, 1], _3: InOut[Array[i64, 1]], _4: Owned[i64]) -> None {
    let _0: None; // return
    let _1: i64; // parameter iteration
    let _2: Array[i64, 1]; // parameter values
    let _3: Array[i64, 1]; // parameter bins
    let _4: i64; // parameter last
    let _5: i64; // i
    let _6: i64;
    let _7: bool;
    let _8: i64;
    let _9: i64;
    let _10: i64;
    let _11: i64;
    let _12: bool;
    let _13: bool;
    let _14: bool;
    let _15: bool;
    let _16: bool;
    let _17: bool;
    let _18: i64;
    let _19: i64;
    let _20: bool;
    let _21: bool;
    let _22: bool;

    bb0: {
        _6 = copy _1;
        goto -> bb1;
    }

    bb1: {
        _7 = Less(copy _6, copy _4);
        branch copy _7 -> [true: bb2, false: bb4];
    }

    bb2: {
        _5 = copy _6;
        _8 = len(_3, 0);
        _10 = len(_2, 0);
        _11 = copy _5;
        _12 = GreaterEqual(copy _11, 0_i64);
        _13 = Less(copy _11, copy _10);
        _14 = BitAnd(copy _12, copy _13);
        assert(copy _14, index in bounds in dimension 0: copy _11 < copy _10) -> bb6;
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
        _9 = copy _2[_11];
        _15 = GreaterEqual(copy _9, 0_i64);
        _16 = Less(copy _9, copy _8);
        _17 = BitAnd(copy _15, copy _16);
        assert(copy _17, index in bounds in dimension 0: copy _9 < copy _8) -> bb7;
    }

    bb7: {
        accumulate _3[_9] += 1_i64;
        _18 = len(_3, 0);
        _19 = 0_i64;
        _20 = GreaterEqual(copy _19, 0_i64);
        _21 = Less(copy _19, copy _18);
        _22 = BitAnd(copy _20, copy _21);
        assert(copy _22, index in bounds in dimension 0: copy _19 < copy _18) -> bb8;
    }

    bb8: {
        accumulate _3[_19] -= 1_i64;
        goto -> bb5;
    }
}
";

/// An array listed in `accumulate=` is passed last, `InOut`, and listed as accumulated; in the
/// body, `bins[values[i]] += 1` checks the index, then adds with `Accumulate`.
#[test]
fn accumulate_adds_with_accumulate_statements() {
    let program = "
def histogram(bins: InOut[Array[i64, 1]], values: Array[i64, 1]):
    for i in prange(len(values), accumulate=bins):
        bins[values[i]] += 1
        bins[0] -= 1
";
    assert_eq!(lower(program, &["histogram"]), ACCUMULATED);
}

/// The lowered body in `accumulate_of_a_field_adds_through_its_own_parameter`.
const FIELD_ACCUMULATED: &str = "\
fn(_1: InOut[Atoms], _2: i64) -> None {
    let _0: None; // return
    let _1: Atoms; // parameter atoms
    let _2: i64; // parameter n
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
        _4 = 0_i64;
        _5 = copy _2;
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
        _21 = i64(copy _20);
        _8 = copy _21;
        goto -> bb2;
    }

    bb2: {
        parallel_for body0(copy _8; _1, accumulate _1.0) -> bb3;
    }

    bb3: {
        _0 = None;
        return;
    }
}

body0: fn(_1: Owned[i64], _2: Atoms, _3: InOut[Array[f64, 1]], _4: Owned[i64]) -> None {
    let _0: None; // return
    let _1: i64; // parameter iteration
    let _2: Atoms; // parameter atoms
    let _3: Array[f64, 1]; // parameter atoms.forces
    let _4: i64; // parameter last
    let _5: i64; // i
    let _6: i64;
    let _7: bool;
    let _8: i64;
    let _9: i64;
    let _10: bool;
    let _11: bool;
    let _12: bool;

    bb0: {
        _6 = copy _1;
        goto -> bb1;
    }

    bb1: {
        _7 = Less(copy _6, copy _4);
        branch copy _7 -> [true: bb2, false: bb4];
    }

    bb2: {
        _5 = copy _6;
        _8 = len(_2.0, 0);
        _9 = 0_i64;
        _10 = GreaterEqual(copy _9, 0_i64);
        _11 = Less(copy _9, copy _8);
        _12 = BitAnd(copy _10, copy _11);
        assert(copy _12, index in bounds in dimension 0: copy _9 < copy _8) -> bb6;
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
        accumulate _3[_9] += 1.0_f64;
        goto -> bb5;
    }
}
";

/// `accumulate=atoms.forces`: the body reaches `atoms` through its own borrowed parameter, for
/// the bounds check's length, and the add goes to the accumulated parameter `_3`.
#[test]
fn accumulate_of_a_field_adds_through_its_own_parameter() {
    let program = "
class Atoms(Struct):
    forces: Array[f64, 1]

def push(atoms: InOut[Atoms], n: i64):
    for i in prange(n, accumulate=atoms.forces):
        atoms.forces[0] += 1.0
";
    assert_eq!(lower(program, &["push"]), FIELD_ACCUMULATED);
}

/// The lowered body in `min_is_a_reduction`.
const MINIMUM: &str = "\
fn(_1: Array[f64, 1]) -> f64 {
    let _0: f64; // return
    let _1: Array[f64, 1]; // parameter xs
    let _2: f64; // low
    let _3: i64; // i
    let _4: i64;
    let _5: i64;
    let _6: bool;
    let _7: bool;
    let _8: bool;
    let _9: i64;
    let _10: i64;
    let _11: i64;
    let _12: i64;
    let _13: i64;
    let _14: i64;
    let _15: bool;
    let _16: i64;
    let _17: bool;
    let _18: u64;
    let _19: u64;
    let _20: u64;
    let _21: i64;
    let _22: bool;
    let _23: u64;
    let _24: u64;
    let _25: u64;
    let _26: u64;
    let _27: i64;

    bb0: {
        _4 = len(_1, 0);
        _5 = 0_i64;
        _6 = GreaterEqual(copy _5, 0_i64);
        _7 = Less(copy _5, copy _4);
        _8 = BitAnd(copy _6, copy _7);
        assert(copy _8, index in bounds in dimension 0: copy _5 < copy _4) -> bb1;
    }

    bb1: {
        _2 = copy _1[_5];
        _9 = 0_i64;
        _11 = len(_1, 0);
        _10 = copy _11;
        _12 = copy _9;
        _13 = copy _10;
        _14 = 0_i64;
        _15 = Less(copy _12, copy _13);
        branch copy _15 -> [true: bb2, false: bb3];
    }

    bb2: {
        _16 = BitAnd(copy _12, 9223372036854775807_i64);
        _17 = Less(copy _12, 0_i64);
        _18 = u64(copy _16);
        _19 = u64(copy _17);
        _19 = ShiftLeft(copy _19, 63_u64);
        _20 = BitOr(copy _18, copy _19);
        _21 = BitAnd(copy _13, 9223372036854775807_i64);
        _22 = Less(copy _13, 0_i64);
        _23 = u64(copy _21);
        _24 = u64(copy _22);
        _24 = ShiftLeft(copy _24, 63_u64);
        _25 = BitOr(copy _23, copy _24);
        _26 = Subtract(copy _25, copy _20);
        _27 = i64(copy _26);
        _14 = copy _27;
        goto -> bb3;
    }

    bb3: {
        parallel_for body0(copy _14; _1, reduce Min _2) -> bb4;
    }

    bb4: {
        _0 = copy _2;
        return;
    }
}

body0: fn(_1: Owned[i64], _2: Array[f64, 1], _3: InOut[f64], _4: Owned[i64]) -> None {
    let _0: None; // return
    let _1: i64; // parameter iteration
    let _2: Array[f64, 1]; // parameter xs
    let _3: f64; // parameter low
    let _4: i64; // parameter last
    let _5: i64; // i
    let _6: i64;
    let _7: bool;
    let _8: f64;
    let _9: f64;
    let _10: i64;
    let _11: i64;
    let _12: bool;
    let _13: bool;
    let _14: bool;
    let _15: bool;

    bb0: {
        _6 = copy _1;
        goto -> bb1;
    }

    bb1: {
        _7 = Less(copy _6, copy _4);
        branch copy _7 -> [true: bb2, false: bb4];
    }

    bb2: {
        _5 = copy _6;
        _8 = copy _3;
        _10 = len(_2, 0);
        _11 = copy _5;
        _12 = GreaterEqual(copy _11, 0_i64);
        _13 = Less(copy _11, copy _10);
        _14 = BitAnd(copy _12, copy _13);
        assert(copy _14, index in bounds in dimension 0: copy _11 < copy _10) -> bb6;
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
        _9 = copy _2[_11];
        _15 = Less(copy _9, copy _8);
        branch copy _15 -> [true: bb7, false: bb8];
    }

    bb7: {
        _8 = copy _9;
        goto -> bb8;
    }

    bb8: {
        _3 = copy _8;
        goto -> bb5;
    }
}
";

/// `low = min(low, xs[i])` on a shared `low` is a `Min` reduction: each iteration lowers the
/// `min` as written, against the chunk's private `low`.
#[test]
fn min_is_a_reduction() {
    let smallest = "
def smallest(xs: Array[f64, 1]) -> f64:
    low = xs[0]
    for i in prange(len(xs)):
        low = min(low, xs[i])
    return low
";
    assert_eq!(lower(smallest, &["smallest"]), MINIMUM);
}
