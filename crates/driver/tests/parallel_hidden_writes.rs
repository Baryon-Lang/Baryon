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
   = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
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
   = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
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
   = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
   = note: to keep a value for one iteration, assign a new variable inside the loop"
    );
}

/// `del xs[i]` shortens the shared list `xs` and moves its elements, so no index makes it one
/// iteration's own (roadmap 1.7.121.2); a list inside `rows[i]`, or made in the iteration, is.
#[test]
fn del_of_an_element_in_a_parallel_loop_writes_the_list() {
    let program = r#"
class Holder(Struct):
    names: list[str]


def main():
    xs = [str(i) for i in range(2000)]
    for i in prange(900):
        del xs[i]
    for i in simd(range(900)):
        del xs[i]
    for i in prange(900):
        del xs[i:i + 1]
    holder = Holder(["a", "b"])
    for i in prange(1):
        del holder.names[i]
    rows = [[1, 2], [3, 4]]
    for i in prange(2):
        del rows[i][0]
        own = [i, i]
        del own[0]
"#;
    let expected = r"
error: iterations of this parallel loop all write `xs`
 --> main.byn:8:13
  |
8 |         del xs[i]
  |             ^^ not a reduction
 ::: main.byn:7:14
  |
7 |     for i in prange(900):
  |              ----------- iterations run in parallel
  = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
  = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this vector loop all write `xs`
  --> main.byn:10:13
   |
10 |         del xs[i]
   |             ^^ not a reduction
  ::: main.byn:9:14
   |
 9 |     for i in simd(range(900)):
   |              ---------------- iterations run several at a time
   = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `xs`
  --> main.byn:12:13
   |
12 |         del xs[i:i + 1]
   |             ^^ not a reduction
  ::: main.byn:11:14
   |
11 |     for i in prange(900):
   |              ----------- iterations run in parallel
   = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `holder.names`
  --> main.byn:15:13
   |
15 |         del holder.names[i]
   |             ^^^^^^^^^^^^ not a reduction
  ::: main.byn:14:14
   |
14 |     for i in prange(1):
   |              --------- iterations run in parallel
   = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
   = note: to keep a value for one iteration, assign a new variable inside the loop";
    assert_eq!(check_one(program.trim_start()), expected.trim_start());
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

/// The program of [`library_stores_in_a_parallel_loop_write_their_value`].
const LIBRARY_STORES: &str = r#"import fits
import h5by


def headers() -> None:
    hdr = fits.Header()
    for i in prange(100):
        hdr[f"K{i}"] = f"val_{i}"
    for i in simd(range(50)):
        hdr[f"S{i}"] = f"val_{i}"
    for i in range(100):
        hdr[f"R{i}"] = f"val_{i}"


def files() -> Raises[None, OSError | ValueError | KeyError]:
    hf = h5by.File("out.h5", "w")
    hf.create_group("g")
    for i in prange(100):
        try:
            hf.attrs[f"k{i}"] = f"val_{i}"
        except OSError:
            pass
        except ValueError:
            pass
    for i in prange(50):
        try:
            hf["g"].attrs[f"k{i}"] = f"val_{i}"
        except OSError:
            pass
        except ValueError:
            pass
        except KeyError:
            pass
    for i in prange(50):
        try:
            hf.attrs[f"a{i}"] = Array.zeros(4)
        except OSError:
            pass
        except ValueError:
            pass
    for i in prange(50):
        try:
            hf["g"].create_dataset(f"d{i}", data=Array.zeros(4))
        except OSError:
            pass
        except ValueError:
            pass
        except KeyError:
            pass
    for i in prange(50):
        try:
            hf["g"].create_group(f"s{i}")
        except OSError:
            pass
        except ValueError:
            pass
        except KeyError:
            pass
    for i in range(50):
        hf["g"].create_group(f"t{i}")
    hf.close()


def main() -> Raises[None, OSError | ValueError | KeyError]:
    headers()
    files()
"#;

/// A FITS header card or an HDF5 attribute stored in a parallel loop, `hdr[f"K{i}"] = v` or
/// `hf.attrs[k] = v`, and a group made or a dataset written through a lookup,
/// `hf["g"].create_dataset(...)`, write the shared header or file, so iterations race (roadmap
/// 1.9.1190, Neon's issue #1640). Before, each read as a read, and every worker wrote one
/// header or file at once. A sequential loop still builds.
#[test]
fn library_stores_in_a_parallel_loop_write_their_value() {
    assert_eq!(
        check_one(LIBRARY_STORES),
        "\
error: iterations of this parallel loop all write `hdr[f\"K{i}\"]`
 --> main.byn:8:9
  |
8 |         hdr[f\"K{i}\"] = f\"val_{i}\"
  |         ^^^^^^^^^^^^ not a reduction
 ::: main.byn:7:14
  |
7 |     for i in prange(100):
  |              ----------- iterations run in parallel
  = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= \
e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
  = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this vector loop all write `hdr[f\"S{i}\"]`
  --> main.byn:10:9
   |
10 |         hdr[f\"S{i}\"] = f\"val_{i}\"
   |         ^^^^^^^^^^^^ not a reduction
  ::: main.byn:9:14
   |
 9 |     for i in simd(range(50)):
   |              --------------- iterations run several at a time
   = note: a shared variable is written in a vector loop only as a reduction: `x += e`, `x -= e`, \
`x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `hf.attrs[f\"k{i}\"]`
  --> main.byn:20:13
   |
20 |             hf.attrs[f\"k{i}\"] = f\"val_{i}\"
   |             ^^^^^^^^^^^^^^^^^ not a reduction
  ::: main.byn:18:14
   |
18 |     for i in prange(100):
   |              ----------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= \
e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `hf[\"g\"].attrs[f\"k{i}\"]`
  --> main.byn:27:13
   |
27 |             hf[\"g\"].attrs[f\"k{i}\"] = f\"val_{i}\"
   |             ^^^^^^^^^^^^^^^^^^^^^^ not a reduction
  ::: main.byn:25:14
   |
25 |     for i in prange(50):
   |              ---------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= \
e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `hf.attrs[f\"a{i}\"]`
  --> main.byn:36:13
   |
36 |             hf.attrs[f\"a{i}\"] = Array.zeros(4)
   |             ^^^^^^^^^^^^^^^^^ not a reduction
  ::: main.byn:34:14
   |
34 |     for i in prange(50):
   |              ---------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= \
e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `hf[\"g\"]`
  --> main.byn:43:13
   |
43 |             hf[\"g\"].create_dataset(f\"d{i}\", data=Array.zeros(4))
   |             ^^^^^^^ not a reduction
  ::: main.byn:41:14
   |
41 |     for i in prange(50):
   |              ---------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= \
e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `hf[\"g\"]`
  --> main.byn:52:13
   |
52 |             hf[\"g\"].create_group(f\"s{i}\")
   |             ^^^^^^^ not a reduction
  ::: main.byn:50:14
   |
50 |     for i in prange(50):
   |              ---------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= \
e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop"
    );
}

/// Views of shared arrays written whole in parallel loops: passed to an `InOut` parameter and
/// filled, in `prange` and `simd` (roadmap 1.9.1193, Neon's issue #1645). Before, each read as
/// a read of the array: an `Array` raced and a `Fixed` array lost every write.
const VIEW_WRITES: &str = "
Mat = Fixed[f64, (2, 2)]


def change(x: InOut[Array[f64, 2]]):
    x[0, 0] = 99.0


def main():
    f = Mat((1.0, 2.0), (3.0, 4.0))
    a = Array.zeros((10, 10), f64)
    for i in prange(4):
        change(f.reshape(2, 2))
    for i in prange(100):
        a.reshape(10, 10).fill(f64(i))
    for i in simd(range(4)):
        f.reshape(2, 2).fill(99.0)
    for i in range(4):
        change(a.reshape(10, 10))
";

#[test]
fn a_view_written_whole_in_a_parallel_loop_writes_its_array() {
    let program = VIEW_WRITES;
    assert_eq!(
        check_one(program),
        "\
error: iterations of this parallel loop all write `f.reshape(2, 2)`
  --> main.byn:13:16
   |
13 |         change(f.reshape(2, 2))
   |                ^^^^^^^^^^^^^^^ not a reduction
  ::: main.byn:12:14
   |
12 |     for i in prange(4):
   |              --------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= \
e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `a.reshape(10, 10)`
  --> main.byn:15:9
   |
15 |         a.reshape(10, 10).fill(f64(i))
   |         ^^^^^^^^^^^^^^^^^ not a reduction
  ::: main.byn:14:14
   |
14 |     for i in prange(100):
   |              ----------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= \
e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this vector loop all write `f.reshape(2, 2)`
  --> main.byn:17:9
   |
17 |         f.reshape(2, 2).fill(99.0)
   |         ^^^^^^^^^^^^^^^ not a reduction
  ::: main.byn:16:14
   |
16 |     for i in simd(range(4)):
   |              -------------- iterations run several at a time
   = note: a shared variable is written in a vector loop only as a reduction: `x += e`, `x -= e`, \
`x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop"
    );
}
