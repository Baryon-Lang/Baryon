//! `==`, `in` and `count` on lists and tuples that hold structs, dicts or arrays (roadmap
//! 1.9.1442, issue #2525): errors of the check, which used to pass them to a build that stopped.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001). What is compared runs in
//! `build/list_membership.rs`.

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

/// Each form names the type it cannot compare, and a struct with `__eq__` is pointed to the loop
/// that calls it.
#[test]
fn items_that_are_not_compared_are_errors() {
    let program = "\
class Item(Struct):
    name: str

    def __eq__(self, other: Item) -> bool:
        return self.name == other.name


class Star(Struct):
    flux: f64


def main():
    items = [Item(\"a\"), Item(\"b\")]
    stars = [Star(1.0), Star(2.0)]
    print(items.count(items[0]))
    print(stars == stars)
    print(1 in (1, stars[0].copy()))
    print(stars[0] in stars)
    print([{\"a\": 1}] == [{\"a\": 1}])
    print((1, Array([1.0])) != (1, Array([1.0])))
";
    assert_eq!(
        check_one(program),
        "\
error: `count` does not compare `Item` values inside a list or tuple
  --> main.byn:15:23
   |
15 |     print(items.count(items[0]))
   |                       ^^^^^^^^ not compared yet
   = note: compare the items in a loop: `==` on two of them calls `__eq__`

error: `==` does not compare `Star` values inside a list or tuple
  --> main.byn:16:16
   |
16 |     print(stars == stars)
   |                ^^^^^^^^^ not compared yet
   = note: compare a field of each item in a loop

error: `in` does not compare `Star` values inside a list or tuple
  --> main.byn:17:12
   |
17 |     print(1 in (1, stars[0].copy()))
   |            ^^^^^^^^^^^^^^^^^^^^^^^^ not compared yet
   = note: compare a field of each item in a loop

error: `in` does not compare `Star` values inside a list or tuple
  --> main.byn:18:19
   |
18 |     print(stars[0] in stars)
   |                   ^^^^^^^^^ not compared yet
   = note: compare a field of each item in a loop

error: `==` does not compare `dict[str, i64]` values inside a list or tuple
  --> main.byn:19:21
   |
19 |     print([{\"a\": 1}] == [{\"a\": 1}])
   |                     ^^^^^^^^^^^^^^ not compared yet
   = note: loop over the items and compare what each one holds

error: `!=` does not compare `Array[f64, 1]` values inside a list or tuple
  --> main.byn:20:28
   |
20 |     print((1, Array([1.0])) != (1, Array([1.0])))
   |                            ^^^^^^^^^^^^^^^^^^^^^ not compared yet
   = note: loop over the items and compare what each one holds"
    );
}
