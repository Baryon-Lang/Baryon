# Image render

`images.render` makes pictures out of nothing but numbers, as GIMP's Filters > Render menu does:
noise that looks like clouds, smoke or marble, cells like those of skin, stone or cracked mud,
regular patterns, and the Mandelbrot set. They serve as textures, backgrounds, heights of a landscape and test data.

| Function | Gives |
| --- | --- |
| [`noise(size, scale=64.0, octaves=1, ...)`](#noise) | Smooth noise from 0 to 1, in mode "L;F" |
| [`cells(size, scale=64.0, rank=1, norm=2.0, ...)`](#cells) | How far each pixel is from the nearest of random points, in mode "L;F" |
| [`cell_colors(size, scale=64.0, rank=1, norm=2.0, ...)`](#cells) | The same cells, each in a colour at random, in mode "RGB" |
| [`checkerboard(size, tile=(16.0, 16.0), first="black", second="white", offset=(0.0, 0.0))`](#checkerboards-grids-and-ripples) | Tiles in two colours, in mode "RGBA;F" |
| [`grid(size, step=(16.0, 16.0), width=1.0, color="black", ground="#0000", offset=(0.0, 0.0))`](#checkerboards-grids-and-ripples) | Lines across and down, clear between them, in mode "RGBA;F" |
| [`ripples(size, centers, length=16.0, phase=0.0)`](#checkerboards-grids-and-ripples) | Waves around points, added up, from 0 to 1, in mode "L;F" |
| [`mandelbrot(size, center=(-0.75, 0.0), width=3.5, rounds=256)`](#fractals) | The Mandelbrot set, from 0 to 1, in mode "L;F" |
| [`julia(size, c, center=(0.0, 0.0), width=3.5, rounds=256)`](#fractals) | The Julia set of `c`, likewise |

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

## Fractals

Each pixel is a number of the complex plane. It is squared and moved by `c`, again and again, and
the picture says after which share of `rounds` it is gone for good, with parts of a round, so there
are no steps. It is 1 where the number stays. In the Mandelbrot set `c` is the pixel itself; a Julia
set has one `c` for all. The imaginary part grows upward.

[`gradient_map`](image-fills.md#colours-by-brightness) gives the shares colours, as often in turn
as you ask:

```python
from images.fills import gradient_map
from images.render import mandelbrot


def main() -> Raises[None, ValueError]:
    size = (300, 200)
    shares = mandelbrot(size, (-0.7436, 0.1318), 0.005, 1000)
    fire = [(0.0, "black"), (0.4, "navy"), (0.7, "orange"), (0.99, "white"), (1.0, "black")]
    print(shares.to_array(f32)[100, ::75, 0])
    print(gradient_map(shares, fire, repeats=8.0).convert("RGB").to_array(u8)[100, ::75, :])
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

## Errors

| What went wrong | Error |
| --- | --- |
| A side of `size` below 1 | `ValueError` |
| A `scale`, or a `length` of ripples, below 2 pixels or not finite | `ValueError` |
| Fewer than 1 of `octaves`, a `roughness` outside 0 to 1, or a `turn` that is not finite | `ValueError` |
| A `rank` other than 1, 2 or 3, or a `norm` below 1 | `ValueError` |
| A `tile` or `step` below 1 pixel, or lines wider than a step | `ValueError` |
| No centre of ripples | `ValueError` |
| A `width` of the plane that is not above 0, or fewer than 1 of `rounds` | `ValueError` |
| A place, an `offset` or a `phase` that is not finite, or a colour that cannot be read | `ValueError` |

## Cost

For 24 million pixels on four cores: 0.5 seconds for each octave of simplex noise, 0.35 for one of
Perlin noise, and 1.5 to 2 for cells. For 6 million: 0.3 for a checkerboard, and 0.2 for the whole
Mandelbrot set with 500 rounds, which grows with the rounds and the share of pixels that stay.

## Sources

Perlin noise follows Perlin, "Improving noise" (SIGGRAPH 2002), and octaves and turbulence his "An
image synthesizer" (SIGGRAPH 1985). Simplex noise follows Gustavson and McEwan, "Tiling simplex noise
and flow noise in two and three dimensions" (Journal of Computer Graphics Techniques 11, 2022), cells
Worley, "A cellular texture basis function" (SIGGRAPH 1996). The sets follow Peitgen and Richter, "The
Beauty of Fractals" (1986), and their counts Vepstas, "Renormalizing the Mandelbrot escape" (1997). The random numbers are Baryon's own, so
a seed gives another pattern than in GIMP. Settings are GIMP's as its manual describes them, except
that its Cell Noise also has octaves.

## Not built yet

Fractal flames, mazes and spirograph curves (roadmap 4.8.11).
