"""Records what `images_select.byn` and `images_masks.byn` should give, for `select.byn` to compare
with.

Run from this folder with NumPy, SciPy and scikit-image: `python3 select.py`. The input is random:
soft blobs, a hard mask and a picture of few colours, so that nothing is taken from another program.
"""

import numpy as np
from scipy import ndimage
from skimage.color import deltaE_ciede2000, rgb2lab
from skimage.morphology import reconstruction

ROWS, COLUMNS = 45, 71


def disc(radius: float) -> np.ndarray:
    """The pixels whose middles are at most `radius` from the middle one's."""
    reach = int(radius)
    y, x = np.mgrid[-reach : reach + 1, -reach : reach + 1]
    return x * x + y * y <= radius * radius


def spread(mask: np.ndarray, radius: float, outside: float) -> np.ndarray:
    """Dilation by the disc, with `outside` past the edges."""
    return ndimage.maximum_filter(mask, footprint=disc(radius), mode="constant", cval=outside)


def filled(mask: np.ndarray) -> np.ndarray:
    """The mask without holes: reconstruction by erosion from the edges."""
    ground = np.pad(mask, 1)
    seed = np.pad(np.ones_like(mask), 1)
    cross = ndimage.generate_binary_structure(2, 1)
    return reconstruction(seed, ground, "erosion", cross)[1:-1, 1:-1]


def ellipse(steps: int) -> np.ndarray:
    """How much of each pixel an ellipse 61.4 wide and 37.2 high around (33.3, 20.6) covers: the
    mean over `steps` lines through each row of pixels, along which the covered part is exact."""
    y = (np.arange(ROWS * steps) + 0.5) / steps
    half = 30.7 * np.sqrt(np.maximum(0, 1 - ((y - 20.6) / 18.6) ** 2))
    edges = np.arange(COLUMNS)
    right = np.minimum((33.3 + half)[:, None], edges + 1)
    covered = np.clip(right - np.maximum((33.3 - half)[:, None], edges), 0, 1)
    return covered.reshape(ROWS, steps, COLUMNS).mean(1)


def main() -> None:
    """Writes the files."""
    source = np.random.default_rng(4813)
    noise = ndimage.gaussian_filter(source.random((ROWS, COLUMNS)), 1.5, mode="nearest")
    soft = np.clip((noise - np.median(noise)) * 12 + 0.5, 0, 1).astype(np.float32)
    np.save("select_soft.npy", soft)
    changed = [
        ndimage.gaussian_filter(soft.astype(float), 2.5, mode="constant"),
        ndimage.gaussian_filter(soft.astype(float), 2.5, mode="nearest"),
        spread(soft, 1, 0),
        spread(soft, 4.3, 0),
        -spread(-soft, 4.3, 0),
        -spread(-soft, 4.3, -np.inf),
        spread(soft, 3, 0) + spread(-soft, 3, 0),
        filled(soft),
        ellipse(4000),
    ]
    np.save("select_masks.npy", np.array(changed).astype(np.float32))

    few = source.random((9, 3))
    blobs = [ndimage.gaussian_filter(source.random((ROWS, COLUMNS)), 2.0) for _ in few]
    picture = few[np.argmax(blobs, 0)] + source.normal(0, 0.01, (ROWS, COLUMNS, 3))
    picture = np.clip(picture, 0, 1).astype(np.float32)
    alpha = (source.random((ROWS, COLUMNS, 1)) > 0.05).astype(np.float32)
    np.save("select_colors.npy", np.concatenate([picture, alpha], 2))
    lab = rgb2lab(picture.astype(float))
    alike = deltaE_ciede2000(lab, np.broadcast_to(lab[20, 30], lab.shape)) <= 12
    alike &= alpha[:, :, 0] > 0
    result = [alike]
    for structure in [ndimage.generate_binary_structure(2, 1), np.ones((3, 3))]:
        groups, _ = ndimage.label(alike, structure)
        result.append(groups == groups[20, 30])
    assert alike[20, 30] and result[1].sum() < result[2].sum() < alike.sum()
    np.save("select_alike.npy", np.array(result).astype(np.float32))


if __name__ == "__main__":
    main()
