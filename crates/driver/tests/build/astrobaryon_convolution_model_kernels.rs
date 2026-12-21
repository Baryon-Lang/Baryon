//! `AstroBaryon`'s model kernels (roadmap 4.2.9.4), `Model1DKernel` and `Model2DKernel`, against
//! `AstroPy` 8.0.3, recorded in `tests/fixtures/astrobaryon_convolution/models.txt`, and on a
//! program's own models. Each kernel is its model's values, so it is `AstroPy`'s to the last bit
//! where the model's values are.

use super::astrobaryon_convolution_fft::{kernel_bounds, printed};
use super::examples::prints;
use std::io;

/// `Model1DKernel` and `Model2DKernel` of ten of the library's models give `AstroPy`'s weights
/// and flags in 160 cases, each sampling mode and odd or even size, and `AstroPy`'s message for
/// a mode it does not know.
#[test]
fn model_kernels_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_convolution/model_kernels.byn");
    let models = printed(
        "astrobaryon-model-kernels",
        program,
        "models.txt",
        kernel_bounds(),
    )?;
    assert_eq!(models, "done\n");
    Ok(())
}

/// A program's own models, structs that name `Fittable1DModel` or `Fittable2DModel`, make
/// kernels as the library's do, and so does a polynomial, which `AstroPy`'s model kernels
/// refuse; `"integrate"` raises `ValueError`.
#[test]
fn a_program_s_own_model_makes_a_kernel() -> io::Result<()> {
    prints(
        "astrobaryon-own-model-kernel",
        "\
from astrobaryon.convolution import Model1DKernel, Model2DKernel
from astrobaryon.modeling.models import Fittable1DModel, Fittable2DModel, Parameter, Polynomial1D


class Parabola(Struct, Fittable1DModel):
    scale: Parameter

    def __init__(self, scale: f64):
        self.scale = Parameter(\"scale\", scale)

    def fit_parameters(self) -> list[Parameter]:
        return [Parameter(\"scale\", self.scale.value)]

    def with_parameters(self, values: Array[f64, 1]) -> Parabola:
        return Parabola(values[0])

    def fit_evaluate(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 1]:
        return values[0] * x * x

    def fit_derivatives(self, x: Array[f64, 1], values: Array[f64, 1]) -> Array[f64, 2] | None:
        return None


class Tilt(Struct, Fittable2DModel):
    slope: Parameter

    def __init__(self, slope: f64):
        self.slope = Parameter(\"slope\", slope)

    def fit_parameters(self) -> list[Parameter]:
        return [Parameter(\"slope\", self.slope.value)]

    def with_parameters(self, values: Array[f64, 1]) -> Tilt:
        return Tilt(values[0])

    def fit_evaluate(
        self, x: Array[f64, 1], y: Array[f64, 1], values: Array[f64, 1]
    ) -> Array[f64, 1]:
        return values[0] * x + y

    def fit_derivatives(
        self, x: Array[f64, 1], y: Array[f64, 1], values: Array[f64, 1]
    ) -> Array[f64, 2] | None:
        return None


def main() -> Raises[None, ValueError]:
    centre = Model1DKernel(Parabola(2.0), 3)
    print(centre.array[0], centre.array[1], centre.array[2], centre.is_bool, centre.separable)
    edges = Model1DKernel(Parabola(2.0), 2, mode=\"linear_interp\")
    print(edges.array[0], edges.array[1])
    spread = Model1DKernel(Parabola(2.0), 1, mode=\"oversample\", factor=2)
    print(spread.array[0])
    tilted = Model2DKernel(Tilt(1.0), 3, 2)
    print(tilted.array[0, 0], tilted.array[0, 2], tilted.array[1, 0], tilted.array[1, 2])
    square = Model1DKernel(Polynomial1D(2, None, (-1.0, 1.0), [0.0, 0.0, 1.0]), 3)
    print(square.array[0], square.array[1], square.array[2])
    try:
        Model1DKernel(Parabola(2.0), 3, mode=\"integrate\")
    except ValueError as error:
        print(error.message)
",
        "2.0 0.0 2.0 False False\n1.0 1.0\n0.125\n-1.5 0.5 -0.5 1.5\n1.0 0.0 1.0\n\
mode='integrate' is not provided yet; 'oversample' with a large factor is close\n",
    )
}
