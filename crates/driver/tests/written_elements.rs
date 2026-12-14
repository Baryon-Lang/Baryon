//! What `tofile` takes (roadmap 1.9.861): it writes every byte of every element, so its
//! elements are plain data, as `tobytes` and `Array.fromfile` require.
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

/// `tofile` writes every byte of every element, so, like `tobytes`, it takes only plain data
/// (roadmap 1.9.861, Neon's issue #1314): an enum's or a union's bytes include a payload no
/// member set. A `Copy` struct of numbers is fine, padding and all.
#[test]
fn tofile_takes_only_plain_data() {
    let program = r#"class Rec(Struct, Copy):
    tag: u8
    value: f64


class Phase(Enum):
    SOLID = 0
    LIQUID = 1


def main() -> Raises[None, OSError]:
    recs = Array.fill(2, Rec(u8(1), 2.0))
    recs.tofile("r.bin")
    phases = Array.fill(2, Phase.SOLID)
    phases.tofile("p.bin")
"#;
    assert_eq!(
        check_one(program),
        "\
error: `tofile` cannot write elements of type `Phase` yet
  --> main.byn:15:5
   |
15 |     phases.tofile(\"p.bin\")
   |     ^^^^^^^^^^^^^^^^^^^^^^ not plain data
   = note: the elements are a number, a `bool`, a `Fixed` array of them or a `Copy` struct of them"
    );
}
