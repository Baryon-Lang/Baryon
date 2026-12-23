//! `Final` constants computed from those of `math` (roadmap 1.7.80), built and run: `G: Final =
//! 4.0 * pi * pi` is a number wherever a program uses it, the same one the program would compute.
//! Every use but `print(G)` stopped the build before.

use super::examples::prints;
use std::io;

/// A program whose constants come from `math`, by both spellings, and are used in arithmetic, as
/// a default and through one another. Each is compared with the value the
/// running program computes from a variable.
const CONSTANTS: &str = r#"import math
from math import e, pi, sqrt

G: Final = 4.0 * pi * pi
TURN: Final = math.tau
HALF: Final[f32] = math.pi / 2
ROOT: Final = sqrt(2) * e
AREA: Final = pi * G
CUBE: Final = pi**3
FAR: Final = -math.inf
NONE: Final = math.nan


def scaled(x: float, by: float = G) -> float:
    return x * by


def main():
    p = pi
    two = 2.0
    print(G * two, G * two == 4.0 * p * p * two, scaled(0.5), G > 39.0)
    print(TURN - 2.0 * p, HALF, ROOT == math.sqrt(two) * math.e, AREA == p * G, CUBE == p**3)
    print(FAR, f"{G:.3f}", [G, ROOT], math.isnan(NONE))
"#;

/// The constants are the numbers the program itself computes, to the last bit.
#[test]
fn constants_of_math_are_numbers_in_every_use() -> io::Result<()> {
    prints(
        "constants-of-math",
        CONSTANTS,
        "78.95683520871486 True 19.739208802178716 True\n\
         0.0 1.5707964 True True True\n\
         -inf 39.478 [39.47841760435743, 3.844231028159117] True\n",
    )
}

/// The reference page's example prints what it says.
#[test]
fn the_reference_example_runs() -> io::Result<()> {
    let page = include_str!("../../../../docs/reference/types.md");
    let example = page
        .split("```python\n")
        .find(|block| block.starts_with("from math import pi, sqrt\n"))
        .and_then(|block| block.split("```").next())
        .unwrap_or_default();
    prints("constants-of-math-page", example, "11.857824421031035\n")
}
