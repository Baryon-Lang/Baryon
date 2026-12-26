//! A program's own model that is linear in its parameters, fitted in one step, and the names of
//! fits and colour mappings that a program can read. The numbers are `AstroPy` 8.0.3's.

use super::examples::prints;
use std::io;

/// A struct that names `Linear1DModel` and has its six methods is fitted by `LinearLSQFitter`,
/// with a parameter held too, and with 3,000 points, which it gets a piece at a time. The outlier
/// clipper of a robust fit can be read back, and the two colour mappings give what each intensity
/// is multiplied by, below 0 and NaN included.
#[test]
fn a_program_s_own_linear_model_fits() -> io::Result<()> {
    prints(
        "astrobaryon-own-linear-model",
        "\
from astrobaryon.modeling.fitting import FittingWithOutlierRemoval, LinearLSQFitter
from astrobaryon.modeling.models import Linear1DModel, Parameter
from astrobaryon.stats import SigmaClip
from astrobaryon.visualization import AsinhMapping, LinearMapping
from linalg import LinAlgError
from math import nan


class Reciprocal(Struct, Linear1DModel):
    \"\"\"`level + slope / x`, linear in both of its parameters.\"\"\"

    level: Parameter
    slope: Parameter

    def __init__(self, level: f64 = 0.0, slope: f64 = 1.0):
        self.level = Parameter(\"level\", level)
        self.slope = Parameter(\"slope\", slope)

    def fit_parameters(self) -> list[Parameter]:
        return [
            Parameter(\"level\", self.level.value, self.level.fixed),
            Parameter(\"slope\", self.slope.value, self.slope.fixed),
        ]

    def with_parameters(self, values: Array[f64, 1]) -> Reciprocal:
        model = Reciprocal(values[0], values[1])
        model.level.fixed = self.level.fixed
        model.slope.fixed = self.slope.fixed
        return model

    def fit_evaluate(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 1]:
        return values[0] + values[1] / x

    def fit_derivatives(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 2] | None:
        out: Array[f64, 2] = Array.ones((2, len(x)))
        for k in range(len(x)):
            out[1, k] = 1.0 / x[k]
        return out

    def fit_domain(self, x: Array[f64, 1]) -> Raises[Reciprocal, ValueError]:
        return self.with_parameters(Array([self.level.value, self.slope.value]))

    def fit_mapped(self, x: Array[f64, 1]) -> Array[f64, 1]:
        return x.copy()


def main() -> Raises[None, ValueError | LinAlgError]:
    x = Array([1.0, 2.0, 4.0, 5.0, 8.0, 10.0])
    y = Array([5.1, 2.9, 2.1, 1.7, 1.6, 1.3])
    fitted = LinearLSQFitter()(Reciprocal(), x, y)
    print(f\"{fitted.level.value:.6f} {fitted.slope.value:.6f}\")
    held = Reciprocal(level=1.0)
    held.level.fixed = True
    fitted = LinearLSQFitter()(held, x, y)
    print(f\"{fitted.level.value:.6f} {fitted.slope.value:.6f}\")
    far = Array.arange(1.0, 3001.0)
    fitted = LinearLSQFitter()(Reciprocal(), far, 2.0 + 3.0 / far)
    print(f\"{fitted.level.value:.12f} {fitted.slope.value:.12f}\")
    robust = FittingWithOutlierRemoval(LinearLSQFitter(), SigmaClip(sigma=2.5), niter=5)
    print(robust.outlier_func.sigma, robust.niter)
    I: Array[f64, 2] = Array([[-1.0, 0.5, 20.0], [300.0, 0.0, nan]])
    print(LinearMapping(0.0, 200.0).map_intensity_to_uint8(I))
    print(AsinhMapping(0.0, 100.0, Q=8.0).map_intensity_to_uint8(I))
",
        "\
0.964653 4.097509
1.000000 4.041723
2.000000000000 3.000000000000
2.5 5
[[0.    1.275 1.275]
 [0.85  0.    1.275]]
[[0.         2.78360141 2.17349903]
 [0.44916502 0.                nan]]
",
    )
}
