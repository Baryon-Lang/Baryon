//! Loops of `math.exp`, logarithms, `math.sin`, `math.cos`, arcsines, arctangents, hypotenuses and
//! powers, which a release build computes eight iterations of at once (roadmap 1.13.26, 1.13.28,
//! 1.13.42, 1.13.44 and 4.7.48): no result may show it.

use super::{BARYON, build_runtime, package, panic_report, stderr};
use std::io;
use std::process::{Command, Output};

/// Loops of every length to 20 and of a few thousand, over ordinary arguments and the ones the
/// fast steps leave to the function of one number, in every lane; sums, whose order must not
/// change; and a sine and a cosine of one angle. Each array is printed as an exact checksum of
/// its values and their order.
const PROGRAM: &str = "\
import math


def mixed(values: Array[f64, 1]) -> f64:
    total = 0.0
    for i in range(len(values)):
        total = total * 0.75 + values[i]
    return total


def arguments(n: int) -> Array[f64, 1]:
    rare = Array([0.0, -0.0, 1.0e-300, 1.0e-9, 70000.0, -1.0e22, 706.9, -745.2, -720.5])
    x = Array.zeros(n, f64)
    for i in range(n):
        x[i] = (f64(i) * 0.6180339887498949) % 1.0 * 40.0 - 20.0
        if i % 11 == 10:
            x[i] = rare[(i // 11) % 9]
    return x


def show(n: int) -> None:
    x = arguments(n)
    out = Array.zeros(n, f64)
    for i in range(n):
        out[i] = 0.5 * math.exp(-0.5 * x[i])
    print(n, mixed(out))
    for i in range(n):
        out[i] = math.sin(x[i]) * 3.0
    print(mixed(out))
    for i in range(n):
        out[i] = math.cos(x[i] + 0.25)
    print(mixed(out))
    for i in range(n):
        out[i] = math.sin(x[i]) - 2.0 * math.cos(x[i])
    print(mixed(out))
    for i in range(n):
        out[i] = abs(x[i]) ** 0.23
    print(mixed(out))
    for i in range(n):
        out[i] = math.log(1.0 + abs(x[i])) - math.log2(abs(x[i]) + 0.001)
    print(mixed(out))
    for i in range(n):
        out[i] = max(-2.5 * math.log10(x[i]) + 25.0, -1000.0) if x[i] == x[i] else 0.0
    print(out)
    for i in range(n):
        out[i] = min(math.pow(x[i], 0.125 * x[n - 1 - i]), 1.0e9)
    print(out.sum())
    for i in range(n):
        out[i] = min(math.pow(abs(x[i]), 0.125 * x[n - 1 - i]), 1.0e9)
    print(mixed(out))
    for i in range(n):
        out[i] = 2.0 * math.asin(0.999 * math.cos(x[i])) - math.asin(x[i] / (1.0 + abs(x[i])))
    print(mixed(out))
    for i in range(n):
        out[i] = math.atan(x[i]) + 2.0 * math.atan2(x[i], x[n - 1 - i])
    print(mixed(out))
    for i in range(n):
        out[i] = math.atan2(-x[n - 1 - i], math.hypot(x[i], 0.5)) * 180.0 / math.pi
    print(mixed(out))
    for i in range(n):
        out[i] = min(math.hypot(x[i], x[n - 1 - i]), 1.0e9)
    print(mixed(out))
    total = 0.0
    for i in range(n):
        total += math.sin(x[i])
    largest = 0.0
    for i in range(n):
        if x[i] < 500.0 and x[i] > -500.0:
            largest = max(largest, math.exp(x[i]))
    print(total, largest)


def main() -> None:
    for n in range(20):
        show(n)
    show(4001)
    # Added in any other order, the large terms would swallow different small ones.
    total = 0.0
    for i in range(4000):
        size = 0.0
        if i % 4 == 0:
            size = 1.0e16
        elif i % 4 == 2:
            size = -1.0e16
        total += size + math.exp(0.0) * f64(i % 2)
    print(total)
";

/// Functions behind a test, in loops that skip none, some or all of their calls: an `if`, a
/// `continue`, `and`, a conditional expression, a `while` loop with two ways back, an early
/// `break`, a call after one that can raise, powers, arcsines, arctangents and
/// hypotenuses. Each prints what the debug build does.
const BEHIND_A_TEST: &str = "\
import math


def near(x: f64) -> Raises[f64, ValueError]:
    if x > 0.999:
        raise ValueError(\"too far\")
    return x


def show(x: Array[f64, 1], cutoff: f64) -> None:
    out = Array.zeros(len(x), f64)
    total = 0.0
    for i in range(len(x)):
        if x[i] < cutoff:
            total += math.exp(-x[i])
    for i in range(len(x)):
        if x[i] >= cutoff:
            continue
        out[i] = math.sin(x[i]) + math.cos(x[i])
    print(cutoff, total, out.sum())
    for i in range(len(x)):
        angle = 30.0 * x[i]
        if x[i] < cutoff:
            out[i] = 3.0 * math.cos(angle) - math.sin(angle)
            total += math.sin(angle) * math.cos(2.0 * angle)
        if x[i] < 0.5 * cutoff:
            out[i] += math.cos(angle)
    print(total, out.sum())
    count = 0
    for i in range(len(x)):
        if x[i] < cutoff and math.exp(-x[i]) > 0.7:
            count += 1
        if x[i] < 0.1 or math.sin(x[i]) < cutoff:
            count += 1
    for i in range(len(x)):
        out[i] = math.exp(x[i]) if x[i] < cutoff else math.cos(cutoff)
    print(count, out.sum())
    i = 0
    while i < len(x):
        i += 1
        if x[i - 1] >= cutoff:
            continue
        total += math.cos(x[i - 1])
    for i in range(len(x)):
        if x[i] > cutoff + 0.5:
            break
        total += math.sin(x[i])
    print(total)
    try:
        for i in range(len(x)):
            total += math.exp(-near(x[i] * cutoff))
    except ValueError as error:
        print(error)
    print(total)
    total = -0.0
    twice = 0.0
    left = 10.0
    for i in range(len(x)):
        if x[i] < cutoff:
            total += math.exp(-x[i])
            twice += x[i]
            if x[i] > 0.25:
                twice += math.exp(x[i])
                left -= 0.5
    print(total, twice, left)
    for i in range(len(x)):
        if x[i] < cutoff:
            total += x[i] ** 0.23 + math.log10(2.0 + abs(x[i]))
            out[i] = math.pow(x[i], -cutoff)
    print(total, out.sum())
    for i in range(len(x)):
        if x[i] < cutoff:
            total += math.atan(x[i]) + math.asin(x[i] / (1.0 + abs(x[i])))
            out[i] = math.atan2(x[i] - 1.0, cutoff) + math.hypot(x[i], cutoff)
    print(total, out.sum())


def main() -> None:
    x = Array.zeros(3001, f64)
    for i in range(len(x)):
        x[i] = (f64(i) * 0.6180339887498949) % 1.0
    for cutoff in [0.0, 0.02, 0.5, 1.0]:
        show(x, cutoff)
";

/// Functions in a loop that a test of the loop around it guards: each is called, and what it gives
/// added, many times in one pass of the outer loop. The numbers printed are `CPython`'s.
const LOOP_BEHIND_A_TEST: &str = "\
import math


def main() -> None:
    x = Array([1.0, -1.0, 0.05])
    total = 0.0
    for v in x:
        if v > 0.0:
            t = v
            while t > 0.01:
                total += math.exp(-t)
                t *= 0.5
    print(total)
    total = 0.0
    other = 0.0
    for i in range(len(x)):
        if x[i] > 0.0:
            for j in range(5):
                if j == 3:
                    continue
                total += math.exp(-x[i] * f64(j))
                other += math.cos(x[i])
            other += total
    print(total, other)
    total = 0.0
    for i in range(len(x)):
        if x[i] > 0.0:
            while True:
                total += math.sin(x[i])
                if total > 2.0 * f64(i + 1):
                    break
            total += math.exp(-x[i])
    print(total)
";

/// A sum in a loop behind a test adds every term, not the last of each pass of the outer loop.
#[test]
fn a_loop_behind_a_test_adds_every_term() -> io::Result<()> {
    let printed = printed("eight-lanes-inner", LOOP_BEHIND_A_TEST)?;
    assert_eq!(
        printed,
        "8.442967657858233\n5.196327958911445 12.874068587260659\n6.992209484148565\n"
    );
    Ok(())
}

/// Functions behind a test of one array that take elements of others: a vector, a row of a table, a
/// column the loop does not change, behind two tests, behind `and`, and after a write to the array
/// read. The last call reads past the end of the shorter array, on a pass whose test holds, and
/// before it the same length does no harm where no test holds.
const TWO_ARRAYS: &str = "\
import math


def taken(u: Array[f64, 1], x: InOut[Array[f64, 1]], table: Array[f64, 2], cutoff: f64) -> f64:
    total = -0.0
    for i in range(len(u)):
        if u[i] < cutoff:
            total += math.exp(-x[i])
    print(total)
    for i in range(len(u)):
        if u[i] < cutoff and x[i] > 0.25:
            total += math.sin(x[i]) * table[i, 1]
        if u[i] > 0.75:
            if x[i] < 0.5:
                total -= math.cos(table[i, 0])
    print(total)
    for i in range(len(u)):
        if u[i] >= cutoff:
            continue
        x[i] = 1.0 - x[i]
        total += math.exp(x[i])
    print(total)
    for i in range(table.shape[0]):
        for j in range(table.shape[1]):
            if table[i, j] < cutoff:
                total += math.exp(-x[j])
    return total


def main() -> None:
    u = Array.zeros(3001, f64)
    x = Array.zeros(3001, f64)
    table = Array.zeros((3001, 2), f64)
    for i in range(len(x)):
        u[i] = (f64(i) * 0.7548776662466927) % 1.0
        x[i] = (f64(i) * 0.6180339887498949) % 1.0
        table[i, 0] = 1.0 - x[i]
        table[i, 1] = 0.5 * u[i]
    x[17] = math.nan
    u[17] = 2.0
    for cutoff in [-1.0, 0.02, 0.5, 1.0]:
        print(cutoff, taken(u, x, table, cutoff))
    short = x[:3000].copy()
    print(taken(u, short, table, -1.0))
    print(taken(u, short, table, 1.0))
";

/// The debug build, which vectorizes nothing, and the release build print the same digits.
#[test]
fn loops_of_eight_give_the_bits_of_one_at_a_time() -> io::Result<()> {
    let printed = printed("eight-lanes", PROGRAM)?;
    assert!(printed.ends_with("\n1.0\n"), "{printed}");
    Ok(())
}

/// A call behind a test gives the same results in both builds, however many passes make it.
#[test]
fn calls_behind_a_test_give_the_same_results_in_both_builds() -> io::Result<()> {
    let printed = printed("eight-lanes-tests", BEHIND_A_TEST)?;
    assert!(printed.starts_with("0.0 0.0 0.0\n"), "{printed}");
    assert!(printed.contains("\n-0.0 0.0 10.0\n"), "{printed}");
    assert!(printed.contains("\ntoo far\n"), "{printed}");
    Ok(())
}

/// Elements of one array behind a test of another give the same results in both builds, and one
/// past the end of its array still stops the program, only where the test holds.
#[test]
fn elements_behind_a_test_of_another_array_give_the_same_results() -> io::Result<()> {
    let [debug, release] = outputs("eight-lanes-two-arrays", TWO_ARRAYS)?;
    assert_eq!(debug.stdout, release.stdout);
    let printed = String::from_utf8_lossy(&release.stdout);
    assert!(printed.starts_with("-0.0\n"), "{printed}");
    for output in [debug, release] {
        let report = panic_report(&output);
        assert!(
            report.starts_with("panic: index 3000 is out of range for dimension 0 of length 3000"),
            "{report}"
        );
    }
    Ok(())
}

/// Loops that take their mathematics through functions of the program: one that calls another, a
/// generic one, one with a branch, one that calls itself, one that can raise, one that holds a
/// loop, one that is called behind a test, and one passed in as an argument.
const HELPERS: &str = "\
import math


def bell(x: f64, center: f64, width: f64) -> f64:
    z = (x - center) / width
    return math.exp(-0.5 * z * z)


def bells(x: f64) -> f64:
    return bell(x, 1.0, 0.5) + 0.5 * bell(x, 2.0, 0.25)


def bent(x: f64, index: f64) -> f64:
    return (1.0 + x) ** index + math.log(2.0 + x * x)


def apart(x: f64, y: f64) -> f64:
    return math.atan2(math.hypot(x, 1.0), y)


def two[T: Float](x: T, scale: T) -> T:
    return math.exp(-x) * scale + math.sin(x)


def turned(x: f64, y: f64, angle: f64) -> f64:
    return x * math.cos(angle) - y * math.sin(angle)


def piece(x: f64) -> f64:
    if x > 1.2:
        return math.exp(-x)
    return x * x


def down(x: f64) -> f64:
    if x < 1.0:
        return x
    return math.exp(-x) + down(x - 1.0)


def root(x: f64) -> Raises[f64, ValueError]:
    if x > 2.99:
        raise ValueError(\"too far\")
    return math.exp(-x)


def series(x: f64) -> f64:
    total = 0.0
    for k in range(3):
        total += math.sin(f64(k) * x)
    return total


def apply(f: Callable[[f64], f64], x: Array[f64, 1]) -> f64:
    total = 0.0
    for i in range(len(x)):
        total += f(x[i]) + math.cos(x[i])
    return total


def show(x: Array[f64, 1]) -> None:
    out = Array.zeros(len(x), f64)
    total = 0.0
    for i in range(len(x)):
        out[i] = bell(x[i], 1.0, 0.5)
        total += bells(x[i]) + two(x[i], 0.5) + f64(two(f32(x[i]), 0.25))
    print(len(x), total, out.sum())
    for i in range(len(x)):
        out[i] = piece(x[i]) + down(x[i]) + series(x[i])
    print(out.sum())
    for i in range(len(x)):
        if x[i] < 1.0:
            total += bell(x[i], 1.0, 0.5)
            out[i] = math.exp(x[i])
    print(total, out.sum(), apply(piece, x), apply(down, x))
    for i in range(len(x)):
        out[i] = turned(x[i], 2.0, 0.5 * x[i])
        total += bent(x[i], -1.7) + apart(x[i], 0.5 - x[i])
    print(out.sum())
    try:
        for i in range(len(x)):
            total += root(x[i])
    except ValueError as error:
        print(error)
    print(total)


def main() -> None:
    for n in [0, 1, 7, 8, 9, 23, 1001]:
        x = Array.zeros(n, f64)
        for i in range(n):
            x[i] = 3.0 * ((f64(i) * 0.6180339887498949) % 1.0)
        show(x)
";

/// Mathematics in a function the loop calls gives the same results in both builds.
#[test]
fn helpers_give_the_same_results_in_both_builds() -> io::Result<()> {
    let printed = printed("eight-lanes-helpers", HELPERS)?;
    assert!(printed.starts_with("0 0.0 0.0\n"), "{printed}");
    assert!(printed.contains("\ntoo far\n"), "{printed}");
    Ok(())
}

/// A loop asks for eight iterations at once for the mathematics of a small function it calls
/// every time round, directly or through another, and for that of no other function.
#[test]
fn only_loops_of_plain_helpers_ask_for_eight_iterations() {
    let taken = "return math.exp(-x)";
    let once = "total += helper(x[i])";
    let cases = [
        (taken, once, true),
        ("return other(x) + 1.0", once, true),
        ("y = math.sin(x)\n    return y * math.exp(y)", once, true),
        ("return x * x + 1.0", once, false),
        ("return math.sin(x) + math.cos(x)", once, true),
        (
            "if x < 1.0:\n        return x\n    return math.exp(-x)",
            once,
            false,
        ),
        (
            "if x < 1.0:\n        return x\n    return math.exp(-x) * helper(x - 1.0)",
            once,
            false,
        ),
        ("return f64(math.exp(f32(x)))", once, false),
        ("print(x)\n    return math.exp(-x)", once, false),
        (taken, "total += helper(x[i]) if x[i] < 1.0 else 0.0", false),
        (taken, "total += helper(x[i]) / x[i]", true),
        (taken, "print(helper(x[i]))", false),
    ];
    for (body, call, shared) in cases {
        let program = format!(
            "import math\n\n\ndef other(x: f64) -> f64:\n    return math.exp(x)\n\n\n\
             def helper(x: f64) -> f64:\n    {body}\n\n\n\
             def main() -> None:\n    x = Array.zeros(9, f64)\n    total = 0.0\n    \
             for i in range(len(x)):\n        {call}\n    print(total)\n"
        );
        let mut session = driver::Session::new();
        session.add_file("main.byn", &program).unwrap();
        let module = session.compile(None, driver::Profile::Release).unwrap();
        assert_eq!(module.contains("vectorize.width"), shared, "{program}");
    }
}

/// What `program`, built as the package `name`, prints in a debug and in a release build, which
/// must be the same.
///
/// # Errors
///
/// When a file cannot be written or a program started.
fn printed(name: &str, program: &str) -> io::Result<String> {
    let [debug, release] = outputs(name, program)?.map(|ran| {
        assert!(ran.status.success(), "{}", stderr(&ran));
        String::from_utf8_lossy(&ran.stdout).into_owned()
    });
    assert_eq!(debug, release);
    Ok(debug)
}

/// What running `program`, built as the package `name`, gives in a debug and in a release build.
///
/// # Errors
///
/// When a file cannot be written or a program started.
fn outputs(name: &str, program: &str) -> io::Result<[Output; 2]> {
    build_runtime();
    let directory = package(name, &[("main.byn", program)])?;
    let run = |mode: &[&str], name: &str| {
        let executable = directory.join(name);
        let output = Command::new(BARYON)
            .arg("build")
            .args(mode)
            .arg(directory.join("package"))
            .arg(&executable)
            .output()?;
        assert!(output.status.success(), "{}", stderr(&output));
        Command::new(&executable).output()
    };
    Ok([run(&[], "debug")?, run(&["--release"], "release")?])
}
