//! What the checker says of functions, operators, methods and formats given a quantity they
//! cannot take (decision 0078, roadmap 3.35.1). What they give when they can is in
//! `tests/build/unit_functions.rs`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Every diagnostic, rendered and joined by blank lines, of a program whose `main` holds `lines`
/// after a length `d`, an array of lengths `xs` and a unit's time `t`. An empty string means the
/// program is clean.
fn check(lines: &str) -> String {
    let program = format!(
        "import math\n\nfrom astrobaryon import units as u\n\n\ndef main():\n    d = 2.0 * u.km\n    \
         t = 3.0 * u.s\n    xs = Array([1.0, 2.0]) * u.m\n    print(d, t, xs)\n    {lines}\n"
    );
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", &program) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// The first line of what [`check`] says of printing `expression`.
fn message(expression: &str) -> String {
    let shown = check(&format!("print({expression})"));
    shown.lines().next().unwrap_or_default().to_owned()
}

/// Each kind of message in full: a function of angles given a length, two kinds of unit where one
/// is needed, and a unit that has no form in the system asked for.
#[test]
fn what_a_quantity_cannot_do_is_reported() {
    assert_eq!(
        check("print(math.sin(d))"),
        "\
error: `sin` takes an angle, not a quantity in `km`
  --> main.byn:11:20
   |
11 |     print(math.sin(d))
   |                    ^ another kind of unit
   = note: `km` reduces to `1000 m`"
    );
    assert_eq!(
        check("print(min(d, t))"),
        "\
error: `min` takes a quantity of the kind of `km`, not a quantity in `s`
  --> main.byn:11:18
   |
11 |     print(min(d, t))
   |                  ^ another kind of unit
   = note: `s` reduces to `s`"
    );
    assert_eq!(
        check("print((1.0 * u.V).cgs)"),
        "\
error: `V` has no CGS form: it reduces to `m2 kg / (A s3)`
  --> main.byn:11:11
   |
11 |     print((1.0 * u.V).cgs)
   |           ^^^^^^^^^^^^^^^ no such unit in the system"
    );
    assert_eq!(check("print(u.km.to_string(\"ogip\"))"), "\
error: `to_string` does not write `ogip` yet
  --> main.byn:11:11
   |
11 |     print(u.km.to_string(\"ogip\"))
   |           ^^^^^^^^^^^^^^^^^^^^^^ not built yet
   = note: a unit is written as `generic`, `console`, `unicode`, `latex`, `latex_inline`, `fits` or `vounit`; `AstroPy`'s formats for other files are not built yet");
}

/// The first line of every other message.
#[test]
fn a_quantity_of_the_wrong_kind_is_named() {
    for (expression, expected) in [
        (
            "f64(d)",
            "`f64` takes a plain number, not a quantity in `km`",
        ),
        (
            "int(d)",
            "`int` takes a plain number, not a quantity in `km`",
        ),
        (
            "bool(d)",
            "`bool` takes a plain number, not a quantity in `km`",
        ),
        (
            "math.exp(d)",
            "`exp` takes a plain number, not a quantity in `km`",
        ),
        (
            "math.gamma(d)",
            "`gamma` takes a plain number, not a quantity in `km`",
        ),
        (
            "math.asin(d)",
            "`asin` takes a plain number, not a quantity in `km`",
        ),
        (
            "math.hypot(d, 3.0)",
            "`hypot` takes a plain number, not a quantity in `km`",
        ),
        (
            "math.atan2(d, t)",
            "`atan2` takes a quantity of the kind of `km`, not a quantity in `s`",
        ),
        ("math.fma(d, d, d)", "`fma` of a quantity is not built yet"),
        (
            "min(d, 3.0)",
            "`min` takes a plain number, not a quantity in `km`",
        ),
        (
            "sum([d, d], 1.0)",
            "`sum` takes a plain number, not a quantity in `km`",
        ),
        (
            "round(d, 0.5)",
            "`round` takes a whole number of digits, found `f64`",
        ),
        ("divmod(d, t)", "`s` and `km` are different kinds of unit"),
        (
            "divmod(xs, d)",
            "`divmod` takes two single quantities, not arrays of them",
        ),
        (
            "d % 3.0",
            "`%` does not combine `Quantity[f64, km]` and `f64`",
        ),
        ("d % t", "`s` and `km` are different kinds of unit"),
        ("d // t", "`s` and `km` are different kinds of unit"),
        (
            "2.0 ** d",
            "`**` takes a plain number, not a quantity in `km`",
        ),
        ("u.mag.si", "`mag` has no SI form: it reduces to `-0.4 dex`"),
        ("u.km.to(2.0)", "`to` takes a unit, found `f64`"),
        ("u.km.to(u.s)", "`km` and `s` are different kinds of unit"),
        (
            "u.km.is_equivalent(3.0)",
            "`is_equivalent` takes a unit, found `f64`",
        ),
        (
            "(Array([1.0]) * u.m).to_string(precision=3)",
            "`to_string` of an array with a unit is not built yet",
        ),
        (
            "xs.to_string()",
            "`to_string` of an array with a unit is not built yet",
        ),
        (
            "xs.clip(1.0, 2.0)",
            "`clip` of a quantity in `m` takes quantities",
        ),
        ("xs.clip(t, t)", "`s` and `m` are different kinds of unit"),
        ("xs.prod()", "`prod` on a quantity is not built yet"),
    ] {
        assert_eq!(
            message(expression),
            format!("error: {expected}"),
            "{expression}"
        );
    }
}

/// A specification of a quantity is checked as one of its number, but for `AstroPy`'s formats and
/// one of text alone, which pads the number and the unit together (issue #2671, roadmap
/// 1.9.2176): before it was checked, a program read memory nothing had written.
#[test]
fn a_specification_on_a_quantity_is_checked() {
    for (specification, expected) in [
        ("q", "`q` is not a format specification"),
        ("unicode", "`unicode` is not a format specification"),
        (".2x", "format code `x` cannot format a float"),
        ("d", "format code `d` cannot format a float"),
    ] {
        for value in ["d", "xs[0]"] {
            let shown = message(&format!("f\"{{{value}:{specification}}}\""));
            assert_eq!(shown, format!("error: {expected}"), "{value}");
        }
    }
    for specification in ["latex", ".2x", ".2f", ">10"] {
        assert_eq!(
            message(&format!("f\"{{xs:{specification}}}\"")),
            "error: a value of type `Quantity[Array[f64, 1], m]` takes no format specification"
        );
    }
    for taken in [
        "d:.2f",
        "d:>10",
        "d:>12s",
        "d:+.3e",
        "d:latex",
        "d!r:>10",
        "xs[0]:latex_inline",
        "xs",
        "u.km",
        "u.km:latex",
        "u.km:unicode",
        "u.km:>10",
    ] {
        assert_eq!(message(&format!("f\"{{{taken}}}\"")), "", "{taken}");
    }
    assert_eq!(
        message("f\"{u.km:.2f}\""),
        "error: format code `f` cannot format a `str`"
    );
}

/// A unit has no value when the program runs, so a generic function that prints its `T` wrote
/// `1.0` for one (roadmap 1.9.2176).
#[test]
fn a_unit_is_not_shown_through_a_type_parameter() {
    let shown = check("say(u.km)\n\n\ndef say[T](x: T):\n    print(x)");
    let expected = "error: `say` shows its `T`, a unit here, which cannot be shown through a type parameter yet";
    assert_eq!(shown.lines().next(), Some(expected));
}
