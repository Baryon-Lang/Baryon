//! A frame's column is one place however it is named: `df.price` and `df["price"]` overlap in
//! the exclusivity check and in a loop's borrow, so neither form can change a column that the
//! other is reading (roadmap 1.9.109). Before, the two spellings were different places, and a
//! call or loop that mixed them read freed memory.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. An empty
/// string means the program is clean. The program's first newline is dropped.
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

/// A call that changes a column through one spelling and reads it through the other.
#[test]
fn a_column_named_both_ways_in_one_call_is_reported() {
    let program = r#"
def change_and_read(x: InOut[Array[f64, 1]], y: Array[f64, 1]):
    x = Array.zeros(2)
    print(y.sum())


def main():
    df = DataFrame({"price": Array.ones(4), "qty": Array.ones(4)})
    change_and_read(df.price, df["price"][:])
    change_and_read(df["price"], df.price)
    change_and_read(df["price"], df["price"])
"#;
    assert_eq!(
        check_one(program),
        r#"error: `df.price` is changed by this call and also passed to it
 --> main.byn:8:31
  |
8 |     change_and_read(df.price, df["price"][:])
  |                               ^^^^^^^^^^^^^^ `df["price"][:]` is part of `df.price`
 ::: main.byn:8:21
  |
8 |     change_and_read(df.price, df["price"][:])
  |                     -------- `df.price` is passed as `InOut`
  = note: a value this call changes cannot also be read through another argument; pass a copy: `df["price"][:].copy()`

error: `df["price"]` is changed by this call and also passed to it
 --> main.byn:9:34
  |
9 |     change_and_read(df["price"], df.price)
  |                                  ^^^^^^^^ `df.price` is the same as `df["price"]`
 ::: main.byn:9:21
  |
9 |     change_and_read(df["price"], df.price)
  |                     ----------- `df["price"]` is passed as `InOut`
  = note: a value this call changes cannot also be read through another argument; pass a copy: `df.price.copy()`

error: `df["price"]` is changed by this call and also passed to it
  --> main.byn:10:34
   |
10 |     change_and_read(df["price"], df["price"])
   |                                  ^^^^^^^^^^^ `df["price"]` again
  ::: main.byn:10:21
   |
10 |     change_and_read(df["price"], df["price"])
   |                     ----------- `df["price"]` is passed as `InOut`
   = note: a value this call changes cannot also be read through another argument; pass a copy: `df["price"].copy()`"#
    );
}

/// A loop over a column, whichever spelling, that replaces it through either spelling.
#[test]
fn a_loop_over_a_column_that_replaces_it_is_reported() {
    let program = r#"
def main():
    df = DataFrame({"names": Array(["alpha", "beta"])})
    for t in df["names"]:
        df.names = Array(["x", "y"])
        print(t)
    for t in df.names:
        df["names"] = Array(["x", "y"])
        print(t)
    for t in df["names"]:
        df["names"] = Array(["x", "y"])
        print(t)
"#;
    assert_eq!(
        check_one(program),
        r#"error: `df["names"]` cannot be changed while a loop goes over it
 --> main.byn:4:9
  |
4 |         df.names = Array(["x", "y"])
  |         ^^^^^^^^ changed here
 ::: main.byn:3:14
  |
3 |     for t in df["names"]:
  |              ----------- the loop goes over `df["names"]` here
  = note: loop over the indices instead: `for i in range(len(df["names"])):`

error: `df.names` cannot be changed while a loop goes over it
 --> main.byn:7:9
  |
7 |         df["names"] = Array(["x", "y"])
  |         ^^^^^^^^^^^ changed here
 ::: main.byn:6:14
  |
6 |     for t in df.names:
  |              -------- the loop goes over `df.names` here
  = note: loop over the indices instead: `for i in range(len(df.names)):`

error: `df["names"]` cannot be changed while a loop goes over it
  --> main.byn:10:9
   |
10 |         df["names"] = Array(["x", "y"])
   |         ^^^^^^^^^^^ changed here
  ::: main.byn:9:14
   |
 9 |     for t in df["names"]:
   |              ----------- the loop goes over `df["names"]` here
   = note: loop over the indices instead: `for i in range(len(df["names"])):`"#
    );
}

/// Different columns stay different places, however each is named.
#[test]
fn different_columns_check_clean() {
    let program = r#"
def change_and_read(x: InOut[Array[f64, 1]], y: Array[f64, 1]):
    x = Array.zeros(2)
    print(y.sum())


def main():
    df = DataFrame({"price": Array.ones(4), "qty": Array.ones(4)})
    change_and_read(df.price, df["qty"])
    change_and_read(df["qty"], df.price)
    for q in df["qty"]:
        df.price = Array.zeros(4)
        df["price"] = Array.zeros(4)
"#;
    assert_eq!(check_one(program), "");
}
