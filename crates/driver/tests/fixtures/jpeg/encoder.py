"""A small JPEG encoder, for files that Pillow does not write: any sampling, one scan for each
colour, RGB, 16-bit quantization tables. Written from ITU-T T.81; it shares no code with Baryon
or libjpeg.

`encode` also gives what the file holds by the letter of the standard, worked out with NumPy.
"""

import numpy as np

COSINES = np.array(
    [
        [np.cos((2 * x + 1) * u * np.pi / 16) * (0.5 if u else np.sqrt(0.125)) for x in range(8)]
        for u in range(8)
    ]
)
ORDER = sorted(
    range(64), key=lambda i: (i // 8 + i % 8, i // 8 if (i // 8 + i % 8) % 2 else i % 8)
)


def segment(kind: int, body: bytes) -> bytes:
    """A marker segment."""
    return bytes([255, kind]) + (len(body) + 2).to_bytes(2, "big") + body


class Writer:
    """The bits of a scan, with the zero after each byte of 255."""

    def __init__(self) -> None:
        self.bits = ""

    def put(self, value: int, size: int) -> None:
        """Adds `size` bits."""
        self.bits += format(value, f"0{size}b") if size else ""

    def number(self, value: int, size: int) -> None:
        """Adds a coefficient of `size` bits; a negative one is one less, by its lowest bits."""
        self.put(value if value >= 0 else value + (1 << size) - 1, size)

    def done(self) -> bytes:
        """The bytes, with ones up to the last whole one."""
        self.bits += "1" * (-len(self.bits) % 8)
        packed = bytes(int(self.bits[i : i + 8], 2) for i in range(0, len(self.bits), 8))
        return packed.replace(b"\xff", b"\xff\x00")


def flat_table(symbols: list[int]) -> tuple[bytes, dict]:
    """A Huffman table in which codes grow from 2 bits to 16 as the symbols go on, and the code of
    each symbol, its value and length. The code of only ones stays free, as T.81 asks."""
    counts, codes, code, place = [0] * 16, {}, 0, 0
    for length in range(1, 17):
        code <<= 1
        left = len(symbols) - place
        # Take a third of the free codes, unless the rest must fit in one more step.
        free = (1 << length) - code - 1
        count = min(left, free if length == 16 else free // 3)
        for _ in range(count):
            codes[symbols[place]] = (code, length)
            code, place = code + 1, place + 1
        counts[length - 1] = count
    assert place == len(symbols)
    return bytes(counts) + bytes(symbols), codes


def upsampled(plane: np.ndarray, size: int, count: int, most: int, axis: int) -> np.ndarray:
    """`plane` made `size` along `axis`: straight lines between samples in the middle of the pixels
    that they cover."""
    places = (np.arange(size) + 0.5) * count / most - 0.5
    known = np.arange(plane.shape[axis])
    return np.apply_along_axis(lambda line: np.interp(places, known, line), axis, plane)


def encode(
    picture: np.ndarray,
    factors: list[tuple[int, int]],
    step: int,
    interval: int = 0,
    apart: bool = False,
    wide: bool = False,
    is_rgb: bool = False,
    adobe: int = -1,
    fill: int = 0,
) -> tuple[bytes, np.ndarray]:
    """The file and its exact pixels. `picture` holds the channels as the file stores them, each
    made smaller by taking every nth sample. `factors` are how many samples each has across and
    down;
    `step` is the quantization step of the fastest wave."""
    height, width, count = picture.shape
    across, down = max(f[0] for f in factors), max(f[1] for f in factors)
    steps = np.array([1 + (step * (i // 8 + i % 8)) // 14 for i in range(64)])
    table = b"".join(int(steps[i]).to_bytes(2 if wide else 1, "big") for i in ORDER)
    out = b"\xff\xd8" + segment(0xDB, bytes([16 * wide]) + table)
    if adobe >= 0:
        out += segment(0xEE, b"Adobe\0d\0\0\0\0" + bytes([adobe]))
    names = [82, 71, 66] if is_rgb else [1, 2, 3]
    header = bytes([8]) + height.to_bytes(2, "big") + width.to_bytes(2, "big") + bytes([count])
    for name, (h, v) in zip(names, factors[:count]):
        header += bytes([name, 16 * h + v, 0])
    out += segment(0xC1 if wide else 0xC0, header)
    first_table, firsts = flat_table(list(range(12)))
    other_table, others = flat_table(
        [0, 0xF0] + [16 * run + size for size in range(1, 11) for run in range(16)]
    )
    out += segment(0xC4, b"\x00" + first_table + b"\x13" + other_table)
    if interval:
        out += segment(0xDD, interval.to_bytes(2, "big"))
    if count == 1:
        across, down = factors[0]
    groups = -(-height // (8 * down)), -(-width // (8 * across))
    numbers, exact = [], []
    for channel in range(count):
        h, v = factors[channel]
        rows, columns = -(-height * v // down), -(-width * h // across)
        small = picture[:: down // v, :: across // h, channel][:rows, :columns].astype(float)
        full = groups[0] * v * 8, groups[1] * h * 8
        small = np.pad(small, ((0, full[0] - rows), (0, full[1] - columns)), mode="edge") - 128
        blocks = small.reshape(full[0] // 8, 8, full[1] // 8, 8).swapaxes(1, 2)
        coded = np.rint(COSINES @ blocks @ COSINES.T / steps.reshape(8, 8)).astype(int)
        numbers.append(coded)
        back = COSINES.T @ (coded * steps.reshape(8, 8)) @ COSINES + 128
        plane = np.floor(back.clip(0, 255) + 0.5).swapaxes(1, 2).reshape(full)[:rows, :columns]
        exact.append(upsampled(upsampled(plane, height, v, down, 0), width, h, across, 1))
    scans = [[channel] for channel in range(count)] if apart else [list(range(count))]
    for scan in scans:
        body = bytes([len(scan)]) + b"".join(bytes([names[c], 0x03]) for c in scan)
        out += segment(0xDA, body + bytes([0, 63, 0]))
        size = groups
        if len(scan) == 1:
            h, v = factors[scan[0]]
            size = -(-(-(-height * v // down)) // 8), -(-(-(-width * h // across)) // 8)
        writer, before = Writer(), [0] * count
        for group in range(size[0] * size[1]):
            if interval and group and group % interval == 0:
                out += writer.done() + b"\xff" * fill
                out += bytes([255, 0xD0 + (group // interval - 1) % 8])
                writer, before = Writer(), [0] * count
            for c in scan:
                h, v = factors[c] if len(scan) > 1 else (1, 1)
                for place in range(h * v):
                    row = group // size[1] * v + place // h
                    block = numbers[c][row, group % size[1] * h + place % h].ravel()
                    put_block(writer, [int(block[i]) for i in ORDER], before[c], firsts, others)
                    before[c] = int(block[0])
        out += writer.done()
    colors = np.stack(exact, -1)
    if count == 3 and not is_rgb and adobe != 0:
        y, cb, cr = colors[:, :, 0], colors[:, :, 1] - 128, colors[:, :, 2] - 128
        green = y - 0.114 * 1.772 / 0.587 * cb - 0.299 * 1.402 / 0.587 * cr
        colors = np.stack([y + 1.402 * cr, green, y + 1.772 * cb], -1)
    return out + b"\xff\xd9", np.floor(colors.clip(0, 255) + 0.5).astype("u1")


def put_block(writer: Writer, block: list[int], before: int, firsts: dict, others: dict) -> None:
    """Writes the 64 coefficients of a block, in the file's order."""
    change = block[0] - before
    size = abs(change).bit_length()
    writer.put(*firsts[size])
    writer.number(change, size)
    zeros = 0
    for value in block[1:]:
        if value == 0:
            zeros += 1
            continue
        while zeros > 15:
            writer.put(*others[0xF0])
            zeros -= 16
        size = abs(value).bit_length()
        writer.put(*others[16 * zeros + size])
        writer.number(value, size)
        zeros = 0
    if zeros:
        writer.put(*others[0])
