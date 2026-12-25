"""Writes `analysis_fits.txt`: what `analysis_fits.byn` prints, made by scikit-image 0.26.0 with
the same calls on the same points. Run it from this directory with scikit-image installed.
"""

import numpy as np
from skimage.measure import CircleModel, LineModelND, ransac
from skimage.transform import probabilistic_hough_line


class Level:
    """One height for all points."""

    @classmethod
    def from_estimate(cls, data):
        """The mean height."""
        level = cls()
        level.height = data[:, 1].mean()
        return level

    def residuals(self, data):
        """How far each point is above it."""
        return data[:, 1] - self.height


def good_ones(good):
    """How many points are good, times 1000, and the sum of their places."""
    return 1000 * good.sum() + np.nonzero(good)[0].sum()


def pieces(found):
    """The ends of the pieces as Baryon prints them."""
    return [tuple(tuple(int(place) for place in end) for end in piece) for piece in found]


out = []
k = np.arange(60)
off = np.where(k % 4 == 1, (k * 53) % 41 - 20.0, ((k * 37) % 11 - 5) / 20)
data = np.stack([k / 2, 3 + 0.75 * k + off], axis=1)
line, good = ransac(data, LineModelND, 2, 1.0, max_trials=50, rng=0)
ends = line.predict_y(np.array([0.0, 30.0]))
out.append(f"line {good_ones(good)} {line.origin[0]:.9f} {ends[0]:.9f} {ends[1]:.9f}")
out.append(f"line_x {line.predict_x(np.array([10.0]))[0]:.9f}")
line, good = ransac(
    data, LineModelND, 3, 0.5, max_trials=100, stop_sample_num=20, stop_probability=0.9, rng=7
)
out.append(f"line_soon {good_ones(good)} {line.residuals(data).sum():.9f}")
first = data[:, 0] > 25
line, good = ransac(data, LineModelND, 2, 1.0, max_trials=1, rng=3, initial_inliers=first)
out.append(f"line_first {good_ones(good)} {line.residuals(data).sum():.9f}")
line = LineModelND.from_estimate(data)
out.append(f"line_all {line.residuals(data).sum():.9f}")

ring = CircleModel((12.0, -7.0), 9.0).predict_xy(np.linspace(0, 6, 40))
ring[::5, 0] += np.arange(0, 40, 5) - 11.0
circle, good = ransac(ring, CircleModel, 3, 0.1, max_trials=100, rng=4)
out.append(f"circle {good_ones(good)} {circle.center[0]:.9f} {circle.radius:.9f}")
circle = CircleModel.from_estimate(ring)
out.append(f"circle_all {circle.center[1]:.9f} {circle.residuals(ring).sum():.9f}")

level, good = ransac(data, Level, 2, 6.0, rng=1)
out.append(f"level {good_ones(good)} {level.height:.9f}")

mask = np.zeros((50, 70), bool)
for k in range(48):
    mask[k + 1, k + 9] = True
    mask[20, k + 3] = k % 9 != 0
    mask[(k * 29) % 50, (k * 41) % 70] = True
    mask[k, 60 - k // 3] = True
out.append(f"pieces {pieces(probabilistic_hough_line(mask, 10, 5, 3, rng=0))}")
out.append(f"long {pieces(probabilistic_hough_line(mask, 15, 30, 1, rng=11))}")
few = np.array([-0.8, -0.785, 0.0])
out.append(f"angles {pieces(probabilistic_hough_line(mask, 5, 10, 2, few, 5))}")
with open("analysis_fits.txt", "w", encoding="utf-8") as file:
    file.write("\n".join(out) + "\n")
