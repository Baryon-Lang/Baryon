//! `str` values built at run time, end to end (decision 0022): f-strings, `copy()` and `+`
//! lowered to the mid-level IR, and the checker's diagnostics for a format specification that
//! does not fit its value, and those for `encode` and `decode` arguments that are not UTF-8 or
//! not bytes (decision 0064).

use driver::Session;

/// The IR text of the function `name` in `program`, or the program's diagnostics, rendered and
/// joined by blank lines, when it has any.
fn lower(program: &str, name: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", program) {
        return error.to_string();
    }
    let mut errors = session.check();
    if errors.is_empty() {
        match session.mir(name) {
            None => return format!("no function `{name}`"),
            Some(Ok(text)) => return text,
            Some(Err(found)) => errors = found,
        }
    }
    errors
        .iter()
        .map(|error| diagnostics::render(error, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Checks `program` and returns its diagnostics, rendered and joined by blank lines.
fn check(program: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", program) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// An f-string becomes one `format` rvalue with its literal pieces and each value's checked
/// specification, doubled braces become single ones, and `copy()` and `+` are `format` too.
#[test]
fn f_strings_copies_and_joins_lower_to_format() {
    let program = "\
        def report(step: i64, name: str, energy: f64) -> str:\n\
        \x20   line = f\"step {step:4d}: {name} = {energy:10.4f} {{ok}}\"\n\
        \x20   copied = line.copy()\n\
        \x20   return copied + \"!\"\n";
    assert_eq!(
        lower(program, "report"),
        "\
fn(_1: i64, _2: str, _3: f64) -> str {
    let _0: str; // return
    let _1: i64; // parameter step
    let _2: str; // parameter name
    let _3: f64; // parameter energy
    let _4: str; // line
    let _5: str; // copied
    let _6: str;
    let _7: str;
    let _8: str;

    bb0: {
        _6 = format(\"step \", {_1:4d}, \": \", {_2:}, \" = \", {_3:10.4f}, \" {ok}\");
        drop(_4);
        _4 = move _6;
        _7 = format({_4:});
        drop(_5);
        _5 = move _7;
        _8 = \"!\";
        _0 = format({_5:}, {_8:});
        drop(_8);
        drop(_5);
        drop(_4);
        return;
    }
}
"
    );
}

/// A specification that does not fit its value's type is reported at the specification, with
/// the type it was asked to format.
#[test]
fn specifications_that_do_not_fit_their_values_are_reported() {
    let program = "\
        def show(name: str, count: i64, flag: bool) -> str:\n\
        \x20   return f\"{name:+} {count:.2} {flag:s} {name:q}\"\n";
    let note = "  = note: an f-string's format specification follows Python's format mini-language";
    let line = "2 |     return f\"{name:+} {count:.2} {flag:s} {name:q}\"";
    assert_eq!(
        check(program),
        format!(
            "\
error: a sign cannot format a `str`
 --> main.byn:2:20
  |
{line}
  |                    ^ formats a value of type `str`
{note}

error: a precision cannot format an integer
 --> main.byn:2:30
  |
{line}
  |                              ^^ formats a value of type `i64`
{note}

error: format code `s` cannot format a `bool`
 --> main.byn:2:40
  |
{line}
  |                                        ^ formats a value of type `bool`
{note}

error: `q` is not a format specification
 --> main.byn:2:49
  |
{line}
  |                                                 ^ formats a value of type `str`
{note}"
        )
    );
}

/// `!a` is reported by the checker, since lowering does not build it, in the message of an
/// `assert` too (roadmap 1.9.71); `{value=}`, `!r` and `!s` are allowed. A specification that holds
/// whole numbers is checked whatever the numbers are, one that holds other values only for
/// its use on the type, and one after a conversion as a specification of text (roadmap 1.7.75).
#[test]
fn conversions_and_made_specifications_are_checked() {
    let program = r#"def f(xs: list[i64], name: str, n: i64) -> str:
    assert len(xs) > 0, f"{name!a} is empty"
    return f"{xs=} {name!r} {name!a} {name!s} {xs!r:>{n}}"


def g(xs: list[i64], name: str, n: i64) -> str:
    a = f"{name:{n}d} {n:.{n}} {n:{n}q} {xs:{n}} {n!r:d}"
    return a + f"{name:{name}{n}} {xs:{name}}"
"#;
    assert_eq!(
        check(program),
        r#"error: `!a` in an f-string is not supported yet
 --> main.byn:2:27
  |
2 |     assert len(xs) > 0, f"{name!a} is empty"
  |                           ^^^^^^^^ not supported yet
  = note: write `!r`, which leaves letters outside ASCII as they are

error: `!a` in an f-string is not supported yet
 --> main.byn:3:29
  |
3 |     return f"{xs=} {name!r} {name!a} {name!s} {xs!r:>{n}}"
  |                             ^^^^^^^^ not supported yet
  = note: write `!r`, which leaves letters outside ASCII as they are

error: format code `d` cannot format a `str`
 --> main.byn:7:17
  |
7 |     a = f"{name:{n}d} {n:.{n}} {n:{n}q} {xs:{n}} {n!r:d}"
  |                 ^^^^ formats a value of type `str`
  = note: an f-string's format specification follows Python's format mini-language

error: a precision cannot format an integer
 --> main.byn:7:26
  |
7 |     a = f"{name:{n}d} {n:.{n}} {n:{n}q} {xs:{n}} {n!r:d}"
  |                          ^^^^ formats a value of type `i64`
  = note: an f-string's format specification follows Python's format mini-language

error: `{n}q` is not a format specification
 --> main.byn:7:35
  |
7 |     a = f"{name:{n}d} {n:.{n}} {n:{n}q} {xs:{n}} {n!r:d}"
  |                                   ^^^^ formats a value of type `i64`
  = note: an f-string's format specification follows Python's format mini-language

error: a value of type `list[i64]` takes no format specification
 --> main.byn:7:45
  |
7 |     a = f"{name:{n}d} {n:.{n}} {n:{n}q} {xs:{n}} {n!r:d}"
  |                                             ^^^ a format specification

error: format code `d` cannot format a `str`
 --> main.byn:7:55
  |
7 |     a = f"{name:{n}d} {n:.{n}} {n:{n}q} {xs:{n}} {n!r:d}"
  |                                                       ^ formats a value of type `str`
  = note: an f-string's format specification follows Python's format mini-language

error: a value of type `list[i64]` takes no format specification
 --> main.byn:8:39
  |
8 |     return a + f"{name:{name}{n}} {xs:{name}}"
  |                                       ^^^^^^ a format specification"#
    );
}

/// `encode` and `decode` take only the encoding `"utf-8"`, as `open` does, and `decode` needs
/// an `Array[u8, 1]`; `decode` takes no `errors=` (decision 0064).
#[test]
fn encode_and_decode_are_utf_8_only() {
    let program = r#"def main() -> Raises[None, ValueError]:
    data = "é".encode("latin-1")
    floats = Array.zeros(3, f64)
    print(floats.decode())
    print(data.decode(errors="replace"))
    print(data.decode("utf8"), len("x".encode(encoding="utf-8")))
"#;
    assert_eq!(
        check(program),
        r#"error: text files are UTF-8
 --> main.byn:2:23
  |
2 |     data = "é".encode("latin-1")
  |                       ^^^^^^^^^ not UTF-8
  = note: leave `encoding` out, or write `encoding="utf-8"`

error: `decode` needs an `Array[u8, 1]`, found `Array[f64, 1]`
 --> main.byn:4:11
  |
4 |     print(floats.decode())
  |           ^^^^^^^^^^^^^^^ not bytes
  = note: `decode` reads UTF-8 bytes, as `gzip.decompress` gives them

error: `decode` takes only `encoding="utf-8"`
 --> main.byn:5:11
  |
5 |     print(data.decode(errors="replace"))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ wrong arguments
  = note: bytes are decoded as UTF-8: write `data.decode()` (decision 0064)"#
    );
}

/// An array of text, an array with missing values and a data frame take no specification, as
/// other arrays take none; each printed the start of its text (roadmap 1.9.2176).
#[test]
fn a_specification_on_a_library_array_is_refused() {
    for (value, shown) in [
        ("Array([\"a\", \"b\"])", "Array[str, 1]"),
        ("Array([1, None])", "Array[i64 | None, 1]"),
        ("DataFrame([Row(1.0)])", "DataFrame[Row]"),
    ] {
        let program = format!(
            "class Row(Struct):\n    a: f64\n\n\ndef main():\n    x = {value}\n    print(f\"{{x:.2}}\")\n"
        );
        assert_eq!(
            check(&program),
            format!(
                "\
error: a value of type `{shown}` takes no format specification
 --> main.byn:7:16
  |
7 |     print(f\"{{x:.2}}\")
  |                ^^ a format specification"
            )
        );
    }
}
