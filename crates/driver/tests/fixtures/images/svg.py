"""Records where random SVG paths go, for `svg.byn` to compare with.

Run from this folder with NumPy and svgpathtools: `python3 svg.py`. `svg.txt` has a path on each
line, and `svg.npy` how long it is and the box around it. The curves are the true
ones; an arc of the library is up to 0.03% of its radius off.
"""

import numpy as np
from svgpathtools import parse_path

COMMANDS = {"M": 2, "L": 2, "H": 1, "V": 1, "C": 6, "S": 4, "Q": 4, "T": 2, "A": 7, "Z": 0}


def written(random: np.random.Generator, value: float) -> str:
    """`value` in one of the ways SVG allows."""
    way = random.integers(4)
    text = f"{value:.2f}"
    if way == 0:
        return text.replace("0.", ".", 1) if text.lstrip("-").startswith("0.") else text
    if way == 1:
        return f"{value:.3e}"
    return f"{value:.0f}" if way == 2 else text


def path(random: np.random.Generator) -> str:
    """A path of up to 12 commands."""
    letters = "".join(random.choice(list("LHVCSQTAZMLCSQTA"), random.integers(1, 12)))
    words = []
    for letter in "M" + letters:
        rows = 1 if letter == "Z" else random.integers(1, 3)
        words.append(letter if random.random() < 0.5 else letter.lower())
        for _ in range(rows):
            values = random.uniform(-40, 40, COMMANDS[letter])
            numbers = [written(random, value) for value in values]
            if letter == "A":
                numbers[3:5] = [str(flag) for flag in random.integers(0, 2, 2)]
            words.extend(numbers)
    text = random.choice([" ", ",", " , "]).join(words)
    for letter in "MLHVCSQTAZmlhvcsqtaz":
        for mark in [" , ", ",", " "]:
            text = text.replace(letter + mark, letter).replace(mark + letter, letter)
    return text


def main() -> None:
    """Writes the paths and what is known of them."""
    random = np.random.default_rng(48145)
    texts = [path(random) for _ in range(150)]
    known = []
    for text in texts:
        pieces = [piece for piece in parse_path(text) if piece.length() > 1e-9]
        boxes = np.array([piece.bbox() for piece in pieces]) if pieces else np.zeros((1, 4))
        known.append([
            sum(piece.length(error=1e-9) for piece in pieces),
            boxes[:, 0].min(), boxes[:, 2].min(), boxes[:, 1].max(), boxes[:, 3].max(),
        ])
    with open("svg.txt", "w", encoding="ascii") as file:
        file.write("".join(text + "\n" for text in texts))
    np.save("svg.npy", np.array(known))


if __name__ == "__main__":
    main()
