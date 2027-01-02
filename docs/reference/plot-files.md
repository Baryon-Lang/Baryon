# Plot files: SVG, PNG and PDF

What `savefig` writes for each kind of file, and what it costs. This page continues
[Plotting](plotting.md), which covers the `byplot` module that draws the plots
([decision 0046](../decisions/0046-plotting.md)).

## The page

Every kind of file shows the whole figure on white unless told otherwise. A figure for a paper or a
slide is mostly saved without its empty edges:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    ax = plt.axes()
    ax.plot([0.0, 1.0, 2.0], [1.0, 3.0, 2.0], label="model")
    ax.legend(loc="upper left", bbox_to_anchor=(1.02, 1.0))
    ax.savefig("model.pdf", bbox_inches="tight")
    ax.savefig("slide.png", bbox_inches="tight", transparent=True)
```

- `bbox_inches="tight"` cuts the page to what is drawn with `pad_inches` around it, 0.1 unless
  given. Where a title, a label or a legend reaches past the figure, as the one beside the axes
  here, the page grows to hold it. The plot keeps its size;
  [`fig.tight_layout()`](plotting.md#grids-of-plots) keeps the page and changes the axes. The sizes
  are matplotlib's; those of a PNG file can differ by a few pixels, since matplotlib rounds the
  width of each letter to pixels there.
- `transparent=True` leaves out the white behind the figure and the axes, so that a slide's own
  color shows through. A PDF file never has any.

## SVG files

A figure is 460.8 by 345.6 points, 6.4 by 4.8 inches, with the axes in matplotlib's default box.
Text is written as SVG text in DejaVu Sans, matplotlib's font, as matplotlib writes it with
`svg.fonttype = "none"`, so it stays searchable and editable; a viewer without DejaVu Sans draws
it in Arial, Helvetica or another sans-serif font, and labels may then sit slightly off. Every
point of every line is written, about 15 bytes a point, so a line of a million points makes a
file of about 15 MB. An image is embedded as a PNG compressed with `zlib`, written in base64.
It costs about 0.5 bytes a cell for a smooth field and about 2.3 for random noise, so a 1000 by
1000 image makes a file of 0.5 to 2.3 MB.

## PNG files

`savefig` writes a PNG image when the file's name ends in `.png`, in any case, as matplotlib
does:

```python
import byplot as plt


def main() -> Raises[None, OSError | ValueError]:
    t = Array([0.0, 1.0, 2.0, 3.0])
    ax = plt.axes()
    ax.plot(t, t * t, marker="o", label="µ")
    ax.set_title("Growth of µ with ΔT")
    ax.legend()
    ax.savefig("growth.png")
```

The image is 640 by 480 pixels, the 6.4 by 4.8 inch figure at matplotlib's 100 dots an inch.
`savefig("growth.png", dpi=300)` draws it with 300 dots an inch, 1920 by 1440 pixels, for print:
the same plot, with every line and letter three times as many pixels across. The time and memory
a file takes grow with the square of `dpi`. An SVG or PDF file is drawn in points, not pixels, so
`dpi` changes nothing there. A `dpi` that is not positive panics, where matplotlib raises
`ValueError`.

A PNG has white behind it and every pixel fully opaque, unless it is
[transparent](#the-page). It is drawn with anti-aliasing: each edge
pixel takes the color by the share of it the shape covers, worked out exactly. Lines and
rectangles whose sides all run straight across or down, such as the axes' frame, ticks and grid
lines, are moved onto the pixel grid first, as matplotlib's snapping moves them, so they stay
sharp.

A line is cut to a margin around the image before it is drawn, as matplotlib cuts a path, so a
point at 1e20 or a bar of NaN height costs no more than one on the image. A dash pattern shorter
than a quarter of a pixel is drawn as a solid line, which is how it looks, and a marker wider
than the image is filled where each point puts it.

Text is drawn from the outlines of DejaVu Sans, compiled into Baryon, so a PNG looks the same on
every machine whether or not the font is installed. Its widths and kerning are the font's own,
so text is placed more exactly than in an SVG file, whose viewer draws the text. Text is not
hinted, so small text looks a little softer than matplotlib's.

A PNG or PDF file has these characters, and draws any other, such as Cyrillic or Chinese, as the
font's empty box:

| Characters | For |
| --- | --- |
| Printable ASCII, and the Greek letters with `ϕ`, `ϵ` and `ϑ` | Words, numbers and names of quantities |
| `⁰` to `⁹`, `⁺`, `⁻`, `ⁿ`, `₀` to `₉`, `ʰ`, `ᵐ`, `ˢ` | Powers and indices: `"B (W m⁻²)"`, `"x₀"` |
| `× · ± − √ ½ ∞ ∂ ∇ ∫ ∑ ∏ ≈ ≠ ≤ ≥ ≪ ≫ ∝ ∼ ≡ ∈ ⟨ ⟩ ⊥ ∥` | Formulas |
| `° ′ ″ µ ħ ℏ ℓ ☉ †` | Units and symbols |
| `→ ← ↔ ↑ ↓ – — …` | Arrows and dashes |
| `Å å Ä ä Ö ö Ü ü ß É é è ç Ø ø ñ` | Names and units: `"λ (Å)"`, `"Schrödinger"` |
| The other letters of Europe's Latin alphabets, `À` to `ž`, and `« » ¿ ¡ § © ® ¼ ¾ £ ¥ € ‘ ’ “ ” „ • ‰ ™` | Names and words: `"São Paulo"`, `"Čech"`, `"Łódź"` |

A [formula](plot-formulas.md), such as `r"m$^{-2}$"`, also has slanted letters and more signs.

The pixels are compressed with `zlib`, so a typical plot makes a file of about 50 kB. Drawing
costs about one step a pixel of the box around each piece of a line or shape, and a marker is
drawn once and copied onto each point, also where `scatter` gives each point a size of its own:
past 32 sizes they are rounded to a sixteenth of a pixel. Points of a line closer than a quarter of
a pixel to the last one kept are passed over, as matplotlib's path simplification passes them, and
of a stretch of a solid line narrower than a sixteenth of a pixel only the first, lowest, highest
and last point are drawn. So a line of a million points takes about a tenth of a second in a
`--release` build, and a quarter of a second when they are noise. The images are
not pixel-identical to matplotlib's, which hints its text and draws in its newer default font;
they show the same plot at the same size and place.

## PDF files

`savefig` writes a PDF file of one page when the file's name ends in `.pdf`, as matplotlib does:
`ax.savefig("growth.pdf")`. The page is the figure's size, 6.4 by 4.8 inches, and everything on
it stays a vector, lines, shapes and markers alike, so it prints sharp at any size and goes
straight into a LaTeX document with `\includegraphics`. Images go in at their own pixels, and the
reader stretches them, blending neighbouring pixels only where matplotlib would.

Text is written as text in DejaVu Sans, embedded in the file as a Type 3 font built from the
same outlines the PNG renderer draws, as matplotlib embeds fonts by default. A reader shows it
the same without the font installed, and can search and copy it, Greek letters and the minus
sign included. The file holds the outlines of the characters it uses, of those the
[PNG files](#png-files) section lists, and their widths and kerning are the font's own. The page and
the font are compressed with `zlib`, so a small plot makes a file of about 5 kB.
