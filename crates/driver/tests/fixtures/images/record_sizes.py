"""Writes `sizes.txt`: what Pillow 13.0.0 makes of small pictures it resizes, crops, pastes and
turns.

Each line is a case, as `sizes.byn` names it, and the CRC-32 of the samples; a 16-bit or float
case has the samples themselves, since the last digit of a sine may move one of them a step.
Pillow has no 16-bit or float colour, so its one-channel results are put together a channel at a
time, with alpha multiplied in and out in NumPy as Pillow does for 8 bits. Run it from this
directory with Pillow and NumPy installed.
"""

import zlib

import numpy as np
from PIL import Image

FILTERS = ["NEAREST", "LANCZOS", "BILINEAR", "BICUBIC", "BOX", "HAMMING"]
SIZES = [(20, 11), (90, 70), (53, 9), (7, 37), (1, 1), (53, 37)]
# Pictures, height by width, and sizes that make Pillow weigh the columns first; and the widths of
# lines whose new centres fall between two pixels.
TALL = [((52, 18), (15, 42)), ((60, 40), (39, 12)), ((40, 30), (30, 36)), ((41, 30), (25, 9))]
TIES = [((3, 32), (71, 5)), ((32, 3), (4, 71)), ((24, 48), (112, 80))]
HEIGHT, WIDTH = 37, 53
TOPS = {"u1": 255, "u2": 65535, "f4": 1}


def picture(channels, kind, height=HEIGHT, width=WIDTH, state=1):
    """The noise `drawn` makes in `sizes.byn`, in the number type `kind`."""
    values = np.empty(height * width * channels, dtype=np.int64)
    for i in range(len(values)):
        state = (state * 1103515245 + 12345) & 0x7FFFFFFF
        values[i] = state >> 15
    values = values.reshape(height, width, channels)
    if kind == "u1":
        return (values >> 8).astype("u1")
    return values.astype("<u2") if kind == "u2" else (values / 65535).astype("<f4")


def plane_by_plane(pixels, size, resample):
    """`pixels` resized by Pillow one channel at a time."""
    planes = [
        np.asarray(Image.fromarray(pixels[:, :, i].copy()).resize(size, resample))
        for i in range(pixels.shape[2])
    ]
    return np.stack(planes, axis=2)


def resized(pixels, size, name):
    """`pixels` resized by Pillow, alpha counted when there are 2 or 4 channels."""
    resample = Image.Resampling[name]
    kind = pixels.dtype.str[1:]
    if kind == "u1" and pixels.shape[2] > 1:
        return np.asarray(Image.fromarray(pixels).resize(size, resample))
    if pixels.shape[2] % 2 == 1 or name == "NEAREST":
        return plane_by_plane(pixels, size, resample)
    top = TOPS[kind]
    alpha = pixels[:, :, -1:].astype("f8")
    color = pixels[:, :, :-1] * alpha / top
    if kind != "f4":
        color = np.floor(color + 0.5)
    out = plane_by_plane(np.concatenate([color, alpha], 2).astype(pixels.dtype), size, resample)
    alpha = out[:, :, -1:].astype("f8")
    color = out[:, :, :-1] * float(top) / np.where(alpha == 0, top, alpha)
    if kind != "f4":
        color = np.minimum(np.floor(color), top)
    return np.concatenate([color.astype(pixels.dtype), out[:, :, -1:]], axis=2)


def check(pixels):
    """The CRC-32 of `pixels`, little-endian."""
    return zlib.crc32(np.ascontiguousarray(pixels).tobytes())


with open("sizes.txt", "w") as out:
    for channels in [1, 2, 3, 4]:
        for name in FILTERS:
            for size in SIZES:
                made = resized(picture(channels, "u1"), size, name)
                print(f"u1-{channels}-{name}-{size[0]}x{size[1]}", check(made), file=out)
            for kind, size in [("u2", (5, 3)), ("u2", (2, 45)), ("f4", (5, 3))]:
                made = resized(picture(channels, kind), size, name)
                values = " ".join(str(value) for value in made.ravel())
                print(f"{kind}-{channels}-{name}-{size[0]}x{size[1]}", values, file=out)
    for channels in [1, 2, 3, 4]:
        for name in FILTERS:
            for shape, size in TIES if name == "NEAREST" else TALL:
                made = resized(picture(channels, "u1", *shape), size, name)
                case = f"shape_{channels}_{name}_{shape[0]}_{shape[1]}_{size[0]}_{size[1]}"
                print(case, check(made), file=out)
    base = Image.fromarray(picture(3, "u1"))
    for box in [(5, 6, 20, 30), (-4, -3, 10, 8), (40, 30, 60, 45), (60, 40, 70, 50)]:
        print("crop-" + ",".join(map(str, box)), check(np.asarray(base.crop(box))), file=out)
    small = Image.fromarray(picture(4, "u1", 9, 12, 7))
    grey = Image.fromarray(picture(1, "u1", 9, 12, 9)[:, :, 0])
    for box in [(0, 0), (30, 20), (-5, -4), (48, 33), (100, 0)]:
        for name, mask in [("none", None), ("grey", grey), ("alpha", small)]:
            changed = base.copy()
            changed.paste(small, box, mask)
            print(f"paste-{name}-{box[0]},{box[1]}", check(np.asarray(changed)), file=out)
    for method in Image.Transpose:
        for channels in [1, 4]:
            made = np.asarray(Image.fromarray(picture(channels, "u1").squeeze()).transpose(method))
            print(f"turn-{channels}-{method.name}", check(made), file=out)
    for angle in [0, 3, 30, 45, 90, 180, 270, 342.5, -17.5]:
        for name in ["NEAREST", "BILINEAR", "BICUBIC"]:
            for channels in [1, 2, 3, 4]:
                for expand in [0, 1]:
                    source = Image.fromarray(picture(channels, "u1").squeeze())
                    made = np.asarray(source.rotate(angle, Image.Resampling[name], expand))
                    case = f"rotate_{channels}_{name}_{angle}_{expand}"
                    print(case, check(made), made.shape[1], made.shape[0], file=out)
    for angle, expand, center, translate in [
        (30, 0, (10.0, 5.5), None), (30, 1, (10.0, 5.5), None), (342.5, 0, None, (7, -4)),
        (342.5, 1, None, (7, -4)), (90, 0, (20.0, 20.0), None), (180, 0, (3.0, 30.0), (12, 2)),
        (0, 0, None, (5, 6)), (0, 1, (4.0, 4.0), None), (-61.3, 0, (-8.25, 60.5), (20, 25)),
    ]:
        for name in ["NEAREST", "BILINEAR", "BICUBIC"]:
            for channels in [1, 4]:
                source = Image.fromarray(picture(channels, "u1").squeeze())
                filter = Image.Resampling[name]
                made = np.asarray(source.rotate(angle, filter, expand, center, translate))
                about = f"{center[0]}_{center[1]}" if center else "none_none"
                by = f"{translate[0]}_{translate[1]}" if translate else "none_none"
                case = f"pivot_{channels}_{name}_{angle}_{expand}_{about}_{by}"
                print(case, check(made), made.shape[1], made.shape[0], file=out)
    for size in [(20, 20), (100, 100), (53, 10), (10, 3), (7, 1000), (1, 1), (52, 37), (40, 28)]:
        made = Image.fromarray(picture(1, "u1").squeeze())
        made.thumbnail(size)
        print(f"thumbnail-{size[0]},{size[1]}", made.width, made.height, file=out)
