//! Writes and reads a parallel loop cannot see at a glance (roadmap 1.9.875, 1.9.989 and
//! 1.9.1032): `del d[k]` and a call of a struct whose `__call__` changes it both write a shared
//! value, and a call through an element, `fns[k](i)`, reads the list and the index, so
//! iterations of a `prange` or `simd` loop that race on them are reported as an assignment is.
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

/// `del d[k]` writes `d`, so iterations of a `prange` or `simd` loop that delete from a shared dict
/// race (roadmap 1.9.875, Neon's issue #1328); a dict made in the iteration is its own.
#[test]
fn del_in_a_parallel_loop_writes_the_dict() {
    let program = r#"class Holder(Struct):
    d: dict[int, int]


def main():
    d: dict[i64, str] = {}
    for j in range(10):
        d[j] = f"val_{j}"
    for i in prange(100):
        k = i % 10
        if k in d:
            del d[k]
    h = Holder({0: 10, 1: 20})
    for i in prange(2):
        del h.d[0]
    e = {"a".copy(): 1, "b".copy(): 2}
    for i in simd(range(2)):
        del e["a"]
    for i in prange(4):
        own = {i: 1, i + 1: 2}
        del own[i]
        print(len(own))
"#;
    assert_eq!(
        check_one(program),
        "\
error: iterations of this parallel loop all write `d[k]`
  --> main.byn:12:17
   |
12 |             del d[k]
   |                 ^^^^ not a reduction
  ::: main.byn:9:14
   |
 9 |     for i in prange(100):
   |              ----------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `h.d[0]`
  --> main.byn:15:13
   |
15 |         del h.d[0]
   |             ^^^^^^ not a reduction
  ::: main.byn:14:14
   |
14 |     for i in prange(2):
   |              --------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this vector loop all write `e[\"a\"]`
  --> main.byn:18:13
   |
18 |         del e[\"a\"]
   |             ^^^^^^ not a reduction
  ::: main.byn:17:14
   |
17 |     for i in simd(range(2)):
   |              -------------- iterations run several at a time
   = note: a shared variable is written in a vector loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop"
    );
}

/// Calling a struct whose `__call__` takes `self` as `InOut` changes the struct, so iterations of
/// a parallel loop that call a shared one all write it (roadmap 1.9.989, Neon's issue #1239).
#[test]
fn a_changing_call_of_a_struct_value_writes_it() {
    let program = r#"class Counter(Struct):
    s: str

    def __call__(self: InOut[Self], x: i64):
        self.s = self.s + "x"


class Holder(Struct):
    counter: Counter


def main():
    counter = Counter("")
    for i in prange(50):
        counter(i)
    h = Holder(Counter(""))
    for i in prange(50):
        h.counter(i)
    print(len(counter.s), len(h.counter.s))
"#;
    assert_eq!(
        check_one(program),
        "\
error: iterations of this parallel loop all write `counter`
  --> main.byn:15:9
   |
15 |         counter(i)
   |         ^^^^^^^ not a reduction
  ::: main.byn:14:14
   |
14 |     for i in prange(50):
   |              ---------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `h.counter`
  --> main.byn:18:9
   |
18 |         h.counter(i)
   |         ^^^^^^^^^ not a reduction
  ::: main.byn:17:14
   |
17 |     for i in prange(50):
   |              ---------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop"
    );
}

/// A callee that is not a name or a method, `fns[1](i)` or `fns[idxs[0]](i)`, reads the list and
/// every index in it (roadmap 1.9.1032, Neon's issue #1427): the checker skipped the callee, so a
/// loop that replaced `fns[i]` freed a struct another iteration was calling. A loop that only
/// calls stays fine.
#[test]
fn a_call_through_an_element_reads_the_list() {
    let program = r"class FnObj(Struct):
    xs: list[i64]

    def __call__(self: Self, x: i64) -> i64:
        return len(self.xs) + x


def main():
    n = 256
    fns = [FnObj([i + j for j in range(100)]) for i in range(n)]
    idxs = [0, 1, 2]
    total = 0
    for i in prange(n):
        total += fns[1](i) + fns[idxs[0]](i)
        fns[i] = FnObj([])
    for i in prange(3):
        idxs[i] = i
        total += fns[idxs[0]](i)
    ok = 0
    for i in prange(n):
        ok += fns[1](i)
    print(total, ok)
";
    let expected = [
        "error: an iteration of this parallel loop may read an element of `fns` that another iteration writes\n",
        "  --> main.byn:14:18\n",
        "   |\n",
        "14 |         total += fns[1](i) + fns[idxs[0]](i)\n",
        "   |                  ^^^^^^ indexed by `1`, not by the loop variable `i`\n",
        "  ::: main.byn:13:14\n",
        "   |\n",
        "13 |     for i in prange(n):\n",
        "   |              --------- iterations run in parallel\n",
        "   = note: an array the loop writes may be read only at the loop variable's index; read a copy made before the loop instead\n",
        "\n",
        "error: an iteration of this parallel loop may read an element of `fns` that another iteration writes\n",
        "  --> main.byn:14:30\n",
        "   |\n",
        "14 |         total += fns[1](i) + fns[idxs[0]](i)\n",
        "   |                              ^^^^^^^^^^^^ indexed by `idxs[0]`, not by the loop variable `i`\n",
        "  ::: main.byn:13:14\n",
        "   |\n",
        "13 |     for i in prange(n):\n",
        "   |              --------- iterations run in parallel\n",
        "   = note: an array the loop writes may be read only at the loop variable's index; read a copy made before the loop instead\n",
        "\n",
        "error: an iteration of this parallel loop may read an element of `idxs` that another iteration writes\n",
        "  --> main.byn:18:22\n",
        "   |\n",
        "18 |         total += fns[idxs[0]](i)\n",
        "   |                      ^^^^^^^ indexed by `0`, not by the loop variable `i`\n",
        "  ::: main.byn:16:14\n",
        "   |\n",
        "16 |     for i in prange(3):\n",
        "   |              --------- iterations run in parallel\n",
        "   = note: an array the loop writes may be read only at the loop variable's index; read a copy made before the loop instead",
    ];
    assert_eq!(check_one(program), expected.concat());
}
