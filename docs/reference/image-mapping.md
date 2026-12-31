# Pictures seen through another

`images.filters` presses the relief of one picture from [`images`](images.md) into another, pulls a
picture about by the light of a second one, looks at a panorama as a planet or through a camera, and
sees a picture through a fractal. These are tools of GIMP's Map menu. [Image filters and
layers](image-filters.md) explains what holds for all filters. It is a **preview**:
[1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`bump_map(image, heights, azimuth=135.0, elevation=45.0, depth=3.0, bump=Bump.LINEAR, offset=(0, 0), water=0.0, ambient=0.0, keep_light=True, invert=False, tiled=False)`](#the-relief-of-another-picture) | Presses the relief of a second picture into it |
| [`displace(image, across, down=None, amounts=(20.0, 20.0), polar=False, center=(0.5, 0.5), border=Border.CLAMP)`](#pulled-about-by-another-picture) | Moves each pixel as far as a second picture is light there |
| [`little_planet(image, pan=0.0, tilt=0.0, spin=0.0, zoom=1.0)`](#panoramas) | A panorama as a small planet |
| [`panorama_view(image, pan=0.0, tilt=0.0, spin=0.0, view=90.0)`](#panoramas) | What a camera sees in a panorama |
| [`fractal_trace(image, area=(-1.0, -1.0, 0.5, 1.0), depth=3, julia=None, bailout=100.0, border=Border.LOOP)`](#fractals-and-copies) | Shows it through the Mandelbrot or a Julia set |
| [`illusion(image, copies=8, inward=False)`](#fractals-and-copies) | Lays faint copies in a ring around it |

## A word on cloth

```python
from images import Image
from images.filters import bump_map, displace, gaussian_blur


def main() -> Raises[None, ValueError]:
    # Folds: light where the cloth is high.
    folds = Image.new("L", (240, 80), "black")
    for x in range(20, 240, 80):
        folds.rectangle((x, 0, x + 40, 80), "white")
    folds = gaussian_blur(folds, 8.0)
    print("folds", [folds.getpixel((x, 40)) for x in [0, 20, 40, 60, 80]])

    flag = Image.new("RGB", (240, 80), "white")
    flag.line([(0, 40), (239, 40)], "firebrick", width=8)
    bent = displace(flag, folds, folds, (0.0, 12.0))
    for x in [0, 40]:
        rows = [y for y in range(80) if bent.getpixel((x, y))[1] < 100]
        print("the stripe at", x, "is in rows", rows[0], "to", rows[-1])
    lit = bump_map(bent, folds, 180.0, depth=10.0)
    print("lit from the left", [lit.getpixel((x, 70))[0] for x in [20, 40, 60]])
```

It prints:

```text
folds [[31], [191], [252], [192], [46]]
the stripe at 0 is in rows 47 to 53
the stripe at 40 is in rows 26 to 32
lit from the left [255, 255, 211]
```

The stripe runs up over each fold and down between them. The side of a fold that faces the light
cannot get lighter than white, the top stays as it was, and the far side is in the shade.

## The relief of another picture

`bump_map` lights the picture as [`emboss`](image-prints.md#relief) does, but takes the heights from
a second one, its luminance: white is `depth` pixels higher than black, and clear pixels lie as low
as black. The map may have another size. It lies `offset` to the right and down, and past its edges
goes on level or, `tiled`, begins again.

`bump` bends the heights: `SPHERICAL` makes round pearls of soft dots, and `SINUSOIDAL` rounds off
both the lowest and the highest places. `water` levels everything below it. `ambient` is light from
everywhere, which softens the relief.

## Pulled about by another picture

`displace` reads a second picture of the same size as a map: white pulls the picture `amounts[0]`
pixels to the left, black as far to the right, and the grey with the sRGB number 0.5 of 1 leaves it
where it is. So with a map of 210 of 255 and an amount of 30 it moves 19.4 pixels. `down` does the
same up and down. A soft map bends the picture, and a hard edge in a map tears it.

With `polar=True` the first map draws the picture towards `center` where it is white, and the second
turns it with the clock, by up to `amounts[1]` degrees.

## Panoramas

Phones and 360 degree cameras store a whole sphere in a picture twice as wide as high: 360 degrees
from the left edge to the right one, and 180 from the zenith at the top to the ground at the bottom.

`little_planet` shows the ground in the middle and the sky all round. The horizon is a circle half
as wide as the shorter side, times `zoom`. `tilt` rolls the planet, and with 180 it becomes a tunnel
with the sky at its end. `panorama_view` is a camera in the middle of the sphere, `view` degrees
wide, whose straight lines stay straight. `pan` turns to the right, `tilt` looks up, and `spin`
turns the finished picture with the clock. Both keep the size of the picture, so make a square one
by cropping the middle.

## Fractals and copies

`fractal_trace` lays the plane of complex numbers over the picture, `area` naming the numbers at its
left, upper, right and lower edge. Each number z is replaced by z² + c again and again, `depth`
times or until it is further than `bailout` from 0, and the pixel shows what the picture has there.
c is the number of the pixel itself, or the one that `julia` names. With `Border.LOOP` the picture
goes on for ever, and with `Border.WHITE` or `Border.BLACK` one sees where it ends.

`illusion` mixes the picture half and half with `copies` of itself around the middle.

## Errors

| When | What |
| --- | --- |
| A setting that is not finite, or a `center` more than 1e9 pictures away | `ValueError` |
| An `elevation` that is not above 0 and at most 90, or `water` or `ambient` outside 0 to 1 | `ValueError` |
| A map of `displace` of another size than the picture | `ValueError` |
| A `zoom` of 0 or below, or a `view` that is not above 0 and below 180 | `ValueError` |
| An `area` without a width or a height, a `depth` outside 0 to 1000, or a `bailout` below 0 | `ValueError` |
| `copies` outside 1 to 1000 | `ValueError` |

## Where it differs from GIMP

The formulas are published, geometry or our own, and stand with each function. `displace` follows
the rule in GIMP's manual. The others give another picture for the same settings: the pan and the
zoom of the planets have other units, `fractal_trace` and `illusion` other rules, and the azimuth of
`bump_map` is 0 at the right. The Inverse Transform of the planets is not here. The menu's tiles are
on [a page of their own](image-tiles.md), and so is [Map Object](image-lamps.md). For Warp, which
moves a picture in small steps along the slope of a map, call `displace` several times.

[Where each function comes from](../../crates/driver/tests/fixtures/gimp/sources.md) lists the
published source of each.

## Cost

Seconds on 4 cores for a photograph of 24 million 8-bit RGB pixels, at the usual settings:

| Function | Seconds |
| --- | --- |
| `bump_map` | 0.4 |
| `displace`, `panorama_view` | 1.1, 1.4 |
| `little_planet`, `illusion` | 2.4, 2.5 |
| `fractal_trace` | 13 |

`fractal_trace` takes that long because most of its pixels see a wide part of the picture, of which
each is the mean of 64 places. Try it on a small copy first.
