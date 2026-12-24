//! The items of a list or a tuple that no comparison is built for, and the lists whose slices
//! cannot be assigned to (issue #2525), through every stage up to the type checker: the check
//! passed them, and the build then stopped.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines.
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

/// One mistake on each line of `main`, after the lists.
const MISTAKES: &str = r#"
class Plain(Struct):
    n: int


class Raising(Struct):
    n: int

    def __eq__(self, other: Raising) -> Raises[bool, ValueError]:
        return self.n == other.n


class Star(Struct):
    n: int

    def __eq__(self, other: Star) -> bool:
        return self.n == other.n


def main():
    plain = [Plain(1)]
    raising = [Raising(1)]
    stars = [Star(1)]
    tables = [{"a": 1}]
    print(Plain(1) in plain)
    print(plain.count(Plain(1)))
    print((1, Plain(1)) == (1, Plain(2)))
    print(raising == raising)
    print(stars < stars)
    print(tables.index({"a": 1}))
    print({"a": 1} == {"a": 1})
    stars[0:1] = [Star(2)]
    print(Star(1) in stars, stars == stars, stars)
"#;

#[test]
fn items_without_a_comparison_are_named() {
    assert_eq!(
        check_one(MISTAKES),
        r#"
error: `in` cannot compare `Plain` values
  --> main.byn:24:19
   |
24 |     print(Plain(1) in plain)
   |                   ^^^^^^^^^ no `__eq__` that fits
   = note: `Plain` needs `def __eq__(self, other: Plain) -> bool`, which says when two are equal

error: `count` cannot compare `Plain` values
  --> main.byn:25:23
   |
25 |     print(plain.count(Plain(1)))
   |                       ^^^^^^^^ no `__eq__` that fits
   = note: `Plain` needs `def __eq__(self, other: Plain) -> bool`, which says when two are equal

error: `==` cannot compare `Plain` values
  --> main.byn:26:24
   |
26 |     print((1, Plain(1)) == (1, Plain(2)))
   |                        ^^^^^^^^^^^^^^^^^ no `__eq__` that fits
   = note: `Plain` needs `def __eq__(self, other: Plain) -> bool`, which says when two are equal

error: `==` cannot compare `Raising` values
  --> main.byn:27:18
   |
27 |     print(raising == raising)
   |                  ^^^^^^^^^^^ no `__eq__` that fits
   = note: `Raising` needs `def __eq__(self, other: Raising) -> bool`, which says when two are equal

error: `<` cannot compare `Star` values
  --> main.byn:28:16
   |
28 |     print(stars < stars)
   |                ^^^^^^^^ no order
   = note: structs inside a tuple or a list have no order yet; `sort` with a `key=`, or compare one field

error: `index` cannot compare `dict[str, i64]` values
  --> main.byn:29:24
   |
29 |     print(tables.index({"a": 1}))
   |                        ^^^^^^^^ not built yet
   = note: values of this type are not compared yet; loop over them and compare the values you need

error: `==` cannot compare `dict[str, i64]` values
  --> main.byn:30:19
   |
30 |     print({"a": 1} == {"a": 1})
   |                   ^^^^^^^^^^^^ not built yet
   = note: values of this type are not compared yet; loop over them and compare the values you need

error: a slice of `list[Star]` cannot be assigned to: it takes copies, and `Star` moves
  --> main.byn:31:5
   |
31 |     stars[0:1] = [Star(2)]
   |     ^^^^^^^^^^ not built yet
   = note: assign the elements one by one, `xs[i] = value`, or change the list with `insert` and `pop`
"#
        .trim_start_matches('\n')
        .trim_end_matches('\n')
    );
}
