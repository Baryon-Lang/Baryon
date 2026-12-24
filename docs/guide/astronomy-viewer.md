# Look at a FITS image and measure a star

[`fits_viewer.byn`](../examples/fits_viewer.byn) is a small program that shows a FITS image in a
window. It chooses the stretch and the limits, zooms and scrolls, says the value and the place in
the sky under the mouse, and measures a star on a click. It is about 380 lines, made of
[`fits`](../reference/data-files.md#fits-files), [AstroBaryon](astronomy.md),
[Photutils-Baryon](astronomy-photometry.md) and the [`gui` module](../reference/gui.md), and it is
meant to be changed. `gui` is a preview, which a later release may change.

![The viewer with an invented galaxy and stars. The column on the left holds the stretch, the
limits and what a click measured; the circles in the image mark the star.](images/fits-viewer.jpg)

## Run it

Put the program in a directory of its own as `main.byn`, and give it a file:

```sh
baryon build --release viewer look
./look m31.fits
```

Without a file it shows Photutils' made-up image of 100 stars, so you can try it at once. It shows
the first image of two axes in the file, tile-compressed (`.fits.fz`) or not, and the button Open
asks for another file. Unpack a `.fits.gz` first, with `gunzip`. It needs a screen: a Mac's, or
Linux with X11 or XWayland, as the [`window` module](../reference/window.md) says.

| To | Do |
| --- | --- |
| Scroll | Turn the wheel, with Shift for sideways, or drag with the middle button |
| Zoom about the mouse | Turn the wheel with Control |
| See the whole image | Press Whole image |
| Bring out faint or bright parts | Choose a stretch and limits, or move Black and White |
| Print or compare with a chart | Turn on Dark stars on white |
| Measure a star | Click on it or beside it |

Row 0 is at the bottom, as astronomers draw it. A pixel without a value, NaN, is dark red.

## Stretch and limits

A camera's values run from a few hundred to 65,535 and a screen has 256 greys, so something has to
be left out. The *limits* are the values shown black and white; the *stretch* says how the greys
are shared out between them. They are
[`astrobaryon.visualization`](../reference/astrobaryon-visualization.md)'s:

- **zscale** looks at 1000 values and finds limits close about the sky, which shows the faintest
  things and burns out the bright ones. The limits are the same as AstroPy's `ZScaleInterval`.
- **The middle 99.5%** leaves out the darkest and brightest 0.25 per cent, from an even sample of
  200,000 values or more. It keeps the shape of a galaxy.
- **Lowest to highest** leaves nothing out, and one bright star makes the rest black.
- **By hand** is what the list says once you have moved Black or White.

The program does not stretch 16 million values. It stretches a table of 65,536 steps once, and each
pixel looks its grey up:

```python
ramp = AsinhStretch()(Array.linspace(0.0, 1.0, SHADES))
```

## The place in the sky

The third line under the sliders is the ICRS right ascension and declination under the mouse,
from the file's [world coordinate system](../reference/astrobaryon-wcs.md). It is worked out for the
point under the mouse, not the middle of the pixel. The line is empty when the file gives no place,
or a map that `astrobaryon.wcs` does not read yet, such as SCAMP's distortion.

## What a click measures

`measure` starts from the brightest pixel within the aperture's radius of the click, or within 3
pixels, and moves to the middle of the light until that stays put. Then it does
[aperture photometry](../reference/photutils-aperture-stats.md):

| Line | What it is |
| --- | --- |
| Star at | The middle of the light, in pixels counted from 0; a whole number is a pixel's centre |
| Flux | The sum inside the green circle, without the sky, in the image's units |
| +- | The error that the sky's noise gives the flux |
| Sky | The median of the ring between the yellow circles, other stars clipped away |
| Width | The full width at half maximum of the light inside the green circle; no line where it has none, as a cosmic ray may |

The slider Aperture sets the green circle's radius, and the yellow ones are 2 and 3 times as wide.
Know what the numbers leave out before you use them:

- **The error is the sky's alone.** The star's own photon noise needs the camera's gain, which files
  name in many ways. For a bright star the true error is larger.
- **The circle does not hold all of the light.** With a radius of 6, a star 3.5 pixels wide loses
  about 0.03 per cent, and a wider one much more.
- **"Part of it has no pixels"** means that the star is at the image's edge or on dead pixels. The
  flux is then too small and the middle is moved, by 0.4 pixels for a star 3.5 pixels wide whose
  middle is in column 1.
- **A saturated star**, whose brightest pixels are cut off, gives too small a flux and too wide a
  star. The program does not know your camera's limit, so look at the values under the mouse.
- **"No star stands out there"** means that the flux is less than 5 times its error.

The measurement needs no window. This program does it to one star of Photutils' image of four
sources, whose sky is 5.

File `one/main.byn`:

```python
"""Measure one star as a click in the viewer does."""

from astrobaryon.stats import SigmaClip
from photutils.aperture import ApertureStats, CircularAnnulus, CircularAperture
from photutils.datasets import make_4gaussians_image


def main() -> Raises[None, ValueError]:
    image = make_4gaussians_image(noise=False)
    x = 150.0
    y = 25.0
    radius = 10.0
    around = CircularAnnulus((x, y), 2.0 * radius, 3.0 * radius)
    sky = ApertureStats(image, around, sigma_clip=SigmaClip(3.0)).median[0]
    light = ApertureStats(image, CircularAperture((x, y), radius), local_bkg=Array([sky]))
    print(f"star at {light.x_centroid[0]:.2f}, {light.y_centroid[0]:.2f}")
    print(f"flux {light.sum[0]:.1f}, sky {sky:.3f}, width {light.fwhm[0]:.2f} pixels")
```

```text
$ baryon run one
star at 150.00, 25.00
flux 8447.6, sky 5.000, width 6.98 pixels
```

For a whole catalog use [Photutils' finders](astronomy-photometry.md) instead of clicking.

## How fast it is

An image of 4096 by 4096 `f32` values, on 4 cores of a shared machine, built with `--release`, in
the window of 1100 by 800 pixels the program opens:

| Step | Time |
| --- | --- |
| Open: read the file, find the limits and draw it the first time | 160 ms |
| Another stretch, or a step of Black or White | 41 ms |
| Limits by another rule | 83 to 95 ms |
| A step of zoom or scroll | 22 to 31 ms |
| A click on a star | 35 ms, of which measuring takes 0.3 |

Each is the time until the window shows it, the file already in the system's cache. An image of 6000
by 4000 pixels zooms and scrolls in 23 to 31 ms, because only the pixels that show are read. In a
window of 1920 by 1080 pixels a step takes 45 to 64 ms.

## Make it yours

The program's functions know nothing of the window, so each can go into another program: `read_sky`,
`limits`, `shades`, `draw`, `measure` and `place`. `main` holds the controls, one line each. To add
a stretch, add its name to the list and a branch to `shades`:

```python
elif stretch == 3:
    ramp = SquaredStretch()(ramp)
```
