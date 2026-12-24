//! What an assignment to several targets, `rows = columns = 100`, refuses (roadmap 1.7.98), by the
//! full text of each error.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// A value that owns memory, which Python would share; a literal that is not of every target's
/// type; a tuple among the targets; and a target in another unit than the value's.
#[test]
fn what_python_would_share_is_an_error() {
    let program = r#"
from astrobaryon import units as u


class Orbit(Struct):
    near: Quantity[u.km]
    far: Quantity[u.m]


def main() -> None:
    a = b = [0]
    a.append(1)
    first = middle = last = "x"
    grid = Array.zeros((2, 2))
    old = new = grid
    x = 1.0
    x = y = 1
    pair = (one, two) = (1, 2)
    orbit = Orbit(1.0 * u.km, 1.0 * u.m)
    orbit.near = orbit.far = 5.0 * u.km
    print(b, first, middle, last, old, new, y, pair, one, two)
"#;
    let mut session = Session::new();
    session.add_file("main.byn", program.trim_start()).unwrap();
    let errors: Vec<String> = session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect();
    assert_eq!(errors.join("\n\n"), ERRORS);
}

/// The errors of the program above.
const ERRORS: &str = r#"error: one `list[i64]` cannot be assigned to several targets
  --> main.byn:10:13
   |
10 |     a = b = [0]
   |             ^^^ owns memory, so it has one owner
   = note: Python would share it between them; write `a = [0]`, then `b = a.copy()`

error: one `str` cannot be assigned to several targets
  --> main.byn:12:29
   |
12 |     first = middle = last = "x"
   |                             ^^^ owns memory, so it has one owner
   = note: Python would share it between them; write `first = "x"`, then `middle = first.copy()` and `last = first.copy()`

error: one `Array[f64, 2]` cannot be assigned to several targets
  --> main.byn:14:17
   |
14 |     old = new = grid
   |                 ^^^^ owns memory, so it has one owner
   = note: Python would share it between them; write `old = grid`, then `new = old.copy()`

error: `x` holds `f64`, and the value for every target is `i64`
  --> main.byn:16:5
   |
16 |     x = y = 1
   |     ^ another type
   = note: assign it on a line of its own: `x = 1`

error: names in a tuple cannot be one of several targets
  --> main.byn:17:12
   |
17 |     pair = (one, two) = (1, 2)
   |            ^^^^^^^^^^ unpacks the value
   = note: unpack on a line of its own: `pair = value`, then `x, y = pair`

error: one of several targets cannot convert the value's unit
  --> main.byn:19:18
   |
19 |     orbit.near = orbit.far = 5.0 * u.km
   |                  ^^^^^^^^^ holds another unit
   = note: assign it on a line of its own: `orbit.far = 5.0 * u.km`"#;
