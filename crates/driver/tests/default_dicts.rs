//! What `collections.defaultdict` and `collections.deque` refuse (roadmap 1.7.112), each with its
//! full message.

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

/// Reading a `defaultdict` by index adds the missing key, so a read-only parameter cannot be, a
/// loop over it cannot, and a factory gives the type the values have.
#[test]
fn what_a_defaultdict_refuses_says_what_to_write() {
    let program = r#"
from collections import defaultdict


def show(d: defaultdict[str, list[int]]) -> int:
    return len(d["a"])


def main():
    d: defaultdict[str, list[int]] = defaultdict(list)
    for k in d:
        d["z"].append(len(k))
    n: defaultdict[str, int] = defaultdict(list)
    m = defaultdict(int)
"#;
    assert_eq!(check_one(program), REFUSED);
}

/// What [`what_a_defaultdict_refuses_says_what_to_write`] reports.
const REFUSED: &str = r#"error: `d` is a read-only parameter, so it cannot be changed
 --> main.byn:5:16
  |
5 |     return len(d["a"])
  |                ^ changed here
  = note: take it as `InOut[...]` to change the caller's value, or change a copy: `work = d.copy()`

error: `d` cannot be changed while a loop goes over it
  --> main.byn:11:9
   |
11 |         d["z"].append(len(k))
   |         ^ changed here
  ::: main.byn:10:14
   |
10 |     for k in d:
   |              - the loop goes over `d` here
   = note: loop over the indices instead: `for i in range(len(d)):`

error: `d` cannot be changed while a loop goes over it
  --> main.byn:11:9
   |
11 |         d["z"].append(len(k))
   |         ^^^^^^ changed here
  ::: main.byn:10:14
   |
10 |     for k in d:
   |              - the loop goes over `d` here
   = note: loop over the indices instead: `for i in range(len(d)):`

error: `defaultdict(list)` makes a `list`, but the values here are `i64`
  --> main.byn:12:44
   |
12 |     n: defaultdict[str, int] = defaultdict(list)
   |                                            ^^^^ makes another type
   = note: name what makes one, such as `defaultdict(lambda: [0, 0])`

error: `defaultdict` does not say what its keys and values are
  --> main.byn:13:9
   |
13 |     m = defaultdict(int)
   |         ^^^^^^^^^^^^^^^^ types not known here
   = note: write them on the variable, for example `d: defaultdict[str, int] = defaultdict(int)`"#;
