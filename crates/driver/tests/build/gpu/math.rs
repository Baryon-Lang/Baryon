//! The functions of `math` that a loop on a GPU computes with the library's own code (decision
//! 0103), and the tables of constants that code looks up.

use super::prints;
use std::fmt::Write as _;
use std::io;

/// The arguments the runtime tests its correctly rounded functions on and the results MPFR gives
/// for them, each line `name argument result` as the bits of the floats: the special values and
/// the arguments whose result is hardest to round.
const VALUES: &str = include_str!("../../../../runtime/tests/fixtures/rounded/values.txt");

/// `value` as Baryon writes it.
fn literal(value: f64) -> String {
    if value.is_nan() {
        "math.nan".to_owned()
    } else if value.is_infinite() {
        format!("{}math.inf", if value < 0.0 { "-" } else { "" })
    } else {
        format!("{value:?}")
    }
}

/// `math.exp` and `math.sin` give MPFR's results in a loop on a GPU, to the bit and the sign of
/// zero.
#[test]
fn the_hardest_arguments_round_correctly_on_a_device() -> io::Result<()> {
    let mut main = "import gpu
import math
from gpu import DeviceError


def wrong(found: Array[f64, 1], wanted: Array[f64, 1]) -> int:
    count = 0
    for i in range(len(wanted)):
        a = found[i]
        b = wanted[i]
        both_nan = a != a and b != b
        if not both_nan and (a != b or math.copysign(1.0, a) != math.copysign(1.0, b)):
            count += 1
    return count


def main() -> Raises[None, DeviceError]:
"
    .to_owned();
    let mut expected = String::new();
    for function in ["exp", "sin"] {
        let mut lists = [Vec::new(), Vec::new()];
        for line in VALUES.lines() {
            let mut fields = line.split_whitespace();
            if fields.next() == Some(function) {
                for (list, field) in lists.iter_mut().zip(fields) {
                    let bits = u64::from_str_radix(field, 16).map_err(io::Error::other)?;
                    list.push(literal(f64::from_bits(bits)));
                }
            }
        }
        let [arguments, results] = lists;
        assert!(arguments.len() > 90 && arguments.len() == results.len());
        let _ = write!(
            main,
            "    x_{function} = gpu.to_device(Array([{}]))
    y_{function} = gpu.zeros_like(x_{function})
    for i in prange(len(x_{function})):
        y_{function}[i] = math.{function}(x_{function}[i])
    wanted_{function} = Array([{}])
    print(\"{function}\", len(x_{function}), wrong(y_{function}.to_host(), wanted_{function}))
",
            arguments.join(", "),
            results.join(", ")
        );
        let _ = writeln!(expected, "{function} {} 0", arguments.len());
    }
    prints("gpu-math-hardest", &main, &expected)
}

/// `math.exp` and `math.sin` give the processor's bits for arguments of every size, in a debug
/// build, where the library's whole numbers have to wrap without a panic.
#[test]
fn exponentials_and_sines_match_the_processor() -> io::Result<()> {
    prints(
        "gpu-math-random",
        r#"import gpu
import math
import random
from gpu import DeviceError


def compare(name: str, x: Array[f64, 1]) -> Raises[None, DeviceError]:
    n = len(x)
    d = gpu.to_device(x)
    e = gpu.zeros(n)
    s = gpu.zeros(n)
    for i in prange(n):
        e[i] = math.exp(d[i])
        s[i] = math.sin(d[i])
    found_e = e.to_host()
    found_s = s.to_host()
    wrong = 0
    for i in range(n):
        if found_e[i] != math.exp(x[i]) or found_s[i] != math.sin(x[i]):
            wrong += 1
    print(name, wrong)


def main() -> Raises[None, DeviceError]:
    n = 20_000
    g = random.Philox(3)
    x = Array.zeros(n)
    for i in range(n):
        x[i] = g.uniform() * 20.0 - 10.0
    compare("near", x)
    for i in range(n):
        x[i] = g.uniform() * 1500.0 - 760.0
    compare("the range of exp", x)
    for i in range(n):
        x[i] = 2.0 ** (g.uniform() * 2090.0 - 1070.0) * (g.uniform() - 0.5)
    compare("every size", x)
"#,
        "near 0\nthe range of exp 0\nevery size 0\n",
    )
}

/// A `Fixed` array of constants gives the same elements whether the kernel looks it up in device
/// memory, as it does a long one that is only read, or holds it in a variable, as it does one that
/// changes, is short or is passed on whole.
#[test]
fn arrays_of_constants_hold_their_elements() -> io::Result<()> {
    prints(
        "gpu-tables",
        r"import gpu
from gpu import DeviceError

Primes = Fixed[i32, (17,)]
Halves = Fixed[f32, (17,)]
Flags = Fixed[bool, (17,)]
Grid = Fixed[f64, (4, 5)]
Short = Fixed[int, (3,)]


def total(values: Primes) -> int:
    sum = 0
    for k in range(17):
        sum += int(values[k])
    return sum


def main() -> Raises[None, DeviceError]:
    n = 17
    d = gpu.zeros((n, 7))
    for i in prange(n):
        primes = Primes(-2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59)
        halves = Halves(0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5, 10.5, 11.5, 12.5, 13.5,
                        14.5, 15.5, -16.5)
        flags = Flags(True, False, False, True, True, True, False, False, False, True, False,
                      True, False, True, False, False, True)
        grid = Grid((0.0, 1.0, 2.0, 3.0, 4.0), (5.0, 6.0, 7.0, 8.0, 9.0),
                    (10.0, 11.0, 12.0, 13.0, 14.0), (15.0, 16.0, 17.0, 18.0, 19.0))
        changed = Primes(1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1)
        changed[i] = 100
        passed = Primes(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17)
        short = Short(7, 8, 9)
        d[i, 0] = f64(primes[i])
        d[i, 1] = f64(halves[n - 1 - i])
        d[i, 2] = 1.0 if flags[i] else 0.0
        d[i, 3] = grid[i % 4, i % 5]
        d[i, 4] = f64(total(changed))
        d[i, 5] = f64(total(passed) + int(passed[i]))
        d[i, 6] = f64(short[i % 3])
    host = d.to_host()
    for row in [0, 1, 4, 16]:
        print(host[row, :])
",
        "\
[ -2.  -16.5   1.    0.  116.  154.    7. ]
[  3.   15.5   0.    6.  116.  155.    8. ]
[ 11.   12.5   1.    4.  116.  158.    8. ]
[ 59.    0.5   1.    1.  116.  170.    8. ]
",
    )
}
