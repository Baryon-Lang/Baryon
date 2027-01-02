//! Names and tuples that may hold one of two functions a call passes (row 1.9.2288), which the
//! check accepted and `baryon build` then refused: each call is reported, with the place in the
//! called function.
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

/// Calls that pass two functions where a name or a tuple of the called function may hold either.
/// The last two calls pass the same function twice, or leave the name unread, and are no errors.
const FUNCTIONS: &str = r"import math


def kept(f: Callable[[f64], f64], g: Callable[[f64], f64], first: bool) -> f64:
    h = g
    if first:
        h = f
    return h(1.0)


def paired(f: Callable[[f64], f64], g: Callable[[f64], f64]) -> f64:
    pair = (f, 2.0)
    return pair[0](pair[1]) + g(1.0)


def handed(f: Callable[[f64], f64]) -> f64:
    return kept(f, math.cos, True)


class Root(Struct):
    x: f64

    def __init__(self, f: Callable[[f64], f64], g: Callable[[f64], f64] = math.exp):
        h = f
        h = g
        self.x = h(1.0)


def copied(f: Callable[[f64], f64], g: Callable[[f64], f64]) -> f64:
    h = f
    h = g
    unused = h
    return f(g(1.0))


def main():
    print(kept(math.sin, math.cos, True))
    print(kept(lambda x: x, math.cos, True))
    print(paired(math.sin, math.cos))
    print(handed(math.sin))
    print(Root(math.sin).x)
    print(kept(math.sin, math.sin, True), paired(math.sin, math.sin), handed(math.cos))
    print(copied(math.sin, math.cos))
";

/// What the check says of [`FUNCTIONS`].
const FUNCTIONS_REPORT: &str = r"error: `kept` cannot take `sin` as its `f` and `cos` as its `g`: `h` may hold two different functions
  --> main.byn:37:11
   |
37 |     print(kept(math.sin, math.cos, True))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ called here
  ::: main.byn:7:9
   |
 7 |         h = f
   |         - not one function
   = note: which function a value holds must be known when compiling (decision 0026); call each by its own name, `f(x) if condition else g(x)`

error: `kept` cannot take a `lambda` as its `f` and `cos` as its `g`: `h` may hold two different functions
  --> main.byn:38:11
   |
38 |     print(kept(lambda x: x, math.cos, True))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ called here
  ::: main.byn:7:9
   |
 7 |         h = f
   |         - not one function
   = note: which function a value holds must be known when compiling (decision 0026); call each by its own name, `f(x) if condition else g(x)`

error: `paired` cannot take `sin` as its `f` and `cos` as its `g`: a tuple cannot hold `f` while another parameter of its signature holds another function
  --> main.byn:39:11
   |
39 |     print(paired(math.sin, math.cos))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^ called here
  ::: main.byn:12:13
   |
12 |     pair = (f, 2.0)
   |             - not one function
   = note: which function a value holds must be known when compiling (decision 0026); call each by its own name, `f(x) if condition else g(x)`

error: `handed` cannot take `sin` as its `f`: `h` may hold two different functions
  --> main.byn:40:11
   |
40 |     print(handed(math.sin))
   |           ^^^^^^^^^^^^^^^^ called here
  ::: main.byn:7:9
   |
 7 |         h = f
   |         - not one function
   = note: which function a value holds must be known when compiling (decision 0026); call each by its own name, `f(x) if condition else g(x)`

error: `Root` cannot take `sin` as its `f` and `exp` as its `g`: `h` may hold two different functions
  --> main.byn:41:11
   |
41 |     print(Root(math.sin).x)
   |           ^^^^^^^^^^^^^^ called here
  ::: main.byn:25:9
   |
25 |         h = g
   |         - not one function
   = note: which function a value holds must be known when compiling (decision 0026); call each by its own name, `f(x) if condition else g(x)`";

/// Every error of [`FUNCTIONS`], as the check shows it.
#[test]
fn functions_not_known_when_compiling_are_reported() {
    assert_eq!(check_one(FUNCTIONS), FUNCTIONS_REPORT);
}
