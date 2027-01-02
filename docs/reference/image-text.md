# Image text

`image.text` writes on a picture, as Pillow's `ImageDraw.text` does. For more, `images.fonts` turns
text into a [path](image-paths.md), in a built-in font or one from a file. The path is filled, stroked, turned or made larger as any other, so letters stay sharp at any size. It
is a **preview**: a later release may change its names and forms. [Roadmap](../../ROADMAP.md) 4.8.15
lists what follows.

| Name | What it does |
| --- | --- |
| [`image.text(xy, text, fill, font, anchor="la", ...)`](#writing-on-a-picture) | Writes `text` on `image`, changing it |
| [`Font.default(size)`](#the-built-in-font) | The font of Baryon's plots, `size` pixels large; needs no file |
| [`Font.truetype(path, size, index=0)`](#drawing-text) | Reads a font, a `.ttf`, `.otf` or `.ttc` file, `size` pixels large |
| [`font.path(text, start=(0.0, 0.0))`](#drawing-text) | The outlines of `text`, whose baseline begins at `start` |
| [`font.path(..., width=None, align="left")`](#several-lines) | The same in lines no wider than `width`, aligned |
| [`font.path_along(text, path, start=0.0)`](#text-along-a-path) | The outlines of `text` with its letters standing on `path` |
| [`font.getlength(text)`](#placing-text) | How far the text goes along its line, in pixels |
| [`font.getbbox(text, *, stroke_width=0.0, anchor="la", ...)`](#writing-on-a-picture) | The box around the text that `image.text` writes |
| [`font.getmetrics()`](#placing-text) | How far a line reaches above its baseline and below it |
| [`font.size`](#placing-text) | The size, which can be changed |

`truetype`, `getlength`, `getbbox`, `getmetrics` and `size` mean what they mean in Pillow's `ImageFont`.

> **Not every script can be drawn yet.** Text in Latin, Greek, Cyrillic, Chinese, Japanese and
> Korean letters, from the left to the right, works. Arabic, Hebrew, Devanagari and the other
> scripts of India, Thai, Khmer, Burmese and the like do not: their letters join, change, move or
> run from the right, by rules that are not here yet. They are a `ValueError`, since they would be
> drawn wrongly.

## Writing on a picture

This program writes a title in the middle of a card, and a small credit in its lower right corner:

```python
from images import Image
from images.fonts import Font


def main() -> Raises[None, OSError | ValueError]:
    card = Image.new("RGB", (400, 200), "#1c2951")
    font = Font.default(40.0)
    card.text((200, 100), "Tycho", fill="gold", font=font, anchor="mm")
    card.text((395, 195), "43.3° S", fill="white", anchor="rd")
    card.save("card.png")

    left, top, right, bottom = font.getbbox("Tycho", anchor="mm")
    print(f"the title is {right - left} wide and {bottom - top} high")
    print(card.getpixel((0, 0)))
```

```text
the title is 115 wide and 40 high
[28, 41, 81]
```

The arguments and their order are Pillow's:

| Argument | What it says |
| --- | --- |
| `xy` | A column and a row, whole numbers or floats: where the anchor lies |
| `text` | The text. A line break, `"\n"`, starts a new line |
| `fill` | The colour, as text or numbers, [as for `line`](images.md#drawing); white without one |
| `font` | A `Font`. Without one, the built-in font 12 pixels large |
| `anchor` | Which point of the text lies at `xy`, two letters |
| `spacing` | The pixels added between lines, 4 |
| `align` | How several lines lie to each other: `"left"`, `"center"` or `"right"` |
| `stroke_width` | How far a rim reaches around the letters, 0 |
| `stroke_fill` | The colour of the rim, of the same kind as `fill`; that of the letters without one |

Without a `font`, `fill` is a colour as text, and what follows it is given by name.

The first letter of `anchor` is `l`, `m` or `r`, for the left, the middle and the right of the text.
The second is one of these:

| Letter | Row of the text at `xy` |
| --- | --- |
| `a` | The top of the first line, as high as any letter of the font reaches |
| `m` | The middle between the top of the first line and the bottom of the last |
| `s` | The baseline of the first line |
| `d` | The bottom of the last line, as low as any letter reaches |
| `t`, `b` | The top and the bottom of these very letters. One line only |

So `"la"`, the usual, has the upper left corner at `xy`, and `"mm"` centres. `getbbox` with the same
settings gives the box around text written at `(0, 0)`, as `crop` takes it, to draw a frame behind
it or to choose a size.

- Letters have soft edges, mixed with what is there. A colour with alpha replaces the alpha of the
  picture, as for shapes. For a watermark that shines through, write on a clear picture and lay it
  over the photo with [`Image.alpha_composite`](images.md#cropping-and-pasting).
- The letters lie where Pillow puts them, for most fonts and sizes to the pixel. Their edges differ
  a little, since Pillow runs the font's hints and this does not, and so a box can differ by a pixel
  or two in height.
- What falls outside the picture is left out.

## Drawing text

The programs on this page use `baryon-test.ttf`, a tiny font that has just the letters they need and
lies in the repository under `crates/driver/tests/fixtures/images`. Put any TrueType or OpenType
font in its place: the path of a file, or the name of an installed one, such as `"DejaVuSans"` on
many Linux systems or `"Arial"` on a Mac.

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

## The built-in font

`Font.default` needs no file, and gives the same letters on every computer. It is DejaVu Sans, as in
[plots](plotting.md) and [windows](gui.md), with 432 characters: the letters of Europe's languages
in Latin script, the digits and signs of a keyboard, `©`, `®`, `™`, `°`, `€`, dashes and quotation
marks such as `“ ”` and `„`, the Greek letters without accents, and
[the signs of formulas](plot-files.md#png-files) that labels of plots use. The gaps between letters
are the font's own, but beside accented letters and quotation marks they are up to a tenth of a
letter wider than in a font file.

```python
from images import Image
from images.fills import fill
from images.fonts import Font


def main() -> Raises[None, OSError | ValueError]:
    font = Font.default(24.0)
    print(font.getlength("Tycho, 43.3° S"))
    paper: Array[u8, 2] = Array.zeros((40, 200), u8)
    words = font.path("Tycho, 43.3° S", (10.0, 28.0))
    photo = fill(Image.fromarray(paper).convert("RGB"), "gold", words.to_selection((200, 40)))
    photo.save("caption.png")
    try:
        print(font.getlength("Жук"))
    except ValueError as error:
        print(error.message)
```

```text
171.7734375
the default font has no 'Ж', U+0416: name a font file with Font.truetype
```

It draws no box for a character that it lacks, as a font from a file does: that is a `ValueError`,
so no wrong picture goes out unseen.

## Which font file

`truetype` first takes `path` as it is. When there is no such file, and `path` names no folder, it
looks for a file of that name among the installed fonts, as Pillow does. The ending can be left out:
`.ttf` is tried first, then `.otf`, then `.ttc`. Upper and lower case count.

| Computer | Folders, with those inside them, in this order |
| --- | --- |
| Linux | `~/.local/share/fonts`, `~/.fonts`, `/usr/local/share/fonts`, `/usr/share/fonts`; `XDG_DATA_HOME` and `XDG_DATA_DIRS` change them |
| Mac | `~/Library/Fonts`, `/Library/Fonts`, `/System/Library/Fonts` |

The name is that of the file, which is not always that of the font: the file of DejaVu Sans Bold is
`DejaVuSans-Bold.ttf`. A program that must run on other computers should bring its font along, since
no font is on all of them.

`installed_fonts()` gives these names, sorted, for a person to choose from. Any of them is a `path`
for `truetype`:

```python
from images.fonts import installed_fonts


def main() -> None:
    names = installed_fonts()
    print(names == sorted(names))
```

```text
True
```

It looks through the folders each time, a few thousandths of a second for a hundred fonts, and does
not open the files.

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

## Several lines

With a `width`, in pixels, `path` breaks text that is longer into lines, each as full as it goes.
`align` places them: `"left"`, `"center"`, `"right"`, or `"justify"` for lines that all reach both
sides. This program sets a caption 200 pixels wide:

```python
from images.fonts import Font


def main() -> Raises[None, OSError | ValueError]:
    font = Font.truetype("baryon-test.ttf", 40.0)
    text = "Viol V Viol lil oil A Viol"
    for align in ["left", "right", "justify"]:
        left, top, right, bottom = font.path(text, (10.0, 40.0), 200.0, align).bounds()
        print(f"{align}: from ({left:g}, {top:g}) to ({right:g}, {bottom:g})")
```

```text
left: from (10.8, 11.2) to (194.8, 89.6)
right: from (25.2, 11.2) to (206.8, 89.6)
justify: from (10.8, 11.2) to (206.8, 89.6)
```

- Lines break by Unicode's rules: at spaces, after a hyphen or a dash, between Chinese or Japanese
  characters, and not inside a number, before a comma or after an opening bracket. Spaces at a break
  take no room.
- A line break in the text always starts a new line. In justified text the line before it keeps its
  own width, as the last line of a paragraph does.
- `"justify"` widens the spaces of a line. A line without any, such as one of Chinese, stays as it
  is.
- A word wider than `width` is not cut. It sticks out on the right.
- A soft hyphen, `"\u00ad"`, marks where a long word may break, and shows as a hyphen only there:
  `"kilo\u00admetres"`. Words are not divided without one. A no-break space, `"\u00a0"`, keeps two
  words on one line: `"85\u00a0km"`.
- Without a `width`, `align` places the lines within the longest one.

## Text along a path

`path_along` sets the letters of one line on a [path](image-paths.md): a name along a river on a
map, or around the rim of a dial. Each letter stands on the path at its own middle and is turned as
the path turns below it. `start` is how far along the path the text begins, in pixels, and
`path.length()` how long the path is. This program centres a word on an arch, and writes another at
the top of a circle:

```python
from images.fonts import Font
from images.paths import Path


def main() -> Raises[None, OSError | ValueError]:
    font = Font.truetype("baryon-test.ttf", 40.0)
    arch = Path.from_svg("M 20 150 C 80 50 220 50 280 150")
    start = (arch.length() - font.getlength("Viol")) / 2.0
    print(f"the arch is {arch.length():.1f} long, and the word starts at {start:.1f}")
    left, top, right, bottom = font.path_along("Viol", arch, start).bounds()
    print(f"the letters lie from ({left:.1f}, {top:.1f}) to ({right:.1f}, {bottom:.1f})")

    # An ellipse starts at its right side and runs clockwise, so its top is three quarters along.
    rim = Path.ellipse((50.0, 50.0, 250.0, 250.0))
    start = 0.75 * rim.length() - font.getlength("Viol") / 2.0
    left, top, right, bottom = font.path_along("Viol", rim, start).bounds()
    print(f"on the rim from ({left:.1f}, {top:.1f}) to ({right:.1f}, {bottom:.1f})")
```

```text
the arch is 314.1 long, and the word starts at 125.1
the letters lie from (115.2, 46.2) to (183.6, 77.7)
on the rim from (113.6, 21.2) to (185.9, 54.1)
```

- The text runs in the direction in which the path was drawn, and stands on its left. On a circle of
  `Path.ellipse` that is the outside.
- A letter whose middle is past an end of the path is left out, so a text too long for its path is
  cut short. Compare `getlength` with `path.length()` first.
- On a closed path the text goes on where the path meets itself, and stops after one round.
- Where a path bends sharply, letters meet on the inner side of the bend and part on the outer. A
  smoother path or a smaller `size` helps.

These are the rules of `textPath` in SVG 2, which browsers follow too.

## What is drawn

Letters are drawn exactly as the font's maker drew them, with soft edges. The hints in a font, small
programs that push letters onto whole pixels, are not run. Text below about 12 pixels therefore
looks softer than in a window, and looks right in print.

- A character that the font lacks is drawn as the font's sign for that, most often an empty box.
- The font's own rules are followed, as a good typesetter would: pairs such as `AV` move closer,
  letters such as `ffi` join into one sign where the font has it, and an accent that is a character
  of its own sits on the letter before it. `getlength` counts all of this.
- A font without a rule for an accent draws it where it stands, which may not be over the letter.
  The letter that has the accent, `é` as one character, is always right.
- Variable fonts are drawn in their default form, and coloured ones without their colours.

Not built yet: a font's optional features, such as small capitals, and a way to turn the standard
ones off; fonts by the name of their family; spacing between letters and lines of your choice; words
divided by a dictionary; and scripts that need shaping.

## Errors

| What went wrong | Error |
| --- | --- |
| A file that is not there, cannot be read, is not a font, or is damaged | `OSError`, with the path |
| An `index` that a file of several fonts does not have | `OSError` |
| A font with no table of Unicode characters, or with no outlines, only pictures | `OSError` |
| A script that cannot be drawn yet | `ValueError`, with the character's number |
| A character that the built-in font lacks | `ValueError`, with the character and its number |
| A `size` that is not above 0 or is past 1e9 pixels, or a `start` that is not finite | `ValueError` |
| A `width` that is not above 0, an `align` of another name, or `"justify"` without a `width` | `ValueError` |
| An `anchor` that is none of these, or `t` or `b` with several lines; a negative `stroke_width`; `"justify"` in `image.text`; a colour that does not fit the picture | `ValueError` |
| `path_along` with several lines of text, or a path that is not one curve with a length | `ValueError` |

A font from a stranger is safe to open. Every number in it is checked before it is used, and a
letter can have no more points than the format allows.

## Cost

Making the built-in font takes 3 milliseconds, so make it once for many texts. Reading a font reads
its whole file: 0.7 megabytes for DejaVu Sans, and up to 20 or so for a Chinese one. A letter's
outline is read each time it is drawn. On 4 cores, a page of 5,700 letters becomes a path in 0.04
seconds, and filling it on a picture of 3 million pixels takes 0.13. Breaking 18,000 letters into
lines of 90 takes 0.4 seconds. `image.text` with a word of 12 letters 40 pixels high takes 0.6
milliseconds, where Pillow takes 0.15; without a `font` it takes 1.2, as it makes the built-in one
each time.
