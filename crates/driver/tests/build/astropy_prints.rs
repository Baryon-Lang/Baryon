//! What `print` shows of `AstroBaryon`'s models, parameters and `SigmaClip`, and of a FITS table's
//! columns, a header and a card (roadmap 4.2.19.11), against the text `AstroPy` 8.0.3 prints for
//! the same programs, recorded in `tests/fixtures/astropy_prints/` by its `record.py`. The programs
//! run under Valgrind on Linux.

use super::time_columns::run;
use std::io;

/// Every model of the library, with numbers short and long, and compounds joined by each operator,
/// with tables wider than 80 columns, print `AstroPy`'s text.
#[test]
fn models_print_as_astropy_prints_them() -> io::Result<()> {
    let program = include_str!("../fixtures/astropy_prints/models.byn");
    let (shown, _) = run("astropy-prints-models", program, &[], &[])?;
    assert_eq!(shown, include_str!("../fixtures/astropy_prints/models.txt"));
    Ok(())
}

/// Parameters with constraints, `SigmaClip`, and a table's columns, header and cards print
/// `AstroPy`'s text, and `{x!r}` its `repr`.
#[test]
fn settings_and_tables_print_as_astropy_prints_them() -> io::Result<()> {
    let program = include_str!("../fixtures/astropy_prints/values.byn");
    let (shown, _) = run("astropy-prints-values", program, &[], &[])?;
    assert_eq!(shown, include_str!("../fixtures/astropy_prints/values.txt"));
    Ok(())
}

/// A program's own model in a compound: `AstroPy` prints any class this way, by its name.
const OWN_MODEL: &str = r#"
from astrobaryon.modeling.models import CompoundModel1D, Const1D, Fittable1DModel, Parameter


class Ramp(Struct, Fittable1DModel):
    slope: Parameter

    def __init__(self, slope: f64 = 1.0):
        self.slope = Parameter("slope", slope)

    def fit_parameters(self) -> list[Parameter]:
        return [Parameter("slope", self.slope.value)]

    def with_parameters(self, values: Array[f64, 1]) -> Ramp:
        return Ramp(values[0])

    def fit_evaluate(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 1]:
        return x * values[0]

    def fit_derivatives(
        self, x: Array[f64, 1], values: Array[f64, 1]
    ) -> Array[f64, 2] | None:
        return None


def main():
    print(CompoundModel1D(Ramp(0.5)) + Const1D(2.0))
"#;

/// The compound shows the class's name and its parameters, though the class has no `__str__`.
#[test]
fn a_model_of_the_programs_own_prints_in_a_compound() -> io::Result<()> {
    let (shown, _) = run("astropy-prints-own", OWN_MODEL, &[], &[])?;
    assert_eq!(
        shown,
        "\
Model: CompoundModel
Inputs: ('x',)
Outputs: ('y',)
Model set size: 1
Expression: [0] + [1]
Components: \n    [0]: <Ramp(slope=0.5)>

    [1]: <Const1D(amplitude=2.)>
Parameters:
    slope_0 amplitude_1
    ------- -----------
        0.5         2.0
"
    );
    Ok(())
}
