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
    let _12: tuple[i64, bool];
    let _13: bool;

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
        _12 = CheckedSubtract(copy _8, copy _7);
        _13 = Not(copy _12.1);
        assert(copy _13, no overflow: Subtract) -> bb3;
    }

    bb2: {
        parallel_for body0(copy _9; _2, accumulate _1) -> bb4;
    }

    bb3: {
        _11 = copy _12.0;
        _9 = copy _11;
        goto -> bb2;
    }

    bb4: {
        _0 = None;
        return;
    }
}

body0: fn(_1: Owned[i64], _2: Array[i64, 1], _3: InOut[Array[i64, 1]]) -> None {
    let _0: None; // return
    let _1: i64; // parameter iteration
    let _2: Array[i64, 1]; // parameter values
    let _3: Array[i64, 1]; // parameter bins
    let _4: i64; // i
    let _5: i64;
    let _6: i64;
    let _7: i64;
    let _8: i64;
    let _9: bool;
    let _10: bool;
    let _11: bool;
    let _12: bool;
    let _13: bool;
    let _14: bool;
    let _15: i64;
    let _16: i64;
    let _17: bool;
    let _18: bool;
    let _19: bool;

    bb0: {
        _4 = copy _1;
        _5 = len(_3, 0);
        _7 = len(_2, 0);
        _8 = copy _4;
        _9 = GreaterEqual(copy _8, 0_i64);
        _10 = Less(copy _8, copy _7);
        _11 = BitAnd(copy _9, copy _10);
        assert(copy _11, index in bounds in dimension 0: copy _8 < copy _7) -> bb2;
    }

    bb1: {
        _0 = None;
        return;
    }

    bb2: {
        _6 = copy _2[_8];
        _12 = GreaterEqual(copy _6, 0_i64);
        _13 = Less(copy _6, copy _5);
        _14 = BitAnd(copy _12, copy _13);
        assert(copy _14, index in bounds in dimension 0: copy _6 < copy _5) -> bb3;
    }

    bb3: {
        accumulate _3[_6] += 1_i64;
        _15 = len(_3, 0);
        _16 = 0_i64;
        _17 = GreaterEqual(copy _16, 0_i64);
        _18 = Less(copy _16, copy _15);
        _19 = BitAnd(copy _17, copy _18);
        assert(copy _19, index in bounds in dimension 0: copy _16 < copy _15) -> bb4;
    }

    bb4: {
        accumulate _3[_16] -= 1_i64;
        goto -> bb1;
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
    let _11: tuple[i64, bool];
    let _12: bool;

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
        _11 = CheckedSubtract(copy _7, copy _6);
        _12 = Not(copy _11.1);
        assert(copy _12, no overflow: Subtract) -> bb3;
    }

    bb2: {
        parallel_for body0(copy _8; _1, accumulate _1.0) -> bb4;
    }

    bb3: {
        _10 = copy _11.0;
        _8 = copy _10;
        goto -> bb2;
    }

    bb4: {
        _0 = None;
        return;
    }
}

body0: fn(_1: Owned[i64], _2: Atoms, _3: InOut[Array[f64, 1]]) -> None {
    let _0: None; // return
    let _1: i64; // parameter iteration
    let _2: Atoms; // parameter atoms
    let _3: Array[f64, 1]; // parameter atoms.forces
    let _4: i64; // i
    let _5: i64;
    let _6: i64;
    let _7: bool;
    let _8: bool;
    let _9: bool;

    bb0: {
        _4 = copy _1;
        _5 = len(_2.0, 0);
        _6 = 0_i64;
        _7 = GreaterEqual(copy _6, 0_i64);
        _8 = Less(copy _6, copy _5);
        _9 = BitAnd(copy _7, copy _8);
        assert(copy _9, index in bounds in dimension 0: copy _6 < copy _5) -> bb2;
    }

    bb1: {
        _0 = None;
        return;
    }

    bb2: {
        accumulate _3[_6] += 1.0_f64;
        goto -> bb1;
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
    let _17: tuple[i64, bool];
    let _18: bool;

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
        _17 = CheckedSubtract(copy _13, copy _12);
        _18 = Not(copy _17.1);
        assert(copy _18, no overflow: Subtract) -> bb4;
    }

    bb3: {
        parallel_for body0(copy _14; _1, reduce Min _2) -> bb5;
    }

    bb4: {
        _16 = copy _17.0;
        _14 = copy _16;
        goto -> bb3;
    }

    bb5: {
        _0 = copy _2;
        return;
    }
}

body0: fn(_1: Owned[i64], _2: Array[f64, 1], _3: InOut[f64]) -> None {
    let _0: None; // return
    let _1: i64; // parameter iteration
    let _2: Array[f64, 1]; // parameter xs
    let _3: f64; // parameter low
    let _4: i64; // i
    let _5: f64;
    let _6: f64;
    let _7: i64;
    let _8: i64;
    let _9: bool;
    let _10: bool;
    let _11: bool;
    let _12: bool;

    bb0: {
        _4 = copy _1;
        _5 = copy _3;
        _7 = len(_2, 0);
        _8 = copy _4;
        _9 = GreaterEqual(copy _8, 0_i64);
        _10 = Less(copy _8, copy _7);
        _11 = BitAnd(copy _9, copy _10);
        assert(copy _11, index in bounds in dimension 0: copy _8 < copy _7) -> bb2;
    }

    bb1: {
        _0 = None;
        return;
    }

    bb2: {
        _6 = copy _2[_8];
        _12 = Less(copy _6, copy _5);
        branch copy _12 -> [true: bb3, false: bb4];
    }

    bb3: {
        _5 = copy _6;
        goto -> bb4;
    }

    bb4: {
        _3 = copy _5;
        goto -> bb1;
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
