"""Writes `moves.txt`: small pictures of noise moved by a plain NumPy program, one new pixel at a
time, written from the published formulas that `docs/reference/images-transforms.md` names.

It shares nothing with `images.transforms`: it inverts the matrix with NumPy, takes the scale along
each old axis from differences between neighbouring places, and weighs every pixel of the old
picture, near and far.
"""

import numpy as np

HEIGHT, WIDTH = 13, 17
KERNELS = ["NEAREST", "LINEAR", "CUBIC", "MITCHELL", "LANCZOS"]
CLAMPS = ["NONE", "BELOW", "BOTH"]


def noise():
    """The old picture, 0 to 65535, by the generator `moves.byn` uses too."""
    pixels = np.zeros((HEIGHT, WIDTH))
    state = 1
    for row in range(HEIGHT):
        for column in range(WIDTH):
            state = (state * 1103515245 + 12345) & 0x7FFFFFFF
            pixels[row, column] = state >> 15
    return pixels


def curve(kernel, x):
    """How much a pixel at distance `x` counts."""
    x = np.abs(x)
    if kernel == "LINEAR":
        return np.where(x < 1, 1 - x, 0)
    if kernel == "LANCZOS":
        return np.where(x < 3, np.sinc(x) * np.sinc(x / 3), 0)
    if kernel == "CUBIC":
        b, c = 0, 1 / 2
    else:
        b, c = 1 / 3, 1 / 3
    near = (12 - 9 * b - 6 * c) * x**3 + (-18 + 12 * b + 6 * c) * x**2 + 6 - 2 * b
    far = (-b - 6 * c) * x**3 + (6 * b + 30 * c) * x**2 + (-12 * b - 48 * c) * x + 8 * b + 24 * c
    return np.where(x < 1, near, np.where(x < 2, far, 0)) / 6


def place(back, x, y):
    """The old place of the new place (`x`, `y`), and the third number of the matrix."""
    across, down, depth = back @ [x, y, 1]
    return np.array([across / depth, down / depth]), depth


def moved(pixels, matrix, height, width, kernel, clamp, fill, flux):
    """`pixels` moved by `matrix`."""
    back = np.linalg.inv(matrix)
    out = np.full((height, width), fill)
    step = 1e-5
    for row in range(height):
        for column in range(width):
            (x, y), depth = place(back, column, row)
            if depth <= 0 or not (-0.5 <= x < WIDTH - 0.5 and -0.5 <= y < HEIGHT - 0.5):
                continue
            right = place(back, column + step, row)[0] - place(back, column - step, row)[0]
            below = place(back, column, row + step)[0] - place(back, column, row - step)[0]
            right, below = right / (2 * step), below / (2 * step)
            wide, tall = np.hypot(right, below)
            wide = wide if wide > 1 + 1e-7 else 1
            tall = tall if tall > 1 + 1e-7 else 1
            if kernel == "NEAREST":
                value = pixels[int(np.floor(y + 0.5)), int(np.floor(x + 0.5))]
            else:
                across = curve(kernel, (np.arange(WIDTH) - x) / wide)
                down = curve(kernel, (np.arange(HEIGHT) - y) / tall)
                weights = np.outer(down / down.sum(), across / across.sum())
                there = np.isfinite(pixels)
                share = weights[there].sum()
                value = np.nan
                if share >= 0.5:
                    value = (weights[there] * pixels[there]).sum() / share
                    reach = 3 if kernel == "LANCZOS" else 1 if kernel == "LINEAR" else 2
                    read = there & np.outer(
                        np.abs(np.arange(HEIGHT) - y) < reach * tall,
                        np.abs(np.arange(WIDTH) - x) < reach * wide,
                    )
                    if clamp != "NONE":
                        value = max(value, pixels[read].min())
                    if clamp == "BOTH":
                        value = min(value, pixels[read].max())
            if flux:
                value *= abs(right[0] * below[1] - right[1] * below[0])
            out[row, column] = value
    return out


def about(a, b, c, d, x, y, shift=(0.0, 0.0)):
    """The matrix that takes a step (u, v) from (x, y) to (a u + b v, c u + d v), then shifts."""
    return np.array(
        [[a, b, x - a * x - b * y + shift[0]], [c, d, y - c * x - d * y + shift[1]], [0, 0, 1]]
    )


def main():
    """Records every case."""
    turn = np.radians(33.7)
    cos, sin = np.cos(turn), np.sin(turn)
    moves = {
        "shift": (about(1, 0, 0, 1, 0, 0, (0.37, -1.21)), 13, 17),
        "whole-shift": (about(1, 0, 0, 1, 0, 0, (2.0, 1.0)), 6, 7),
        "turn": (about(cos, sin, -sin, cos, 8.1, 5.9), 13, 17),
        "smaller": (about(0.31, 0, 0, 0.43, -0.5, -0.5), 6, 6),
        "larger": (about(1.83, 0, 0, 2.21, 3.3, 4.1), 9, 9),
        "mirrored": (about(-1.13, 0, 0, 0.97, 8.2, 6.3), 7, 9),
        "sheared": (about(1, 0.41, -0.23, 1, 8, 6), 9, 9),
        "turned-smaller": (about(0.4 * cos, 0.4 * sin, -0.4 * sin, 0.4 * cos, 4.1, 3.7), 8, 9),
        "perspective": (
            np.array([[0.9, 0.12, 0.7], [0.08, 1.1, -0.6], [0.021, -0.013, 1.0]]), 9, 9
        ),
        "steep": (np.array([[0.7, 0.05, 1.2], [0.11, 0.8, 0.4], [-0.041, 0.075, 1.0]]), 9, 9),
    }
    lines = []
    for name, (matrix, height, width) in moves.items():
        for kernel in KERNELS:
            for option in range(4):
                clamp = CLAMPS[option % 3]
                holes, flux = option == 3, option == 2
                pixels = noise()
                if holes:
                    pixels[4:6, 5:8] = np.nan
                    pixels[9, 11] = np.inf
                fill = -7.0 if option == 1 else np.nan
                out = moved(pixels, matrix, height, width, kernel, clamp, fill, flux)
                case = f"{name}-{kernel}-{option}"
                head = [case, kernel, clamp, holes, flux, fill, height, width]
                numbers = " ".join("%.17g" % v for v in matrix.ravel())
                found = " ".join("%.12g" % v for v in out[::2, ::2].ravel())
                lines.append(" ".join(map(str, head)) + " " + numbers + " " + found)
    with open("moves.txt", "w") as file:
        file.write("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
