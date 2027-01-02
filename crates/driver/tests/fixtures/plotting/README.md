# Ticks recorded from matplotlib, and reference plots

`ranges.txt` holds 310 axis ranges, one `vmin vmax` pair a line: ten written by hand, from
`0 10` to ranges near a large offset, and 300 drawn at random over magnitudes from 1e-6 to 1e8.
`matplotlib_ticks.txt` holds, for each range, two lines that matplotlib 3.11.2 wrote on Linux
x86-64: the positions its `MaxNLocator(nbins=9, steps=[1, 2, 2.5, 5, 10])` gives, as Python's
`repr`, and the labels its `ScalarFormatter` writes for them on an axis showing that range,
joined by `|`, then a space and the offset text. The build tests in
[`../../build/plotting.rs`](../../build/plotting.rs) compare `ticker`'s results with them line
for line, so the tests show that Baryon places and labels ticks as matplotlib does
(decision 0046) without Python running in the tests.

To record them again, run this in this directory:

```text
import matplotlib
matplotlib.use("svg")
import matplotlib.pyplot as plt
from matplotlib.ticker import MaxNLocator, ScalarFormatter

locator = MaxNLocator(nbins=9, steps=[1, 2, 2.5, 5, 10])
fig, ax = plt.subplots()
lines = []
for line in open("ranges.txt"):
    low, high = map(float, line.split())
    ticks = locator.tick_values(low, high)
    lines.append(" ".join(repr(float(tick)) for tick in ticks))
    ax.set_xlim(low, high)
    formatter = ScalarFormatter()
    formatter.set_axis(ax.xaxis)
    lines.append("|".join(formatter.format_ticks(ticks)) + " " + formatter.get_offset())
open("matplotlib_ticks.txt", "w").write("\n".join(lines) + "\n")
```

`log_ranges.txt` holds 176 positive ranges for logarithmic axes: eleven written by hand, from
a tenth of a decade to sixty decades, then every range of `ranges.txt` above 0.
`matplotlib_log_ticks.txt` holds five lines for each: the ticks matplotlib 3.11.2's
`LogLocator(subs=(1.0,), numticks=9)` gives, the labels its `LogFormatterSciNotation` writes for
them on an axis showing that range, joined by `|`, the same two for `LogLocator(subs="auto",
numticks=9)`, the minor ticks, and the ticks of `LogLocator(subs=(1.0,), numticks=3)`. The build
tests in [`../../build/plotting_log.rs`](../../build/plotting_log.rs) compare `ticker`'s results
with them. It was written with:

```text
import matplotlib
matplotlib.use("svg")
import matplotlib.pyplot as plt
from matplotlib.ticker import LogFormatterSciNotation, LogLocator

fig, ax = plt.subplots()
ax.set_xscale("log")
lines = []
for line in open("log_ranges.txt"):
    low, high = map(float, line.split())
    ax.set_xlim(low, high)
    formatter = LogFormatterSciNotation()
    formatter.set_axis(ax.xaxis)
    for subs in [(1.0,), "auto"]:
        ticks = LogLocator(subs=subs, numticks=9).tick_values(low, high)
        lines.append(" ".join(repr(float(tick)) for tick in ticks))
        lines.append("|".join(formatter.format_ticks(ticks)))
    ticks = LogLocator(subs=(1.0,), numticks=3).tick_values(low, high)
    lines.append(" ".join(repr(float(tick)) for tick in ticks))
open("matplotlib_log_ticks.txt", "w").write("\n".join(lines) + "\n")
```

`matplotlib_colormaps.txt` holds, for each colormap `cm` has and each one reversed, the colors
matplotlib 3.11.2's `colormaps[name](x, bytes=True)` gives at eleven values of `x`, from -0.5
to 1.5 and NaN, as red, green, blue and alpha bytes. The tests in
[`../../build/plotting_images.rs`](../../build/plotting_images.rs) draw each colormap over those
values with `imshow` and compare the pixels of the PNG inside the SVG with it. It was written
with:

```text
import matplotlib as m
names = "viridis plasma inferno magma cividis gray Greys coolwarm RdBu".split()
names += "Blues Reds Greens YlOrRd Spectral seismic bwr hot jet hsv".split()
xs = [-0.5, 0.0, 0.001, 0.1, 0.25, 0.5, 0.7, 0.999, 1.0, 1.5, float("nan")]
with open("matplotlib_colormaps.txt", "w") as f:
    for name in names + [n + "_r" for n in names]:
        colors = [m.colormaps[name](x, bytes=True) for x in xs]
        f.write(name + " " + " ".join(",".join(str(int(v)) for v in c) for c in colors) + "\n")
```

`polynomials.svg`, `offset.svg`, `shapes.svg`, `markers.svg`, `histogram.svg`, `grid.svg`,
`saddle.svg`, `auto.svg`, `logaxes.svg`, `lognarrow.svg`, `figures.svg`, `contours.svg`,
`saddles.svg`, `patches.svg`, `ticks.svg`, `twins.svg`, `annotations.svg`, `touches.svg`,
`norms.svg`, `logdata.svg`, `formulas.svg`, `slanted.svg`, `clabel.svg` and
`bars.svg` are Baryon's own output, checked by eye
against matplotlib's drawing of the same data and stored so any change to how a plot is drawn shows
up as a difference. When a change to drawing is intended, write them again from the programs in
`plotting.rs`, `plotting_images.rs`, which draws `grid.svg`, `saddle.svg` and `auto.svg`,
`plotting_log.rs`, which draws `logaxes.svg` and `lognarrow.svg`, `plotting_figures.rs`, which
draws `figures.svg` and `ticks.svg`, `plotting_contour.rs`, which draws `contours.svg` and
`saddles.svg`, and `plotting_patches.rs`, which draws `patches.svg`, and from `twins.byn`,
`annotations.byn`, `touches.byn`, `norms.byn`, `logdata.byn`, `formulas.byn`, `slanted.byn`, `clabel.byn` and
`bars.byn`, which
write their SVG file as `plot.svg`, and look at them before committing. `figures.svg` was also
compared with matplotlib 3.11.2's SVG of the same figure, drawn with `font.family` set to DejaVu
Sans: its text is placed within a thousandth of a point of matplotlib's, apart from labels whose
width is estimated. `contours.svg` and `saddles.svg` were compared with matplotlib's drawings of
the same grids: the lines and bands fall in the same places, the colors are the same bytes, and
only where a dash starts differs. `polynomials.svg` and `shapes.svg` were written again when dashed
lines took matplotlib's `"butt"` dash cap. `patches.svg` was compared with matplotlib's drawing of
the same patches: the shapes, colors, opacity and axis ranges agree; matplotlib draws the circle
and the ellipse as Bézier curves, Baryon as 128 sides. `ticks.svg` was compared with matplotlib's
drawing of the same figure: the ticks, their labels and the ranges agree. `twins.svg` was compared
with matplotlib's drawing of the same six plots, made with `twiny()` and `twinx()`: the shared
ranges, the ticks and labels on the far sides, the grids, the legend and the titles agree, and a
few y axes have fewer or more ticks, since matplotlib measures its own text for how many fit.
`annotations.svg` was compared with matplotlib's drawing of the same twelve plots, whose program
differs in `dict(` for the two structs: the arrows, heads, bends, boxes and lines of text agree,
apart from the side of a box or the start of an arrow that depends on an estimated width.
`touches.svg` was compared with matplotlib's drawing of the same six plots: ticks, turned text,
stars, legends and histograms agree. Bars and outlines of one plot lie in another order, and
matplotlib's `alpha` fades an edge too. `norms.svg` was compared with matplotlib's drawing of the
same six plots, with `LogNorm` for `norm="log"`, `fig.colorbar` and AstroPy's `imshow_norm`:
colors, the ticks of the colorbars, sizes, edges and the legend agree. `shapes.svg`, `markers.svg`,
`waves.png` and two files of `tutorial` were written again when `scatter`'s edges became 1 point
wide, as matplotlib 3.11 draws them, where they were 1.5. The diamond in `markers.svg` was written
again as matplotlib's square on a corner. `logdata.svg` was compared with matplotlib's drawing of
the same eight plots, made by the same calls: bars, outlines, error bars, bands, cells and limits
agree.

