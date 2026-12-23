# Image render

`images.render` makes pictures out of nothing but numbers, as GIMP's Filters > Render menu does:
noise that looks like clouds, smoke or marble, and cells like those of skin, stone or cracked mud.
They serve as textures, backgrounds, heights of a landscape and test data.

| Function | Gives |
| --- | --- |
| [`noise(size, scale=64.0, octaves=1, ...)`](#noise) | Smooth noise from 0 to 1, in mode "L;F" |
| [`cells(size, scale=64.0, rank=1, norm=2.0, ...)`](#cells) | How far each pixel is from the nearest of random points, in mode "L;F" |
| [`cell_colors(size, scale=64.0, rank=1, norm=2.0, ...)`](#cells) | The same cells, each in a colour at random, in mode "RGB" |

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

## Errors

| What went wrong | Error |
| --- | --- |
| A side of `size` below 1 | `ValueError` |
| A `scale` below 2 pixels, or not finite | `ValueError` |
| Fewer than 1 of `octaves`, a `roughness` outside 0 to 1, or a `turn` that is not finite | `ValueError` |
| A `rank` other than 1, 2 or 3, or a `norm` below 1 | `ValueError` |

## Cost

For 24 million pixels on four cores: 0.5 seconds for each octave of simplex noise, 0.35 for one of
Perlin noise, and 1.5 to 2 for cells.

## Sources

Perlin noise follows Perlin, "Improving noise" (SIGGRAPH 2002), and octaves and turbulence his "An
image synthesizer" (SIGGRAPH 1985). Simplex noise follows Gustavson and McEwan, "Tiling simplex noise
and flow noise in two and three dimensions" (Journal of Computer Graphics Techniques 11, 2022), cells
Worley, "A cellular texture basis function" (SIGGRAPH 1996). The random numbers are Baryon's own, so
a seed gives another pattern than in GIMP. Settings are GIMP's as its manual describes them, except
that its Cell Noise also has octaves.

## Not built yet

Checkerboards, grids and waves, fractals and flames, mazes and spirograph curves (roadmap 4.8.11).
