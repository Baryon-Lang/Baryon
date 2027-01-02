//! `prange` loops built and run (decision 0018): the iterations spread over the runtime's
//! thread pool, arrays written at each iteration's own elements, and reductions combined in a
//! fixed order, so the result is the same on every run.

mod complex_sums;
mod quantities;
mod writes;

use super::examples::prints;
use super::{baryon_build, package, panic_report, program_command, stderr};

/// A `prange` over 100,000 iterations writes `ys[i]` and sums into `total`, and one with a
/// start, a step and `continue` multiplies into `product`. The float sum gives the same bits on
/// every run, whatever the thread count.
#[test]
fn prange_loops_build_and_run() {
    let program = "\
def scale(xs: Array[f64, 1], ys: InOut[Array[f64, 1]], factor: f64) -> f64:
    total = 0.0
    for i in prange(len(xs)):
        y = xs[i] * factor
        ys[i] = y
        total += y
    return total


def odd(n: i64) -> i64:
    product = 1
    for i in prange(1, n, 2):
        if i == 5:
            continue
        product *= i
    return product


def main():
    n = 100000
    xs: Array[f64, 1] = Array.zeros(n)
    for i in range(n):
        xs[i] = 1.0 / (i + 1)
    ys: Array[f64, 1] = Array.zeros(n)
    scaled = scale(xs, ys, 2.0)
    print(scaled, ys[0], ys[n - 1])
    print(odd(12), odd(0))
";
    let directory = package("prange", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let first = program_command(&program).output().unwrap();
    assert_eq!(stderr(&first), "");
    assert_eq!(
        String::from_utf8_lossy(&first.stdout),
        "24.180292259726855 2.0 2e-05\n2079 1\n"
    );
    for _ in 0..5 {
        let again = program_command(&program).output().unwrap();
        assert_eq!(again.stdout, first.stdout);
    }
}

/// A `prange` that sums or multiplies into a variable of a type parameter reduces as one of a
/// number type does, a copy per thread combined at the end (roadmap 1.9.443, issue #1201):
/// before, every thread added into the one variable at once, so the sum of 100,000 ones was
/// about 40,000 on four threads. The race shows on any machine with two cores or more, as
/// every CI runner has; five runs make a lucky pass unlikely.
#[test]
fn prange_reduces_into_a_type_parameter() {
    let program = "\
def total_of[T: Number](a: Array[T, 1], zero: T) -> T:
    total = zero
    for i in prange(len(a)):
        total += a[i]
    return total


def product_of[T: Number](a: Array[T, 1], one: T) -> T:
    p = one
    for i in prange(len(a)):
        p *= a[i]
    return p


def main():
    a = Array.zeros(100000)
    for i in range(100000):
        a[i] = 0.5
    b = Array.zeros(100000).astype(i64)
    for i in range(100000):
        b[i] = 1
    b[5] = 2
    print(total_of(a, 0.0), total_of(b, 0), product_of(b, 1))
";
    let directory = package("prange-type-parameter", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    for _ in 0..5 {
        let ran = program_command(&program).output().unwrap();
        assert_eq!(stderr(&ran), "");
        assert_eq!(String::from_utf8_lossy(&ran.stdout), "50000.0 100001 2\n");
    }
}

/// Arrays listed in `accumulate=` (decisions 0013 and 0024): a histogram whose iterations add
/// into any bin, and a pair loop that applies each pair's force to both atoms, `Fixed`
/// elements and single lanes included. The results match the serial loops and give the same
/// bits on every run.
#[test]
fn accumulated_arrays_build_and_run() {
    let program = "\
Vec3 = Fixed[f64, (3,)]


def histogram(bins: InOut[Array[i64, 1]], n: i64):
    for i in prange(n, accumulate=bins):
        bins[(i * 7919) % 10] += 1
        bins[0] -= 1


def pairs(positions: Array[Vec3, 1], forces: InOut[Array[Vec3, 1]], n: i64):
    for i in prange(n, accumulate=forces):
        for j in range(i + 1, n):
            force = (positions[i] - positions[j]) / float(j - i)
            forces[i] += force
            forces[j] -= force
            forces[j][2] += 0.5


def main():
    bins: Array[i64, 1] = Array.zeros(10)
    histogram(bins, 100000)
    print(bins[0], bins[1], bins[9])
    n = 2000
    positions = Array.zeros(n, dtype=Vec3)
    for k in range(n):
        positions[k][0] = float(k)
        positions[k][1] = 1.0 / float(k + 1)
    forces = Array.zeros(n, dtype=Vec3)
    pairs(positions, forces, n)
    print(forces[0][0], forces[0][1], forces[n - 1][1], forces[n - 1][2])
";
    let directory = package("accumulate", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let first = program_command(&program).output().unwrap();
    assert_eq!(stderr(&first), "");
    assert_eq!(
        String::from_utf8_lossy(&first.stdout),
        "-90000 10000 10000\n-1999.0 7.178368103610292 -0.004088934051805141 999.5\n"
    );
    for _ in 0..5 {
        let again = program_command(&program).output().unwrap();
        assert_eq!(again.stdout, first.stdout);
    }
}

/// Adds into accumulated arrays of 1-, 4- and 8-byte scalars that span several 4 KiB blocks
/// land in the right element: compiled code finds each scalar's block in the chunk's table by
/// its byte position (roadmap 1.14.3), so the scalar's size must scale the index. 7919 and 31
/// are coprime to the lengths, which divide 60,000, so every element gets the same count.
#[test]
fn accumulated_scalars_of_every_size_land_in_place() {
    let program = "\
def spread(small: InOut[Array[i8, 1]], middle: InOut[Array[f32, 1]], wide: InOut[Array[i64, 1]]):
    for i in prange(60000, accumulate=(small, middle, wide)):
        small[(i * 7919) % 5000] += 1
        middle[(i * 31) % 3000] += 0.5
        wide[(i * 7919) % 2000] += 3


def main():
    small: Array[i8, 1] = Array.zeros(5000, dtype=i8)
    middle: Array[f32, 1] = Array.zeros(3000, dtype=f32)
    wide: Array[i64, 1] = Array.zeros(2000, dtype=i64)
    spread(small, middle, wide)
    print(small[0], small[4095], small[4096], small[4999])
    print(middle[0], middle[1023], middle[1024], middle[2999])
    print(wide[0], wide[511], wide[512], wide[1999], wide.sum())
";
    prints(
        "accumulate-sizes",
        program,
        "12 12 12 12\n10.0 10.0 10.0 10.0\n90 90 90 90 180000\n",
    )
    .unwrap();
}

/// `accumulate=` of a struct field (decision 0024): the same pair loop as
/// `accumulated_arrays_build_and_run`, with positions and forces held in one struct, gives the
/// same bits as that loop on every run.
#[test]
fn accumulated_fields_build_and_run() {
    let program = "\
Vec3 = Fixed[f64, (3,)]


class Atoms(Struct):
    positions: Array[Vec3, 1]
    forces: Array[Vec3, 1]


def pairs(atoms: InOut[Atoms], n: i64):
    for i in prange(n, accumulate=atoms.forces):
        for j in range(i + 1, n):
            force = (atoms.positions[i] - atoms.positions[j]) / float(j - i)
            atoms.forces[i] += force
            atoms.forces[j] -= force
            atoms.forces[j][2] += 0.5


def main():
    n = 2000
    atoms = Atoms(Array.zeros(n, dtype=Vec3), Array.zeros(n, dtype=Vec3))
    for k in range(n):
        atoms.positions[k][0] = float(k)
        atoms.positions[k][1] = 1.0 / float(k + 1)
    pairs(atoms, n)
    print(atoms.forces[0][0], atoms.forces[0][1], atoms.forces[n - 1][1], atoms.forces[n - 1][2])
";
    let directory = package("accumulate_field", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let first = program_command(&program).output().unwrap();
    assert_eq!(stderr(&first), "");
    assert_eq!(
        String::from_utf8_lossy(&first.stdout),
        "-1999.0 7.178368103610292 -0.004088934051805141 999.5\n"
    );
    for _ in 0..5 {
        let again = program_command(&program).output().unwrap();
        assert_eq!(again.stdout, first.stdout);
    }
}

/// A number added into a `Fixed` element of an accumulated array adds into every lane
/// (roadmap 1.9.140): `v[0] += 1.0` on a vector, through a slice, and into a rank-2 `Fixed`
/// of integers. Lowering passed the number where the backend adds a whole element, which
/// wrote LLVM IR that clang refused.
#[test]
fn a_number_adds_into_every_lane_of_an_accumulated_element() {
    prints(
        "accumulate-broadcast",
        "\
Vec3 = Fixed[f64, (3,)]
Pair = Fixed[i64, (2, 2)]


def main():
    v: Array[Vec3, 1] = Array.zeros(2, dtype=Vec3)
    for i in prange(4, accumulate=v):
        v[0] += 1.0
        v[1] -= 0.5
    print(v[0][0], v[0][2], v[1][1])
    w: Array[Vec3, 1] = Array.zeros(3, dtype=Vec3)
    w_step = Array([Vec3(1.0, 0.0, 2.0), Vec3(0.0, 1.0, 0.0)])
    for j in prange(5, accumulate=w):
        w[0:2] += 2.0
    print(w[0][1], w[1][2], w[2][0])
    for j in prange(5, accumulate=w):
        w[1:3] -= w_step[0:2]
    print(w[0], w[1], w[2])
    p: Array[Pair, 1] = Array.zeros(1, dtype=Pair)
    for k in prange(3, accumulate=p):
        p[0] += 2
    print(p[0][0, 0], p[0][1, 1], p[0][0, 1])
",
        "4.0 4.0 -2.0\n10.0 10.0 0.0\n[10. 10. 10.] [ 5. 10.  0.] [ 0. -5.  0.]\n6 6 6\n",
    )
    .unwrap();
}

/// `sys.exit` reached through a call inside a `prange` body panics instead of writing out files
/// other iterations are still writing, which crashed the program before (roadmap 1.13.17). Each
/// of 64 iterations writes 400 KB to its own file, so writers are busy when iteration 3 exits.
#[test]
fn exit_inside_a_parallel_loop_panics() {
    let program = "\
import sys


def stop(i: int):
    if i == 3:
        sys.exit(0)


def main():
    for i in prange(64):
        try:
            out = open(f\"out{i}.txt\", \"w\")
            for k in range(20000):
                out.write(\"xxxxxxxxxxxxxxxxxxxx\")
        except OSError:
            pass
        stop(i)
";
    let directory = package("exit_in_prange", &[("main.byn", program)]).unwrap();
    let (output, executable) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{output:?}");
    for _ in 0..3 {
        let run = program_command(&executable)
            .current_dir(&directory)
            .output()
            .unwrap();
        assert_eq!(run.status.code(), Some(101));
        assert_eq!(
            panic_report(&run),
            "panic: `sys.exit` cannot end the program inside a parallel loop\n  --> main.byn:6:9\n"
        );
    }
}

/// A number variable bound inside a `prange` body is private to the iteration, so the body may
/// assign it again: `r = r * 2.0`, and `j = j + 1` walking a `while` loop. Lowering took any
/// such assignment for a write to a shared variable and stopped with "not built yet", which
/// kept a linked-list walk, as in the half-list Lennard-Jones kernel, out of `prange`.
#[test]
fn a_variable_bound_in_the_body_is_assigned_again() {
    prints(
        "prange-rebind",
        "\
def main():
    total = 0.0
    for i in prange(10):
        r = f64(i)
        r = r * 2.0
        j = 0
        while j < 3:
            total += r
            j = j + 1
    print(total)
",
        "270.0\n",
    )
    .unwrap();
}

/// Loops after the first that reuse its names (roadmap 1.9.976): the loop variable `i`, the
/// private `x` and the unpacked `p, q`. Lowering keyed each name by its first binding, in the
/// first loop, so the second loop's body never set its own `i` and was left unreachable: it
/// crashed in a debug build and did nothing in a release build. Assigning `x` again stopped
/// the build as a write to a shared variable. `y`, assigned again between loops but only read
/// inside them, stays shared.
#[test]
fn later_loops_reuse_the_names_of_earlier_ones() {
    prints(
        "prange-reuse",
        "\
def main():
    a: Array[i64, 1] = Array.zeros(2, dtype=i64)
    b: Array[i64, 1] = Array.zeros(2, dtype=i64)
    for i in prange(1, accumulate=a):
        a[0] += 2
    for i in prange(1, accumulate=b):
        b[0] += 3
    s = 0
    low = 100
    for i in prange(3):
        x = i * 2
        p, q = i, i + 1
        s += x + p * q
    for i in prange(4):
        x = i + 10
        p, q = i + 1, 2
        s += p * q
        low = min(low, x)
    y = 1
    for i in prange(2):
        s += y
    y = 5
    for i in prange(2):
        s += y
    print(a[0], b[0], s, low)
",
        "2 3 46 10\n",
    )
    .unwrap();
}

/// A `Callable` parameter called inside a `prange` body (roadmap 1.9.45): one received
/// function, and two parameters of one signature that received different functions, one also
/// copied into a local before the loop; and a local of `main` that holds a function. Each call in the outlined body is a direct call of the
/// function the instance received. Before, the build stopped on "values of type `Callable`".
#[test]
fn callables_are_called_inside_prange() {
    let program = "\
def square(x: f64) -> f64:
    return x * x


def cube(x: f64) -> f64:
    return x * x * x


def fill(f: Callable[[f64], f64], n: i64) -> Array[f64, 1]:
    out = Array.zeros(n)
    for i in prange(n):
        out[i] = f(float(i))
    return out


def both[T: Float](f: Callable[[T], T], g: Callable[[T], T], n: i64, one: T) -> T:
    h = g
    total = one - one
    for i in prange(n):
        total += f(one) + h(one) + g(one)
    return total


def main():
    print(fill(square, 4))
    print(both(square, cube, 4, 2.0))
    h = cube
    out = Array.zeros(3)
    for i in prange(3):
        out[i] = h(float(i))
    print(out)
";
    let directory = package("prange_callables", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "[0. 1. 4. 9.]\n80.0\n[0. 1. 8.]\n"
    );
}

/// A product of complex numbers in a `prange` loop is not built yet, and the error says so, where
/// it said the backend did not compile `complex128` values at all. A sum is (`complex_sums`).
#[test]
fn a_complex_reduction_names_what_is_not_built() {
    let program = "
def main():
    z = complex(1.0, 0.0)
    for i in prange(4):
        z *= complex(1.0, 2.0)
    print(z)
";
    let directory = package("parallel-complex", &[("main.byn", program)]).unwrap();
    let (built, _) = baryon_build(&directory).unwrap();
    assert!(!built.status.success());
    assert_eq!(
        stderr(&built),
        "\
error: the compiler cannot handle a `prange` reduction with `*=` on `complex128` yet
 --> main.byn:2:5
  |
2 | def main():
  |     ^^^^ the compiler cannot handle a `prange` reduction with `*=` on `complex128` yet

"
    );
}

/// Iterations that print to standard output and standard error, and loops with no iterations,
/// run clean, under Helgrind too when the nightly race check runs this test (roadmap 1.18.5,
/// issues #1406 and #1407): the race-check runtime used to show every `print` in a `prange`
/// body to Helgrind as a race inside the standard library, and to destroy the never-used locks
/// of an empty loop, which Valgrind's DRD reported.
#[test]
fn printing_and_empty_loops_run_clean() {
    let program = "\
import sys


def main():
    for i in prange(200):
        try:
            sys.stdout.write(f\"out {i}\\n\")
        except OSError:
            pass
        print(i, file=sys.stderr)
    for j in prange(0):
        print(\"never\", j)
    for k in prange(-3):
        print(\"never\", k)
";
    let directory = package("prange_print", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = program_command(&program).output().unwrap();
    assert!(run.status.success(), "{}", stderr(&run));
    // One `write` is one line, so standard output holds whole lines in some order. A `print`
    // writes its value and its line end separately, which other iterations' may split, so
    // standard error is checked by its digits alone.
    let mut lines: Vec<String> = String::from_utf8_lossy(&run.stdout)
        .lines()
        .map(str::to_owned)
        .collect();
    lines.sort_by_key(|line| line.rsplit(' ').next().and_then(|n| n.parse::<i64>().ok()));
    let expected: Vec<String> = (0..200).map(|i| format!("out {i}")).collect();
    assert_eq!(lines, expected);
    let digits = |text: String| {
        let mut digits: Vec<char> = text.chars().filter(char::is_ascii_digit).collect();
        digits.sort_unstable();
        digits
    };
    let printed: String = (0..200).map(|i| i.to_string()).collect();
    assert_eq!(digits(stderr(&run)), digits(printed));
}

/// The first long array of zeros may be made inside a loop, by several threads at once. The
/// nightly race check runs this too, and must find no race in it (issue #3198).
#[test]
fn a_loop_may_make_the_first_long_array_of_zeros() {
    let program = "\
def main():
    out: Array[f64, 1] = Array.zeros(8)
    for k in prange(8):
        long: Array[f64, 1] = Array.zeros(600007)
        long[k] = 1.0
        out[k] = long[k]
    print(out.sum())
";
    let directory = package("prange_zeros", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let run = program_command(&program).output().unwrap();
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(String::from_utf8_lossy(&run.stdout), "8.0\n");
}