`tutorial` holds ten programs of the kinds matplotlib's beginner tutorials draw, `simple.byn` to
`scatter.byn`, each with the SVG file it writes, for
[`../../build/plotting_tutorial.rs`](../../build/plotting_tutorial.rs). They were compared with
matplotlib 3.11.2's drawings of the same data: the ranges, ticks, labels, colors, dashes, legends
and titles agree. To write one again after an intended change, run it with `baryon run` and look at
the file before committing.

`matplotlib_contour_ticks.txt` holds, for each range of `ranges.txt`, the levels matplotlib
3.11.2's `MaxNLocator(8)` gives with its default steps, as contour levels are chosen before
they are trimmed to the data. [`../../build/plotting_contour.rs`](../../build/plotting_contour.rs)
compares `ticker`'s with them. It was written with:

```text
from matplotlib.ticker import MaxNLocator

locator = MaxNLocator(8)
lines = []
for line in open("ranges.txt"):
    low, high = map(float, line.split())
    lines.append(" ".join(repr(float(t)) for t in locator.tick_values(low, high)))
open("matplotlib_contour_ticks.txt", "w").write("\n".join(lines) + "\n")
```

## PNG images

`waves.png` and `grid.png` are Baryon's own PNG output, from the programs in
[`../../build/plotting_png.rs`](../../build/plotting_png.rs), checked by eye against
matplotlib 3.11.2's PNG of the same plots: the same lines, dashes, markers, bands and colors in
the same places, with text in DejaVu Sans where matplotlib 3.11 draws its newer default font. The
tests read both files back and allow a color value to differ by one level, so the last bit of
`sin` and `cos` may differ between platforms. When a change to drawing is intended, write them
again from those programs and look at them before committing.

`formulas.png` is `formulas.byn`'s, byte for byte: the figure holds nothing that differs between
platforms.

## Formulas

`matplotlib_formulas.txt` holds 80 labels of astronomy and physics plots, each on a line of its own
and followed by its letters, as `letter x y size`, and its rules, as `rule x y width height`, for a
font size of 100, then an empty line. The build tests in
[`../../build/plotting_formulas.rs`](../../build/plotting_formulas.rs) compare what Baryon draws
with them, to half a point. matplotlib 3.11.2 wrote it, with the labels in `formulas.txt`, a line
each:

```text
from math import ceil

import matplotlib
from matplotlib.font_manager import FontProperties
from matplotlib.mathtext import MathTextParser

matplotlib.rcdefaults()
parser = MathTextParser("path")
lines = []
for label in open("formulas.txt", encoding="utf-8").read().splitlines():
    _, height, _, letters, rules = parser.parse(label, 72, FontProperties(size=100))
    lines.append(label)
    lines += [f"{chr(code)} {x:.2f} {y:.2f} {size:.1f}" for _, size, code, _, x, y in letters]
    lines += [f"rule {x:.2f} {y:.2f} {w:.2f} {h:.2f}" for x, y, w, h in rules]
    lines.append("")
open("matplotlib_formulas.txt", "w", encoding="utf-8").write("\n".join(lines))
```

Labels with a root or a tall bracket are not in the file: matplotlib draws those from another font.
`formulas.svg` and `formulas.png` were compared with matplotlib's drawing of the same two plots:
every text stands within 0.15 points of matplotlib's.

## PDF pages

`grid_page.txt` is the drawing operators of the page Baryon writes for the figure in
[`../../build/plotting_pdf.rs`](../../build/plotting_pdf.rs), as the program reads them back
from its PDF file. The file was drawn by poppler's `pdftoppm` and checked by eye against the PNG
of the same figure, and opened by MuPDF, which reported no errors and extracted the text,
Greek letters and the minus sign included. When a change to drawing is intended, write it
again from that program and look at the page before committing.

## DejaVu Sans

`crates/driver/library/dejavu_sans.byn` is written from matplotlib's own copy of
`DejaVuSans.ttf` by this script, run with `fontTools` installed, the font's path and the output
path as its arguments:

```text
import sys
import textwrap
from fontTools.ttLib import TTFont

font = TTFont(sys.argv[1])
cmap = font.getBestCmap()
glyf = font["glyf"]
hmtx = font["hmtx"]
chars = (
    [chr(c) for c in range(32, 127)] + list("×−°±µ·")
    + [chr(c) for c in range(0x3B1, 0x3CA) if c != 0x3C2] + list("ΓΔΘΛΞΠΣΦΨΩʰᵐˢ")
    + list("²³¹⁰⁴⁵⁶⁷⁸⁹⁺⁻ⁿ₀₁₂₃₄₅₆₇₈₉√∞∂∇∫∑∏≈≠≤≥≪≫∝∼≡→←↔↑↓⟨⟩ħℏℓ∈⊥∥′″…–—†☉½ςϕϵϑ")
    + list("ÅåÄäÖöÜüßÉéèçØøñ")
)
B64 = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"


def two(value, offset):
    value += offset
    assert 0 <= value < 4096
    return B64[value >> 6] + B64[value & 63]


def glyph(name):
    g = glyf[name]
    out = two(hmtx[name][0], 0)
    if g.numberOfContours == 0:
        return out
    coords, ends, flags = g.getCoordinates(glyf)
    start, parts = 0, []
    for end in ends:
        parts.append("".join(
            ("" if flags[k] & 1 else "~") + two(coords[k][0], 1024) + two(coords[k][1], 1024)
            for k in range(start, end + 1)
        ))
        start = end + 1
    return out + ".".join(parts)


names = [".notdef"] + [cmap[ord(c)] for c in chars]
index = {name: k for k, name in enumerate(names)}
data = ",".join(glyph(name) for name in names)
kerning = "".join(
    two(index[a], 0) + two(index[b], 0) + two(v, 2048)
    for (a, b), v in sorted(font["kern"].kernTables[0].kernTable.items())
    if a in index and b in index and a != ".notdef"
)
```

