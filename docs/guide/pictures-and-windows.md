# Pictures and windows

This page starts with one photograph and ends with a small picture editor in a window of its own.
Each step is a whole program. You need to know what [the beginner's guide](README.md) teaches; if
you know Pillow or GIMP, [Coming from Pillow](coming-from-pillow.md) and [Coming from
GIMP](coming-from-gimp.md) are shorter ways in.

Two libraries do the work: `images` for pictures and `gui` for windows. Both are **previews**, which
[1.0.0 does not promise](../reference/README.md#what-100-promises) to keep as they are.

## A photograph for the web

A photograph from a camera is large, and its shadows are often too dark. This program makes it
smaller, opens the shadows and saves it. So that it runs as it is, it draws a picture first; yours
starts at `Image.open`.

File `web/main.byn`:

```python
from images import Image
from images.filters import shadows_highlights


def main() -> Raises[None, OSError | ValueError]:
    drawing = Image.new("RGB", (2400, 1600), "#203040")
    drawing.ellipse((900, 400, 1500, 1000), fill="gold")
    drawing.save("photo.jpg")

    photo = Image.open("photo.jpg")
    photo.thumbnail((1200, 1200))
    lighter = shadows_highlights(photo, shadows=0.5)
    lighter.save("web.jpg", quality=85)
    print(photo.size, photo.getpixel((20, 20)), lighter.getpixel((20, 20)))
```

```text
$ baryon run web
(1200, 800) [32, 48, 64] [48, 66, 84]
```

`thumbnail` changes the picture itself and keeps its shape. A filter leaves the picture alone and
gives a new one, so its result needs a name. The first line of `main` says which errors may end the
program: `OSError` for a file that cannot be read, `ValueError` for a setting out of range. When you
leave one out, the compiler says which.

Settings of filters are mostly shares of 1: `shadows=0.5` is half as strong as it goes.
[Image filters](../reference/image-filters.md) lists the filters, by what they are for.

## A folder on one sheet

This puts all pictures of a folder on one white sheet, each with its name:

File `sheet/main.byn`:

```python
from pathlib import Path

from images import Image
from images.fonts import Font


def main() -> Raises[None, OSError | ValueError]:
    folder = Path("pictures")
    folder.mkdir(exist_ok=True)
    colors = [("sea", "teal"), ("sand", "khaki"), ("sky", "skyblue"), ("wood", "sienna")]
    for name, color in colors:
        Image.new("RGB", (900, 600), color).save(folder / f"{name}.png")

    paths = folder.glob("*.png")
    across = 3
    down = (len(paths) + across - 1) // across
    sheet = Image.new("RGB", (across * 220, down * 180), "white")
    font = Font.default(14.0)
    for k, path in enumerate(paths):
        photo = Image.open(path)
        photo.thumbnail((200, 140))
        x, y = 220 * (k % across) + 10, 180 * (k // across) + 10
        sheet.paste(photo, (x, y))
        sheet.text((x, y + 145), path.name, "black", font)
    sheet.save("sheet.png")
    print(len(paths), "pictures on", sheet.size)
```

```text
$ baryon run sheet
4 pictures on (660, 360)
```

A place is always a column and a row, counted from the upper left corner. `Font.default` has the
letters of English and Greek and common signs, but no `©`. For that, and for other languages, name a
[font of your computer](../reference/image-text.md#which-font-file): `Font.truetype("DejaVuSans",
14.0)`.

## Words over a photograph

A name in the corner should let the photograph through. Write it on a picture of its own that is
clear, and lay that on:

File `words/main.byn`:

```python
from images import Image
from images.filters import drop_shadow
from images.fonts import Font


def main() -> Raises[None, OSError | ValueError]:
    photo = Image.new("RGB", (600, 400), "seagreen")
    words = Image.new("RGBA", photo.size)
    font = Font.default(40.0)
    words.text((580, 385), "Ada, 1843", "#ffffffc0", font, anchor="rs")
    words = drop_shadow(words, expand=False)
    signed = Image.alpha_composite(photo.convert("RGBA"), words)
    signed.convert("RGB").save("signed.jpg")
    print(words.getbbox(), signed.getpixel((10, 10)))
```

```text
$ baryon run words
(375, 352, 600, 400) [46, 139, 87, 255]
```

- `"RGBA"` is red, green, blue and alpha, which says how solid a pixel is. A new picture in this
  mode is clear, and `#ffffffc0` is white that is three quarters solid.
- `anchor="rs"` says which point of the words is at the place: their right end, on the baseline.
- A shadow needs room, so `drop_shadow` makes the picture larger. `expand=False` keeps the size, as
  both pictures of `alpha_composite` must be equally large.
- JPEG has no alpha, so `convert("RGB")` comes before `save`.

## One thing cut out

A [`Selection`](../reference/image-selections.md) says which pixels are meant. This one begins at a
place and takes what looks like it and hangs together with it, as the magic wand of other programs:

File `cut/main.byn`:

```python
from images import Image
from images.selections import Selection


def main() -> Raises[None, OSError | RuntimeError | ValueError]:
    photo = Image.new("RGB", (400, 300), "#404850")
    photo.ellipse((150, 80, 250, 180), fill="#d03020")

    ball = Selection.region(photo, (200, 130), threshold=10.0)
    print("columns and rows:", ball.bounds())
    cutout = photo.convert("RGBA")
    cutout.putalpha(ball.feather(2.0).to_image())
    page = Image.new("RGB", photo.size, "white")
    page.paste(cutout, (0, 0), cutout)
    print(page.getpixel((10, 10)), page.getpixel((200, 130)))
    cutout.save("ball.png")
```

```text
$ baryon run cut
columns and rows: (150, 80, 251, 181)
[255, 255, 255] [208, 48, 32]
```

`threshold` says how different a colour may be: 1 is what the eye can hardly tell apart, 10 the
shades of one colour in even light, and 20 to 30 a colour from light to shade, so try 25 on a
photograph. `feather(2.0)` makes the edge soft. [Image selections](../reference/image-selections.md)
has other ways to choose, and `grow`, `shrink` and the operators that join two.

## Your numbers in a window

`gui` opens a window. Its loop runs once for each thing the person does, and each turn names every
control again. The call itself gives what the person set, so there is nothing to connect.

File `viewer/main.byn`:

```python
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    counts: Array[f64, 2] = Array.zeros((400, 600), f64)
    for row in range(400):
        for column in range(600):
            distance = f64((row - 200) ** 2 + (column - 300) ** 2)
            counts[row, column] = 1000.0 / (1.0 + distance / 900.0)

    ui = gui.open("Counts", 900, 600)
    view = gui.view()  # which part of the picture shows, and how large
    white = 1000.0
    picture: Array[u8, 3] = Array.zeros((400, 600, 3), u8)
    while ui.frame():
        white = ui.slider("White at", white, 1.0, 1000.0)
        grey = (counts / white * 255.0).clip(0.0, 255.0).astype(u8)
        for channel in range(3):
            picture[:, :, channel] = grey
        ui.canvas("The counts", picture, view)
        for event in ui.events:
            if view.holds(event):
                row, column = int(view.row(event.y)), int(view.column(event.x))
                ui.view.set_title(f"{counts[row, column]:.1f}")
```

```text
$ baryon check viewer
checked 1 file(s): 0 error(s)
```

`baryon run viewer` opens it: a slider, and the array as a picture. The wheel scrolls, with Control
it zooms, and the title of the window says the number under the mouse. A picture for a window is an
array of `u8`, height by width by 3, which is also what `photo.convert("RGB").to_array(u8)` gives.

## A small editor

An [`Editor`](../reference/image-editing.md) holds a picture in layers and remembers every step.
With it and a window, this is a program that opens a picture, paints on it, blurs it, takes steps
back and saves it:

File `editor/main.byn`:

```python
import gui
from images import Image
from images.brushes import Brush
from images.editing import Editor
from images.filters import gaussian_blur


def buttons(
    ui: InOut[gui.Ui], editor: InOut[Editor], view: InOut[gui.View]
) -> Raises[None, OSError | ValueError]:
    """The row of buttons, and what each does."""
    if ui.button("Open"):
        path = gui.open_file(ui, "Open a picture", endings=[".png", ".jpg", ".xcf"])
        if path is not None:
            editor = Editor.open(path)
            editor.choose(0)
            view.fit()
    ui.beside()
    if ui.button("Save"):
        path = gui.save_file(ui, "Save the picture", name="picture.png")
        if path is not None:
            editor.save(path)
    ui.beside()
    if ui.button("Undo"):
        editor.undo()
    ui.beside()
    if ui.button("Redo"):
        editor.redo()
    ui.beside()
    if ui.button("Blur"):
        editor.replace(gaussian_blur(editor.pixels(), 4.0))


def main() -> Raises[None, gui.WindowError | OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (800, 600), "white"))
    editor.choose(0)  # the picture itself, and not the clear layer above it
    ui = gui.open("My editor", 1000, 700)
    view = gui.view()
    size = 12.0
    paints = False
    last = (0.0, 0.0)
    while ui.frame():
        buttons(ui, editor, view)
        size = ui.slider("Brush", size, 1.0, 60.0)
        ui.canvas("The picture", editor.shown, view)
        has_painted = False
        for event in ui.events:
            here = (view.column(event.x), view.row(event.y))
            if event.kind == gui.EventKind.PRESS and event.button == 1 and view.holds(event):
                editor.begin()
                paints = True
                last = here
            if paints:
                editor.paint(last, here, Brush(size), "#d04020")
                last = here
                has_painted = True
            if event.kind == gui.EventKind.RELEASE:
                paints = False
        if has_painted:
            ui.again()
```

```text
$ baryon check editor
checked 1 file(s): 0 error(s)
```

Build it with `baryon build --release editor my-editor` and start `./my-editor`: large pictures want
the faster code of `--release`.

- **`begin` and `paint`.** What is painted after one `begin` is one stroke, and one step for Undo.
- **`ui.again()`** asks for one more turn, because the picture was shown before the stroke was
  painted in it. It comes after the loop over `ui.events`, not inside: the compiler refuses to
  change `ui` while a loop goes over a part of it.
- **`InOut[gui.Ui]`** is how a function of your own gets the window. `Ui` is the type of what
  `gui.open` gives, and `InOut` says that the function changes it.
- **Large photographs.** Here every turn draws all that shows. `paint` gives the part of the picture
  that it changed, and `ui.canvas` takes that as `changed`, as [Large
  pictures](../reference/gui.md#large-pictures) says. Then a stroke stays quick on 24 million
  pixels.

## Where to go on

| To | Read |
| --- | --- |
| Open, change and save pictures | [Images](../reference/images.md) |
| Look for a filter | [Image filters and layers](../reference/image-filters.md) |
| Find and measure things in a picture | [Coming from scikit-image](coming-from-scikit-image.md) |
| Give the editor layers, texts, selections and filters that stay | [Image editing](../reference/image-editing.md) |
| Add menus, lists, dialogs for files and keys | [Buttons, sliders and text fields](../reference/gui.md) |
| See a whole editor | The [example photo editor](../reference/gui.md#the-example-photo-editor) and [its program](../examples/photo_editor/main.byn) |
| Show an astronomical image | [Look at a FITS image and measure a star](astronomy-viewer.md) |
