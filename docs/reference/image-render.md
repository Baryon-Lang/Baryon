# Image render

Three modules make pictures out of nothing but numbers, as GIMP's Filters > Render menu does.
`images.render` has noise that looks like clouds, smoke or marble, cells like those of skin, stone
or cracked mud, regular patterns, and the Mandelbrot set. `images.flames` has fractal flames, ferns
and the like. `images.figures` has spirograph curves and mazes, as [paths](image-paths.md) to draw
with any pen. They serve as textures, backgrounds, heights of a landscape and test data. All three
are **previews**: a later release may change their names and forms. [Roadmap](../../ROADMAP.md)
4.8.11 lists what follows.

| Function | Gives |
| --- | --- |
| [`noise(size, scale=64.0, octaves=1, ...)`](#noise) | Smooth noise from 0 to 1, in mode "L;F" |
| [`cells(size, scale=64.0, rank=1, norm=2.0, ...)`](#cells) | How far each pixel is from the nearest of random points, in mode "L;F" |
| [`cell_colors(size, scale=64.0, rank=1, norm=2.0, ...)`](#cells) | The same cells, each in a colour at random, in mode "RGB" |
| [`checkerboard(size, tile=(16.0, 16.0), first="black", second="white", offset=(0.0, 0.0))`](#checkerboards-grids-and-ripples) | Tiles in two colours, in mode "RGBA;F" |
| [`grid(size, step=(16.0, 16.0), width=1.0, color="black", ground="#0000", offset=(0.0, 0.0))`](#checkerboards-grids-and-ripples) | Lines across and down, clear between them, in mode "RGBA;F" |
| [`ripples(size, centers, length=16.0, phase=0.0)`](#checkerboards-grids-and-ripples) | Waves around points, added up, from 0 to 1, in mode "L;F" |
| [`coupled_maps(size, chaos=1.75, coupling=0.3, ...)`](#numbers-that-sway-each-other) | A row of numbers that change step by step, each row a step later, in mode "L;F" |
| [`mandelbrot(size, center=(-0.75, 0.0), width=3.5, rounds=256)`](#fractals) | The Mandelbrot set, from 0 to 1, in mode "L;F" |
| [`julia(size, c, center=(0.0, 0.0), width=3.5, rounds=256)`](#fractals) | The Julia set of `c`, likewise |
| [`flame(size, maps, stops, center=(0.0, 0.0), width=4.0, ...)`](#flames-and-ferns), in `images.flames` | Where a jumping point lands, in mode "RGBA;F" |
| [`spirograph(center, radius, ring=96, wheel=36, hole=0.8, outside=False)`](#curves-and-mazes), in `images.figures` | What a pen in a toothed wheel draws, as a `Path` |
| [`lissajous(center, size, across=3, down=2, phase=0.25)`](#curves-and-mazes), in `images.figures` | The figure of two swings, as a `Path` |
| [`maze(columns, rows, cell=16.0, offset=(0.0, 0.0), growth=Growth.DEPTH_FIRST, seed=0)`](#curves-and-mazes), in `images.figures` | The walls of a maze, as a `Path` |

`size` is width first. The same settings and `seed` always give the same picture, however many cores
work on it, and a larger `size` goes on where a smaller one ends. A mode with "F" holds floats:
`picture.convert("L")` makes it one to save as a PNG file.

## Noise

| Setting | Does |
| --- | --- |
| `scale=64.0` | How wide the largest spots are, in pixels, at least 2 |
| `octaves=1` | How many sizes of spots there are, each half as wide as the last, down to 2 pixels |
| `roughness=0.5` | How strong each size is next to the last, 0 to 1. Near 1 is like gravel |
| `lattice=Lattice.TRIANGLES` | Simplex noise. `Lattice.SQUARES` gives Perlin noise, softer and with edges that run more across and down |
| `turbulent=False` | Dark creases where light and dark meet, as in smoke |
| `tileable=False` | Whether it joins with itself on every side |
| `turn=0.0` | From 0 to 1 the noise flows and comes back to where it was, for an animation |
| `seed=0` | Another number gives another pattern |

```python
from images.render import Lattice, noise


def main() -> Raises[None, ValueError]:
    clouds = noise((320, 200), 80.0, octaves=6)
    print(clouds.mode, clouds.to_array(f32)[100, ::64, 0])
    smoke = noise((320, 200), 80.0, octaves=6, turbulent=True, lattice=Lattice.SQUARES)
    print(smoke.to_array(f32)[100, ::64, 0])
```

```text
L;F [0.2604866  0.68925595 0.5941929  0.59254986 0.5319164 ]
[0.3336314  0.11227973 0.18088144 0.13788804 0.3284271 ]
```

### Plasma, marble and difference clouds

Three of GIMP's effects are a few lines each. Plasma is noise of its own in every channel. Marble is
a wave that noise pushes aside. Difference clouds are noise laid over a photo.

```python
from math import pi, sin

from images import Image
from images.layers import Blend, with_layer
from images.render import noise


def main() -> Raises[None, ValueError]:
    size = (160, 100)
    colors: Array[f32, 3] = Array.zeros((100, 160, 3), f32)
    for channel in range(3):
        colors[:, :, channel] = noise(size, 80.0, 7, seed=channel).to_array(f32)[:, :, 0]
    plasma = Image.fromarray(colors)
    print("plasma", plasma.convert("RGB").to_array(u8)[50, 80, :])

    pushed = noise(size, 60.0, 5, turbulent=True).to_array(f32)
    stone: Array[f32, 2] = Array.zeros((100, 160), f32)
    for row in range(100):
        for column in range(160):
            place = float(column) / 40.0 + 3.0 * float(pushed[row, column, 0])
            stone[row, column] = f32(0.5 + 0.5 * sin(2.0 * pi * place))
    print("marble", Image.fromarray(stone).convert("L").to_array(u8)[50, ::40, 0])

    clouds = noise(size, 60.0, 5).convert("RGB")
    changed = with_layer(plasma.convert("RGB"), clouds, Blend.DIFFERENCE)
    print("difference clouds", changed.to_array(u8)[50, 80, :])
```

```text
plasma [137 143 196]
marble [238 178  40  30]
difference clouds [ 44  50 103]
```

## Cells

Points are scattered at random, one on average in each square of `scale` pixels. The brightness is
the distance to the nearest one, where 1 is `scale` pixels.

| Setting | Does |
| --- | --- |
| `rank=1` | 2 or 3 takes the second or third nearest point instead |
| `norm=2.0` | The shape of the cells: 1 is a diamond, 2 round, `inf` a square, or any number between |
| `tileable=False`, `seed=0` | As for `noise` |

The second nearest less the nearest is 0 where two cells meet, which draws their walls:

```python
from images.render import cell_colors, cells


def main() -> Raises[None, ValueError]:
    size = (200, 120)
    near, next = cells(size, 30.0).to_array(f32), cells(size, 30.0, rank=2).to_array(f32)
    walls = Array.zeros((120, 200), u8)
    for row in range(120):
        for column in range(200):
            walls[row, column] = 255 if next[row, column, 0] - near[row, column, 0] < 0.05 else 0
    print(walls[60, 90:110])
    print(cell_colors(size, 30.0).to_array(u8)[60, ::50, :])
```

```text
[  0   0   0   0   0 255 255 255 255 255 255   0   0   0   0   0   0   0
   0   0]
[[122 127  28]
 [255 244 151]
 [221 119 207]
 [ 46  66   5]]
```

## Checkerboards, grids and ripples

Tiles and lines may have any size in pixels, also 2.5. A pixel on an edge is mixed as light from
what covers it. A `grid` is clear between its lines, so it can lie on a photo with
[`with_layer`](image-filters.md).

Ripples are cosines. Two centres give the pattern of light behind two slits, many give GIMP's
Diffraction Patterns, and one far outside of the picture gives straight waves. `phase` from 0 to 1
moves them outward by one wave.

```python
from images.render import checkerboard, grid, ripples


def main() -> Raises[None, ValueError]:
    floor = checkerboard((8, 4), (2.5, 2.0), "teal", "ivory")
    print(floor.convert("RGB").to_array(u8)[0, :, 0])
    print(grid((8, 4), (3.0, 3.0), color="red").to_array(f32)[1, :, 3])
    slits = [(0.0, 60.0), (0.0, 100.0)]
    print(ripples((200, 160), slits, 10.0).to_array(f32)[80:120:10, 150, 0])
```

```text
[  0   0 188 255 255   0   0 188]
[1. 0. 0. 1. 0. 0. 1. 0.]
[0.70589656 0.5647167  0.5228667  0.8903134 ]
```

## Numbers that sway each other

GIMP's CML Explorer draws numbers in a row that change step by step, each by a rule of its own and
by its neighbours. `coupled_maps` does that with the rule physicists use most: a number x from -1 to
1 becomes 1 - `chaos` x², and then takes the share `coupling` of the mean of its two neighbours.
Each row of the picture is `steps` later than the one above it, and `unseen` steps go by first. The
row goes around, so copies of the picture meet left and right. The random numbers of the first row
come from `seed`.

```python
from images.render import coupled_maps


def main() -> Raises[None, ValueError]:
    calm = coupled_maps((300, 200), 1.2, unseen=1000).to_array(f32)
    wild = coupled_maps((300, 200), 1.9, unseen=1000).to_array(f32)
    # With little chaos all come back to the same number every 2 or 4 steps.
    print("calm", calm[0:3, 7, 0], calm[4:7, 7, 0])
    print("wild", wild[0:3, 7, 0], wild[4:7, 7, 0])
```

```text
calm [0.9895182  0.44974425 0.9895182 ] [0.9895182  0.44974425 0.9895182 ]
wild [0.6059776  0.9529607  0.22556631] [0.7945418 0.6428378 0.7953703]
```

| `chaos` and `coupling` | What the picture shows |
| --- | --- |
| Up to 1.4, any | A rhythm in time, in stripes and patches |
| About 1.45 and 0.1 to 0.4 | Patches that stay for ever, each with a rhythm of its own |
| About 1.75 and 0.3 | Triangles of calm within chaos, as on some sea shells |
| 1.9 to 2 | Chaos everywhere |

## Fractals

Each pixel is a number of the complex plane. It is squared and moved by `c`, again and again, and
the picture says after which share of `rounds` it is gone for good, with parts of a round, so there
are no steps. It is 1 where the number stays. In the Mandelbrot set `c` is the pixel itself; a Julia
set has one `c` for all. The imaginary part grows upward.

[`color_by_brightness`](image-fills.md#colours-by-brightness) gives the shares colours, as often in
turn as you ask:

```python
from images.fills import color_by_brightness
from images.render import mandelbrot


def main() -> Raises[None, ValueError]:
    size = (300, 200)
    shares = mandelbrot(size, (-0.7436, 0.1318), 0.005, 1000)
    fire = [(0.0, "black"), (0.4, "navy"), (0.7, "orange"), (0.99, "white"), (1.0, "black")]
    print(shares.to_array(f32)[100, ::75, 0])
    print(color_by_brightness(shares, fire, repeats=8.0).convert("RGB").to_array(u8)[100, ::75, :])
```

```text
[0.02992461 0.03339743 0.09558829 0.04567844]
[[  0   0  77]
 [  0   0  85]
 [255 185  57]
 [  0   0 117]]
```

For smooth edges draw it twice as large and [`resize`](images.md) it. Below a `width` of about 1e-13
the pixels are closer than the numbers of an `f64`, and squares appear.

## Flames and ferns

A point jumps from place to place for ever, each time by one of a few maps drawn at random. Where it
goes is a figure made of smaller copies of itself, one for each map. A `Map` has these fields:

| Field | What it is |
| --- | --- |
| `straight` | `(a, b, c, d, e, f)`, which move `(x, y)` to `(a * x + b * y + c, d * x + e * y + f)`: to turn, scale, shear and move |
| `weight=1.0` | How often the map is drawn, next to the others |
| `shade=0.0` | Where its colour is among the stops, 0 to 1 |
| `variations=[]` | How the place is bent after that: pairs of a `Variation` and how much of it is added |

With straight maps alone it is what GIMP calls an IFS fractal. The four maps of this fern are those
of Barnsley's book. Bent ones give flames. The variations are `LINEAR`, `SINUSOIDAL`, `SPHERICAL`,
`SWIRL`, `HORSESHOE`, `POLAR`, `HANDKERCHIEF`, `HEART`, `DISC`, `SPIRAL`, `HYPERBOLIC`, `DIAMOND`,
`EX`, `JULIA`, `BENT`, `FISHEYE`, `EXPONENTIAL`, `POWER` and `COSINE`.

```python
from images import Image
from images.flames import Map, Variation, flame


def main() -> Raises[None, OSError | ValueError]:
    leaves = [
        Map((0.0, 0.0, 0.0, 0.0, 0.16, 0.0), 0.01, 0.0),
        Map((0.85, 0.04, 0.0, -0.04, 0.85, 1.6), 0.85, 0.5),
        Map((0.2, -0.26, 0.0, 0.23, 0.22, 1.6), 0.07, 1.0),
        Map((-0.15, 0.28, 0.0, 0.26, 0.24, 0.44), 0.07, 1.0),
    ]
    greens = [(0.0, "darkgreen"), (1.0, "yellowgreen")]
    fern = flame((120, 200), leaves, greens, center=(0.0, 5.0), width=6.0)
    print(fern.mode, fern.convert("RGBA").to_array(u8)[100, ::30, :])

    fire = [
        Map((0.6, -0.4, 0.3, 0.4, 0.6, -0.1), 1.0, 0.0, [(Variation.JULIA, 0.9)]),
        Map((-0.7, 0.3, 0.8, -0.3, -0.7, 0.2), 1.0, 1.0, [(Variation.SPHERICAL, 0.5)]),
    ]
    night = Image.fromarray(Array.zeros((100, 160, 3), u8))
    flames = flame((160, 100), fire, [(0.0, "orangered"), (1.0, "skyblue")])
    night.paste(flames, (0, 0), flames)
    print(night.to_array(u8)[50, ::40, :])
```

```text
RGBA;F [[  0   0   0   0]
 [ 96 165  31 198]
 [ 91 162  30 196]
 [  0   0   0   0]]
[[  0   0   0]
 [108  63  47]
 [ 46  57  62]
 [ 94  99 102]]
```

A pixel is the less clear the more often the point lands in it: alpha is the logarithm of the count,
1 for the most, to the power 1 / `gamma`. So the figure can be laid on any picture. Its colour is
the mean of those the point had there; each jump takes it half of the way to the `shade` of its map.
`width` is how much of the plane the picture is wide, and y grows upward. `quality` is how many
jumps there are for each pixel: 50 is enough for a look, and 500 for a smooth picture.

With `symmetry=6` the figure is the same after each sixth of a turn about 0, 0. Below 0 it is also
its own mirror image: -1 is that alone, and -5 a star. `last` is one map more that each place goes
through before it is drawn, a lens over the whole figure:

```python
from images.flames import Map, Variation, flame


def main() -> Raises[None, ValueError]:
    arm = [
        Map((0.7, -0.5, 0.6, 0.5, 0.7, -0.3), variations=[(Variation.SINUSOIDAL, 0.9)]),
        Map((-0.7, 0.3, 0.8, -0.3, -0.7, 0.5), shade=1.0),
    ]
    stops = [(0.0, "gold"), (1.0, "crimson")]
    star = flame((200, 200), arm, stops, symmetry=-5)
    lens = Map((1.0, 0.0, 0.0, 0.0, 1.0, 0.0), variations=[(Variation.FISHEYE, 1.0)])
    seen = flame((200, 200), arm, stops, symmetry=-5, last=lens)
    for picture in [star, seen]:
        alpha = picture.to_array(f32)[:, :, 3].copy()
        print("left", round(alpha[:, :100].mean(), 2), "right", round(alpha[:, 100:].mean(), 2))
```

```text
left 0.64 right 0.65
left 0.34 right 0.35
```

## Curves and mazes

`spirograph` rolls a toothed wheel around in a ring, or around it with `outside`. The curve has
`ring / gcd(ring, wheel)` points, so 96 and 36 teeth give 8. `hole` is how far out the pen is, 1 at
the rim. `lissajous` swings `across` times from side to side and `down` times up and down.

`maze` has one way between any two cells, a way in at the upper left and a way out at the lower
right. `Growth.DEPTH_FIRST` winds on for long, and `Growth.PRIM` has many short dead ends.

```python
from images import Image
from images.figures import lissajous, maze, spirograph
from images.paths import Cap
from images.vectors import VectorLayer


def main() -> Raises[None, ValueError]:
    flower = spirograph((100.0, 100.0), 90.0, ring=96, wheel=60)
    print(f"{flower.length():.2f}", len(flower.curves[0].nodes))
    print(f"{lissajous((100.0, 100.0), (180.0, 120.0), 3, 4).length():.2f}")
    walls = maze(24, 16, 10.0, offset=(5.0, 5.0), seed=3)
    drawn = VectorLayer(walls, fill=None, stroke="gold", width=2.0, cap=Cap.SQUARE)
    paper = Image.fromarray(Array.zeros((170, 250, 3), u8))
    print(drawn.draw_on(paper).to_array(u8)[90, 0:60:5, 0])
```

```text
1238.21 120
1538.73
[  0 255   0 255   0   0   0   0   0   0   0 255]
```

## Errors

| What went wrong | Error |
| --- | --- |
| A side of `size` below 1 | `ValueError` |
| A `scale`, or a `length` of ripples, below 2 pixels or not finite | `ValueError` |
| Fewer than 1 of `octaves`, a `roughness` outside 0 to 1, or a `turn` that is not finite | `ValueError` |
| A `rank` other than 1, 2 or 3, or a `norm` below 1 | `ValueError` |
| A `tile` or `step` below 1 pixel, an `offset` past 1e9 pixels, or lines wider than a step | `ValueError` |
| No centre of ripples | `ValueError` |
| A `width` of the plane that is not above 0, or fewer than 1 of `rounds` | `ValueError` |
| No map of a flame, a `weight` below 0 or none above 0, or a `shade` outside 0 to 1 | `ValueError` |
| A `quality` or `gamma` that is not above 0, or a `quality` above 1e6 | `ValueError` |
| A wheel with no fewer teeth than the ring it rolls in, or teeth or swings outside 1 to 10,000 | `ValueError` |
| A maze of no cell or more than 16 million, or a figure with a size of 0 | `ValueError` |
| A place or any other number that is not finite, or a colour that cannot be read | `ValueError` |

## Cost

For 24 million pixels on four cores: 0.5 seconds for each octave of simplex noise, 0.35 for one of
Perlin noise, and 1.5 to 2 for cells. For 6 million: 0.3 for a checkerboard, and 0.2 for the whole
Mandelbrot set with 500 rounds, which grows with the rounds and the share of pixels that stay. A
flame takes 1.5 to 3 seconds for 100 million jumps, which is 50 for each of 2 million pixels, and a
maze of a million cells 0.15. `coupled_maps` takes 0.1 for 24 million numbers.

## Sources

Perlin noise follows Perlin, "Improving noise" (SIGGRAPH 2002), and octaves and turbulence his "An
image synthesizer" (SIGGRAPH 1985). Simplex noise follows Gustavson and McEwan, "Tiling simplex
noise and flow noise in two and three dimensions" (Journal of Computer Graphics Techniques 11,
2022), cells Worley, "A cellular texture basis function" (SIGGRAPH 1996). The sets follow Peitgen
and Richter, "The Beauty of Fractals" (1986), and their counts Vepstas, "Renormalizing the
Mandelbrot escape" (1997). Numbers in a row follow Kaneko, "Pattern dynamics in spatiotemporal
chaos" (Physica D 34, 1989). Flames follow Draves and Reckase, "The fractal flame algorithm" (2003,
revised 2008), and ferns Barnsley, "Fractals Everywhere" (1988). The random numbers are Baryon's
own, so a seed gives another pattern than in GIMP. Settings are GIMP's as its manual describes them,
except that its Cell Noise also has octaves.

## Not built yet

Motion for flames, the other rules of GIMP's CML Explorer, and its Qbist and Sphere Designer
(roadmap 4.8.11).