`codes` holds each character's Unicode code point as four hexadecimal digits, `"".join("%04X" %
ord(c) for c in chars)`. The script then writes `data`, `codes`, `kerning`, the characters and the
font's license notice, its `name` record 13 wrapped at 96 columns, into the file's functions and
docstring, with each long string cut into lines of at most 88 characters joined by `+`.

`crates/driver/library/dejavu_sans_latin.byn`, which the `gui` module's text reads and a plot whose labels need it, holds the
letters and signs of Europe's Latin alphabets that the first file leaves out. After the script
above, with its `glyph`, `cmap` and `chars`:

```text
latin = (
    [chr(c) for c in (*range(0xA1, 0x180), *range(0x218, 0x21C)) if c != 0xAD and chr(c) not in chars]
    + list("ẞ‘’‚“”„‡•‰‹›€™")
)
data = ",".join(glyph(cmap[ord(c)]) for c in latin)
```

`glyphs` holds `data` and `characters` holds `latin`, joined, cut into lines in the same way.

`crates/driver/library/dejavu_sans_math.byn`, which only formulas read, holds the slanted letters,
the signs that `dejavu_sans.byn` leaves out and four large signs. After the first script, with its
`two` and with `glyph` taking the font as its first argument, where `plain`, `oblique` and `display`
are matplotlib's `DejaVuSans.ttf`, `DejaVuSans-Oblique.ttf` and `DejaVuSansDisplay.ttf`:

```text
from string import ascii_letters

slanted = (
    sorted(ascii_letters) + [chr(c) for c in range(0x3B1, 0x3CA)] + list("ϕϵϑϖϱÅħℓ")
)
upright = (
    list("Υ⊙⊕⊗⊖⋆∗≃≅≲≳∓÷∘∙⋅⋯∣‖∅∀∃∉⊂⊃⊆⊇∪∩∧∨⇒⇐⇔↦⌊⌋⌈⌉")
    + [chr(c) for c in (0x300, 0x301, 0x302, 0x303, 0x304, 0x306, 0x307, 0x308, 0x20D7)]
)
sources = [(slanted, oblique), (upright, plain), (list("∑∏∫∮"), display)]
glyphs = [glyph(font, font.getBestCmap()[ord(c)]) for chars, font in sources for c in chars]
index = {oblique.getBestCmap()[ord(c)]: k + 1 for k, c in enumerate(slanted)}
kerning = "".join(
    two(index[a], 0) + two(index[b], 0) + two(v, 2048)
    for (a, b), v in sorted(oblique["kern"].kernTables[0].kernTable.items())
    if a in index and b in index
)
data = ",".join(["AA"] + glyphs)
```

The empty outline `AA` comes first, for a character the font lacks.

`matplotlib_arrows.txt` holds the corners of the arrows of six `quiver` calls, a line an arrow: the
name of the picture, then across and down for each of eight corners, in points from the figure's top
left. The build tests in [`../../build/plotting_fields.rs`](../../build/plotting_fields.rs) draw the
same six and compare. matplotlib 3.11.2 wrote it with:

```text
import matplotlib
import numpy as np

matplotlib.use("Agg")
import matplotlib.pyplot as plt, re
matplotlib.rcdefaults()
x=np.linspace(-2,2,5);y=np.linspace(-1,1,4);X,Y=np.meshgrid(x,y);U=-Y;V=X.copy();V[0,0]=np.nan
out=[]
for name,args,kw in [("uv",(X,Y,U,V),{}),("xy",(X,Y,U,V),dict(angles="xy",scale_units="xy",scale=2,pivot="middle",width=.01)),
  ("tip",(x,y,U,V),dict(angles="xy",pivot="tip",scale_units="inches")),("values",(X,Y,U,V,np.hypot(X,Y)),dict(scale=30,scale_units="height")),
  ("bare",(X,Y,U,V),dict(headwidth=0,headlength=0,headaxislength=0,pivot="middle")),
  ("wide",(X,Y,U,V),dict(headwidth=6,headlength=8,headaxislength=6,width=.005))]:
    fig,ax=plt.subplots();q=ax.quiver(*args,**kw);fig.canvas.draw()
    v=q._make_verts(q.XY,q.U,q.V,q.angles); v=np.ma.filled(v,np.nan)
    p=v*q._trans_scale+ax.transData.transform(q.XY)[:,None,:]
    p=p*0.72; p[:,:,1]=345.6-p[:,:,1]
    for a in p:
        if np.isfinite(a[0,0]): out.append(name+" "+" ".join(f"{c:.3f}" for c in a.ravel()))
open("matplotlib_arrows.txt","w").write("\n".join(out)+"\n")
```

`matplotlib_keys.txt` holds five keys of `quiverkey`, a line each: across and down for each of the
arrow's eight corners, as above, then how far across its label is aligned, and the label. The build
test `a_key_shows_how_long_a_unit_is` draws the same and compares. It was written with:

```text
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt, numpy as np
matplotlib.rcdefaults()
x=np.linspace(-2,2,5);y=np.linspace(-1,1,4);X,Y=np.meshgrid(x,y)
fig,ax=plt.subplots();a=ax.quiver(X,Y,-Y,X);b=ax.quiver(X,Y,X,Y,scale=4,scale_units="inches",width=.01,pivot="middle")
c=ax.quiver(X,Y,X,Y,angles="xy",scale_units="xy",scale=5)
keys=[ax.quiverkey(a,.9,1.05,2,"2 m/s",labelpos="E"),ax.quiverkey(a,.2,1.05,1,"one",labelpos="W"),
  ax.quiverkey(b,.75,.95,3,"three",coordinates="figure",angle=30),
  ax.quiverkey(b,1,.5,2,"two",labelpos="S",coordinates="data",labelsep=.2),
  ax.quiverkey(c,1,.3,1,"up",labelpos="E",coordinates="inches",angle=90)]
fig.canvas.draw();out=[]
for k in keys:
    p=k.vector.get_paths()[0].vertices[:8]*k.Q._trans_scale+k.get_transform().transform((k.X,k.Y))
    p=p*.72;p[:,1]=345.6-p[:,1]
    out.append(" ".join(f"{v:.3f}" for v in p.ravel())+f" {k.text.get_position()[0]*.72:.3f} {k.label}")
open("matplotlib_keys.txt","w").write("\n".join(out)+"\n")
```

`matplotlib_limits.txt` holds the ends of the error bars of three plots with limits, a line each: the
plot, the mark as matplotlib numbers or names it (8 to 11 are arrows left, right, up and down), its
size, the width of its line, and how far across and down it is. The build tests in
[`../../build/plotting_limits.rs`](../../build/plotting_limits.rs) draw the same and compare. It was
written with:

```text
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt, numpy as np
matplotlib.rcdefaults()
x=np.array([.5,1,1.5,2]);y=np.array([1,.7,.55,.42]);up=np.array([False,True,True,False]);low=np.array([False,False,True,True])
out=[]
def put(name,draw):
    fig,ax=plt.subplots();bars=draw(ax);fig.canvas.draw()
    for line in bars[1]:
        for a,b in ax.transData.transform(line.get_xydata()):
            out.append(f"{name} {line.get_marker()} {line.get_markersize():.3f} {line.get_markeredgewidth():.1f} {a*.72:.3f} {345.6-b*.72:.3f}")
put("down",lambda ax:ax.errorbar(x,y,yerr=.1,uplims=True))
put("mixed",lambda ax:ax.errorbar(x,y,yerr=.2*y,xerr=.1*x,uplims=up,lolims=low,xlolims=True,capsize=4,capthick=2,fmt="o"))
def turned(ax):
    ax.invert_xaxis();return ax.errorbar(x,y,xerr=.2*x,xuplims=up,xlolims=low)
