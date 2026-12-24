"""Records how long the lines at one half of a soft random mask are, for `outlines.byn` to compare
with.

Run from this folder with NumPy, SciPy and scikit-image: `python3 outlines.py`.
"""

import numpy as np
from scipy.ndimage import gaussian_filter
from skimage.measure import find_contours


def main() -> None:
    """Writes the mask and the lengths, the shortest first. Nothing is selected outside the
    picture. Where only two pixels across a corner from each other are selected, "high" joins them.
    So does the library, when the mean of the four is a half or more, as it is in this mask."""
    noise = np.random.default_rng(92).random((36, 48))
    mask = np.clip(0.5 + 4 * (gaussian_filter(noise, 1.2) - 0.48), 0, 1).astype(np.float32)
    np.save("outlines_in.npy", mask)
    lines = find_contours(np.pad(mask.astype(np.float64), 1), 0.5, fully_connected="high")
    lengths = [np.hypot(*np.diff(line, axis=0).T).sum() for line in lines]
    np.save("outlines.npy", np.sort(lengths))


if __name__ == "__main__":
    main()
