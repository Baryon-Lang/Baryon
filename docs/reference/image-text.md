# Image text

`images.fonts` turns text into a [path](image-paths.md), from a font file of your choice. The path
is filled, stroked, turned or made larger as any other, so letters stay sharp at any size. It is a
first draft; [roadmap](../../ROADMAP.md) 4.8.15 lists what follows.

| Name | What it does |
| --- | --- |
| [`Font.truetype(path, size, index=0)`](#drawing-text) | Reads a font, `size` pixels large |
| [`font.path(text, start=(0.0, 0.0))`](#drawing-text) | The outlines of `text`, whose baseline begins at `start` |
| [`font.getlength(text)`](#placing-text) | How far the text goes along its line, in pixels |
| [`font.getmetrics()`](#placing-text) | How far a line reaches above its baseline and below it |
| [`font.size`](#placing-text) | The size, which can be changed |

`truetype`, `getlength`, `getmetrics` and `size` mean what they mean in Pillow's `ImageFont`.

> **Not every script can be drawn yet.** Text in Latin, Greek, Cyrillic, Chinese, Japanese and
> Korean letters, from the left to the right, works. Arabic, Hebrew, Devanagari and the other scripts of
> India, Thai, Khmer, Burmese and the like do not: their letters join, change, move or run from the
> right, by rules that are not here yet. They are a `ValueError`, since they would be drawn wrongly.

## Drawing text

The programs on this page use `baryon-test.ttf`, a tiny font that has just the letters they need and
lies in the repository under `crates/driver/tests/fixtures/images`. Put the path of any TrueType
font in its place, such as `/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf` on many Linux systems
or `/System/Library/Fonts/Supplemental/Arial.ttf` on a Mac.

This one writes a word in gold with a dark rim. A [`VectorLayer`](image-paths.md#vector-layers)
holds the colours:

```python
from images import Image
from images.fonts import Font
from images.vectors import VectorLayer


def main() -> Raises[None, OSError | ValueError]:
    blank: Array[u8, 2] = Array.zeros((120, 300), u8)
    paper = Image.fromarray(blank).convert("RGB")
    paper.rectangle((0, 0, 299, 119), fill="#1c2951")

    font = Font.truetype("baryon-test.ttf", 100.0)
    title = VectorLayer(font.path("Viol", (40.0, 90.0)), fill="gold", stroke="black", width=2.0)
    drawn = title.draw_on(paper)
    drawn.save("title.png")

    pixels = drawn.to_array(u8)
    for name, x, y in [("paper", 5, 5), ("the l", 187, 60), ("inside the o", 150, 65)]:
        print(name, pixels[y, x, :])
```

```text
paper [28 41 81]
the l [255 215   0]
inside the o [28 41 81]
```

`start` is where the baseline begins, the line that letters stand on. A `p` hangs below it. A line
break in the text, `"\n"`, starts a new line below, as far down as the font says.

## Placing text

`getlength` says how much room text takes along its line, and `getmetrics` how much a line of any
text takes above and below the baseline. `path(...).bounds()` is the box around the letters
themselves. This program centres a word on a card, and then finds the size at which it fills the
card's width:

```python
from images.fonts import Font


def main() -> Raises[None, OSError | ValueError]:
    font = Font.truetype("baryon-test.ttf", 40.0)
    width, height = 300.0, 100.0
    ascent, descent = font.getmetrics()
    x = (width - font.getlength("Viol")) / 2.0
    y = (height + ascent - descent) / 2.0
    print(f"start at ({x:g}, {y:g})")
    left, top, right, bottom = font.path("Viol", (x, y)).bounds()
    print(f"the letters lie from ({left:g}, {top:g}) to ({right:g}, {bottom:g})")

    font.size = font.size * width / font.getlength("Viol")
    print(f"at size {font.size:g} it is {font.getlength('Viol'):g} wide")
```

```text
start at (118, 64)
the letters lie from (118.8, 35.2) to (178.8, 66)
at size 187.5 it is 300 wide
```

`size` is the height of the font's em in pixels, a little less than one line. At 72 pixels to the
inch it is the size in points; for a picture printed at 300, a size in points is `points * 300 /
72`.

## What is drawn

Letters are drawn exactly as the font's maker drew them, with soft edges. The hints in a font, small
programs that push letters onto whole pixels, are not run. Text below about 12 pixels therefore
looks softer than in a window, and looks right in print.

- A character that the font lacks is drawn as the font's sign for that, most often an empty box.
- The font's own rules are followed, as a good typesetter would: pairs such as `AV` move closer,
  letters such as `ffi` join into one sign where the font has it, and an accent that is a character of
  its own sits on the letter before it. `getlength` counts all of this.
- A font without a rule for an accent draws it where it stands, which may not be over the letter. The
  letter that has the accent, `é` as one character, is always right.
- Variable fonts are drawn in their default form, and coloured ones without their colours.

Not built yet: a font's optional features, such as small capitals, and a way to turn the standard ones
off; the PostScript outlines of most `.otf` files (roadmap 4.8.15.4); text along a path (4.8.15.5);
finding installed fonts by name (4.8.15.6); broken and justified lines (4.8.15.7); and scripts that
need shaping.

## Errors

| What went wrong | Error |
| --- | --- |
| A file that cannot be read, is not a font, or is damaged | `OSError`, with the path |
| An `index` that a file of several fonts does not have | `OSError` |
| A font with no table of Unicode characters, or with PostScript outlines | `OSError` |
| A script that cannot be drawn yet | `ValueError`, with the character's number |
| A `size` that is not above 0, or a `start` that is not finite | `ValueError` |

A font from a stranger is safe to open. Every number in it is checked before it is used, and a
letter can have no more points than the format allows.

## Cost

Reading a font reads its whole file: 0.7 megabytes for DejaVu Sans, and up to 20 or so for a Chinese
one. A letter's outline is read each time it is drawn.
On 4 cores, a page of 5,700 letters becomes a path in 0.04 seconds, and filling it on a picture of
3 million pixels takes 0.13.
