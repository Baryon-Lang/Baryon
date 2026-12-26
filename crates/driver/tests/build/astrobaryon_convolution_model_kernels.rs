//! `AstroBaryon`'s model kernels (roadmap 4.2.9.4), `Model1DKernel` and `Model2DKernel`, against
//! `AstroPy` 8.0.3, recorded in `tests/fixtures/astrobaryon_convolution/models.txt`, and on a
//! program's own models. Each kernel is its model's values, so it is `AstroPy`'s to the last bit
//! where the model's values are.

use super::astrobaryon_convolution_fft::{KERNEL_BOUNDS, printed};
use super::examples::prints;
use std::io;

/// `Model1DKernel` and `Model2DKernel` of ten of the library's models give `AstroPy`'s weights
/// and flags in 190 cases, each sampling mode and odd or even size, integrated pixels included
/// (roadmap 4.7.28), and `AstroPy`'s message for a mode it does not know.
#[test]
fn model_kernels_match_astropy() -> io::Result<()> {
    let program = include_str!("../fixtures/astrobaryon_convolution/model_kernels.byn");
    let models = printed(
        "astrobaryon-model-kernels",
        program,
        "models.txt",
        KERNEL_BOUNDS,
    )?;
    assert_eq!(models, "done\n");
    Ok(())
}

/// A program's own models, structs that name `Fittable1DModel` or `Fittable2DModel`, make
/// kernels as the library's do, and so does a polynomial, which `AstroPy`'s model kernels
/// refuse. The integral of the parabola 2 x² over the pixel about 1 is 2 + 1/6.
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
    whole = Model1DKernel(Parabola(2.0), 3, mode=\"integrate\")
    print(f\"{whole.array[0]:.12f} {whole.array[1]:.12f}\")
    print(f\"{Model2DKernel(Tilt(1.0), 3, 2, mode=\"integrate\").array[1, 2]:.12f}\")
",
        "2.0 0.0 2.0 False False\n1.0 1.0\n0.125\n-1.5 0.5 -0.5 1.5\n1.0 0.0 1.0\n\
2.166666666667 0.166666666667\n1.500000000000\n",
    )
}

/// The kernels with names of their own, integrated over each pixel, have the weights `AstroPy`
/// 8.0.3 gives, to the last bit but for the Airy disk's, whose Bessel function is Baryon's own.
/// (Roadmap 4.7.28.)
#[test]
fn integrated_kernels_match_astropy() -> io::Result<()> {
    prints(
        "astrobaryon-integrated-kernels",
        "\
from astrobaryon.convolution import (
    AiryDisk2DKernel, Gaussian1DKernel, Gaussian2DKernel, Moffat2DKernel, RickerWavelet1DKernel,
    Trapezoid1DKernel,
)
from photutils.segmentation import make_2dgaussian_kernel


def main() -> Raises[None, ValueError]:
    print(Gaussian1DKernel(1.3, mode=\"integrate\").array[3])
    print(Trapezoid1DKernel(3.0, mode=\"integrate\").array[0])
    print(RickerWavelet1DKernel(2.0, mode=\"integrate\").array[5])
    print(Gaussian2DKernel(1.0, mode=\"integrate\").array[4, 4])
    print(make_2dgaussian_kernel(2.5, 5, mode=\"integrate\").array[2, 1])
    print(Moffat2DKernel(2.0, 1.5, x_size=5, mode=\"integrate\").array[2, 3])
    airy = AiryDisk2DKernel(2.0, x_size=5, mode=\"integrate\")
    print(f\"{airy.array[2, 3]:.12f}\")
",
        "0.09704868929581717\n0.125\n-0.01933151219747056\n0.14663348915230193\n\
         0.0902709885719641\n0.0664750706760913\n0.119532561686\n",
    )
}

/// An image of enough samples to share among the cores has the values of the model at each pixel,
/// and the means that `Gaussian2DKernel`, which goes another way, normalizes (roadmap 4.2.9.14).
#[test]
fn a_shared_image_has_the_model_s_values() -> io::Result<()> {
    let program = r#"from astrobaryon.convolution import Gaussian2DKernel, KernelSizeError, Model2DKernel, discretize_model
from astrobaryon.modeling.models import Gaussian2D
from math import pi


def main() -> Raises[None, ValueError | KernelSizeError]:
    star = Gaussian2D(2.0, 3.25, -1.5, 9.0, 14.0, 0.4)
    image = discretize_model(star, (-60.0, 41.0), y_range=(-50.0, 90.0))
    wrong = 0
    for i in range(140):
        for j in range(101):
            wrong += 0 if image[i, j] == star(f64(j - 60), f64(i - 50)) else 1
    print(image.shape, wrong)

    height = 1.0 / (2.0 * pi * 3.0 * 4.0)
    round_star = Gaussian2D(height, 0.0, 0.0, 3.0, 4.0, 0.7)
    for mode in ["center", "linear_interp", "oversample"]:
        own = Model2DKernel(round_star, x_size=31, y_size=25, mode=mode).array
        named = Gaussian2DKernel(3.0, 4.0, 0.7, x_size=31, y_size=25, mode=mode).array
        print(mode, own.shape, abs(own / own.sum() - named).max() < 1e-17)
"#;
    prints(
        "astrobaryon-shared-samples",
        program,
        "(140, 101) 0\ncenter (25, 31) True\nlinear_interp (25, 31) True\n\
         oversample (25, 31) True\n",
    )
}
