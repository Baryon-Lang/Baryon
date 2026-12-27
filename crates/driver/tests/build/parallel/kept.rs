//! A `@cached_property` read in `prange` loops (decision 0125): the threads that read it first at
//! the same time may each compute the value, one is kept, and every thread sees it whole. Beside
//! the loops of the module above, so that the nightly race check runs it under Helgrind.

use super::super::{baryon_build, package, program_command, stderr};

/// A list, an array and a text read first inside a loop, by every thread at once, in a struct made
/// anew each time; one property that reads another and one that runs a loop of its own; and loops
/// that write to a field, each iteration of which drops what is kept.
const PROGRAM: &str = r#"from functools import cached_property


class Signal(Struct):
    samples: Array[f64, 1]
    name: str

    @cached_property
    def squares(self) -> Array[f64, 1]:
        out = Array.zeros(len(self.samples))
        for i in prange(len(out)):
            out[i] = self.samples[i] * self.samples[i]
        return out

    @cached_property
    def power(self) -> f64:
        return self.squares.sum()

    @cached_property
    def label(self) -> str:
        return f"{self.name} {len(self.samples)}"

    @cached_property
    def parts(self) -> list[str]:
        return [f"{self.label} {i}" for i in range(4)]


def read(signal: Signal, count: int) -> f64:
    out = Array.zeros(count)
    for i in prange(count):
        out[i] = signal.squares[i % 100] + signal.power + f64(len(signal.parts[i % 4]))
    return out.sum()


def main() -> None:
    for turn in range(20):
        signal = Signal(Array.linspace(0.0, 1.0, 100), f"s{turn}")
        first = read(signal, 400)
        for i in prange(100):
            signal.samples[i] = 2.0 * signal.samples[i]
        second = read(signal, 400)
        if turn % 10 == 0:
            print(f"{first:.6f} {second:.6f} {signal.parts[3]}")
"#;

/// The answers are the ones a plain property gives, on every run.
#[test]
fn a_kept_property_is_first_read_in_a_loop() {
    let directory = package("prange-kept", &[("main.byn", PROGRAM)]).unwrap();
    let (output, program) = baryon_build(&directory).unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    let ran = program_command(&program).output().unwrap();
    assert_eq!(stderr(&ran), "");
    assert_eq!(String::from_utf8_lossy(&ran.stdout), PRINTED);
}

/// What [`PROGRAM`] prints: the sums of the program with `@property` in place of each
/// `@cached_property`.
const PRINTED: &str = "\
16734.680135 57338.720539 s0 100 3
17134.680135 57738.720539 s10 100 3
";
