# Image editing

`images.editing` is what an image editor does to a picture, without the editor's window: it holds
the picture in layers, paints, fills, erases and filters it, everywhere or where it is selected, and
takes every step back and makes it again. It is a **preview**: [1.0.0 does not
promise](README.md#what-100-promises) to keep it as it is, and a later release may change its names
and forms.

Use it for a window of your own, as the example program
[`photo_editor`](../examples/photo_editor/main.byn) is one, or for a program that tries changes and
takes some back. A program that changes pictures one way, without going back, needs only
[`images`](images.md) and [`images.filters`](image-filters.md).

| Name | What it does |
| --- | --- |
| [`Editor.from_image(picture)`](#a-first-edit) | An editor of a picture, with a clear layer above it to paint on |
| [`Editor.open(path)`, `editor.save(path)`](#files) | From and to a file: `.xcf`, `.psd` and `.psb` with its layers, any other as one picture |
| [`ink(color)`, `to_screen(image)`, `from_screen(image)`](#colours) | Between the colours of a screen and those of a photograph with a colour profile |
| [`Editor.from_layers(layers, size)`](#files) | An editor of [layers](image-layers.md) you have |
| [`begin()`, `paint(start, end, brush, color)`](#a-first-edit) | A stroke of a [brush](image-brushes.md), a piece at a time, also [with a pen or a brush file](#a-pen-and-brushes-from-files) |
| [`clone`, `heal`, `dodge`, `smudge`, `blur`, `sharpen`, `warp`](#retouching) | The same strokes, which change what is on the layer in place of laying a colour |
| [`fill(color, area=None)`](#a-first-edit), [`fill(pattern, area=None)`](#a-part-of-the-picture) | One colour, or a pattern, over the layer, or over [an area of it](#a-part-of-the-picture) |
| [`replace(image, same_step=False, at=None)`](#filters) | Another picture in place of the layer's: how a filter becomes a step, or takes the place of the last try |
| [`change_filters(filters, image, same_step=False, at=None)`, `filters()`, `unfiltered()`, `remove_filters()`](#filters-that-stay) | Filters that can be changed or taken away later |
| [`whole_pixels(margin=0, unfiltered=False)`, `extent()`](#a-filter-on-all-of-a-layer) | All of a layer that is larger than the picture, and where it lies |
| [`lift_filters(refresh=True)`, `is_lifted`](#painting-below-filters) | Strokes and fills on what the filters of a layer work on |
| [`select(selection)`, `selection()`](#a-part-of-the-picture) | Keep changes to a [selection](image-selections.md), or to everything again with `None` |
| [`crop(box, rim="#00000000", keep_outside=False)`, `resize(size)`, `transpose(method)`](#the-whole-picture) | Cut, scale, turn or mirror every layer |
| [`placed_file()`, `replace_placed(file)`](image-layers.md#smart-objects) | Give the file inside a smart object of Photoshop's, and put another in its place |
| [`rotate(angle, crop=True)`](#straightening) | Turn every layer by any angle |
| [`convert(mode)`](#more-than-8-bits-for-a-colour) | More bits for a colour in every layer, or fewer |
| [`undo()`, `redo()`, `can_undo`, `can_redo`](#steps) | Take the last step back, and make it again |
| [`steps()`, `steps_made`, `go_to_step(count)`, `name_step(name)`](#a-list-of-the-steps) | What each step did, in words, and to any of them at once |
| [`limit_steps(memory)`, `steps_memory`](#steps) | How many bytes the steps may take, and how many they do |
| [`choose(layer)`, `add_layer(name, image, at)`, `copy_layer(name)`, `remove_layer()`, `raise_layer()`, `lower_layer()`, `merge_down()`, `flatten()`](#layers) | Which layer the rest changes, and the list of layers |
| [`thumbnail(layer, size, mask=False)`, `rename_layer(name)`, `put_layer(at, depth)`](#a-list-of-layers-in-a-window) | A small picture of a layer or its mask, another name, and another place in the list |
| [`add_group(name)`, `remove_group()`, `merge_group()`](#groups) | Layers that show, move and turn as one |
| [`picture()`, `alpha(box=None)`](#files) | What all layers make, with what is clear, and where that is |
| [`add_adjustment(adjustment, name)`, `change_adjustment(adjustment, *, same_step=False)`](#adjustment-layers) | A layer that changes the colours of those below it, and other settings for it |
| [`change_effects(effects)`](#layer-effects) | The shadow, stroke, glow or colours that follow the shape of a layer or a group |
| [`add_text(text)`, `text()`, `change_text(text)`, `written(text)`](#texts) | Write on a layer of its own, and change the words, size, colour or font later |
| [`add_shape(shape, name="Shape")`, `shape()`, `change_shape(shape)`, `written(shape)`](#shapes) | A path filled with a colour, a ramp or a pattern on a layer of its own, or all of the picture, whose colour and edge can be changed later |
| [`copied()`, `cut()`, `paste(cutout, name)`](#cut-copy-and-paste) | Take what is selected of a layer, as a `Cutout`, and put it on a layer of its own, here or in another editor |
| [`add_mask(shows=None)`, `edit_mask(on)`, `remove_mask(apply)`, `mask()`](#masks) | Hide a part of a layer without losing it, and paint what is hidden |
| [`move_layer(by)`](#moving-a-layer) | Pull what is on the chosen layer right and down |
| [`transform_layer(transform, same_step=False, keep_filters=False)`](#scaling-and-turning-a-layer) | Scale, turn, slant or mirror the chosen layer, or what is selected of it |
| [`put_guides(guides)`](#guides), [`put_paths(paths)`](#paths) | Lines to put things in line by, and curves to select or paint along |
| [`put_channel(name, selection)`, `remove_channel(name)`](#kept-selections) | Keep a selection with the picture, and drop it |
| [`look()`, `change_look(look)`, `settle()`](#layers) | How the chosen layer shows: a `Look` of opacity, blend mode and whether it shows at all, and for a [group](#groups) whether it passes through |

These fields are there to read. Change them only through the methods, or the change is no step.

| Field | What it holds |
| --- | --- |
| `size` | The picture's width and height |
| `layers`, `chosen` | The [`Layer`](image-layers.md) values, the lowest first, each as large as the picture, with [what lies outside](#what-lies-outside-of-the-picture) in `beyond`, a [group](#groups) after what it holds, and which one the methods change |
| `mode` | How [many bits](#more-than-8-bits-for-a-colour) the layers have for a colour: `"RGBA"`, `"RGBA;16"` or `"RGBA;F"` |
| `is_on_mask` | Whether the methods that change pixels change that layer's [mask](#masks) |
| `flat` | The picture that the layers make, on black where they are clear: `u8`, rows by columns by red, green and blue |
| `shown` | The same [in the colours of a screen](#colours), with a dashed line around what is selected, for a window |
| `guides`, `paths`, `channels` | Its [guides](#guides), and its [paths](#paths) and [kept selections](#kept-selections) by their names |
| `profile` | What the samples [mean as colours](#colours), or `None` for sRGB |
| `exif` | The [notes of its camera](image-exif.md), or `None` |
| `dpi` | [How many pixels are an inch in print](image-printing.md), across and down, or `None`. It can be set |
| `caption` | [What is written about it](image-captions.md): title, author, copyright and more, whose fields can be changed |
| `is_simplified` | Whether what was opened held [more than the editor keeps](#files) |
| `left_out` | What that was, a `list[str]` in words, such as `the shape, which is kept as pixels, of layer "Logo"` |

## A first edit

```python
from images import Image
from images.brushes import Brush
from images.editing import Editor


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    editor.begin()
    part = editor.paint((100.0, 240.0), (300.0, 240.0), Brush(40.0), "#ffd060")
    print(part, editor.flat[240, 200, :])
    editor.paint((300.0, 240.0), (300.0, 400.0), Brush(40.0), "#ffd060")
    editor.undo()
    print(editor.flat[240, 200, :], editor.flat[380, 300, :])
```

```text
(79, 219, 321, 261) [255 208  96]
[32 48 64] [32 48 64]
```

A place is a column and a row, from the upper left corner. All that `paint` does after one `begin`
is one stroke and one step, so `undo` took both pieces back. Where a stroke crosses itself it gets no
thicker. A clear colour, `"#00000000"`, erases, in `paint` and in `fill`.

Methods that change pixels give the part of the picture they changed, as its left, top, right and
bottom, the last two left out, or `(0, 0, 0, 0)` for none. A window that draws only that part again
stays quick on a large photograph: one touch of a brush on 24 million pixels takes less than 3
thousandths of a second in a `--release` build.

### A pen, and brushes from files

`paint` also takes two [`Touch`es](image-brushes.md#a-pen) in place of the two places: where a pen
was, how hard it was pressed, how it was tilted and when, which the events of a
[window](window.md#a-pen) say. Then a brush can follow the hand, by its
[dynamics](image-brushes.md#dynamics). And in place of a `Brush` it takes a
[`Stamp`](image-brushes.md#marks-from-pictures), whose marks are pictures, such as
[`load_brush`](image-resources.md#brushes) reads from GIMP's brush files:

```python
from images import Image
from images.brushes import Brush, Dynamic, Input, Setting, Stamp, Touch
from images.editing import Editor


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (200, 100), "black"))
    pen = Brush(20.0, dynamics=[Dynamic(Input.PRESSURE, Setting.SIZE)])
    editor.begin()
    # Pressed harder and harder, in two pieces.
    editor.paint(Touch(20.0, 30.0, 0.1), Touch(100.0, 30.0, 0.5), pen, "white")
    editor.paint(Touch(100.0, 30.0, 0.5), Touch(180.0, 30.0, 1.0), pen, "white")
    print([int((editor.flat[:60, column, 0] > 127).sum()) for column in [40, 100, 160]])

    tile = Stamp([Image.new("L", (8, 8), "white")], spacing=2.0)
    editor.begin()
    editor.paint(Touch(20.0, 80.0), Touch(30.0, 80.0), tile, "#ff8000")
    editor.paint(Touch(30.0, 80.0), Touch(60.0, 80.0), tile, "#ff8000")
    print((editor.flat[80, 14:50, 0] > 0).astype(u8))
```

```text
[4, 10, 18]
[0 0 1 1 1 1 1 1 1 1 0 0 0 0 0 0 0 0 1 1 1 1 1 1 1 1 0 0 0 0 0 0 0 0 1 1]
```

The marks go on from piece to piece as along one line, so a stroke looks the same however often the
mouse reported its place: the second tile above lies 16 pixels after the first, across the two
pieces. Give all of a stroke the same brush. A stamp with colours of its own takes no notice of
`color`, but for a clear one, with which it erases.

## Retouching

After `begin()`, a stroke can change what is on the layer in place of laying a colour. This takes a
speck out and makes a line lighter:

```python
from images import Image
from images.brushes import Brush
from images.editing import Editor
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#806040"))
    editor.choose(0)
    editor.select(Selection.rectangle(editor.size, (300, 200, 304, 204)))
    editor.fill("black")  # a speck of dust
    editor.select(None)
    brush = Brush(24.0, hardness=0.5)
    editor.begin()
    editor.heal((300.0, 200.0), (304.0, 204.0), brush, offset=(80.0, 0.0))
    print(editor.flat[202, 302, :])
    editor.begin()
    editor.dodge((100.0, 100.0), (200.0, 100.0), brush, 1.0)
    print(editor.flat[100, 150, :], editor.flat[100, 250, :])
```

```text
[128  96  64]
[176 133  90] [128  96  64]
```

Each takes the piece of the stroke from `start` to `end` and the brush first, as `paint` does, and
gives the part that changed:

| Call | What it does |
| --- | --- |
| `clone(start, end, brush, offset)` | Lays what the layer has `offset` away, columns to the right and rows down |
| `heal(start, end, brush, offset)` | The same in the light and the colours round the stroke, so that no seam shows |
| `dodge(start, end, brush, stops=0.5, tones=Tones.ALL)` | Makes it lighter by `stops`, 1 for twice the light, or darker below 0. `Tones` of [`images.retouch`](image-retouch.md#dodge-and-burn) keeps to dark, middle or light parts |
| `smudge(start, end, brush, rate=0.5)` | Drags the colours along, as a finger in wet paint. `rate` is how much goes along |
| `blur(start, end, brush, radius=4.0)` | Makes it softer |
| `sharpen(start, end, brush, radius=2.0, amount=1.0)` | Makes it crisper |
| `warp(start, end, brush, way=Warp.PUSH, amount=1.0)` | Pushes it along, or with [`Warp`](image-retouch.md#warp) `GROW` and `TURN` makes it larger or turns it. A second call at one place goes on from the first |

Keep to one of them for a stroke. All but `smudge` start from the layer as it was before the stroke.
Going twice over a place does no more than going once, except with `warp`, and a copy never copies
itself. They keep
to what is selected, and change the [mask](#masks) while `is_on_mask`, as `paint` does. The
functions of [`images.retouch`](image-retouch.md) do the same to a picture without an editor.

On 4 cores a piece 20 pixels long of a brush 80 pixels wide takes 1 to 5 thousandths of a second, in
a picture of any size. `heal` fits the whole stroke again each time: up to a second for one 1,300
pixels long. A window can draw with `clone` while the mouse pulls, and call `heal` for the last
piece alone, which heals all of the stroke; the example editor does.

## A part of the picture

`select` takes any [`Selection`](image-selections.md) as large as the picture. Every change then goes
only there, and partly where a pixel is partly selected:

```python
from images import Image
from images.editing import Editor
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    moon = Selection.ellipse(editor.size, (220, 140, 420, 340))
    editor.select(moon)
    editor.fill("#f4f0d8")
    editor.select(~moon)
    editor.fill("#000010")
    editor.select(None)
    print(editor.flat[240, 320, :], editor.flat[10, 10, :])
```

```text
[244 240 216] [ 0  0 16]
```

Selecting is not a step: `undo` leaves the selection as it is.

**An area of one colour.** `fill` takes a selection of its own as `area`, and fills only that, still
not beyond what is selected. With `Selection.region` it is GIMP's Bucket Fill:

```python
from images import Image
from images.editing import Editor
from images.selections import Selection


def main() -> Raises[None, RuntimeError | ValueError]:
    photo = Image.new("RGB", (640, 480), "#203040")
    photo.rectangle((300, 0, 639, 479), fill="#ffffff")
    editor = Editor.from_image(photo)
    editor.fill("#ffd060", Selection.region(Image.fromarray(editor.flat), (400, 100)))
    print(editor.flat[100, 600, :], editor.flat[100, 100, :])
```

```text
[255 208  96] [32 48 64]
```

**A pattern.** A small picture in place of the colour is laid side by side from the picture's upper
left corner on, so that parts filled one after another fit together. What shows through it leaves
the layer as it is. `tile_seamless` of [`images.filters`](image-tiles.md) takes the edges out of one:

```python
from images import Image
from images.editing import Editor
from images.selections import Selection


def main() -> Raises[None, RuntimeError | ValueError]:
    stripes = Image.new("RGBA", (8, 8))
    stripes.rectangle((0, 0, 3, 7), fill="#e04020")
    editor = Editor.from_image(Image.new("RGB", (64, 48), "#f4f0d8"))
    editor.choose(0)
    editor.fill(stripes, Selection.rectangle(editor.size, (0, 0, 32, 48)))
    print(editor.flat[20, 24:40:4, 0])
```

```text
[224 244 244 244]
```

On 12 million pixels that takes a quarter of a second. In a picture with a colour profile give
`editor.from_screen(pattern)`.

In a large photograph most of the time goes into [finding the area](image-selections.md#cost). A
[`Gradient`](image-fills.md) becomes a step with `replace`:
`editor.replace(fill(editor.pixels(), gradient.render(editor.size)))`, with `fill` of
`images.fills`.

## Filters

Every [filter](image-filters.md) takes a picture and gives a new one. Give it the picture of the
chosen layer, whole, so that a blur also sees what lies beyond the selection, and give `replace`
what comes out:

```python
from images import Image
from images.editing import Editor
from images.filters import gaussian_blur
from images.selections import Selection


def main() -> Raises[None, RuntimeError | ValueError]:
    photo = Image.new("RGB", (640, 480), "#000000")
    photo.rectangle((300, 0, 639, 479), fill="#ffffff")
    editor = Editor.from_image(photo)
    editor.choose(0)
    editor.select(Selection.rectangle(editor.size, (0, 0, 640, 240)))
    editor.replace(gaussian_blur(editor.layers[editor.chosen].image, 8.0))
    print(editor.flat[100, 299, 0] > 90, editor.flat[400, 299, 0])
```

```text
True 0
```

A person seldom knows the right strength beforehand. With `same_step=True`, `replace`
takes the place of the `replace` before it, and both are one step. Make each try from the layer as
it was, not from the last try:

```python
from images import Image
from images.editing import Editor
from images.filters import levels


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#406080"))
    editor.choose(0)
    before = editor.layers[0].image.copy()
    for gamma in [1.0, 1.5, 2.0]:
        editor.replace(levels(before, gamma=gamma), same_step=True)
        print(gamma, editor.flat[0, 0, :])
    editor.undo()
    print(editor.flat[0, 0, :], editor.can_undo)
```

```text
1.0 [ 64  96 128]
1.5 [101 133 161]
2.0 [128 156 181]
[ 64  96 128] False
```

`undo` drops the try. Any other step, another layer or another selection in between ends it, and the
next `replace` is a step of its own. In [`photo_editor`](../examples/photo_editor/main.byn) a slider
calls it for every movement.

### Filters that stay

A filter that `replace` puts on a layer is there for good. `change_filters` keeps it apart: the
layer remembers which filters it has, with their numbers, and its pixels before them. So a blur can
be made weaker tomorrow, or go away, and nothing is blurred twice.

The editor does not run the filters. You make the picture out of `unfiltered()`, and it keeps what
you say you did: a list of `LayerFilter`, each with a name and numbers that mean what you decide. So
a filter of your own can stay too:

```python
from images import Image
from images.editing import Editor, LayerFilter
from images.filters import gaussian_blur, vignette


def used(image: Image, filters: list[LayerFilter]) -> Raises[Image, ValueError]:
    """`image` after those of `filters` that are visible, the first one first."""
    made = image.copy()
    for each in filters:
        if not each.visible:
            continue
        if each.name == "Blur":
            made = gaussian_blur(made, each.settings[0])
        elif each.name == "Vignette":
            made = vignette(made)
    return made


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#ffffff"))
    editor.choose(0)
    filters = [LayerFilter("Blur", [4.0]), LayerFilter("Vignette")]
    editor.change_filters(filters, used(editor.unfiltered(), filters))
    print(editor.flat[0, 0, :], [each.name.copy() for each in editor.filters()])

    # Later: without the vignette for now.
    filters = editor.filters()
    filters[1].visible = False
    editor.change_filters(filters, used(editor.unfiltered(), filters))
    print(editor.flat[0, 0, :], len(editor.filters()))
    editor.undo()
    print(editor.flat[0, 0, :])
    editor.remove_filters()
    print(editor.flat[0, 0, :], len(editor.filters()))
```

```text
[165 165 165] ['Blur', 'Vignette']
[255 255 255] 2
[165 165 165]
[255 255 255] 0
```

| Field of `LayerFilter` | What it holds |
| --- | --- |
| `name` | Which filter it is, a word of your choice |
| `settings` | Its numbers, a `list[f64]` in an order of your choice |
| `visible` | Whether you use it, or pass over it for now |
| `mask` | How much of each pixel it changes, a [`Selection`](image-selections.md) as large as the picture, or `None` for all of it |

`change_filters(filters, image, same_step=True)` takes the place of the call before it in the same
step, as while a person pulls a slider. Each call gives the part of the picture that changed. A
selection does not hold it back: a filter that is to change a part alone has that part as its
`mask`, such as `LayerFilter("Blur", [4.0], mask=editor.selection())`. Mix the two with
`filter.masked(before, made)`, which gives what the filter made where its mask says, and the picture
before it elsewhere. The mask goes with the layer when that is moved, cut, scaled or turned.

The filters stay through `change_text`, `move_layer`, `crop`, `convert`, `copy_layer`, a mask, and
changes of how the layer shows, and with `keep_filters=True` through `resize`, `transpose`, `rotate`
and `transform_layer`. Anything else that changes its pixels, such as a stroke or `replace`, makes
what the filters made the layer's own pixels, and `filters()` is empty then; `undo` brings them
back. `replace(pixels())` does only that. To change what the filters work on and keep them, call
[`lift_filters`](#painting-below-filters) first.

With `keep_filters=True` the editor scales or turns the pixels before the filters, the masks, and
what the filters made, which it shows. That is not what they would make of the new pixels: a blur of
4 pixels was scaled along, and is one of 2 in a picture half as wide. So use them again, with the
numbers that you want, on each layer that has some. `same_step=True` makes it one step with the
change:

```python
from images import Image
from images.editing import Editor, LayerFilter
from images.filters import gaussian_blur
from images.selections import Selection


def blurred(editor: InOut[Editor], blur: LayerFilter, goes_on: bool) -> Raises[None, ValueError]:
    """Puts `blur` alone on the chosen layer, as a part of the step before if it `goes_on`."""
    before = editor.unfiltered()
    made = blur.masked(before, gaussian_blur(before, blur.settings[0]))
    editor.change_filters([blur.copy()], made, same_step=goes_on)


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#ffffff"))
    editor.choose(0)
    left = Selection.rectangle(editor.size, (0, 0, 320, 480))
    blurred(editor, LayerFilter("Blur", [4.0], mask=left), False)

    editor.resize((320, 240), keep_filters=True)
    blur = editor.filters()[0].copy()
    blur.settings[0] *= 0.5
    blurred(editor, blur, True)
    print(editor.filters()[0].settings, len(editor.steps()))
    editor.undo()
    print(editor.size, editor.filters()[0].settings)
```

```text
[2.0] 2
(640, 480) [4.0]
```

A mask takes 4 bytes for each pixel of the picture. A layer with filters takes twice the memory,
192 MB for 24 million pixels. On 4 cores `change_filters` takes about 0.17 seconds for so many,
beside the time of the filters. A text [stays a text](#a-text-with-filters) under them. `save` keeps
filters with GIMP's names in an `.xcf` file, for GIMP 3 and for
[`images.gimp_filters`](image-gimp-filters.md#saving-a-file), which runs them. With any other the
layer is saved as what they made.

### Painting below filters

`lift_filters` takes the filters of the chosen layer off for a while, so that a stroke of any tool,
`fill` and `replace` change the pixels below them. The layer shows without the filters meanwhile.
Then use them again, as after `resize` with `keep_filters=True`: `filters()` still gives them,
`unfiltered()` is what you painted, and `same_step=True` makes all of it one step. GIMP shows the
filters while you paint, too; here they come back when you put them back.

```python
from images import Image
from images.brushes import Brush
from images.editing import Editor, LayerFilter
from images.filters import invert


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "white"))
    editor.choose(0)
    editor.change_filters([LayerFilter("Negative")], invert(editor.unfiltered()))

    editor.lift_filters()
    editor.begin()
    editor.paint((100.0, 100.0), (300.0, 100.0), Brush(20.0), "#ff0000")
    print("while painting", editor.flat[100, 200, :], editor.flat[0, 0, :])

    filters = editor.filters()
    editor.change_filters(filters, invert(editor.unfiltered()), same_step=True)
    print("after it", editor.flat[100, 200, :], editor.flat[0, 0, :], editor.steps())
    editor.undo()
    print("undone", editor.flat[100, 200, :], len(editor.filters()))
```

```text
while painting [255   0   0] [255 255 255]
after it [  0 255 255] [0 0 0] ['Filters', 'Stroke']
undone [0 0 0] 1
```

`is_lifted` says whether filters are off and wait to be put back, so a window can ask that whenever
the button of the mouse comes up. Any other step leaves the layer without them, as `remove_filters`
does, until `undo`. `lift_filters` does nothing for a layer without filters, or while the mask is
what changes. A text that is painted on is no text any more, with filters or without.

A window that shows the stroke in some other way, such as in a small picture of its own, can save
the time in which the whole picture is put together without the filters:
`lift_filters(refresh=False)`. `flat` and `shown` hold what the filters made meanwhile, and the
layer without them only where something changed; `picture()` and `save` are right at any time.
Putting the filters back, any other step, `undo`, choosing another layer and another call of
`lift_filters()` bring `flat` and `shown` up to date.

On 4 cores, for a layer of 24 million pixels, `lift_filters` takes about 0.08 seconds and putting
the filters back 0.13, beside the time of the filters themselves. The step keeps only the tiles of
128 by 128 pixels that changed, below the filters and above.

## Layers

```python
from images import Image
from images.editing import Editor
from images.layers import Blend


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#804020"))
    editor.fill("#ffffff")
    look = editor.look()
    look.mode = Blend.MULTIPLY
    editor.change_look(look)
    print(editor.flat[0, 0, :])
    editor.add_layer("Notes")
    editor.lower_layer()
    print([layer.name.copy() for layer in editor.layers], editor.chosen)
```

```text
[128  64  32]
['Picture', 'Notes', 'Paint 1'] 1
```

`chosen` counts from the lowest layer, 0. A new layer or a copy goes above the chosen one and is
chosen then. A clear layer takes no memory until something is painted there, and then only where
the paint lies. `change_look` changes the opacity, from 0 to 1, the [blend
mode](image-filters.md#laying-one-picture-on-another) and whether the layer shows. A slider calls it
many times while it is pulled; calls that follow each other are one step, until `settle`, which a
window calls when the mouse button goes down. In a picture from a Photoshop file a look also has a
[`fill`](image-layers.md#a-layer), the opacity of the pixels alone, a
[`gamma`](image-layers.md#the-gamma-of-a-layer), which its texts have, and in any picture a
[`knockout`](image-layers.md#knockout), and the `locks` and the `tag` that [mark the
layer](image-layers.md#locks-and-colour-tags) for a person. The editor obeys no lock itself.

`merge_down()` lays the chosen layer on the one below for good, with its mask and its opacity. The
layer that comes out has the name and the blend mode of the lower one. When that is `NORMAL` the
picture stays as it was, but for rounding: by a few of 255 where both layers let something through.
`flatten()` makes one layer of all, and hidden ones go. Each is one step, so `undo` brings the
layers back.

### A list of layers in a window

A window shows the layers with a small picture of each, and lets a person pull one to another place.
`thumbnail` makes such a picture, `rename_layer` gives the chosen layer another name, and
`put_layer(at, depth)` puts it in between the layers `at - 1` and `at`:

```python
from images import Image
from images.editing import Editor


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (6000, 4000), "#804020"))
    editor.add_layer("Notes")
    editor.add_group("Words")
    editor.choose(0)
    editor.rename_layer("Moon")
    small = editor.thumbnail(0, (48, 48))
    print(small.shape, small[0, 0, :])
    for layer in editor.layers:
        print(layer.depth * "  " + layer.name)
    editor.put_layer(3, 1)
    print("then")
    for layer in editor.layers:
        print(layer.depth * "  " + layer.name)
```

```text
(32, 48, 3) [128  64  32]
Moon
Paint 1
  Notes
Words
then
Paint 1
  Notes
  Moon
Words
```

- **`thumbnail(layer, size)`** fits into `size` and keeps the shape of the picture. It is in the
  colours of a screen, with grey squares where the layer is clear, and shows the layer without its
  mask and its opacity. That of a [group](#groups) shows what its layers make. With `mask=True` it
  is the mask, white where the layer shows. It looks at 16 pixels for each of its own, so it takes a
  fraction of a millisecond for a picture of any size.
- **`put_layer(at, depth)`** counts the places from 0, under the lowest layer, to `len(layers)`, on
  top, in the list as it is before. `depth` says in how many groups the layer is to lie; where that
  is not possible the nearest number that is counts. A group goes with all it holds. When nothing
  changes it is no step.
- **`rename_layer(name)`** makes one step of calls that follow each other, as while a person types.
  `rename_layers(names)` gives all layers another name in one step, the lowest first.

### Groups

A group shows its layers as if they were one: it has a [look](#layers) and a [mask](#masks) of its
own, which hold for all in it.

```python
from images import Image
from images.editing import Editor


def names(editor: Editor) -> list[str]:
    return ["  " * layer.depth + layer.name for layer in editor.layers]


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    editor.add_layer("Moon", Image.new("RGB", (100, 100), "#ffffff"), (50, 50))
    editor.add_group("Sky")
    editor.choose(1)
    editor.raise_layer()
    print(names(editor), editor.chosen)
    editor.choose(3)
    look = editor.look()
    look.opacity = 0.5
    editor.change_look(look)
    editor.move_layer((200, 0))
    print(editor.flat[60, 60, :], editor.flat[60, 260, :])
```

```text
['Picture', '  Paint 1', '  Moon', 'Sky'] 1
[32 48 64] [189 190 192]
```

`add_group(name)` puts a group around the chosen layer and chooses the group. In the list `layers` a
group comes right after what it holds, so above it, and `depth` of a layer says in how many groups
it lies. `raise_layer()` and `lower_layer()` go one place at a time: a layer that comes to a group
goes into it, and the highest or lowest of a group goes out of it. So they also move a whole group,
into another too. `add_layer`, `paste` and `add_text` put their layer into the group that is chosen.

`copy_layer`, `remove_layer`, `move_layer` and `transform_layer` take a group with all it holds, and
`merge_down()` counts it as one layer. `merge_group()` makes one layer of it, and `remove_group()`
takes only the group away and leaves its layers. A new group passes through: its layers mix with
what lies below the group one by one, as if it were not there. With `look.pass_through = False` they
are [put together first](image-layers.md#a-group), and the group mixes with the blend mode of its
own look.

A group has no pixels. On one, a stroke does nothing, and `fill`, `replace` and `pixels()` raise
`ValueError`, unless [its mask](#masks) is what they change. `copied()` gives what its layers make.

### Adjustment layers

`add_adjustment(adjustment)` puts an [adjustment](image-layers.md#adjustment-layers) above the
chosen layer and chooses it. All that lies below shows in changed colours, and no pixel is lost:
paint on a lower layer, and the new paint is changed too. When something is selected the adjustment
gets a mask, and works only there. `change_adjustment(adjustment, same_step=True)` is for a slider:
calls that follow each other are one step, and one with the `add_adjustment` before them.

```python
from images import Image
from images.editing import Editor
from images.layers import Adjustment


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#804020"))
    editor.add_adjustment(Adjustment.levels(), "Levels")
    for gamma in [1.2, 1.4, 1.6]:
        editor.change_adjustment(Adjustment.levels(gamma=gamma), same_step=True)
    print(editor.flat[0, 0, :])
    editor.undo()
    print(editor.flat[0, 0, :])
```

```text
[166 107  70]
[128  64  32]
```

Its look and its mask change, and it moves in the list, as those of any layer. It has no pixels: to
fill, copy or replace them, to apply its mask, or to merge a layer down onto it raises
`ValueError`, and a brush does nothing on it. `merge_down()` on the adjustment itself makes the
change for good in the layer below. A `.psd` file keeps it, an `.xcf` file has no room for it.

### Layer effects

`change_effects(effects)` gives the chosen layer or group these
[effects](image-layers.md#layer-effects) in place of those it has, and `[]` takes them away. They
follow the layer: paint on it, move it or write another word, and its shadow is drawn anew. Like
`change_look`, calls that follow each other are one step until `settle`, so a slider can call it at
every move.

```python
from images import Image
from images.editing import Editor
from images.layers import Effect
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    size = (64, 48)
    editor = Editor.from_image(Image.new("RGB", size, "white"))
    editor.add_layer("Badge")
    editor.fill("#4080c0", Selection.rectangle(size, (20, 10, 40, 30)))
    for width in [1.0, 2.0, 3.0]:
        editor.change_effects([Effect.stroke("gold", width)])
    editor.settle()
    print(editor.flat[20, 18, :], len(editor.layers[editor.chosen].effects))
    editor.undo()
    print(editor.flat[20, 18, :], len(editor.layers[editor.chosen].effects))
```

```text
[255 215   0] 1
[255 255 255] 0
```

`save` keeps effects in a `.psd` file, and in an `.xcf` file as
[GIMP's Drop Shadow](image-layers.md#effects-in-an-xcf-file) where that can draw them. Such a file
has filters then, which `Editor.open` refuses: open it with
[`open_editor`](image-gimp-filters.md#opening-a-file) of `images.gimp_filters`.
`merge_down()` draws them into the layer below for good. `ValueError` for an effect with a setting
out of range, for an adjustment, which has no shape, and for a layer with an older mode of GIMP or
one composited by `LAYER` or `INTERSECTION`. While a layer has an effect, a change
puts together the part that changed and as much around it as the effect reaches: a touch of a brush
20 pixels wide takes about 2 milliseconds in a picture of 24 million pixels, in a `--release` build.
An effect with a ramp runs over its whole layer, so every change then puts together the whole
picture, about 0.5 seconds for 12 million pixels.

In an editor each layer is as large as the picture, so its upper left corner is that of the picture.
The offset of a [pattern](image-layers.md#layer-effects) that follows its layer counts from there,
and changes when the layer is moved, scaled or turned, or the picture is cropped, so that the pattern
goes along. The pattern keeps its own size and angle.

### A picture as a layer

`add_layer("Notes")` makes a clear layer. Given a picture as well, it puts that on the new layer,
with its upper left corner at a column and a row. The layer can then be [moved](#moving-a-layer)
without touching what is below:

```python
from images import Image
from images.editing import Editor


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    label = Image.new("RGBA", (300, 60), "#00000000")
    label.ellipse((0, 0, 59, 59), "#ffd060")
    editor.add_layer("Label", label, (200, 100))
    print(editor.layers[2].name, editor.chosen)
    editor.move_layer((0, 250))
    editor.undo()
    editor.undo()
    print(len(editor.layers))
```

```text
Label 2
2
```

What lies beyond the edited picture does not show, but [stays on the
layer](#what-lies-outside-of-the-picture). For words, [`add_text`](#texts) is shorter, and they can
be changed later.

### Cut, copy and paste

`copied()` gives what is selected of the chosen layer, or all of the layer when nothing is, [what
lies outside](#what-lies-outside-of-the-picture) too, as a `Cutout`. `cut()` gives the same and clears it on the layer, as one step. `paste(cutout)` puts it on
a layer of its own, called "Pasted" or what you say, which is chosen then:

```python
from images import Image
from images.editing import Editor
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    editor.choose(0)
    editor.select(Selection.ellipse(editor.size, (100, 100, 300, 250)))
    moon = editor.copied()
    print(moon.image.size, moon.at)
    editor.paste(moon, "Moon")
    editor.select(None)
    editor.move_layer((200, 50))
    other = Editor.from_image(Image.new("RGB", (100, 80), "black"))
    other.paste(moon)
    print(len(editor.layers), other.layers[2].name, other.flat[40, 50, :])
```

```text
(200, 150) (100, 100)
3 Pasted [32 48 64]
```

A cutout holds its pixels as an `image` with alpha, `at`, where they were, and `size`, that of the
picture they come from. A soft edge of the selection stays soft. `paste` puts it where it was when
all of it fits there or the picture has that `size`, and otherwise in the middle, where what is too
large reaches past the picture. `add_layer(name, cutout.image, at)` puts it anywhere else. No editor owns a cutout, so it goes from one picture to another.

### Masks

A mask hides a part of a layer, and the pixels stay under it. `add_mask()` gives the chosen layer
one that shows what is selected, or everything when nothing is. From then on `paint`, `fill` and
`replace` change the mask: white shows the layer, black hides it, a grey shows it in part, and a
clear colour hides too. `edit_mask(False)` goes back to the layer's own pixels, and `edit_mask()` to
the mask.

```python
from images import Image
from images.brushes import Brush
from images.editing import Editor
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    editor.fill("#ff8040")
    editor.select(Selection.rectangle(editor.size, (0, 0, 320, 480)))
    editor.add_mask()
    editor.select(None)
    print(editor.is_on_mask, editor.flat[240, 100, :], editor.flat[240, 500, :])
    editor.begin()
    editor.paint((100.0, 240.0), (500.0, 240.0), Brush(40.0), "white")
    print(editor.flat[240, 500, :], editor.flat[400, 500, :])
    editor.remove_mask()
    print(editor.is_on_mask, editor.flat[400, 500, :])
```

```text
True [255 128  64] [32 48 64]
[255 128  64] [32 48 64]
False [255 128  64]
```

| Call | What it does |
| --- | --- |
| `add_mask()` | A mask from what is selected. One that was there goes |
| `add_mask(Selection.from_image(picture))` | One that shows the more, the brighter `picture` is, as GIMP's "Grayscale copy of layer" does with the layer's own. With it, the bright parts of one exposure lie on another |
| `edit_mask(on=True)` | Which of the two the other methods change |
| `remove_mask()` | Takes the mask away: all of the layer shows |
| `look.mask_is_off = True` with `look()` and `change_look(look)` | Turns the mask off: all of the layer shows, and the mask waits. `False` turns it on again. It can be painted on meanwhile |
| `remove_mask(apply=True)` | Takes it away and clears what it hid |
| `mask()` | A copy of the mask as a [`Selection`](image-selections.md), or `None`. `select(mask())` selects what shows |
| `pixels()` | A copy of what is being changed, the layer's image or its mask as greys: what to give a filter |

Making, changing and removing a mask are steps like any other. The mask moves, turns and scales with
its layer, `copy_layer` copies it, and an `.xcf` file keeps it. A touch of a brush on a mask copies
the mask, so in a picture of 24 million pixels it takes about 30 thousandths of a second.

### Moving a layer

`move_layer` moves what is on the chosen layer by so many pixels to the right and down, or to the
left and up with numbers below 0:

```python
from images import Image
from images.brushes import Brush
from images.editing import Editor


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    editor.begin()
    editor.paint((100.0, 100.0), (200.0, 100.0), Brush(40.0), "#ffd060")
    print(editor.move_layer((-300, 0)))
    print(editor.move_layer((400, 200)))
    print(editor.flat[100, 150, :], editor.flat[300, 250, :])
    editor.undo()
    print(editor.flat[100, 150, :])
```

```text
(80, 80, 220, 120)
(180, 280, 320, 320)
[32 48 64] [255 208  96]
[255 208  96]
```

Like `change_look`, calls that follow each other are one step until `settle`. What leaves the
picture, as the whole stroke did here, [stays on the layer](#what-lies-outside-of-the-picture), and
a later move brings it back. A selection stays where it is and does not hold back what moves. A
layer without anything on it does not move.

The time goes with what is on the layer: about 5 thousandths of a second for a stroke of 600 by 160
pixels in a picture of 24 million, and about 0.15 seconds for that whole picture, in a `--release`
build.

### What lies outside of the picture

A layer may be larger than the picture, or lie partly or wholly outside of it, as in GIMP and
Photoshop. The picture is then a window through which a part of the layer shows:

```python
from images import Image
from images.editing import Editor


def main() -> Raises[None, OSError | ValueError]:
    wide = Image.new("RGB", (1000, 480), "#203040")
    wide.paste("#ffd060", (900, 200, 1000, 280))
    editor = Editor.from_image(Image.new("RGB", (640, 480), "white"))
    editor.add_layer("Wide", wide)
    print(editor.flat[240, 600, :])
    editor.move_layer((-360, 0))
    print(editor.flat[240, 600, :])
    editor.save("wide.xcf")
    again = Editor.open("wide.xcf")
    print(again.layers[2].image.size, again.layers[2].beyond[0].box())
```

```text
[32 48 64]
[255 208  96]
(640, 480) (-360, 0, 640, 480)
```

The `image` of a layer is as large as the picture all the same, and its `mask` too, so that a
program that reads them needs no place. A layer that reaches past the picture also has an entry in
`beyond`: all of it as one `image`, `at` its place, and the `mask` for that. It is there to read.
Inside of the picture the layer's own `image` counts, and `beyond` may hold what was there before
the newest stroke. A layer that lies all in the picture has none, and costs no more than it would
without this.

| What | What it does to the part outside |
| --- | --- |
| `Editor.open`, `Editor.from_layers`, `add_layer`, `paste`, `add_text`, `change_text` | Keep it. Of a text what is further out than 2,000 pixels, or the picture's own width or height when that is more, is left out |
| `move_layer`, `copy_layer`, `convert`, `merge_down`, `merge_group` | Take it along |
| `save` and `save_layers` to `.xcf`, `.psd` and `.psb` files | Write the whole layer |
| `copied`, `cut` and `fill` when nothing is selected | Take it, clear it and fill it too |
| `undo`, `redo` | Bring it back as it was |
| `remove_mask(apply=True)` | Clears there what the mask hid |
| `resize`, `transpose`, `rotate` with `crop=False`, `transform_layer` | Scale it, turn it and mirror it along. What a transform takes out of the picture stays on the layer |
| `replace`, `change_filters` with `at` | [Change it with the rest](#a-filter-on-all-of-a-layer) |
| `remove_filters`, and `fill` after `lift_filters` | Work there as in the picture |
| Strokes of every tool, `replace` without `at`, and all that a selection holds back but `transform_layer` | **Leave it as it is.** They work on what is in the picture |
| `add_mask`, and a mask that is filled all over | The mask goes on outside as it is at the nearest edge |
| `change_filters` without `at` | **Leaves it without what the filters make**: they are used on what is in the picture |
| `change_effects` | A shadow, a glow or a line is worked out from what is in the picture |
| `flatten`, `crop`, `rotate` | **Cut it off.** `undo` brings it back. `crop(box, keep_outside=True)` and `rotate(angle, crop=False)` keep it |

So when a stroke, or a filter without `at`, changed the visible part of such a layer and the layer
is moved afterwards, the part that comes in looks as it did before that.

With `keep_outside=True`, `crop` moves the edges of the picture and no pixel is lost, as when GIMP
crops without "Delete cropped pixels". A larger box shows again what was outside.

A perspective that takes a part of a layer past its horizon still cuts it off at the edge of the
picture, and so does a scale that would make more than 178,956,970 pixels of it.

### A filter on all of a layer

`pixels()` is what a layer holds in the picture. `whole_pixels()` is all of it, as a `Cutout`: its
`image`, which covers the picture and the layer, and the place `at` of its upper left corner. Give
`replace` or `change_filters` both, and the part outside is filtered with the rest:

```python
from images import Image
from images.editing import Editor, LayerFilter
from images.filters import gaussian_blur, invert


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "white"))
    editor.add_layer("Wide", Image.new("RGB", (1000, 480), "#203040"), (-360, 0))
    print(editor.extent())
    whole = editor.whole_pixels()
    print(whole.at, whole.image.size)
    editor.replace(invert(whole.image), at=whole.at)
    editor.move_layer((360, 0))
    print(editor.flat[240, 0, :])
    whole = editor.whole_pixels(margin=30, unfiltered=True)
    blurred = gaussian_blur(whole.image, 8.0)
    editor.change_filters([LayerFilter("Blur", [8.0])], blurred, at=whole.at)
    print(whole.at, editor.layers[editor.chosen].beyond[0].image.size)
```

```text
(-360, 0, 640, 480)
(-360, 0) (1000, 480)
[223 207 191]
(-30, -30) (1060, 540)
```

`margin` adds so many clear pixels on each side of a layer that reaches out, room for what a blur
spreads. A layer that lies all in the picture gets none, and its image is as large as the picture.
A filter that counts from the middle or the edges of the picture, such as a vignette, sees those of
the larger image. The mask of a kept filter goes on outside as it is at the nearest edge:
`filter.masked(before, made, at)` takes the same place. When something is selected, only that
changes, and a mask is as large as the picture.

`extent()` is the box of what is on the chosen layer or on those of a group, or `None` when they are
empty: where a program draws a frame around it.

A layer that lies so far away that it and the picture together would be more than 178,956,970
pixels cannot be saved or merged, which is a `ValueError` that says so.

### Scaling and turning a layer

`transform_layer` takes a [`Transform`](image-transforms.md) and does it to what is on the chosen
layer, as one step:

```python
from images import Image
from images.editing import Editor
from images.selections import Selection
from images.transforms import Transform


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    editor.select(Selection.rectangle(editor.size, (100, 100, 200, 150)))
    editor.fill("#ff8040")
    editor.select(None)
    double = Transform.scaling(2.0, center=(99.5, 99.5))
    editor.transform_layer(double)
    print(editor.flat[180, 280, :], editor.flat[220, 280, :])
    turned = double.then(Transform.rotation(90.0, center=(199.5, 149.5)))
    editor.undo()
    editor.transform_layer(turned)
    print(editor.flat[180, 280, :], editor.flat[220, 200, :])
```

```text
[255 128  64] [32 48 64]
[32 48 64] [255 128  64]
```

Join two transforms with `then` before you use them, as here: twice through `transform_layer` blurs
twice. While a person pulls a handle, give `same_step=True`. Each call then starts from the layer as
it was before the first, so nothing is blurred twice, what left the picture comes back, and one
`undo` takes all of them back. Places in a `Transform` are columns and rows with the middle of a
pixel at a whole number, so the corner of the box above is at 99.5.

A mask goes along with its layer. When a part of the picture is selected, only that part of the
layer goes, over what stays, and the mask and the selection stay where they are. Edges come out
soft. What leaves the picture stays on the layer, and [what lay
outside](#what-lies-outside-of-the-picture) goes along. It gives the part that changed, and an empty
layer is no step. On 4 cores a layer of a million pixels takes less than a tenth of a second, and
one of 24 million about 2 seconds: the example editor shows a small stand-in while the mouse pulls.

## Texts

`add_text` writes on a layer of its own, and the layer remembers what it says. `text()` gives that
back as a `Text`; change what should be different, and `change_text` writes it anew:

```python
from images import Image
from images.editing import Editor, Text


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    editor.add_text(Text("Vega", size=48.0, color="#ffd060", at=(200, 100)))
    editor.move_layer((0, 250))
    text = editor.text()
    if text is not None:
        text.text = "Vega and Altair"
        text.size = 32.0
        editor.change_text(text)
        print(text.at)
    print([layer.name.copy() for layer in editor.layers])
    editor.undo()
    print(editor.layers[editor.chosen].name)
```

```text
(200, 350)
['Picture', 'Paint 1', 'Vega and Altair']
Vega
```

| Field of `Text` | What it holds |
| --- | --- |
| `text` | The words. A line break begins a new line |
| `size` | The height of the font's em in pixels, 48 if left out, as in [`images.fonts`](image-text.md) |
| `color` | As `Image.new` takes it, white if left out. `"#ffd06080"` is half clear |
| `font` | What [`Font.truetype`](image-text.md#which-font-file) reads: a file, or an installed font by name. Empty for [the built-in font](image-text.md#the-built-in-font) |
| `at` | The column and row of the upper left corner of the first line, on the layer |
| `align`, `spacing` | How [several lines](image-text.md#several-lines) lie, `"left"`, `"center"` or `"right"`, in [a box](#a-text-in-a-box) also `"justify"`, and the pixels between them |
| `as_gimp` | `False`: lines lie as in Pillow, `spacing` below the baseline. `True`: as in GIMP, each with room for what hangs below it, and no letter leans out to the left of `at` |
| `underline`, `strike` | Whether a line is under the letters, and whether one goes [through them](#lines-under-and-through-letters); `False` if left out |
| `letter_spacing` | Pixels between two letters of a line, more than the font has, or fewer below 0. After the last one there is none, as in GIMP |
| `parts` | [Letters that look different](#letters-that-look-different) from the others, as `TextPart`s; none if left out |
| `path`, `path_start` | [A path](#a-text-on-a-path) that the text stands on, and how many pixels farther along it; none if left out |
| `box` | The width and height of [a box](#a-text-in-a-box) that the text fills, `(0, 0)` for none |
| `indent` | How many pixels farther in [the first line of each paragraph](#a-text-whose-first-lines-are-indented) begins, or below 0 the lines after it; 0 if left out |
| `matrix` | How the text is [turned, slanted or stretched](#a-text-that-is-turned) around `at`, `(1, 0, 0, 1)` if left out |
| `stroke` | A [line along the edges](#a-line-along-the-edges-of-letters) of the letters, a `TextStroke`, or `None` |

A layer with the default name of its text changes that name along with the words. Calls of
`change_text` that follow each other are one step, as while a person types, until `settle` or
another step. It gives the part that changed. In a picture of 24 million pixels the first such call
takes about 0.06 seconds and each after it less than 0.01, on 4 cores.

The layer stays a text through `move_layer`, `crop`, `copy_layer`, a mask, and changes of how it
shows, under filters that stay, and when it is [scaled](#a-text-that-is-scaled) or
[turned](#a-text-that-is-turned). Anything else that changes its pixels, such as a stroke or
`replace`, makes it a layer like any other, for which `text()` is `None`; `undo` makes it a text
again. An [`.xcf`
file](image-layers.md#the-letters-of-a-text) keeps the words, for GIMP too. In one of another format
the letters are pixels. Most texts of a [Photoshop
file](image-layers.md#the-texts-of-a-photoshop-file) are texts here too.

### Letters that look different

The `size`, `color`, `font`, `underline`, `strike` and `letter_spacing` of a `Text` hold for all of
it but the letters in its `parts`. Each `TextPart(start, end)` has the same six, and a
[`rise`](#raised-letters-and-space-between-some), for the letters from `start` up to `end`, counted
from 0 with the line breaks, and `None` for what is as in the rest. `restyle` puts parts there, as
few as it takes, or changes the text's own look when all letters get it. `retype` changes the words
and lets the parts follow:

```python
from images import Image
from images.editing import Editor, Text


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    text = Text("The red moon", size=32.0, at=(40, 60))
    text.restyle(4, 7, color="#ff4040")
    text.restyle(8, 12, size=64.0)
    text.retype("The dark red moon")
    for part in text.parts:
        print(part.start, part.end, part.size, part.color, part.font)
    editor.add_text(text)
    print([line.text.copy() for line in text.lines()])
```

```text
9 12 None #ff4040 None
13 17 64.0 None None
['The dark red moon']
```

Letters typed between two looks take that of the letter before them, and at the very front that of
the first letter. When two parts share a letter, the later one counts. A `start` or an `end` outside
of the words is taken as their edge. Setting `text.text` changes the words alone, and the parts stay
at their numbers.

All letters of a line stand on one baseline, and a line is as high as its highest letters, so one
large letter moves the lines below. The font moves no two letters of different looks together, as it
does A and V. Bold and italic letters are fonts of their own, such as `"DejaVuSans-Bold"`.

### Lines under and through letters

`underline=True` puts a line under the letters of a `Text`, and `strike=True` one through them.
`restyle` does it for some letters:

```python
from images import Image
from images.editing import Editor, Text


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    text = Text("Full moon at nine ten", size=32.0, at=(40, 60))
    text.restyle(0, 9, underline=True)
    text.restyle(13, 17, strike=True)
    for part in text.parts:
        print(part.start, part.end, part.underline, part.strike)
    editor.add_text(text)
```

```text
0 9 True None
13 17 None True
```

The font says how high each line lies and how thick it is, both made whole pixels as in GIMP, where
the lines are on the same rows. A line has the colour and the size of its letters. One under them
goes on below the spaces between, and one through them ends with the last letter drawn. Letters of
several sizes and one colour have a single straight line through them, at the mean height. Both
follow a text that is turned or on a path, an `.xcf` file keeps them, and they are read from a
Photoshop file too. Two lines under each other and wavy ones, which GIMP's text tool does not offer,
are not here: such a text of an `.xcf` file stays pixels.

### Raised letters and space between some

A `rise` puts letters so many pixels above their line, and below it when it is less than 0. With a
smaller size they are an index or an exponent. `letter_spacing` in a part is the space between its
letters alone:

```python
from images.editing import Text


def main() -> Raises[None, OSError | ValueError]:
    text = Text("H2O at 3 bar", size=40.0)
    text.restyle(1, 2, size=24.0, rise=-8.0)
    print([round(place) for place in text.lines()[0].places[:4]])
    text.restyle(0, 3, letter_spacing=6.0)
    print([round(place) for place in text.lines()[0].places[:4]])
```

```text
[0, 30, 45, 77]
[0, 36, 57, 92]
```

A line with raised letters has as much more room above it, and one with lowered letters below. Lines
under and through letters go up with them. Of the space around a letter half is on each side, as in
GIMP, so where two looks meet there is the mean of both, and none before the first letter of a line
or after the last. An `.xcf` file keeps both; a turned text and one on a path have them too. GIMP's
signs for small raised letters, `<sup>` and `<sub>`, leave the size to the font, so a text with one
stays pixels.

### A line along the edges of letters

White words on a photograph are lost where it is white too. A dark line round each letter keeps them
apart from it:

```python
from images import Image
from images.editing import Editor, Text, TextStroke
from images.layers import StrokeSide


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#c0d0e0"))
    text = Text("Moon", size=96.0, at=(40, 60))
    text.stroke = TextStroke("#102030", 5.0)
    editor.add_text(text)
    print(editor.layers[-1].image.getbbox())

    text.stroke = TextStroke("#102030", 5.0, StrokeSide.CENTER, hollow=True)
    editor.change_text(text)
    print(editor.layers[-1].image.getbbox())

    text.stroke = TextStroke("#102030", 2.0, dashes=[8.0, 4.0])
    editor.change_text(text)
    print(editor.layers[-1].image.getbbox())
```

```text
(44, 75, 298, 157)
(46, 77, 296, 154)
(47, 78, 295, 154)
```

`TextStroke` has a `color` and a `width` in pixels, black and 4 if left out. Its `side` is
`StrokeSide.OUTSIDE` if left out, `INSIDE`, or `CENTER` with half of the width on each side of the
edge. A `hollow` one shows alone, without the letters. `join` says how it goes around a corner, as
in [`Path.stroke`](image-paths.md#stroking), and `miter_limit` how many widths a point may be long.
`dashes`, `dash_offset` and `cap` are those of `Path.stroke` too: the pixels drawn and left out in
turn, how far into them the line begins round each edge, and how a dash ends.

The width is that of the line in the picture, also on letters that a `matrix` makes larger, and it
grows with a picture that is resized. In a box the line shows as far outside as it is wide. It is
the outline of GIMP's Text tool: such texts of an `.xcf` file open with it and are saved with it,
but for one with a pattern or rough edges, which stays pixels. When it is centred, GIMP gives the
width of each half, so the number there is half of ours. A file has the dashes in widths and not in
pixels. GIMP draws all letters in one colour when a text has an outline; here each keeps its own.

[`Effect.stroke`](image-layers.md#effects) draws a line too, around whatever a layer shows, and is
the one that a Photoshop file has. GIMP does not see it in a text's own settings.

### A text that is scaled

`resize` and `transform_layer` write a text anew in its new size, so its letters are as sharp as
before and its words can still be changed. GIMP 3.2.2 scales the letters as pixels and leaves the
size of the font as it was.

```python
from images import Image
from images.editing import Editor, Text


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "white"))
    editor.add_text(Text("Moon over sea", size=48.0, color="#203040", at=(40, 60)))
    editor.resize((1280, 960))
    text = editor.text()
    if text is not None:
        print(text.size, text.at)
```

```text
96.0 (80, 120)
```

A text becomes pixels, scaled as any others, when

- `transform_layer` is given a perspective, which makes letters at one end larger,
- its layer has filters and `keep_filters` is not true, or a part of the layer is selected for
  `transform_layer`,
- the lines in its [box](#a-text-in-a-box) would break elsewhere, the font is not there, or the
  letters do not lie where the text would put them, as in a file of a program that lays them out in
  another way.

`at` and the sides of a box are whole pixels, so after a scaling the letters can lie half a pixel
from where they would as a picture.

### A text that is turned

`transpose`, `rotate` and `transform_layer` turn, mirror, slant or stretch a text and leave it a
text: they change its `matrix`. `(a, b, c, d)` puts what lies `x` pixels to the right of `at` and
`y` below it at `a * x + b * y` to the right and `c * x + d * y` below. `size` stays the height of
the letters where they are only turned, and with a stretch it is the one of letters that cover as
much. New words are turned too:

```python
from images import Image
from images.editing import Editor, Text
from images.transforms import Transform


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "white"))
    editor.add_text(Text("Moon over sea", size=48.0, color="#203040", at=(40, 260)))
    editor.transform_layer(Transform.rotation(30.0, center=(320.0, 240.0)))
    text = editor.text()
    if text is not None:
        print([round(number, 2) for number in text.matrix], text.size, text.at)
        text.text = "Sun over sea"
        editor.change_text(text)
    print(editor.pixels().getbbox())
```

```text
[0.87, 0.5, -0.5, 0.87] 48.0 (87, 398)
(98, 263, 377, 434)
```

A new text can have a matrix from the start: `matrix=(0.0, 1.0, -1.0, 0.0)` writes it from below
upwards. The sides of a box and the lines in it turn along, and so does a path. `lines()` counts as
if the text lay level, and `cursors()` gives the places where they show. `outline()` is the text as
one [path](image-paths.md), wherever it lies, to fill, to bend or for a `Shape`.

A matrix with a number that is not finite, or one that makes a line of each letter, is a
`ValueError`. GIMP's files have no matrix, so such a text is saved as pixels there.

### A text in a box

With a `box` a text fills lines of that many pixels, which break at its spaces. `"justify"` widens
the spaces until each line but the last of a paragraph fills the box. Nothing shows outside of it: a
height of 0 leaves it open below. `lines()` says where each line and each letter stands, for a cursor
between two of them or to find the letter under the mouse:

```python
from images import Image
from images.editing import Editor, Text


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    text = Text(
        "The moon rises over the sea while the harbour sleeps.", size=32.0, at=(40, 60),
        align="justify", box=(300, 200),
    )
    editor.add_text(text)
    for line in text.lines():
        print(line.start, line.text, round(line.places[0]), round(line.places[-1]))
```

```text
0 The moon rises 40 340
15 over the sea while 40 340
34 the harbour 40 340
46 sleeps. 40 152
```

A `TextLine` has its letters as `text`, the place of the first of them in the whole text as `start`,
the column before each and after the last as `places`, and the rows `top` and `bottom`. The spaces at
which a line breaks are in none. A word that no line holds breaks inside, without a hyphen; GIMP puts
one there. `lines()` works without a box too. A page of 1,100 letters takes it 0.005 seconds.

### A text whose first lines are indented

`indent` moves the first line of each paragraph so many pixels in. Below 0 it moves the lines that
follow instead, as in a list or a bibliography:

```python
from images.editing import Text


def main() -> Raises[None, OSError | ValueError]:
    text = Text("The moon rises over the sea.\nThe harbour sleeps.", size=32.0, box=(240, 0))
    for indent in [30.0, -30.0]:
        text.indent = indent
        print([(line.text.copy(), round(line.places[0])) for line in text.lines()])
```

```text
[('The moon', 30), ('rises over the', 0), ('sea.', 0), ('The harbour', 30), ('sleeps.', 0)]
[('The moon', 0), ('rises over', 30), ('the sea.', 30), ('The harbour', 0), ('sleeps.', 30)]
```

An indented line has less room and breaks sooner. With `align="right"` the indent is counted from
the right, and `"center"` has none, all as in GIMP. Without a box each line is the first of a
paragraph, so an indent below 0 does nothing. On a path the text begins that much farther along. A
picture that is resized scales the indent, and an `.xcf` file keeps it.

### A text on a path

With a `path`, one curve of [`images.paths`](image-paths.md), the letters stand on it, each turned
as the path turns below it. The path is counted from `at`, so that a text and its path move
together:

```python
from images import Image
from images.editing import Editor, Text
from images.paths import Path


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    hill = Path([])
    hill.move_to((0.0, 0.0))
    hill.curve_to((100.0, -150.0), (300.0, -150.0), (400.0, 0.0))
    text = Text("Over the hill", 48.0, at=(120, 300), align="center", path=hill.copy())
    editor.add_text(text)
    print(round(hill.length()), round(text.lines()[0].places[0]))
    left, top, right, bottom = text.cursors()[0]
    print(round(left), round(top), round(right), round(bottom))
```

```text
478 92
156 198 189 243
```

The text follows the path in the direction in which it was drawn, and stands on its left: on the
outside of `Path.ellipse`. `align` says where the line lies, at the start of the path, in its middle
or at its end, and `path_start` moves it farther along. Letters past the ends of an open path go on
straight, and around a closed one as often as it takes. A second line stands below the first at a
right angle to the path, so in a bow it has less room. Parts, `letter_spacing` and scaling work as
in other texts; a box does not go with a path.

`lines()` gives the places of the letters in pixels along the path, and `cursors()` where a cursor
before each letter stands in the picture, which leans with them; for a text without a path it stands
upright. A path of [`editor.paths`](#paths) is counted from the corner of the picture: give
`path.transform((1.0, 0.0, -x, 0.0, 1.0, -y))` for a text at `(x, y)`.

GIMP's and Photoshop's files keep such a text as pixels.

### A text with filters

A text can have [filters that stay](#filters-that-stay), such as the shadow that a title from GIMP
has. They work on its letters, so new words need new pixels from them. `written(text)` gives the
letters alone, and `change_text` takes what your filters make of those as its second argument:

```python
from images import Image
from images.editing import Editor, LayerFilter, Text
from images.gimp_filters import use_filters, with_filters


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#ffffff"))
    editor.add_text(Text("Moon", size=64.0, color="#203040", at=(60, 40)))
    # Two columns to the right, three rows down, two pixels soft, in black at half strength.
    shadow = LayerFilter(
        "gegl:dropshadow", [2.0, 3.0, 2.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.5]
    )
    use_filters(editor, [shadow])

    text = editor.text()
    if text is not None:
        text.text = "Full moon"
        editor.change_text(text, with_filters(editor.written(text), editor.filters()))
    print(editor.layers[editor.chosen].name, [each.name.copy() for each in editor.filters()])
    editor.save("card.xcf")
```

```text
Full moon ['gegl:dropshadow']
```

Without that second argument `change_text` raises a `ValueError` for such a text and changes
nothing, so the letters and what you see cannot come apart. In `card.xcf` GIMP finds the words and
the shadow, and can change both.

GIMP keeps a text on a layer that is no larger than its letters. A shadow makes room for itself, and
filters that change each pixel by itself, such as Levels or Sepia, need none. Under any other
filter, such as a blur, the letters would look cut off there, so an `.xcf` file keeps the filter and
the picture of the letters, and not the words.

## Shapes

`add_shape` puts a `Shape` on a layer of its own: a colour, a `Ramp` or a `Pattern` inside of one or
more [paths](image-paths.md), or all over the picture without a path, and a line along the edge. The
layer remembers it: `shape()` gives a copy, or `None` on any other layer, and `change_shape` draws
another in its place. The layer is new and its place, look and effects stay.

```python
from images import Image
from images.editing import Editor, Shape, ShapeLine
from images.paths import Path


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "white"))
    card = Path.rectangle((60.0, 60.0, 360.0, 260.0))
    editor.add_shape(Shape("teal", [card], line=ShapeLine(6.0, "navy")), "Card")
    editor.resize((1280, 960))
    shape = editor.shape()
    if shape is not None:
        print(shape.paths[0].bounds(), shape.color)
        shape.color = "coral"
        shape.paths = [Path.ellipse(shape.paths[0].bounds())]
        print(editor.change_shape(shape))
    print(editor.steps())
    editor.save("card.png")
```

```text
(120.0, 120.0, 720.0, 520.0) teal
(120, 120, 720, 520)
['Shape', 'Resize', 'Shape']
```

| Field of `Shape` | What it says |
| --- | --- |
| `color="#ffffff"` | What fills it, unless `ramp` or `pattern` does |
| `paths=[]` | The edge, in pixels of the picture. What any of the paths encloses shows; within one path every second curve inward is a hole. An empty list is all of the picture, however large it becomes |
| `ramp=None` | A [`Ramp`](image-layers.md#layer-effects) of colours, from edge to edge of the paths |
| `pattern=None` | A [`Pattern`](image-layers.md#layer-effects), a small picture side by side, whose `offset` counts from the corner of the paths |
| `is_filled=True` | `False` for the line alone |
| `line=None` | `ShapeLine(width, color="#000000", side=StrokeSide.INSIDE)`, with sharp corners, over what fills it. `StrokeSide` of `images.layers` also has `CENTER` and `OUTSIDE` |

The [shapes and fill layers of a Photoshop file](image-layers.md#photoshop-files) open as such, so a
logo in a poster gets another colour in one line. Whatever changes the pixels of the layer, such as
a brush, makes it a picture like any other, and `undo` gives the shape back. A crop, a move and a
scaling that is alike in both ways draw it anew, with a sharp edge; one that is not, a turn and a
slant make pixels of it, and so does moving a layer without a path.
With [filters](#filters-that-stay) `change_shape` needs a picture too, as [a text](#a-text-with-filters)
does: what the `filters()` make of `written(shape)`.

A `.psd` or an `.xcf` file gets the pixels of a shape, and opens again without the shape. GIMP 3.2
calls such layers vector layers.

## The whole picture

`crop`, `resize` and `transpose` take what [`Image`'s methods of these names](images.md) take, change
every layer, and are steps like any other:

```python
from images import Image, Transpose
from images.editing import Editor
from images.selections import Selection


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    moon = Selection.ellipse(editor.size, (220, 140, 420, 340))
    editor.crop(moon.bounds())
    print(editor.size)
    editor.crop((-20, 0, 200, 200))
    editor.transpose(Transpose.ROTATE_90)
    print(editor.size)
    editor.resize((400, 440))
    editor.undo()
    print(editor.size)
```

```text
(200, 200)
(200, 220)
(200, 220)
```

A side of `crop`'s box beyond the picture adds clear space, here 20 columns on the left. With
`rim="white"` that space is white, in a new layer called "Rim" below the others: a frame around a
photograph, in one step. What `crop` leaves out is gone from each layer; with `keep_outside=True` it
[stays there, outside of the picture](#what-lies-outside-of-the-picture). All three end the selection, and so does taking them back. Such a step
keeps every layer as it was: 96 MB for each layer of 24 million pixels.

### Straightening

`rotate(angle)` turns the picture against the clock by any number of degrees, as one step. The
result is the largest upright part of the picture's shape that is full to its corners. With
`crop=False` it is all of the picture, and larger, with clear corners, and nothing of a layer that
is larger than the picture is lost. A horizon that falls 9 pixels
over 300 to the right needs `degrees(atan2(9.0, 300.0))`:

```python
from images import Image
from images.editing import Editor
from math import atan2, degrees


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    angle = degrees(atan2(9.0, 300.0))
    print(f"{angle:.2f}")
    editor.rotate(angle)
    print(editor.size)
    editor.undo()
    editor.rotate(angle, crop=False)
    print(editor.size)
```

```text
1.72
(611, 458)
(655, 499)
```

Every turn reads pixels between pixels, which softens a photograph a little, so undo a turn that was
not enough and turn once. Whole quarters are what `transpose` makes, exactly. Texts are written
anew, [turned](#a-text-that-is-turned), and guides are gone after any other angle. A layer of 24
million pixels takes about a second and a half on four cores, and a clear one next to nothing. The
step keeps all as they were.

### Guides

`editor.guides` are the lines that a person puts things in line by, the
[`Guides`](image-layers.md#guides) of `images.layers`. A file with layers keeps them, and `crop`,
`resize` and `transpose` take them along:

```python
from images import Image, Transpose
from images.editing import Editor
from images.layers import Guides


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (100, 80), "white"))
    editor.put_guides(Guides([50], [20]))
    editor.transpose(Transpose.ROTATE_90)
    print(editor.guides.columns, editor.guides.rows)
    editor.undo()
    editor.undo()
    print(editor.guides.columns, editor.guides.rows)
```

It prints:

```text
[20] [50]
[] []
```

`put_guides` is a step like any other. Calls that follow each other are one, for a guide that the
mouse pulls, until `settle()`. A guide outside of the picture is a `ValueError`.

### Paths

`editor.paths` holds curves by their names, each a [`Path`](image-paths.md) that lies on no layer:
to select inside it again, or to paint along it. Files in `.xcf` and `.psd` keep them, GIMP's and
Photoshop's own too, and `crop`, `resize`, `transpose` and `rotate` take them along:

```python
from images import Image, Transpose
from images.editing import Editor
from images.paths import Path


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (100, 80), "white"))
    editor.put_paths({"Roof": Path.polygon([(10.0, 40.0), (50.0, 10.0), (90.0, 40.0)])})
    editor.transpose(Transpose.ROTATE_90)
    editor.select(editor.paths["Roof"].to_selection(editor.size))
    editor.fill("red")
    print(editor.paths["Roof"].to_svg(), editor.flat[50, 30, :])
    editor.save("roof.xcf")
    print(list(Editor.open("roof.xcf").paths.keys()))
```

It prints:

```text
M 40,90 L 10,50 L 40,10 Z [255   0   0]
['Roof']
```

`put_paths` is a step, and calls that follow each other are one, as for guides. A path may reach
past the edges of the picture. A place that is not finite or past 1e9 pixels is a `ValueError`.

### Kept selections

`editor.put_channel(name, selection)` keeps a [`Selection`](image-selections.md) with the picture,
for an outline that took long to draw. GIMP and Photoshop call them channels, their files bring them
along, and `editor.channels` holds them by their names. `crop`, `resize`, `transpose` and `rotate`
change them as they change a mask:

```python
from images import Image
from images.editing import Editor
from images.selections import Selection


def main() -> Raises[None, OSError | ValueError]:
    editor = Editor.from_image(Image.new("RGB", (100, 80), "white"))
    editor.put_channel("Sky", Selection.rectangle(editor.size, (0, 0, 100, 30)))
    editor.crop((0, 10, 100, 80))
    editor.select(editor.channels["Sky"].copy())
    editor.fill("blue")
    print(editor.flat[19, 50, :], editor.flat[20, 50, :])
    editor.save("sky.xcf")
    print(list(Editor.open("sky.xcf").channels.keys()))
```

It prints:

```text
[  0   0 255] [255 255 255]
['Sky']
```

`editor.remove_channel(name)` drops one. Both are steps, and `put_channel` takes the place of one of
the same name. A selection of another size than the picture's, or a name that is not there, is a
`ValueError`. Each takes 4 bytes a pixel.

## More than 8 bits for a colour

An 8-bit picture has 256 shades of a colour. Make it dark and then light again and it has fewer, so
that a sky shows bands. With 16 bits there are 65,536. A picture of 16 bits or floats, such as a
scan, a rendered scene or a PNG file from a raw converter, keeps them in an `Editor`: all layers
have the `mode` of the deepest one, `"RGBA;16"` or `"RGBA;F"`, and everything here works on them.
`convert` changes the mode of all of them, as one step.

```python
from images import Image
from images.editing import Editor
from images.filters import levels


def shades(editor: Editor) -> Raises[int, ValueError]:
    """How many shades of grey the lowest layer has."""
    samples = editor.layers[0].image.to_array(u16)
    found: set[int] = {int(samples[0, column, 0]) for column in range(samples.shape[1])}
    return len(found)


def main() -> Raises[None, RuntimeError | ValueError]:
    ramp: Array[u16, 2] = Array.zeros((1, 4000), u16)
    for column in range(4000):
        ramp[0, column] = u16(16 * column)
    for mode in ["RGBA", "RGBA;16"]:
        editor = Editor.from_image(Image.fromarray(ramp))
        editor.convert(mode)
        editor.choose(0)
        before = shades(editor)
        editor.replace(levels(editor.pixels(), gamma=0.4))
        editor.replace(levels(editor.pixels(), gamma=2.5))
        print(mode, before, shades(editor))
```

```text
RGBA 250 167
RGBA;16 4000 3790
```

`flat` and `shown` stay at 8 bits, which is what a window can draw, and so does a mask where a
filter or a colour goes on it. Layers, copies and steps take twice the memory with 16 bits and four
times with floats. On 4 cores and 24 million pixels, a touch of a brush takes about 2 milliseconds
with 16 bits and 1 with floats, where 8 bits take 0.4, and a new opacity 0.15 seconds and 0.6, where
they take 0.1. Floats are as `Image` has them: numbers of the curve of sRGB from 0 to 1, and those
beyond, such as a very bright light, stay in the layers.

## Steps

`undo` takes the last step back and chooses the layer it was on, or for a layer that the step put in
the one that was chosen before, and `redo` makes it again. A new step forgets those that were taken
back. Without a step both do nothing.

A step that changed pixels holds them as they were, 4 bytes for each, in tiles of 128 by 128 pixels.
Once the next step begins it keeps only the tiles that it changed, and of tiles of one colour that
colour. On a picture of 24 million pixels a filter of all of it takes 96 MB, a brush line from
corner to corner about 3 MB, and a fill of an empty layer nothing to speak of. `crop`, `resize`,
`transpose` and `remove_layer` hold whole layers.

### A list of the steps

`steps()` says what each step did, for a list as GIMP's Undo History. `go_to_step(count)` goes to
the picture after so many of them, back or forth, in the time of a single `undo`:

```python
from images import Image
from images.brushes import Brush
from images.editing import Editor
from images.filters import gaussian_blur


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (640, 480), "#203040"))
    editor.begin()
    editor.paint((100.0, 240.0), (540.0, 240.0), Brush(40.0), "#ffd060")
    editor.replace(gaussian_blur(editor.pixels(), 8.0))
    editor.name_step("Gaussian blur")
    editor.add_layer("Notes")
    print(editor.steps(), editor.steps_made)
    print(editor.go_to_step(1))
    print(editor.steps(), editor.steps_made)
```

```text
['Stroke', 'Gaussian blur', 'Add layer'] 3
(0, 0, 640, 480)
['Stroke', 'Gaussian blur', 'Add layer'] 1
```

The first `steps_made` of the list are made, and the rest were taken back; `go_to_step(0)` is the
picture as it was at first. `name_step` gives the newest step a name of your own, since the editor
cannot know what became the picture that `replace` got.

### The memory that steps take

All steps together take at most 2,000,000,000 bytes; beyond that the oldest are forgotten and can no
longer be taken back. `steps_memory` says how much they take, and `limit_steps(memory)` sets another
limit. That ends a stroke or a pull that goes on, so call it before `begin`:

```python
from images import Image
from images.editing import Editor


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (1024, 768), "#203040"))
    editor.limit_steps(500_000_000)
    editor.fill("#ff8000")
    print(editor.steps_memory)
    editor.add_layer("Notes")
    print(editor.steps_memory)
```

```text
3145728
4
```

## Colours

A photograph from a phone or a camera can carry a [colour profile](image-profiles.md), which says
that its numbers mean more vivid colours than those of a screen. `Editor.open` keeps it as
`profile`, and `Editor.from_image` and `Editor.from_layers` take one. The layers and `flat` keep the
samples of the file, so nothing is lost, and `shown` has the colours that a screen shows.

Between the two, `ink(color)` gives the colour to paint, fill or write with so that it looks like
`color`, `to_screen(image)` turns a part of the picture into sRGB for another program, and
`from_screen(image)` a picture from there into the colours of this one. Without a profile, or with
that of sRGB, they change nothing.

```python
from images import Image
from images.editing import Editor
from images.profiles import Profile


def main() -> Raises[None, OSError | ValueError]:
    photo = Image.new("RGB", (60, 40), "#208040")
    editor = Editor.from_image(photo, Profile.display_p3())
    print(editor.flat[0, 0, :], editor.shown[0, 0, :])
    editor.fill(editor.ink("#ff8000"))
    print(editor.flat[0, 0, :], editor.shown[0, 0, :])
    editor.save("photo.png")
    opened = Editor.open("photo.png")
    match opened.profile:
        case Profile() as profile:
            print(profile.name)
        case None:
            print("none")
```

```text
$ baryon run main.byn
[ 32 128  64] [  0 130  56]
[239 135  51] [255 128   1]
Display P3
```

Layers are mixed as if the samples were sRGB. A grey picture with a profile for greys is turned into
sRGB when it is opened, as the layers have colours.

## Files

`Editor.open` reads the layers of a file whose name ends in `.xcf`, GIMP's own, or in `.psd` or
`.psb`, [Photoshop's](image-layers.md#photoshop-files), and any other picture as `Image.open` does,
with a clear layer above it. `save` writes the layers to a name that ends so, and the picture they
make to any other, in the format its ending names. PNG, WebP, TIFF, BMP, TGA, QOI, PAM, SGI, ICO and
GIF files keep what is clear, GIF only what is clear all through. The others, such as JPEG, have no
room for that and get the colour `background` there, black unless you say another, as in
`editor.save("card.jpg", background="white")`. A picture with nothing clear in it is saved without
an alpha. `picture()` gives what `save` writes into a PNG file, in the `mode` of the layers, without
its alpha when nothing is clear. The `profile` goes into files with layers and PNG, WebP, TIFF
and JPEG files, and for any other the colours are turned into sRGB. The steps are not saved.

The [smart objects](image-layers.md#smart-objects) of a Photoshop file go into the next one, where
the layer lies by then, for each layer that was only moved, scaled, turned, slanted or mirrored.
**They hold the placed picture whole**, also what `crop` cut off and the notes of its camera.
`notes=False` leaves them out, and the layers have their pixels alone. `placed_file()` opens the
picture inside the chosen layer, and `replace_placed(file)` puts another in, for every layer that
shows it, as one step.

A program builds faster where the names it opens and saves stand in its text, `"photo.png"` or
`f"photo{k}.png"`: only the writers of those formats are compiled, and the readers of files with
layers only where a name that `open` gets ends in `.xcf`, `.psd` or `.psb`. A name from outside, such
as one of a file dialog, keeps them all.

A window that shows squares where the picture is clear asks `alpha(box)` for them. It gives how
solid each pixel of a part is, 0 to 255, or `None` when all of it is solid, which it finds out
without putting the layers together:

```python
from images import Image
from images.editing import Editor


def main() -> Raises[None, ValueError]:
    editor = Editor.from_image(Image.new("RGB", (60, 40), "navy"))
    print(editor.alpha() is None)
    editor.crop((-1, 0, 60, 40))  # room for one more column at the left
    match editor.alpha((0, 0, 3, 1)):
        case None:
            print("solid")
        case found:
            print(found)
```

```text
True
[[  0 255 255]]
```

The layers of a Photoshop file mix as they do there, and a layer or a group that is added mixes as
the chosen one does. An `.xcf` file keeps that for the modes that GIMP can mix so. `save` raises
`ValueError` for a layer that a Photoshop file has no room for, such as one in the mode `HSV_HUE`.

The [notes of the camera](image-exif.md) in a PNG, WebP, TIFF or JPEG file or one with layers
become `exif`, and what is [written about the picture](image-captions.md), such as its title, author
and copyright, becomes `caption`. `save` writes both into files of these formats, the notes put
right for the picture as it is now and without the camera's small copy of it. So a photograph that
is kept as an `.xcf` or `.psd` file while you work on it still says when it was taken once it is a
JPEG file.

`save` drops the rest of what the opened file said about the picture:

- where it was taken, both in the camera's notes and in the caption's city and other fields of the
  place, unless you save with `place=True`. That holds for a file with layers too: save it so when
  you want the place later;
- what other programs wrote into the text called XMP beside the fields of a `Caption`: what was done
  to the picture and when, numbers of the camera and of the file, small copies of it, and places
  under other names;
- data that a plug-in of GIMP attached to an `.xcf` file under a name with `exif`, `iptc`, `xmp` or
  `metadata` in it. Other such data [stays as it
  is](image-layers.md#data-of-plug-ins) in an `.xcf` file, unless you save
  with `notes=False`: Baryon does not know what is in it;
- the serial numbers of the camera and the lens, by which all pictures of one camera can be found.
  Baryon 1.0.0 kept them;
- what the camera's maker writes in a form of its own;
- everything with `notes=False`, and in a JPEG file the notes or the caption when they are longer
  than it has room for, about 65,000 bytes each.

`quality=90` is that of a JPEG or WebP file, 1 to 100, and 75 without it;
`lossless=True` keeps every pixel in a WebP file as it is.

With [more than 8 bits for a colour](#more-than-8-bits-for-a-colour) a file with layers or a TIFF
file keeps the samples as they are, and a PNG, PAM or SGI file 16 bits. In any other format they
become 8.

The editor keeps layers and [groups](#groups), with a mask or without, [paths](#paths) and
[channels](#kept-selections). `is_simplified` is `True` when it left something out, such as a colour
profile that is damaged or not read, so a program can say so before it saves over such a file, and
`left_out` names each thing, with the layer that had it.
[`open_layers`](image-layers.md#opening-an-xcf-file) lists what is not read of such files. A file in
which GIMP 3 keeps filters on layers is for [`open_editor`](image-gimp-filters.md).

## Errors

`ValueError` for a picture or a selection of another size, a colour that cannot be read, an opacity
beyond 0 to 1, a crop or a size without pixels, a layer that does not exist, a mode that layers do
not have, and for removing the only layer or moving one past the end, and for changing the pixels of
a group or an adjustment, or the settings of a layer that has none; `OSError` for a file that cannot
be read or written. The picture is then as it was.