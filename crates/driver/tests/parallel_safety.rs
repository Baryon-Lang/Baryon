//! Parallel loops that once slipped past the checker and raced at run time: a body that grows a
//! shared dict, writes through a view, reduces into something other than a plain number, adds
//! at a list of positions, or assigns its own loop variable. Each is now reported.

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

/// A shared dict grows when a key is new, so even `d[i] = x` races: a dict is never written in
/// a parallel loop (row 1.9.100).
#[test]
fn a_shared_dict_written_in_a_parallel_loop_is_reported() {
    let program = r"
def run(d: InOut[dict[i64, f64]], n: i64):
    for i in prange(n):
        d[i] = 1.0
";
    assert_eq!(
        check_one(program),
        r"error: iterations of this parallel loop all write `d[i]`
 --> main.byn:3:9
  |
3 |         d[i] = 1.0
  |         ^^^^ not a reduction
 ::: main.byn:2:14
  |
2 |     for i in prange(n):
  |              --------- iterations run in parallel
  = note: several iterations run at once, so none may add to a shared collection; make an array before the loop, `results = Array.zeros(n)`, and let each iteration write its own element, `results[i] = ...`
  = note: to keep a value for one iteration, assign a new variable inside the loop"
    );
}

/// `.T` and `reshape` are views of their array, so a write through one counts as a write to the
/// whole array (row 1.9.101).
#[test]
fn writes_through_a_view_in_a_parallel_loop_are_reported() {
    let program = r"
def run(a: InOut[Array[f64, 2]], n: i64):
    v: Array[f64, 1] = Array.zeros(n)
    for i in prange(n):
        v.reshape(n, 1)[i, 0] = 1.0
    for i in prange(n):
        a.T[i, :] = 0.0
";
    assert_eq!(
        check_one(program),
        r"error: iterations of this parallel loop all write `v.reshape(n, 1)[i, 0]`
 --> main.byn:4:9
  |
4 |         v.reshape(n, 1)[i, 0] = 1.0
  |         ^^^^^^^^^^^^^^^^^^^^^ not a reduction
 ::: main.byn:3:14
  |
3 |     for i in prange(n):
  |              --------- iterations run in parallel
  = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
  = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `a.T[i, :]`
 --> main.byn:6:9
  |
6 |         a.T[i, :] = 0.0
  |         ^^^^^^^^^ not a reduction
 ::: main.byn:5:14
  |
5 |     for i in prange(n):
  |              --------- iterations run in parallel
  = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
  = note: to keep a value for one iteration, assign a new variable inside the loop"
    );
}

/// Only a plain number variable is a reduction; text, a whole array and a struct field are
/// shared writes (row 1.9.102).
#[test]
fn reductions_into_text_arrays_and_fields_are_reported() {
    let program = r"
class Acc(Struct):
    total: f64


def run(v: InOut[Array[f64, 1]], acc: InOut[Acc], n: i64):
    s = 'a'
    for i in prange(n):
        s += 'b'
    for i in prange(n):
        v += 1.0
    for i in prange(n):
        acc.total += 1.0
";
    assert_eq!(
        check_one(program),
        r"error: iterations of this parallel loop all write `s`
 --> main.byn:8:9
  |
8 |         s += 'b'
  |         ^ not a reduction
 ::: main.byn:7:14
  |
7 |     for i in prange(n):
  |              --------- iterations run in parallel
  = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
  = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `v`
  --> main.byn:10:9
   |
10 |         v += 1.0
   |         ^ not a reduction
  ::: main.byn:9:14
   |
 9 |     for i in prange(n):
   |              --------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop

error: iterations of this parallel loop all write `acc.total`
  --> main.byn:12:9
   |
12 |         acc.total += 1.0
   |         ^^^^^^^^^ not a reduction
  ::: main.byn:11:14
   |
11 |     for i in prange(n):
   |              --------- iterations run in parallel
   = note: a shared variable is written in a parallel loop only as a reduction: `x += e`, `x -= e`, `x *= e`, `x = min(x, e)` or `x = max(x, e)`
   = note: to keep a value for one iteration, assign a new variable inside the loop"
    );
}

