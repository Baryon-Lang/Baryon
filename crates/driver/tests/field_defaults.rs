//! Checking struct field defaults (decision 0097, roadmap 1.7.40), end to end: programs that
//! misuse a field's default go through the parser, the syntax check, the resolver and the
//! checker, and the rendered diagnostics are compared in full.

use driver::Session;

/// Checks a package of one file, `main.byn`, and returns every diagnostic, rendered and joined
/// by blank lines. The program's first newline, which only lets a test start it on its own
/// line, is dropped.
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

/// A field with no default after one that has one, a default beside `__init__`, a default of
/// the wrong type, a default that can raise, and a default that reads another field.
#[test]
fn misused_field_defaults_are_explained() {
    let program = r#"
class Late(Struct):
    x: int = 1
    y: int


class Built(Struct):
    x: int = 1

    def __init__(self, x: int):
        self.x = x


class Wrong(Struct):
    x: float = "fast"
    y: int = int("3")
    z: int = 2
    w: int = z + 1
"#;
    assert_eq!(
        check_one(program),
        r#"error: field `y` has no default, but follows `x`, which has one
 --> main.byn:3:5
  |
3 |     y: int
  |     ^ no default
  = note: give `y` a default, or move it before `x`: a struct built without some fields leaves out the last ones

error: a field default beside `__init__` is not built yet
 --> main.byn:7:14
  |
7 |     x: int = 1
  |              ^ default in a struct with `__init__`
  = note: give the default as a default of `__init__`'s parameter, and set the field there

error: expected `f64`, found `str`
  --> main.byn:14:16
   |
14 |     x: float = "fast"
   |                ^^^^^^ the field's type is `f64`

error: `int` can fail with `ValueError`, which is not handled here
  --> main.byn:15:14
   |
15 |     y: int = int("3")
   |              ^^^^^^^^ can fail with `ValueError`
   = note: a constructor raises nothing, so a field's default cannot fail; compute the value where the struct is built and pass it

error: a field's default cannot read the field `z`
  --> main.byn:17:14
   |
17 |     w: int = z + 1
   |              ^ another field
   = note: a default is computed before the struct exists; use a `Final` constant, or pass the value when building it"#
    );
}

/// A struct built without a field that has no default still names the field, and one built
/// with every default left out checks clean.
#[test]
fn only_fields_with_defaults_may_be_left_out() {
    let program = r#"
class Options(Struct):
    image: str
    radius: f64 = 3.0


def main():
    print(Options("m31.fits"), Options(radius=2.0))
"#;
    assert_eq!(
        check_one(program),
        r#"error: `Options` is missing the argument `image`
 --> main.byn:7:32
  |
7 |     print(Options("m31.fits"), Options(radius=2.0))
  |                                ^^^^^^^^^^^^^^^^^^^ missing arguments"#
    );
}
