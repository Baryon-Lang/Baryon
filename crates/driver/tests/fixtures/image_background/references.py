"""Writes `expected.txt`: what AstroPy, SciPy and NumPy make of the frame of `main.byn`.

    python3 references.py > expected.txt"""

import numpy as np
from astropy.modeling import fitting, models
from astropy.stats import mad_std, sigma_clip
from scipy.interpolate import RBFInterpolator


def frame(height, width):
    """The frame of `main.byn`."""
    out = np.zeros((height, width))
    seed = 7
    for row in range(height):
        for column in range(width):
            noise = 0
            for _ in range(4):
                seed = (seed * 1103515245 + 12345) % 2147483648
                noise += seed // 65536 % 1024
            x = column / width
            y = row / height
            out[row, column] = 400.0 + 90.0 * x - 40.0 * y * y + 30.0 * x * y + noise / 128.0
            away = (x - 0.6) ** 2 + (y - 0.4) ** 2
            if away < 0.02:
                out[row, column] += 1500.0 * (0.02 - away)
            if row < 20 and column < 25:
                out[row, column] = np.nan
    for _ in range(60):
        seed = (seed * 1103515245 + 12345) % 2147483648
        top = seed // 65536 % (height - 4)
        seed = (seed * 1103515245 + 12345) % 2147483648
        left = seed // 65536 % (width - 4)
        out[top : top + 4, left : left + 4] += 900.0
    return out


def sample(part):
    """The sky in a box of pixels."""
    values = part[np.isfinite(part)]
    if 2 * len(values) < part.size or len(values) == 0:
        return np.nan
    return np.median(sigma_clip(values, 3.0, maxiters=None, stdfunc="mad_std", masked=False))


def surface(image, degree, box, lower=3.0, upper=2.0):
    """The samples used and the surface of a polynomial."""
    height, width = image.shape
    rows, columns = height // box, width // box
    x, y, z = [], [], []
    for row in range(rows):
        for column in range(columns):
            top, bottom = row * height // rows, (row + 1) * height // rows
            left, right = column * width // columns, (column + 1) * width // columns
            x.append((left + right - 1) / 2)
            y.append((top + bottom - 1) / 2)
            z.append(sample(image[top:bottom, left:right]))
    x, y, z = np.array(x), np.array(y), np.array(z)
    there = np.isfinite(z)
    fitter = fitting.FittingWithOutlierRemoval(
        fitting.LinearLSQFitter(), sigma_clip, niter=20,
        sigma_lower=lower, sigma_upper=upper, maxiters=1, cenfunc="median", stdfunc="mad_std",
    )
    across, along = 2 * x / (width - 1) - 1, 2 * y / (height - 1) - 1
    model, thrown = fitter(models.Polynomial2D(degree), across[there], along[there], z[there])
    used = np.zeros(len(z), bool)
    used[np.flatnonzero(there)[~thrown]] = True
    v, u = np.mgrid[:height, :width]
    return used, model(2 * u / (width - 1) - 1, 2 * v / (height - 1) - 1)


def main():
    """Prints what `main.byn` does."""
    image = frame(210, 330)
    for degree in range(5):
        for box in [16, 33]:
            used, sky = surface(image, degree, box)
            print(degree, box, used.sum(), np.flatnonzero(used).sum(), f"{sky.mean():.8f}", end=" ")
            print(f"{sky[0, 0]:.8f} {sky[100, 200]:.8f} {sky[209, 329]:.8f}")
    used, sky = surface(image, 2, 16, 1.5, 4.0)
    print(used.sum(), f"{sky.mean():.8f} {sky[0, 329]:.8f}")

    points = np.array([[30.0, 40], [300, 20], [160, 100], [20, 190], [310, 200]])
    values = []
    for x, y in points.astype(int):
        values.append(sample(image[max(y - 10, 0) : y + 11, max(x - 10, 0) : x + 11]))
    v, u = np.mgrid[:210, :330]
    for smoothing in [0.0, 0.1]:
        sheet = RBFInterpolator(points / 330, values, smoothing=smoothing)
        sky = sheet(np.stack([u.ravel(), v.ravel()], 1) / 330).reshape(210, 330)
        print(f"{values[0]:.8f} {values[4]:.8f} {sky.mean():.8f} {sky[0, 0]:.8f}", end=" ")
        print(f"{sky[100, 160]:.8f} {sky[209, 329]:.8f}")

    def look(channels, target, clip):
        """Black, the midtones and white, by bisection for the midtones."""
        middle = np.mean([np.nanmedian(c) for c in channels])
        spread = np.mean([mad_std(c, ignore_nan=True) for c in channels])
        low = max(middle - clip * spread, min(np.nanmin(c) for c in channels))
        high = max(np.nanmax(c) for c in channels)
        part, under, over = (middle - low) / (high - low), 0.0, 1.0
        for _ in range(200):
            half = (under + over) / 2
            under, over = (half, over) if curve(part, half) > target else (under, half)
        return low, half, high

    def curve(x, m):
        """The ratio of two linear functions through (0, 0), (m, 1/2) and (1, 1)."""
        # a x / (c x + 1): a = c + 1 from (1, 1), and 2 a m = c m + 1 from (m, 1/2).
        c = (1 - 2 * m) / m
        return (c + 1) * x / (c * x + 1)

    low, middle, high = look([image], 0.25, 2.8)
    print(f"{low:.8f} {middle:.10f} {high:.8f}")
    shown = np.nan_to_num(curve(np.clip((image - low) / (high - low), 0, 1), middle))
    print(f"{shown[0, 0]:.1f} {shown[50, 60]:.10f} {shown[209, 329]:.10f} {shown.mean():.10f}")
    low, middle, high = look([image, 2 * image, image + 30], 0.1, 1.5)
    print(f"{low:.8f} {middle:.10f} {high:.8f}")
    print("[[0.   0.   0.25 0.5  1.   1.  ]]")


main()
