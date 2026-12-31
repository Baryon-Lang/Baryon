# Animations from pictures

`images.animation` makes the pictures of an animation from one or a few, as GIMP's Filters >
Animation menu does. Each function gives a list for
[`Image.save_all`](images.md#animations), which writes a GIF or WebP file. The module is a
**preview**: [1.0.0 does not promise](README.md#what-100-promises) to keep it as it is.

| Name | What it does |
| --- | --- |
| [`blend_frames(images, between=3, blur=0.0, looped=True)`](#one-picture-into-the-next) | Pictures that go over into each other |
| [`burn_in(background, writing, color="#ffd860", speed=50.0, fade=100.0, corona=8.0)`](#a-writing-of-fire) | A title burnt in by a flame |
| [`globe_frames(image, count=12, to_right=True, tilt=0.0, background=None)`](#a-globe-that-turns) | A globe that turns |
| [`ripple_frames(image, strength=3.0, count=8, scale=24.0, border=Border.CLAMP, seed=0)`](#water) | A picture that sways in water |
| [`wave_frames(image, amplitude=5.0, period=40.0, count=8, inward=False, center=(0.5, 0.5), border=Border.CLAMP)`](#water) | Rings on water |
| [`timing(fp)`](#the-times-of-a-file) | How long each picture of a GIF or WebP file shows, and how often all run |

## A map on a globe

```python
from images import Image
from images.animation import blend_frames, globe_frames


def main() -> Raises[None, OSError | ValueError]:
    world = Image.new("RGB", (240, 120), "#204080")
    world.ellipse((90, 30, 149, 89), "#309030")
    frames = globe_frames(world, 12, background="white")
    print(len(frames), "pictures of", frames[0].size)
    # In front lies land, and half a turn later the sea.
    print("front", frames[0].getpixel((60, 75)), "back", frames[6].getpixel((60, 75)))
    Image.save_all("globe.gif", frames, duration=80, loop=0)
    print("read back", len(Image.open_all("globe.gif")))
    day, night = Image.new("RGB", (60, 40), "gold"), Image.new("RGB", (60, 40), "midnightblue")
    dusk = blend_frames([day, night], 4)
    print("dusk", len(dusk), dusk[2].getpixel((0, 0)))
```

It prints:

```text
12 pictures of (120, 120)
front [44, 135, 44] back [29, 59, 120]
read back 12
dusk 10 [204, 172, 72]
```

## One picture into the next

`blend_frames` puts `between` steps after each picture, in which it goes over into the next, with a
`looped` one from the last to the first too: 2 pictures with 3 steps give 8. Light is mixed, not
sRGB numbers, so halfway between red and blue is (188, 0, 188). `blur` is how many pixels the middle
step is blurred. All pictures need one size and one mode.

## A writing of fire

`burn_in` takes a `background` and a `writing` of the same size with clear parts. The flame goes
from left to right, `speed` pixels a picture. Behind it the writing glows in `color` and cools down
over `fade` pixels; the glow lights up what is `corona` pixels around. The first picture is the
background alone and the last the finished one, so there are about (width + `fade`) / `speed` + 1.

## A globe that turns

`globe_frames` lays the picture once round a ball, as [`on_sphere`](image-lamps.md) does, and turns
it. A map of the world twice as wide as high fits. The pictures are square, as wide as the shorter
side, and clear beside the ball without a `background`. GIF has no half-clear pixels, so for a GIF
file with a smooth edge name the colour of the page.

## Water

`ripple_frames` moves each part of about `scale` pixels on its own, by up to `strength` pixels.
`wave_frames` sends rings out from `center`, with the `amplitude`, `period` and `border` of
[`waves`](image-distorts.md). Both end one step before their start, so they run without end.

## The times of a file

`timing("moving.gif")` gives a `Timing`. Its `durations` are the thousandths of a second that each
picture of [`Image.open_all`](images.md#animations) shows, and its `loop` is how many times the
animation runs again: 0 for without end, `None` for not at all. Both are what `Image.save_all`
takes, so an animation can be changed and keep its pace:

```python
from images import Image
from images.animation import timing


def main() -> Raises[None, OSError | ValueError]:
    frames = [Image.new("RGB", (40, 30), color) for color in ["red", "white", "red"]]
    Image.save_all("blink.gif", frames, [600, 80, 80], loop=0)
    times = timing("blink.gif")
    small = [frame.resize((20, 15)) for frame in Image.open_all("blink.gif")]
    Image.save_all("small.gif", small, times.durations, times.loop)
    print(timing("small.gif").durations)
```

It prints:

```text
[600, 80, 80]
```

A file with one picture, or of another kind, has no durations. Browsers show a picture that asks for
0 or 10 for 100.

## Errors

| When | What |
| --- | --- |
| `blend_frames` without a picture, or with pictures of two sizes or modes | `ValueError` |
| `burn_in` with pictures of two sizes, a `speed` not above 0, or more than 10000 pictures | `ValueError` |
| `count` outside 1 to 10000, or `between` outside 0 to 10000 | `ValueError` |
| A `blur`, `fade` or `corona` outside 0 to 1000000, or a `scale` outside 2 to 1000000 | `ValueError` |
| Another number that is not finite, a `period` not above 0, a `seed` below 0, a colour that is not one | `ValueError` |

## Where it differs from GIMP

GIMP's manual names the settings but does not say how they count; the effects are the same in kind,
not in every pixel. Playback is the work of a program that shows the file. Optimize and Unoptimize
have no function here: `Image.save_all` stores only what changes from picture to picture by itself,
and `Image.open_all` gives whole pictures.

## Cost

For a photograph of 1000 by 1000 pixels on 4 cores, for each picture: 5 milliseconds for
`blend_frames` without a blur, 13 for `burn_in`, 70 for `ripple_frames`, 90 for `wave_frames` and
100 for `globe_frames`.

All pictures are in memory at once: 24 of that size in "RGB" are 72 MB.