put("turned",turned)
open("matplotlib_limits.txt","w").write("\n".join(sorted(out))+"\n")
```

`matplotlib_layouts.txt` holds where matplotlib 3.11.2 puts the axes of three figures: two lines an
axes, the name of the figure with the left, top, width and height of the frame in points from the
figure's top left, then its tick labels and its legend's. The build tests in
[`../../build/plotting_layout.rs`](../../build/plotting_layout.rs) draw the same three and compare.
It was written with:

```text
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt, numpy as np
matplotlib.rcdefaults()
x=np.linspace(0,10,200);y=np.sin(x);d=np.linspace(0,1,11);t=np.linspace(0,2*np.pi,100)
tight,a=plt.subplots(2,2,figsize=(10,8),sharex=True,sharey=True);a=a.ravel()
a[0].plot(x,y);a[1].plot(x,2*y,",");a[2].step(x[::10],y[::10],where="mid",label="mid");a[2].step(x[::10],y[::10],label="pre")
a[2].legend(title="where",ncols=2);a[2].set_xlabel("t");a[3].axvspan(1,3,label="span");a[3].hlines([-1,1],2,8);a[3].vlines([4,6],-1.5,1.5);a[3].legend()
tight.tight_layout()
ratios,a=plt.subplots(2,1,sharex=True,height_ratios=[3,1])
a[0].errorbar(d,d*d,.05,fmt="o",markersize=4,label="data");a[0].plot(d,d*d,label="fit");a[0].bar(d,.1*d,.02,label="bars");a[0].legend();a[1].plot(d,d-d*d);a[1].set_ylim(0,.3)
scales,a=plt.subplots(2,2,width_ratios=[1,2]);a=a.ravel()
a[0].plot(np.cos(t),np.sin(t));a[0].axis("equal");a[1].plot(np.cos(t),np.sin(t));a[1].set_aspect("equal");a[2].plot(np.cos(t),np.sin(t));a[2].axis("off")
a[3].plot(3*np.cos(t),np.sin(t));a[3].axis("equal");a[3].fill_between(t,np.sin(t),.5)
out=[]
for name,fig in [("tight",tight),("ratios",ratios),("scales",scales)]:
    fig.canvas.draw();f=72/fig.dpi;H=fig.get_figheight()*72
    for ax in fig.axes:
        if ax.axison:
            b=ax.get_window_extent();out.append(name+" "+" ".join(f"{v:.2f}" for v in (b.x0*f,H-b.y1*f,b.width*f,b.height*f)))
            words=[k.label1.get_text() for i in (ax.xaxis,ax.yaxis) for k in i._update_ticks() if k.label1.get_visible() and k.label1.get_text()]
            if ax.get_legend(): words+=[w.get_text() for w in ax.get_legend().get_texts()]
            out.append("  "+" ".join(words))
