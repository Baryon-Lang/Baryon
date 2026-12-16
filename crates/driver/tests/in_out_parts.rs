//! `InOut` arguments that name a part no statement may assign, through every stage up to the
//! type checker (roadmap 1.9.1003, 1.9.1006, 1.9.1007 and 1.9.1092): each is the error its
//! assignment gets, worded for the call, also for a generic function's `InOut[T]`, and a plain
//! element or variable still passes.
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

/// A complex number's part, a `VectorSpace` state's element and an element of an array of text
/// or with missing values cannot be passed as `InOut`, as they cannot be assigned (roadmap
/// 1.9.1003, 1.9.1006 and 1.9.1007, Neon's issues #1373, #1377 and #1378): the checker let them
/// through, so a call changed a complex number in place, or changed a copy and lost the write,
/// leaking the text it wrote.
#[test]
fn parts_a_statement_may_not_assign_are_not_in_out_arguments() {
    let program = r#"def bump(x: InOut[f64]) -> None:
    x = 99.0


def grow(s: InOut[str]) -> None:
    s = s + "!"


def fill(x: InOut[i64 | None]) -> None:
    x = 7


def step[S: VectorSpace](y: InOut[S]) -> f64:
    bump(y[0])
    return y[0]


def main():
    z = 1.0 + 2.0j
    bump(z.real)
    bump(z.imag)
    words = Array(["a", "b"])
    grow(words[0])
    counts: Array[i64 | None, 1] = Array([1, None])
    fill(counts[1])
    plain = Array([1.0, 2.0])
    bump(plain[0])
    w = 3.0
    bump(w)
    s = step(plain)
    print(z, words, counts, plain, w, s)
"#;
    assert_eq!(
        check_one(program),
        "\
error: the elements of a `VectorSpace` state cannot be changed by a call
  --> main.byn:14:10
   |
14 |     bump(y[0])
   |          ^^^^ changed by this call
   = note: build a new state with `+`, `-` and `*`, as `y + h * k`

error: the parts of a complex number cannot be changed by a call
  --> main.byn:20:10
   |
20 |     bump(z.real)
   |          ^^^^^^ changed by this call
   = note: pass a variable and build a new number from it: `re = z.real`, then `z = complex(re, z.imag)`

error: the parts of a complex number cannot be changed by a call
  --> main.byn:21:10
   |
21 |     bump(z.imag)
   |          ^^^^^^ changed by this call
   = note: pass a variable and build a new number from it: `re = z.real`, then `z = complex(re, z.imag)`

error: an element of an array of `str` cannot be changed by a call yet
  --> main.byn:23:10
   |
23 |     grow(words[0])
   |          ^^^^^^^^ changed by this call
   = note: the elements are stored end to end; pass a variable and build a new array from a list, `Array(words)`

error: an element of an array with missing values cannot be changed by a call yet
  --> main.byn:25:10
   |
25 |     fill(counts[1])
   |          ^^^^^^^^^ changed by this call
   = note: pass a variable and store it back: `x = values[i]`, then `values[i] = x`"
    );
}

/// A generic function's `InOut[T]` parameter refuses the same parts (roadmap 1.9.1092, Neon's
/// issue #1501): the check ran for a parameter of a written type only, so `set_val(ta[0], ...)`
/// on an array of text lost its write and leaked the text, and `inc(z.real)` changed a complex
/// number in place.
#[test]
fn a_generic_in_out_parameter_refuses_the_same_parts() {
    let program = r#"def set_val[T](x: InOut[T], v: Owned[T]) -> None:
    x = v


def inc[T: Float](x: InOut[T]) -> None:
    x = x + 1.0


def main():
    ta = Array(["a", "b"])
    set_val(ta[0], f"hello_{99}")
    oa: Array[i64 | None, 1] = Array([1, None])
    set_val(oa[0], 99)
    z = 1.0 + 2.0j
    inc(z.real)
    plain = Array([1.0, 2.0])
    inc(plain[0])
"#;
    let expected = [
        "error: an element of an array of `str` cannot be changed by a call yet\n",
        "  --> main.byn:11:13\n",
        "   |\n",
        "11 |     set_val(ta[0], f\"hello_{99}\")\n",
        "   |             ^^^^^ changed by this call\n",
        "   = note: the elements are stored end to end; pass a variable and build a new array from a list, `Array(words)`\n",
        "\n",
        "error: an element of an array with missing values cannot be changed by a call yet\n",
        "  --> main.byn:13:13\n",
        "   |\n",
        "13 |     set_val(oa[0], 99)\n",
        "   |             ^^^^^ changed by this call\n",
        "   = note: pass a variable and store it back: `x = values[i]`, then `values[i] = x`\n",
        "\n",
        "error: the parts of a complex number cannot be changed by a call\n",
        "  --> main.byn:15:9\n",
        "   |\n",
        "15 |     inc(z.real)\n",
        "   |         ^^^^^^ changed by this call\n",
        "   = note: pass a variable and build a new number from it: `re = z.real`, then `z = complex(re, z.imag)`",
    ];
    assert_eq!(check_one(program), expected.concat());
}
