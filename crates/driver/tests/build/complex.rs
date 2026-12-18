//! Complex numbers built and run: literals, the operators, `complex(re, im)`, `real`, `imag`,
//! `conjugate()`, `abs`, `**` and `print`. Every `complex128` line is what CPython prints for
//! the same program; division by zero and zero to a negative power give `NumPy`'s IEEE results,
//! where Python raises; the `complex64` line is what `NumPy` prints for `numpy.complex64`.

use super::{baryon_build, package, stderr};
use std::process::Command;

/// One program, every operation, compared with Python's and `NumPy`'s output.
#[test]
fn complex_numbers_build_and_run_as_python_computes_them() {
    let program = "\
class Wave(Struct, Copy):
    amplitude: complex
    k: f64


def rotate(z: complex, t: f64) -> complex:
    return z * complex(0.0, t)


def main():
    z = 1.5 + 2j
    w = complex(3, -4)
    print(z, w, -2j, 2j, 0j, z.real, z.imag, abs(w))
    print(z + w, z - w, z * w, z / w, z == w, z != w, -z)
    print(z.conjugate(), z ** 2, z ** 0.5, w ** z, 1j ** 1j)
    print(2 * z, z / 2, 1 / z, 1.5 - z)
    u = z
    u += 1
    u *= 1j
    u **= 3
    wave = Wave(amplitude=1 - 1j, k=2.0)
    print(u, (z * wave.amplitude).real, rotate(z, 2.0), complex(1e300, 1e300) / complex(1e300, 1e300))
    print((1 + 1j) / 0, 1j / 0, 0j ** -1)
    a: complex64 = complex64(0.1, 0.2)
    print(a, a * a, abs(a), a.real, a ** 2)
";
    let directory = package("complex", &[("main.byn", program)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = Command::new(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(
        String::from_utf8_lossy(&ran.stdout),
        "\
(1.5+2j) (3-4j) (-0-2j) 2j 0j 1.5 2.0 5.0
(4.5-2j) (-1.5+6j) (12.5+0j) (-0.14+0.48j) False True (-1.5-2j)
(1.5-2j) (-1.75+6j) (1.4142135623730951+0.7071067811865476j) \
(-18.166068671965473+69.08356110951415j) (0.20787957635076193+0j)
(3+4j) (0.75+1j) (0.24-0.32j) -2j
(29.5+14.375j) 3.5 (-4+3j) (1+0j)
(inf+infj) (nan+infj) (nan+nanj)
(0.1+0.2j) (-0.030000001+0.040000003j) 0.2236068 0.1 (-0.030000001+0.040000003j)
"
    );
}

/// Complex numbers in f-strings: the empty specification as `print` writes them, a type letter
/// on each part without parentheses, a width on the whole, `#` keeping every point, and the reference's worked example.
/// Every line is what CPython writes for the same f-strings.
#[test]
fn complex_numbers_format_in_f_strings_as_python_does() {
    let program = "\
def impedance(resistance: f64, reactance: f64) -> str:
    z = complex(resistance, reactance)
    return f\"Z = {z:.1f} ohm, |Z| = {abs(z):.2f}\"


def main():
    z = complex(1.0, -2.5)
    w = complex64(complex(0.1, 0.2))
    print(f\"{z} {z:.2f} [{z:>14}] {2j} {w} {z:+.3e} {z:#} {z:#.0f}\")
    print(impedance(3.0, -4.0))
";
    super::examples::prints(
        "complex-format",
        program,
        "(1-2.5j) 1.00-2.50j [      (1-2.5j)] 2j (0.1+0.2j) +1.000e+00-2.500e+00j (1.-2.5j) 1.-2.j\nZ = 3.0-4.0j ohm, |Z| = 5.00\n",
    )
    .unwrap();
}

/// `complex(...)` assigned to a number its parts read swaps or mixes the parts as Python does
/// (roadmap 1.9.168, issue #837): the real part was stored before the imaginary part read it.
/// Through a variable, a field, a list element, an array element and a `complex64`.
#[test]
fn complex_parts_that_read_the_target_give_pythons_value() {
    let program = "\
class Wave(Struct):
    z: complex128


def main():
    z = complex(1.0, 2.0)
    z = complex(z.imag, z.real)
    w = complex(1.0, 2.0)
    w = complex(w.imag + w.real, w.real - w.imag)
    print(z, w)
    wave = Wave(complex(5.0, 6.0))
    wave.z = complex(wave.z.imag, wave.z.real)
    items = [complex(3.0, 4.0)]
    items[0] = complex(items[0].imag, items[0].real)
    values = Array([complex(7.0, 8.0)])
    values[0] = complex(values[0].imag, values[0].real)
    print(wave.z, items[0], values[0])
    small = complex64(complex(1.5, 2.5))
    small = complex64(complex(small.imag, small.real))
    print(small)
";
    super::examples::prints(
        "complex-parts",
        program,
        "(2+1j) (3-1j)\n(6+5j) (4+3j) (8+7j)\n(2.5+1.5j)\n",
    )
    .unwrap();
}

/// `complex(...)` and `round(...)` with keywords put each in its parameter's place and compute
/// them in the order written (roadmap 1.9.1156, Neon's issue #1577): `complex(imag=2.0,
/// real=1.0)` is `1+2j`, where before it was `2+1j`, and `complex(imag=f(4.0), real=f(5.0))`
/// calls `f(4.0)` first, as Python does.
#[test]
fn keyword_arguments_of_complex_and_round_take_their_places() {
    let program = "\
def f(x: f64) -> f64:
    print(\"f\", x)
    return x


def g(n: int) -> int:
    print(\"g\", n)
    return n


def main():
    z = complex(imag=2.0, real=1.0)
    print(z.real, z.imag)
    w = complex(1.5, imag=f(3.0))
    print(w.real, w.imag)
    v = complex(imag=f(4.0), real=f(5.0))
    print(v.real, v.imag)
    print(round(ndigits=g(1), number=f(2.345)))
    print(round(2.345, ndigits=2))
";
    super::examples::prints(
        "complex-keywords",
        program,
        "1.0 2.0\nf 3.0\n1.5 3.0\nf 4.0\nf 5.0\n5.0 4.0\ng 1\nf 2.345\n2.3\n2.35\n",
    )
    .unwrap();
}

/// An `f32` in an f-string with no presentation letter, and each part of a `complex64`, places
/// its digits as `print` does, in exponent form below `1e-4` and from `1e6` up (roadmap
/// 1.9.477, issue #1631). Before, both took the `f64` rule, and `f"{f32(2147483648.0)}"` wrote
/// `2147483600.0`, with digits the value does not hold.
#[test]
fn an_f32_in_an_f_string_places_its_digits_as_print_does() {
    let program = "\
def main():
    big = f32(2147483648.0)
    small = f32(0.0001)
    print(big, small)
    print(f\"{big} {small} {-big}|{big:>14}|{small:<8}|{big:+}\")
    print(f\"{f32(1000000.0)} {f32(999999.0)} {f32(0.5)}\")
    z = complex64(big, small)
    print(z, f\"{z}\", complex64(1.0, 2.0), f\"{complex64(0.1, 0.2)}\")
";
    super::examples::prints(
        "f32-f-strings",
        program,
        "2.1474836e+09 1e-04\n\
         2.1474836e+09 1e-04 -2.1474836e+09| 2.1474836e+09|1e-04   |+2.1474836e+09\n\
         1e+06 999999.0 0.5\n\
         (2.1474836e+09+1e-04j) (2.1474836e+09+1e-04j) (1+2j) (0.1+0.2j)\n",
    )
    .unwrap();
}

/// A hexadecimal, octal or binary literal used as a complex number has its integer's value
/// (roadmap 1.9.474, issue #1628). Before, its text was read as a decimal float and failed, so
/// `z + 0x10` was `1j`.
#[test]
fn an_integer_literal_in_any_base_is_a_complex_number() {
    let program = "\
def main():
    z = 1j
    print(z + 0x10, z + 0o17, z + 0b101, z - 0x10, z + 1_000)
    w: complex = 0xff
    print(w, -0x10 + z)
";
    super::examples::prints(
        "complex-integer-bases",
        program,
        "(16+1j) (15+1j) (5+1j) (-16+1j) (1000+1j)\n(255+0j) (-16+1j)\n",
    )
    .unwrap();
}
