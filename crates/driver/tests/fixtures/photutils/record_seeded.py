"""Prints `seeded.txt`: what Photutils 3.1.1 gives for the calls of `seeded.byn`.

    python -I record_seeded.py > seeded.txt
"""

from photutils.datasets import (
    apply_poisson_noise, make_4gaussians_image, make_100gaussians_image, make_model_params,
    make_noise_image, make_random_models_table,
)


def image(name, values):
    """The mean of `values`, its corners and a pixel in the middle."""
    rows, columns = values.shape
    picked = (values[0, 0], values[0, -1], values[rows // 2, columns // 3], values[-1, -1])
    print(name, *(f"{value:.10f}" for value in (values.mean(), *picked)))


def table(name, params):
    """Every column of `params` but the ids, to the last bit."""
    for column in params.colnames[1:]:
        for k, value in enumerate(params[column]):
            print(name, column, k + 1, float(value))


image("four", make_4gaussians_image())
image("hundred", make_100gaussians_image())
image("gaussian", make_noise_image((60, 90), distribution="gaussian", mean=5.0, stddev=2.0, seed=123))
image("poisson", make_noise_image((60, 90), distribution="poisson", mean=5.0, seed=123))
image("counts", make_noise_image((60, 90), distribution="poisson", mean=250.0, seed=0))
image("applied", apply_poisson_noise(make_4gaussians_image(noise=False), seed=0))
ranges = {"flux": (100.0, 500.0), "x_fwhm": (1.0, 3.0), "theta": (0.0, 90.0)}
table("params", make_model_params((100, 100), 5, min_separation=3.0, border_size=(10, 10), seed=0,
                                  **ranges))
table("crowded", make_model_params((60, 80), 12, min_separation=11.0, seed=5))
table("together", make_model_params((60, 80), 6, min_separation=0.0, seed=6))
table("models", make_random_models_table(
    4, {"amplitude": (500.0, 1000.0), "x_mean": (0.0, 500.0)}, seed=0))