/// An accumulated array is added at one position at a time; a list of positions may repeat one
/// (row 1.9.103).
#[test]
fn adding_at_a_list_of_positions_is_reported() {
    let program = r"
def run(f: InOut[Array[f64, 1]], n: i64):
    for i in prange(n, accumulate=f):
        f[[0, 1]] += 1.0
";
    assert_eq!(
        check_one(program),
        r"error: `f` is listed in `accumulate=`; adding at a list of positions is not built yet
 --> main.byn:3:9
  |
3 |         f[[0, 1]] += 1.0
  |         ^^^^^^^^^ positions chosen by a list or an array
  = note: add at each position in a loop: `for j in positions: f[j] += x`"
    );
}

/// Every way a body can assign its loop variable, in a parallel and in a vector loop
/// (row 1.9.104).
#[test]
fn assigning_the_loop_variable_is_reported() {
    let program = r"
def run(v: InOut[Array[f64, 1]], n: i64):
    for i in prange(n):
        i = 0
    for i in prange(n):
        for i in range(3):
            pass
    for i in prange(n):
        i, j = 1, 2
    for i in prange(n):
        match n:
            case i:
                pass
    for i in prange(n):
        i += 1
    for i in simd(range(n)):
        i = 0
";
    assert_eq!(
        check_one(program),
        r"error: `i` is this parallel loop's variable and cannot be assigned in its body
 --> main.byn:3:9
  |
3 |         i = 0
  |         ^ assigned here
 ::: main.byn:2:14
  |
2 |     for i in prange(n):
  |              --------- iterations run in parallel
  = note: each iteration writes only at its own `i`; use another name for this value

error: `i` is this parallel loop's variable and cannot be assigned in its body
 --> main.byn:5:13
  |
5 |         for i in range(3):
  |             ^ assigned here
 ::: main.byn:4:14
  |
4 |     for i in prange(n):
  |              --------- iterations run in parallel
  = note: each iteration writes only at its own `i`; use another name for this value

error: `i` is this parallel loop's variable and cannot be assigned in its body
 --> main.byn:8:9
  |
8 |         i, j = 1, 2
  |         ^ assigned here
 ::: main.byn:7:14
  |
7 |     for i in prange(n):
  |              --------- iterations run in parallel
  = note: each iteration writes only at its own `i`; use another name for this value

error: `i` is this parallel loop's variable and cannot be assigned in its body
  --> main.byn:11:18
   |
11 |             case i:
   |                  ^ assigned here
  ::: main.byn:9:14
   |
 9 |     for i in prange(n):
   |              --------- iterations run in parallel
   = note: each iteration writes only at its own `i`; use another name for this value

error: `i` is this parallel loop's variable and cannot be assigned in its body
  --> main.byn:14:9
   |
14 |         i += 1
   |         ^ assigned here
  ::: main.byn:13:14
   |
13 |     for i in prange(n):
   |              --------- iterations run in parallel
   = note: each iteration writes only at its own `i`; use another name for this value

error: `i` is this vector loop's variable and cannot be assigned in its body
  --> main.byn:16:9
   |
16 |         i = 0
   |         ^ assigned here
  ::: main.byn:15:14
   |
15 |     for i in simd(range(n)):
   |              -------------- iterations run several at a time
   = note: each iteration writes only at its own `i`; use another name for this value"
    );
}

/// The forms the stricter checks still allow: a number reduction, a write at the loop
/// variable's index, an accumulated add at a computed position, and a comprehension that names
/// its own `i`.
#[test]
fn parallel_loops_that_stay_legal_check_clean() {
    let program = r"
def run(v: InOut[Array[f64, 1]], f: InOut[Array[f64, 1]], n: i64) -> f64:
    total = 0.0
    for i in prange(n):
        total += v[i]
        v[i] = 2.0 * v[i]
    for i in prange(n, accumulate=f):
        f[i % 64] += 1.0
        squares = [i * i for i in range(3)]
    return total
";
    assert_eq!(check_one(program), "");
}
