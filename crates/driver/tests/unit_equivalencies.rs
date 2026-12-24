//! Unit conversions through `AstroPy`'s equivalencies (decision 0094, roadmap 4.2.3.4): what
//! the checker accepts in `q.to(unit, equivalencies=e)` and `q.to_value(...)`, and what it says
//! where the call is written wrongly or its error is not handled. The rendered diagnostics are
//! compared in full. The conversions themselves run in `tests/build/astrobaryon_equivalencies.rs`.
//!
//! These tests live in the driver because they need several implementations, and only an
//! application crate may depend on more than one (decision 0001).

use driver::Session;

/// Checks `text` as the `main.byn` of a package, with the standard library, and returns every
/// diagnostic, rendered and joined by blank lines. An empty string means the package is clean.
fn check(text: &str) -> String {
    let text = text.strip_prefix('\n').unwrap_or(text);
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

/// Any target unit compiles with `equivalencies=`, from one value or an array, with one
/// equivalency or a sum, in a function whose `Raises` lists `UnitConversionError`.
#[test]
fn conversions_between_kinds_compile() {
    let program = r"
from astrobaryon import units as u


def main() -> Raises[None, u.UnitConversionError]:
    wavelength = 500.0 * u.nm
    frequency: Quantity[u.THz] = wavelength.to(u.THz, equivalencies=u.spectral())
    energy: f64 = wavelength.to_value(u.eV, equivalencies=u.spectral() + u.parallax())
    many = Array([400.0, 500.0]) * u.nm
    speeds = many.to(u.km / u.s, equivalencies=u.doppler_radio(6562.8 * u.AA))
    print(frequency, energy, speeds.value[0])
";
    assert_eq!(check(program), "");
}

/// The call can fail, so its error must be handled; the unit, the equivalencies and the
/// quantity's numbers are checked, which must be `f64`: the library converts no others (issue
/// #1770).
#[test]
fn wrong_conversions_are_reported() {
    let program = r"
from astrobaryon import units as u


def main():
    wavelength = 500.0 * u.nm
    print(wavelength.to(u.THz, equivalencies=u.spectral()))
    print(wavelength.to(3.0, equivalencies=u.spectral()))
    print(wavelength.to_value(u.THz, equivalencies=2.0))
    grid = Array([[1.0, 2.0]]) * u.nm
    print(grid.to(u.THz, equivalencies=u.spectral()))


def single(q: Quantity[Array[f32, 1], u.nm]) -> Raises[Array[f32, 1], u.UnitConversionError]:
    return q.to_value(u.THz, equivalencies=u.spectral())
";
    assert_eq!(
        check(program),
        "error: `wavelength.to` can fail with `UnitConversionError`, which is not handled here
 --> main.byn:6:11
  |
6 |     print(wavelength.to(u.THz, equivalencies=u.spectral()))
  |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ can fail with `UnitConversionError`
  = note: import `UnitConversionError` from the module that raises it, then catch it with `try:` and `except UnitConversionError:`, or let it pass on by declaring `-> Raises[None, UnitConversionError]`

error: `to` takes the unit to convert to
 --> main.byn:7:25
  |
7 |     print(wavelength.to(3.0, equivalencies=u.spectral()))
  |                         ^^^ not one unit
  = note: for example `frequency.to(u.nm, equivalencies=u.spectral())`

error: `equivalencies=` takes the `Equivalencies` that `u.spectral()` and its kin give, not `f64`
 --> main.byn:8:52
  |
8 |     print(wavelength.to_value(u.THz, equivalencies=2.0))
  |                                                    ^^^ not equivalencies

error: `to` with `equivalencies=` converts a quantity of one `f64` or of an `Array[f64, 1]`, not of `Array[f64, 2]`
  --> main.byn:10:11
   |
10 |     print(grid.to(u.THz, equivalencies=u.spectral()))
   |           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet

error: `to_value` with `equivalencies=` converts a quantity of one `f64` or of an `Array[f64, 1]`, not of `Array[f32, 1]`
  --> main.byn:14:12
   |
14 |     return q.to_value(u.THz, equivalencies=u.spectral())
   |            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ not built yet"
    );
}