open("matplotlib_layouts.txt","w").write("\n".join(out)+"\n")
```

`matplotlib_streams.txt` holds the lines matplotlib 3.11.2's `streamplot` finds for the five flows
of `streams.byn`: a line each, the name of the flow, how many points the line has, and its first,
middle and last point on the page, in points from the figure's top left. The build test in
[`../../build/plotting_streams.rs`](../../build/plotting_streams.rs) draws the same five and
compares. It was written with:

```text
import matplotlib
matplotlib.use("Agg")
import matplotlib.pyplot as plt, numpy as np
matplotlib.rcdefaults()
x=np.linspace(-3,3,100);y=np.linspace(-3,3,80);X,Y=np.meshgrid(x,y);U=-1-X*X+Y;V=1+X-Y*Y
hole=U.copy();hole[35:45,40:60]=np.nan
calls=[("plain",U,{}),("spread",U,dict(density=(.5,1),num_arrows=2,arrowsize=2)),
("seeds",U,dict(start_points=[[-2,-2],[0,0],[1,1],[3,2.5]],num_arrows=0)),
("forward",U,dict(density=.5,broken_streamlines=False,integration_direction="forward",maxlength=.5,minlength=.2,arrowstyle="->")),
("hole",hole,dict(density=2,integration_direction="backward"))]
out=[]
for name,u,kw in calls:
    fig,ax=plt.subplots();s=ax.streamplot(X,Y,u,V,**kw);fig.canvas.draw()
    for line in s.lines.get_segments():
        p=ax.transData.transform(line)*.72;p[:,1]=345.6-p[:,1]
        ends=" ".join(f"{v:.3f}" for q in (p[0],p[len(p)//2],p[-1]) for v in q)
        out.append(f"{name} {len(p)} {ends}")
open("matplotlib_streams.txt","w").write("\n".join(out)+"\n")
```

`matplotlib_scales.txt` holds what matplotlib 3.11.2 makes of a few values under `SymLogNorm`,
`PowerNorm` and `TwoSlopeNorm`, and the ticks and their names on the colorbars, in the order in which
`scales_of_color_follow_matplotlib` prints them: six digits of `norm(values)`, and for a bar

```python
fig.canvas.draw()
shown = [v for v in cb.ax.get_yticks() if cb.vmin <= v <= cb.vmax]
print([round(float(cb.norm(v)), 3) for v in shown])
print([label.get_text() for label in cb.ax.get_yticklabels()])  # without "$\mathdefault{" and "}$"
```

A bar with no tick in view is written as one below it, `[-1.0]`, without a name.

`matplotlib_classes.txt` holds the colors that matplotlib 3.11.2 gives nine values under scales of
`BoundaryNorm`, the parts of the scale it gives them under `CenteredNorm`, and after each where the
ticks of the colorbar are, as parts of its height, with their names.
`classes_of_color_follow_matplotlib` prints the same:

```python
values = np.array([-2, 0, 0.5, 4, 4.5, 5, 6.9, 7, 30])
many = np.arange(13.0) * 0.5 - 2
out = []
def bar(ax, mapped):
    cb = ax.figure.colorbar(mapped, ax=ax); ax.figure.canvas.draw()
    low, high = cb.ax.get_ylim()
    inside = [low <= v <= high for v in cb.ax.get_yticks()]
    shown = cb.ax.get_yticks()[inside]
    out.append(str([round(float(cb.ax.transAxes.inverted().transform(cb.ax.transData.transform((0, v)))[1]), 3) for v in shown]))
    out.append(str([t.get_text() for t, a in zip(cb.ax.get_yticklabels(), inside) if a]))
for b, n, e in [([0, 4, 5, 7], 256, "neither"), ([0, 4, 5, 7], 256, "min"), ([0, 4, 5, 7], 256, "max"),
                ([0, 4, 5, 7], 200, "both"), ([0, 4, 5, 7], 3, "neither"), ([0, 7], 256, "neither"),
                ([0, 7], 256, "max"), (many, 256, "neither"), ([0, 2.5, 2.7, 3], 256, "min"), ([0, 1, 2, 3, 4], 256, "neither")]:
    norm = BoundaryNorm(b, n, extend=e)
    fig, ax = plt.subplots()
    m = ax.imshow(values[None, :], norm=norm)
    out.append(" ".join("%02x%02x%02x" % tuple(c[:3]) for c in m.to_rgba(values, bytes=True)))
    bar(ax, m)
for norm in [CenteredNorm(), CenteredNorm(5), CenteredNorm(1, 10), CenteredNorm(1, -10)]:
    fig, ax = plt.subplots()
    m = ax.imshow(values[None, :], norm=norm)
    out.append("[" + ", ".join("%.6f" % v for v in norm(values)) + "]")
    bar(ax, m)
text = "\n".join(out).replace("$\\mathdefault{", "").replace("}$", "")
open("matplotlib_classes.txt", "w").write(text + "\n")
```

`matplotlib_hexagons.txt` holds the cells that matplotlib 3.11.2's `hexbin` draws of 300 points in
six ways: how many, and the ends of the colors, then of every third cell where its
middle is on the page, in points from the top left corner, and its value.
`hexagons_follow_matplotlib` draws the same:

```python
k = np.arange(300.0)
x = k * 0.618034 % 1.0 * 4.0
y = k * 0.414214 % 1.0 * x
c = k * 0.732051 % 1.0 - 0.5
out = []
def write(ax, cells):
    ax.figure.canvas.draw()
    low, high = cells.get_clim()
    every = zip(cells.get_offsets(), cells.get_array())
    drawn = [(at, v) for at, v in every if not np.ma.is_masked(cells.norm(v))]
    out.append(f"{len(drawn)} {low:.6f} {high:.6f}")
    log = ax.get_xscale() == "log"
    for at, v in drawn[::3]:
        across, up = ax.transData.transform(10 ** at if log else at) * 72 / ax.figure.dpi
        out.append(f"{across:.6f} {345.6 - up:.6f} {v:.6f}")
for given in [dict(gridsize=8), dict(gridsize=(5, 4), mincnt=2), dict(C=c, gridsize=7),
              dict(C=c, gridsize=(4, 4), reduce_C_function=np.sum, mincnt=3),
              dict(gridsize=6, extent=(1, 2, 0, 1.5), bins="log"),
              dict(gridsize=6, xscale="log", yscale="log")]:
    fig, ax = plt.subplots()
    log = "xscale" in given
    write(ax, ax.hexbin(x + 0.01 if log else x, y + 0.01 if log else y, **given))
open("matplotlib_hexagons.txt", "w").write("\n".join(out) + "\n")
```

`matplotlib_bands.txt` holds what matplotlib 3.11.2's `contourf` makes of two fields through scales
of color: the color of each band, what is below the first level and above the last among them, and
in the line after it where the ticks of the colorbar are, as parts of its height. `bands_follow_matplotlib`
prints the same:

```python
x = np.linspace(-3, 3, 31)
X, Y = np.meshgrid(x, x)
z = 1000 * np.exp(-X * X - Y * Y)
w = X * 20 * np.exp(-0.3 * (X * X + Y * Y)) + 3
out = []
def case(values, *levels, **more):
    fig, ax = plt.subplots()
    bands = ax.contourf(x, x, values, *levels, **more)
    out.append(" ".join([to_hex(c)[1:] for c in bands.get_facecolor()]))
    cb = fig.colorbar(bands); fig.canvas.draw()
    low, high = cb.ax.get_ylim()
    near = 1e-9 * abs(high - low)
    inside = [low - near <= v <= high + near for v in cb.ax.get_yticks()]
    shown = cb.ax.get_yticks()[inside]
    part = lambda v: cb.ax.transAxes.inverted().transform(cb.ax.transData.transform((0, v)))[1]
    out.append(str([abs(round(float(part(v)), 3)) for v in shown]))
    plt.close(fig)
case(z, norm=colors.LogNorm())
case(z, 4, norm=colors.LogNorm())
case(z, [0.1, 1, 3, 30, 100, 1000], cmap="inferno", norm=colors.LogNorm(), extend="min")
case(z, [1, 10, 100], norm=colors.LogNorm(0.1, 1000), extend="both")
case(w, [-10, -5, 0, 2, 4, 16], vmin=-5, vmax=10)
case(w, 12, cmap="RdBu_r", norm=colors.TwoSlopeNorm(0))
case(w, cmap="RdBu_r", norm=colors.CenteredNorm(), extend="both")
case(w, [-10, -5, 0, 2, 4, 16], norm=colors.CenteredNorm(2, 9), extend="max")
case(w, 20, norm=colors.BoundaryNorm([-15, 0, 5, 20], 256))
case(z, [0, 1, 10, 100, 1000], norm=colors.PowerNorm(0.5))
case(w, [-10, -1, 0, 1, 10], norm=colors.SymLogNorm(1, vmin=-20, vmax=20))
open("matplotlib_bands.txt", "w").write("\n".join(out) + "\n")
```

`matplotlib_lines.txt` holds the color of each line of `contour` of the same two fields, and how many
dashes and gaps its pattern has. `lines_follow_matplotlib` prints the same:

```python
out = []
def case(values, *levels, **more):
    fig, ax = plt.subplots()
    lines = ax.contour(x, x, values, *levels, **more)
    hues = [to_hex(c)[1:] for c in lines.get_edgecolor()]
    dashed = [0 if dash is None else len(dash) for _, dash in lines.get_linestyle()]
    out.append(" ".join(hues) + " " + str(dashed))
    plt.close(fig)
some = [-10, -5, 0, 2, 4, 16]
case(z, norm=colors.LogNorm())
case(z, 4, norm=colors.LogNorm(), linestyles="dashdot")
case(z, [1, 10, 100], norm=colors.LogNorm(0.1, 1000), cmap="magma")
case(z, [30], norm=colors.LogNorm())
case(w, some, vmin=-5, vmax=10, linestyles=":")
case(w, 12, cmap="RdBu_r", norm=colors.TwoSlopeNorm(0))
case(w, cmap="RdBu_r", norm=colors.CenteredNorm())
case(w, some, norm=colors.BoundaryNorm([-15, 0, 5, 20], 256))
case(z, [1, 10, 100, 1000], norm=colors.PowerNorm(0.5))
case(w, [-10, -1, 0, 1, 10], norm=colors.SymLogNorm(1, vmin=-20, vmax=20))
case(w, some, colors="k")
case(w, some, colors="k", linestyles="solid")
case(w, [2])
open("matplotlib_lines.txt", "w").write("\n".join(out) + "\n")
```

`matplotlib_margins.txt` holds the ranges and scales that matplotlib 3.11.2 shows where a program sets
one end of a range, a margin, or the `range` of a histogram, and the counts of those histograms.
`margins.byn` prints the same:

```python
x = np.linspace(1, 5, 9)
y = x * x
def new(): return plt.subplots()[1]
def show(ax):
    print(" ".join(f"{v:.6g}" for v in (*ax.get_xlim(), *ax.get_ylim())), ax.get_xscale(), ax.get_yscale())
ax = new(); ax.plot(x, y); ax.set_ylim(bottom=0); show(ax)
ax = new(); ax.plot(x, y); ax.set_ylim(top=30); ax.set_xlim(left=0); ax.plot(2 * x, 2 * y); show(ax)
ax = new(); ax.plot(x, y); ax.invert_yaxis(); ax.set_ylim(bottom=40); ax.set_xlim(right=-1); show(ax)
ax = new(); ax.semilogy(x, y); ax.set_ylim(top=100); show(ax)
ax = new(); ax.set_xlim(left=-2); show(ax)
ax = new(); ax.plot(x, y); ax.margins(0.1); show(ax)
ax = new(); ax.plot(x, y); ax.margins(0, 0.2); show(ax)
ax = new(); ax.margins(x=0); ax.plot(x, y); show(ax)
ax = new(); ax.plot(x, y); ax.margins(y=-0.1); show(ax)
ax = new(); ax.loglog(x, y); ax.margins(0.1); show(ax)
ax = new(); ax.bar(x, y); ax.margins(x=0.2, y=0.3); show(ax)
ax = new(); ax.imshow(np.outer(x, y)); ax.margins(0.1); show(ax)
ax = new(); ax.plot(x, y); ax.set_xmargin(0.5); ax.set_ymargin(0); show(ax)
def counts(values):
    print(" ".join(f"{v:.6g}" for v in values))
ax = new(); n, edges, _ = ax.hist(y, bins=4, range=(0, 20)); counts(n); counts(edges); show(ax)
ax = new(); n, edges, _ = ax.hist(y, bins=4, range=(0, 20), density=True, log=True); counts(n); show(ax)
ax = new(); n, edges, _ = ax.hist(y, bins=3, range=(0, 9), weights=x, orientation="horizontal", log=True); counts(n); show(ax)
ax = new(); n, edges, _ = ax.hist(y, [0, 4, 30], range=(0, 1), log=True, histtype="step"); counts(n); show(ax)
ax = new(); n, edges, _ = ax.hist([1, 2, 2, 3], 2, range=(0, 4)); counts(n); show(ax)
```

`matplotlib_places.txt` holds where matplotlib 3.11.2 puts six axes and their colorbars, left, top,
width and height in points, then the sizes of pages saved with `bbox_inches="tight"`.
`places.byn` draws the same:

```python
x = np.linspace(-3, 3, 61)
z = np.exp(-x[None] ** 2 - x[:, None] ** 2) * 1000 + 1
fig, axs = plt.subplots(2, 3, figsize=(13, 8))
a = axs.ravel()
def bar(k, drawn, **kw):
    made = fig.colorbar(drawn, ax=a[k], **kw)
    fig.canvas.draw()
    for box in (a[k].get_position(), made.ax.get_position()):
        out.append(" ".join(f"{v:.2f}" for v in (box.x0 * 936, 576 - box.y1 * 576, box.width * 936, box.height * 576)))
bar(0, a[0].imshow(z), orientation="horizontal", label="counts")
bar(1, a[1].imshow(z, aspect="auto", norm="log"), orientation="horizontal", shrink=0.7, pad=0.2)
bar(2, a[2].imshow(z), shrink=0.6, pad=0.02, label="c")
bar(3, a[3].contourf(x, x, z, [1, 10, 100, 200, 500]), orientation="horizontal", label="lev", aspect=30, fraction=0.1)
bar(4, a[4].pcolormesh(x, x, z), orientation="horizontal", ticks=[0, 500, 1000])
bar(5, a[5].imshow(z, norm=colors.PowerNorm(0.5)), orientation="horizontal", aspect=5)
def size(name):
    text = open(name, "rb").read().decode("latin-1")
    found = re.search(r'width="([\d.]+)pt" height="([\d.]+)pt"|MediaBox \[ 0 0 ([\d.]+) ([\d.]+)', text)
    out.append(" ".join(f"{float(v):.2f}" for v in found.groups() if v))
fig, ax = plt.subplots()
ax.plot([0, 1, 2], [1, 3, 2], label="a")
ax.set_xlabel("time")
ax.set_title("A title that is much longer than the axes are wide, " * 2)
ax.legend(loc="upper left", bbox_to_anchor=(1.02, 1))
fig.savefig("wide.svg", bbox_inches="tight"); size("wide.svg")
fig.savefig("wide.pdf", bbox_inches="tight", pad_inches=0.3); size("wide.pdf")
fig, a = plt.subplots(1, 2, figsize=(7, 3))
a[0].scatter([1, 2], [3, 4], alpha=0.5); a[0].axis("off")
fig.colorbar(a[1].imshow([[1, 2], [3, 4]]), ax=a[1], label="counts", orientation="horizontal")
a[1].inset_axes([0.5, 0.5, 0.4, 0.4]); fig.suptitle("both")
fig.savefig("small.svg", bbox_inches="tight"); size("small.svg")
fig.savefig("small.png", dpi=150, bbox_inches="tight", transparent=True)
out.append("%d %d" % plt.imread("small.png").shape[1::-1])
open("matplotlib_places.txt", "w").write("\n".join(out) + "\n")
```

`matplotlib_areas.txt` holds the ranges that matplotlib 3.11.2 shows round areas on their side and on
one another, steps and lines without ends, each with the sides of what is drawn there: left, right,
bottom and top. `areas.byn` prints the same. `PolyCollection`, `StepPatch` and `Line2D` come from
matplotlib's `collections`, `patches` and `lines`:

```python
x = np.linspace(0, 10, 21); a = 2 + np.sin(x); b = 1 + 0.1 * x; c = 2 - 0.15 * x
fig, axs = plt.subplots(3, 4, figsize=(16, 10)); A = axs.ravel()
A[0].fill_betweenx(x, a, b); A[0].fill_betweenx(x, a, 4, where=a > 2.5)
A[1].fill_between(x, a, b, where=a > b); A[1].fill_between(x, a, 0.5, where=a < b)
A[1].fill_between(x, 1.5, 1.0, where=x > 7.2)
A[2].stackplot(x, [a, b, c]); A[3].stackplot(x, [a, b, c], baseline="sym")
A[4].stackplot(x, [a, b, c], baseline="wiggle"); A[5].stackplot(x, [a, b, c], baseline="weighted_wiggle")
A[6].stairs([1, 3, 2], [0, 1, 3, 4]); A[6].stairs([1, 2, 1], baseline=None)
A[7].stairs([1, np.nan, 2, 3], fill=True); A[7].stairs([2, 1], [1, 2, 4], baseline=0.5)
A[8].stairs([1, 3, 2], orientation="horizontal"); A[8].axline((1, 1), (2, 2))
A[9].plot(x, a); A[9].axline((0, 0), slope=0.5); A[9].axline((5, 2), slope=-0.5)
A[9].axline((5, 2), slope=0); A[9].axline((3, 2), slope=np.inf)
A[10].loglog(x[1:], a[1:]); A[10].axline((1, 1), (2, 1.5))
A[11].axline((1, 2), slope=3); A[11].invert_xaxis()
for ax in A:
    print(" ".join(f"{v:.6g}" for v in (*ax.get_xlim(), *ax.get_ylim())))
    for one in ax.get_children():
        if isinstance(one, PolyCollection): points = np.vstack([p.vertices for p in one.get_paths()])
        elif isinstance(one, StepPatch): points = one.get_path().vertices
        elif isinstance(one, Line2D) and len(one.get_xdata()) > 2: points = one.get_xydata()
        else: continue
        low, high = np.nanmin(points, axis=0), np.nanmax(points, axis=0)
        print("  " + " ".join(f"{v:.6g}" for v in (low[0], high[0], low[1], high[1])))
```

`matplotlib_groups.txt` holds the heights and edges that matplotlib 3.11.2 gives for histograms of
several sets of data, then the ranges it shows round them and round lines with markers at some
points and lines in steps. `groups.byn` prints the same:

```python
i=np.arange(60.); a=3*np.sin(.7*i); i=np.arange(90.); b=2+np.sin(1.3*i*i); c=.05*np.arange(30.)
w=[a*a,b*b,c+1]; s=[a,b,c]
fig,A=plt.subplots(4,4,figsize=(18,16)); A=A.ravel()
def t(r):
    for row in r[0]: print("  "+" ".join(f"{v:.6g}" for v in row))
    print("  "+" ".join(f"{v:.6g}" for v in r[1]))
t(A[0].hist(s)); t(A[1].hist(s,6,stacked=True,color=["r","0.5","tab:cyan"]))
t(A[2].hist(s,7,histtype="step",density=True)); t(A[3].hist(s,7,histtype="step",stacked=True,density=True))
t(A[4].hist(s,7,histtype="stepfilled",stacked=True,alpha=.5)); t(A[5].hist(s,[-3,-1,0,.5,4],orientation="horizontal"))
t(A[6].hist(s,5,orientation="horizontal",stacked=True,cumulative=True)); t(A[7].hist(s,5,weights=w,density=True,cumulative=True,edgecolor="k"))
t(A[8].hist(s,5,range=(-1,3),log=True)); t(A[9].hist(s,5,histtype="barstacked",linewidth=2,edgecolor="w"))
t(A[10].hist(s,5,histtype="step",stacked=True,orientation="horizontal")); t(A[11].hist(s,6,histtype="step",linewidth=2))
x=np.linspace(0,6,13); y=np.sin(x)
A[12].plot(x,y,"o-",markevery=3); A[12].plot(x,y+1,"s--",markevery=5,drawstyle="steps-mid",label="mid")
A[13].plot(x,y,marker="o",drawstyle="steps"); A[13].plot(x,y+1,marker="o",drawstyle="steps-post")
A[14].step(x,y,"o-",where="mid",label="k"); A[14].step(x,y-1,marker="x",markersize=10)
A[15].semilogy([1,2,3,4],[1,10,100,50],"o-",markevery=2,drawstyle="steps-pre")
for q in A: print(" ".join(f"{v:.6g}" for v in (*q.get_xlim(), *q.get_ylim())))
```

`matplotlib_symlog.txt` holds the ranges that matplotlib 3.11.2 shows on twelve axes with the scale
`"symlog"`, then the ticks of the first eleven: the axis, how far across or down the page the tick is,
in points, and its label without the markup. `symlog.byn` prints the ranges and draws the ticks:

```python
x=np.linspace(-5,5,101); y=np.sign(x)*abs(x)**5; s=.01*np.sin(3*x)*np.exp(abs(x))
fig,A=plt.subplots(3,4,figsize=(18,12)); A=A.ravel()
A[0].plot(x,y); A[0].set_yscale("symlog"); A[0].grid()
A[1].plot(x,s,"o-",markersize=3); A[1].set_yscale("symlog",linthresh=.01); A[1].axhline(0,color="k")
A[2].plot(y,x); A[2].set_xscale("symlog",linthresh=.5,linscale=.3)
A[3].plot(y,y*1000); A[3].set_xscale("symlog"); A[3].set_yscale("symlog",linthresh=10,linscale=2)
A[4].plot(x,.2*x); A[4].set_yscale("symlog")
A[5].bar([0,1,2,3],[5,-300,40,20000]); A[5].set_yscale("symlog",linthresh=10)
A[6].plot(x,y*1e12); A[6].set_yscale("symlog",linthresh=1e-3)
A[7].plot(x,y); A[7].set_yscale("symlog",linthresh=1); A[7].set_ylim(-50,1e6); A[7].invert_yaxis()
A[8].scatter(y,s); A[8].set_xscale("symlog",linthresh=1); A[8].set_xlim(0,3000); A[8].fill_between(y,s,.5,alpha=.3)
A[9].plot(x,3+abs(y)); A[9].set_yscale("symlog")
A[10].plot(x,y); A[10].set_yscale("symlog",linthresh=5); A[10].set_aspect("equal")
A[11].plot(y,y); A[11].set_xscale("symlog",linthresh=5); A[11].axline((0,0),(10,100),color="r"); A[11].semilogy(y,abs(y)+1)
for q in A: print(" ".join(f"{v:.6g}" for v in (*q.get_xlim(),*q.get_ylim())))
fig.canvas.draw()
for q in A[:11]:
    for axis, up in ((q.xaxis, False), (q.yaxis, True)):
        if axis.get_scale() == "symlog":
            low, top = sorted(axis.get_view_interval())
            for at, text in zip(axis.get_majorticklocs(), axis.get_majorticklabels()):
                if low <= at <= top:
                    x, y = q.transData.transform((q.get_xlim()[0], at) if up else (at, q.get_ylim()[0]))
                    label = re.sub(r"[^-0-9. ×]", "", text.get_text().replace(r"\times", "×"))
                    place = 864 - y * 0.72 if up else x * 0.72
                    print("xy"[up], f"{place:.3f}", label.replace("-", "−").replace(" ", ""))
```

`matplotlib_figure_labels.txt` holds the ranges that matplotlib 3.11.2 shows on six axes with lines
from `hlines` and `vlines`, then where `tight_layout` puts their grid beside the labels of the whole
figure: its left, right, lower and upper edge. `figure_labels.byn` prints the same, and
`figure_labels.svg` is its drawing:

```python
fig, a = plt.subplots(2, 3); a = a.ravel()
at = np.array([1.0, 2.0, 4.0]); top = np.array([3.0, 1.0, 2.0])
a[0].hlines([1, 2], 0, 5, colors="r", linestyles="dashed", label="limit"); a[0].legend()
a[1].vlines(at, 0, top); a[2].vlines([1, 2, 4], 0, [3, 1, 2], "g", linewidth=4)
a[3].hlines([1, 2], [0, 1], [5, 3]); a[4].hlines(at, top, 6, "k", "dotted")
a[5].hlines(at, 0.5, top); a[5].vlines([0.5], 1, 4); a[4].vlines([0.5, 1], [1, 2], [4, 3])
for q in a: print("%.6g %.6g %.6g %.6g" % (*q.get_xlim(), *q.get_ylim()))
fig.suptitle("Limits", y=0.97); fig.supxlabel("time (s)\nsince launch")
fig.supylabel("height $h$ (m)")
fig.tight_layout()
p = fig.subplotpars; print("%.4f %.4f %.4f %.4f" % (p.left, p.right, p.bottom, p.top))
```

`matplotlib_pies.txt` holds the ranges that matplotlib 3.11.2 shows on eight pies. `pies.byn` prints the
same, and `pies.svg` is its drawing, which was laid beside matplotlib's:

```python
fig, a = plt.subplots(2, 4, figsize=(12, 6)); a = a.ravel()
s = np.array([15.0, 30, 45, 10]); n = ["hydrogen", "helium", "dust", "other"]
a[0].pie(s, labels=n, autopct="%1.1f%%")
a[1].pie([1, 2, 3], explode=[0, 0.1, 0.2], startangle=90, colors=["gold", "tab:red"])
a[2].pie(s, labels=n, wedgeprops=dict(width=0.4, edgecolor="w", linewidth=3), radius=1.1)
a[3].pie(s, labels=n, labeldistance=None, counterclock=False)
a[3].legend(loc="lower left")
a[4].pie([0.2, 0.5], normalize=False, autopct="%.0f%%", pctdistance=1.2)
a[5].pie([5.0], wedgeprops=dict(width=0.3, edgecolor="k"))
a[6].pie([5.0], wedgeprops=dict(edgecolor="k"), labels=["all"])
a[7].pie([1.0, 0.0, 2.0], labels=["a", "none", "b"], center=(1, 2), textprops=dict(fontsize=14))
a[7].set_title("moved")
for q in a: print("%.6g %.6g %.6g %.6g" % (*q.get_xlim(), *q.get_ylim()))
```

`matplotlib_violins.txt` holds the ranges that matplotlib 3.11.2 shows on eight plots of violins. `violins.byn` prints the
same, and `violins.svg` is its drawing, which was laid beside matplotlib's:

```python
fig, a = plt.subplots(2, 4, figsize=(12, 6)); a = a.ravel()
k = np.linspace(0, 1, 60); bent = k * k * 4 + 1; flat = k * 3
peaks = np.array([2 + 0.3 * i if i < 5 else 4 - 0.1 * i for i in range(12)])
gaps = np.array([1, np.nan, 2, 2.5, np.inf, 4])
data = [bent, flat, peaks]
a[0].violinplot(data)
a[1].violinplot(data, [1, 2, 5], showmeans=True, showmedians=True, widths=1.5)
a[2].violinplot(data, orientation="horizontal", showextrema=False, side="high")
a[2].violinplot(data, orientation="horizontal", side="low")
a[3].violinplot(data, quantiles=[[0.25, 0.75], [0.5], []], points=20)
a[4].violinplot(bent, bw_method=0.1, quantiles=[0.1, 0.9])
a[5].violinplot(np.array([bent, flat]).T, facecolor="orange", linecolor="k")
a[6].violinplot([gaps, [3.0], [2.0, 2.0]], facecolor="tab:red")
a[7].violinplot(flat); a[7].violinplot(bent, [2]); a[7].set_xticks([1, 2], ["flat", "bent"])
for q in a: print("%.6g %.6g %.6g %.6g" % (*q.get_xlim(), *q.get_ylim()))
```

`band_hatches.svg` is the drawing of `band_hatches.byn`, which was laid beside that of matplotlib
3.11.2, where the bands, their patterns and the colorbars look the same:

```python
x = np.linspace(-3, 3, 24); y = np.linspace(-2, 2, 18)
X, Y = np.meshgrid(x, y); Z = 2 * np.exp(-X * X - Y * Y)
levels = [0, 0.5, 1, 1.5, 2]
fig, a = plt.subplots(2, 3, figsize=(13, 7)); a = a.ravel()
c = a[0].contourf(x, y, Z, levels, hatches=["/", "x", None, ".."]); fig.colorbar(c, ax=a[0])
a[1].contourf(x, y, Z, [0.5, 3], colors="none", hatches=["..."])
c = a[2].contourf(x, y, Z, levels, hatches=["-", "//"], alpha=0.3); fig.colorbar(c, ax=a[2])
c = a[3].contourf(x, y, Z, [0.5, 1, 1.5], extend="both", hatches=["o", "O", "*", "|"],
                  cmap="Greys"); fig.colorbar(c, ax=a[3])
c = a[4].contourf(X, Y, Z + 0.01, [0.01, 0.1, 0.5, 1], norm=LogNorm(), hatches=["", "+", "//"])
fig.colorbar(c, ax=a[4])
c = a[5].contourf(Z, [0.5, 1, 1.5], colors="C1", extend="both", hatches=["\\", "", "|"])
fig.colorbar(c, ax=a[5], orientation="horizontal")
```

`matplotlib_events.txt` holds the ranges that matplotlib 3.11.2 shows on eight event plots. `events.byn` prints the
same, and `events.svg` is its drawing, which was laid beside matplotlib's:

```python
fig, a = plt.subplots(2, 4, figsize=(12, 6)); a = a.ravel()
photons = np.array([0.5, 1.25, 1.5, 3, 4.75])
spikes = [photons, np.array([1.0, 2]), np.array([0.25, 2.5, 4])]
a[0].eventplot(photons, colors="C3", label="photons"); a[0].legend()
a[1].eventplot(spikes, colors=["C0", "C1", "k"], lineoffsets=[-1, 1, 3.5],
               linelengths=[0.5, 1, 1.5], linewidths=[1, 2, 3])
a[2].eventplot(spikes, orientation="vertical", linelengths=0.8, alpha=0.5)
a[3].eventplot(spikes)
a[4].eventplot(np.array([[1.0, 2], [3, 4]]), lineoffsets=2, colors="black")
a[5].eventplot([1, 2, 5], orientation="vertical", lineoffsets=3, linelengths=0.5)
a[6].eventplot([np.zeros(0), photons], linelengths=3, linestyles="--")
a[7].eventplot(spikes, lineoffsets=[1, 2, 4], colors="C2", linewidths=[0.5, 1, 4])
for q in a: print("%.6g %.6g %.6g %.6g" % (*q.get_xlim(), *q.get_ylim()))
```

`matplotlib_locators.txt` holds the ticks that the locators of matplotlib 3.11.2 give, to the last bit,
and `locators.byn` prints the same:

```python
from matplotlib.ticker import *
def show(t): print(len(t), " ".join(repr(float(v)) for v in t))
ranges = [(0, 1), (-0.5, 10.5), (3.2, 3.9), (10, -4), (-1e-3, 2.5e-3), (1e5, 1.01e5),
          (1999.5, 2026.25), (-7, -6.999)]
for low, high in ranges:
    w = abs(high - low)
    for one in (MultipleLocator(w / 7), MultipleLocator(0.1 * w, offset=0.03 * w), LinearLocator(),
                LinearLocator(4), MaxNLocator(), MaxNLocator(4), MaxNLocator(5, integer=True),
                MaxNLocator(nbins=6, steps=[1, 2, 5, 10])):
        show(one.tick_values(low, high))
show(MultipleLocator().tick_values(-2, 3)); show(MultipleLocator(.1).tick_values(.3, 1.2))
marks = [-9, -5.5, -2, 1, 3, 8, 13, 21]
for one in (FixedLocator(marks), FixedLocator(marks, nbins=3), FixedLocator(marks, 5),
            FixedLocator(marks, 1), NullLocator()):
    show(one.tick_values(0, 1))
```

`rules.svg` is the drawing of `rules.byn`, nine axes whose ticks stand by rule, which was laid beside
matplotlib's drawing of the same calls.

`sides.svg` is the drawing of `sides.byn`, which was laid beside the picture of matplotlib 3.11.2 that the same
calls make after `matplotlib.rcdefaults()`: every box, tick, number and label lies within two pixels of
matplotlib's.

`transform.svg` is the drawing of `transform.byn`, which was laid beside the picture of matplotlib 3.11.2 that the
same calls make after `matplotlib.rcdefaults()`: every text, line, band and box lies within two pixels of
matplotlib's.
