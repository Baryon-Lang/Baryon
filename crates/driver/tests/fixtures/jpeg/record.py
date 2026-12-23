"""Writes `images.txt` and `damaged.txt`, the JPEG files `decode.byn` reads, and `written.txt`, the
pictures `encode.byn` writes.

Run from this folder with NumPy and Pillow: `python3 record.py`.
"""

import io
import struct

import numpy as np
from PIL import Image

from encoder import encode, segment

RNG = np.random.default_rng(4641)


def picture(height: int, width: int) -> np.ndarray:
    """Waves, noise and a block with sharp edges."""
    y, x = np.mgrid[:height, :width]
    waves = [128 + 90 * np.sin(x / 9 + c) * np.cos(y / (7 + c)) for c in range(3)]
    result = np.stack(waves, -1) + RNG.normal(0, 9, (height, width, 3))
    result[height // 3 : height // 2, width // 4 : width // 2] = [250, 20, 30]
    return result.clip(0, 255).round().astype("u1")


def by_pillow(image: Image.Image, **options) -> tuple[bytes, np.ndarray]:
    """The file Pillow saves, and what it reads back."""
    held = io.BytesIO()
    image.save(held, "JPEG", **options)
    pixels = np.asarray(Image.open(held))
    return held.getvalue(), pixels.reshape(*pixels.shape[:2], -1)


def images() -> list[tuple[str, bytes, np.ndarray]]:
    """Each file's name, bytes and pixels. The pixels of the first ones are exact, by NumPy, and
    those of the ones whose names start with `pillow` are Pillow's."""
    one, half, tall = (1, 1), (2, 1), (1, 2)
    big = picture(35, 43)
    kinds = {
        "444": ([one, one, one], {}),
        "422": ([half, one, one], {}),
        "440": ([tall, one, one], {}),
        "420": ([(2, 2), one, one], {}),
        "411": ([(4, 1), one, one], {}),
        "410": ([(4, 2), one, one], {}),
        "mixed": ([(4, 4), half, tall], {}),
        "small-light": ([one, (2, 2), (2, 2)], {}),
        "restarts": ([(2, 2), one, one], {"interval": 2}),
        "filled": ([one, one, one], {"interval": 3, "fill": 3}),
        "three-scans": ([(2, 2), one, one], {"apart": True, "interval": 5}),
        "16-bit-steps": ([one, one, one], {"wide": True}),
        "rgb-by-name": ([one, one, one], {"is_rgb": True}),
        "rgb-by-adobe": ([one, one, one], {"adobe": 0}),
        "ycc-by-adobe": ([one, one, one], {"adobe": 1}),
    }
    result = []
    for name, (factors, options) in kinds.items():
        step = 4000 if name == "16-bit-steps" else 12
        result.append((name, *encode(big, factors, step, **options)))
    result.append(("grey", *encode(big[:, :, :1], [one], 5)))
    result.append(("grey-2-by-2", *encode(big[:, :, :1], [(2, 2)], 5)))
    for height, width in ((1, 1), (8, 8), (16, 17), (3, 40)):
        small = picture(height, width)
        result.append((f"420-{height}-{width}", *encode(small, [(2, 2), one, one], 9)))
    for progressive in (False, True):
        for quality, subsampling in ((20, 2), (75, 2), (90, 1), (95, 0), (100, 0)):
            options = {"quality": quality, "subsampling": subsampling, "progressive": progressive}
            name = f"pillow-{quality}-{subsampling}-{'progressive' if progressive else 'baseline'}"
            result.append((name, *by_pillow(Image.fromarray(big), **options)))
        grey = Image.fromarray(big).convert("L")
        name = f"pillow-grey-{'progressive' if progressive else 'baseline'}"
        result.append((name, *by_pillow(grey, quality=80, progressive=progressive)))
    options = {"quality": 85, "progressive": True, "restart_marker_blocks": 2}
    result.append(("pillow-restarts", *by_pillow(Image.fromarray(big), **options)))
    return result


def damaged() -> list[tuple[str, bytes]]:
    """One file for each rule the decoder checks, and some with harmless damage."""
    small = picture(12, 20)
    good, _ = encode(small, [(2, 2), (1, 1), (1, 1)], 30)
    wave, _ = by_pillow(Image.fromarray(small), quality=50, progressive=True)
    frame, scan = good.index(b"\xff\xc0"), good.index(b"\xff\xda")
    table, codes = good.index(b"\xff\xdb"), good.index(b"\xff\xc4")
    first_scan = wave.index(b"\xff\xda")
    next_scan = wave.index(b"\xff\xc4", first_scan)
    restarts, _ = encode(small, [(1, 1)] * 3, 12, interval=2)

    def changed(at: int, value: bytes, data: bytes = good) -> bytes:
        """`data` with `value` at byte `at`."""
        return data[:at] + value + data[at + len(value) :]

    cmyk = io.BytesIO()
    Image.fromarray(small).convert("CMYK").save(cmyk, "JPEG")
    huge = changed(frame + 5, struct.pack(">HH", 13377, 13377))
    last = restarts.rindex(b"\xff\xd1")
    lone = segment(0xDA, bytes([1, 1, 0x03, 0, 63, 0]))
    return [
        ("empty", b""),
        ("marker", b"\x89PNG"),
        ("only-marker", b"\xff\xd8\xff"),
        ("no-frame", good[:frame] + good[-2:]),
        ("scan-first", good[:frame] + good[scan:]),
        ("no-scan", good[:scan] + b"\xff\xd9"),
        ("cut-in-segment", good[: codes + 9]),
        ("cut-in-scan", good[: scan + 40]),
        ("cut-at-scan", good[: scan + 14] + b"\xff\xd9"),
        ("cut-between-scans", wave[:next_scan]),
        ("huge", huge),
        ("past-limit", changed(frame + 5, struct.pack(">HH", 13378, 13378))),
        ("zero-width", changed(frame + 7, b"\0\0")),
        ("zero-height", changed(frame + 5, b"\0\0")),
        ("12-bits", changed(frame + 4, b"\x0c")),
        ("cmyk", cmyk.getvalue()),
        ("lossless", changed(frame + 1, b"\xc3")),
        ("arithmetic", changed(frame + 1, b"\xc9")),
        ("two-frames", good[:scan] + good[frame:]),
        ("frame-size", good[:frame] + segment(0xC0, b"\x08\0\x01\0\x01\x03") + good[scan:]),
        ("no-samples", changed(frame + 11, b"\0")),
        ("same-names", changed(frame + 13, b"\x01")),
        ("table-size", changed(table + 4, b"\x10")),
        ("no-table", good[:table] + good[frame:]),
        ("no-codes", good[:codes] + good[scan:]),
        ("too-many-codes", changed(codes + 5, b"\x03")),
        ("codes-size", changed(codes + 20, b"\xff")),
        ("scan-names", changed(scan + 5, b"\x09")),
        ("scan-size", changed(scan + 4, b"\x02")),
        ("scan-twice", good[:-2] + lone + good[scan + 14 :]),
        ("lost-restart", restarts[:last] + restarts[last + 2 :]),
        ("interval-size", good[:scan] + segment(0xDD, b"\0") + good[scan:]),
        ("late-scan-first", wave[:first_scan] + wave[next_scan:]),
        ("first-scan-twice", wave[:next_scan] + wave[first_scan:]),
        ("progressive", wave),
        ("fine-no-end", good[:-2]),
        ("fine-trailing-bytes", good + b"more"),
        ("fine-bytes-between", good[:frame] + b"\0\x07" + good[frame:]),
    ]


with open("images.txt", "w") as out:
    for name, data, pixels in images():
        shape = " ".join(str(side) for side in pixels.shape)
        print(name, data.hex(), shape, pixels.tobytes().hex(), file=out)
with open("damaged.txt", "w") as out:
    for name, data in damaged():
        print(name, data.hex() or "-", file=out)
with open("written.txt", "w") as out:
    for sides in ((35, 43), (64, 48), (1, 1)):
        pixels = picture(*sides)
        for channels in (3, 1):
            shown = pixels if channels == 3 else pixels[:, :, 0]
            print("picture", *sides, channels, shown.tobytes().hex(), file=out)
            for quality in (1, 30, 75, 95, 100):
                for halved in (0, 1) if channels == 3 else (0,):
                    options = {"quality": quality}
                    if channels == 3:
                        options["subsampling"] = 2 * halved
                    data, read = by_pillow(Image.fromarray(shown), **options)
                    error = ((read.reshape(shown.shape).astype(float) - shown) ** 2).mean()
                    print("file", quality, halved, len(data), f"{error:.4f}", file=out)
