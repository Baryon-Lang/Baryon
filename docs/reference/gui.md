# Buttons, sliders and text fields

This chapter is a **preview**: a later release may change the `gui` module, outside
[what 1.0.0 promises](README.md#what-100-promises). The module puts controls in a window: buttons,
sliders, check boxes, text fields, text and pictures. Baryon draws them itself, so a program looks
the same on every system. It works where the [`window` module](window.md) does: on Linux for now.

```python
import gui


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Orbit", 420, 160)
    mass = 1.0
    grid = False
    while ui.frame():
        ui.text(f"The mass is {mass:.2f}")
        mass = ui.slider("Mass", mass, 0.0, 10.0)
        grid = ui.check_box("Grid", grid)
        if ui.button("Reset"):
            mass = 1.0
```

## How it differs from tkinter

In tkinter a program creates a button once and gives it a function to call later. Here the program
names every control again in each turn of the loop, and the call itself says what happened:
`ui.button("Reset")` is `True` in the turn in which the person pressed it, and `ui.slider` gives the
number the slider has now.

So the program's own variables are the only copy of its data. There are no callbacks, no widget
objects to keep, and nothing to update by hand: `mass = 1.0` moves the slider. A control that should
be there only sometimes goes in an `if`.

Python's rule still holds that a function gets the value and not the variable, which is why a slider
is written `mass = ui.slider("Mass", mass, 0.0, 10.0)`, with `mass` on both sides.

## The loop

`gui.open(title, width, height)` opens a window with that many pixels inside it. It raises
`gui.WindowError` on a machine with no screen.

`while ui.frame():` runs the body once for each thing the person does, and ends once they close the
window. In between the program sleeps and uses no processor time.

| Call | When the next turn starts |
| --- | --- |
| `ui.frame()` | When something happens |
| `ui.frame(wait=1.0)` | When something happens, or after a second: for a clock |
| `ui.frame(wait=0.0)` | At once: for a simulation that draws all the time |

After a control was used the loop turns once more at once, so text above a slider shows the slider's
new number too. A program that changes something else it has already shown in this turn, such as a
picture it paints on, calls `ui.again()` to ask for the same. Work in the body holds up the window:
a turn that computes for a second leaves the buttons dead for a second.

## The controls

| Call | What it gives |
| --- | --- |
| `ui.text(text)` | Nothing; writes a line of text |
| `ui.button(label)` | `True` in the turn in which it was pressed |
| `ui.check_box(label, on)` | Whether it is on now |
| `ui.slider(label, value, low, high)` | The number it has now, always from `low` to `high`: pulled, or typed after a click on the number beside it |
| `ui.spin_box(label, value, low, high, step=1.0)` | The number it has now, typed or changed in steps, always from `low` to `high`. For an `int`, give it `int`s and it gives an `int`, right up to 15 digits. `ui.focus_number(label)`, before the first turn of a dialog, gives it the keyboard with its number selected, so that a new one can be typed at once |
| `ui.text_field(label, value)` | The text it holds now. `ui.focus_field(label)` gives it the keyboard, with the cursor after its text, and `ui.focus_field(label, 0, 5)` with the first five characters selected. `ui.selected_in(label)` says where the person is, as such a pair, or `None` when the field has not the keyboard, and `ui.leave_field()` takes the keyboard away |
| `ui.list_box(label, rows, chosen)` | The place of the chosen row now, -1 for none; `rows` is a `list[str]` |
| `ui.drop_down(label, rows, chosen)` | The same as `list_box` in one line: the rows open under it to choose another |
| `ui.picture_list(label, rows, chosen)` | A `ListUse`: what the person did in a list whose rows have [small pictures and boxes, and can be pulled into order](#a-list-with-pictures) |
| `ui.menu(label, rows)` | The place of the row in the turn in which it was chosen, -1 in every other; a button that opens rows of things to do |
| `ui.picture(label, picture)` | The `Box` it was drawn in; `picture` is an `Array[u8, 3]`, and `label` says what it shows for a person who cannot see it |
| `ui.canvas(label, picture, view)` | Nothing; shows a part of a large picture, which the person [scrolls and zooms](#large-pictures) |
| `ui.ruled_canvas(label, picture, view)` | The same with [rulers](#rulers-and-lines-to-go-by): where they are, as `gui.Rulers` |

Each goes below the last. `ui.column()` starts a new column at the top of the window, to the right
of every control so far, and `ui.beside()` puts the next control to the right of the last instead:

```python
if ui.button("Undo"):
    undo(history)
ui.beside()
if ui.button("Redo"):
    redo(history)
```

`ui.column(left=x)` starts a column `x` pixels from the window's left edge, and `ui.room()` gives
the `Box` that is still free to the right of all controls and below the last. With both, a picture
takes what a column at the window's right edge leaves:

```python
right = float(ui.view.width) - 300.0 * ui.view.scale
ui.column()
ui.canvas("The photograph", picture, view, width=right - ui.room().x)
ui.column(left=right)
ui.text("Beside it")
```

A button counts as pressed when the mouse is let go over it, so a person who pressed the wrong one
can slide off it.

### Menus

A menu gives a number once, so what it does stands beside it:

```python
done = ui.menu("Edit", ["Undo", "Redo", "Clear"])
if done == 0:
    undo(history)
elif done == 1:
    redo(history)
elif done == 2:
    clear(picture)
```

While rows are open, the mouse and the keyboard are theirs: no other control answers, and
`ui.events` leaves out what was for them. A press beside them only closes them. Rows that do not fit
below their control open above it where there is more room, and scroll.

### A list with pictures

`ui.picture_list` shows a `list[gui.Row]`, such as the layers of a picture. `Row(text, pictures, on,
has_box, depth)` has small pictures before its text, each an `Array[u8, 3]`, a box that is ticked
while it is `on`, and lies `depth` steps to the right. The list changes no row itself. It says what
the person did, and the program does it:

```python
use = ui.picture_list("Layers", rows, chosen)
chosen = use.chosen
if use.switched >= 0:
    rows[use.switched].on = not rows[use.switched].on
if use.moved >= 0:
    row = rows.pop(use.moved)
    rows.insert(use.to - int(use.to > use.moved), row)
```

| `ListUse` | What it says |
| --- | --- |
| `chosen` | The place of the chosen row now, -1 for none |
| `switched` | The row whose box was clicked, or -1 |
| `picture` | Which picture of the chosen row was clicked, or -1 |
| `moved`, `to`, `depth` | The row that was pulled and let go, or -1, the row it was let go above, `len(rows)` below the last, and how far to the right |
| `first`, `shown` | The highest row that is in sight, and how many are from there on: a program with many rows need only make the pictures of those |

A row with `has_box=False` has no box. `row_height=72.0` makes the rows higher than the usual 40
units of the desktop, and the pictures may be 8 units less than that.

A line shows where a pulled row will go. Space turns the box of the chosen row, and the arrow keys,
Home and End choose a row as in a `list_box`.

### The keyboard

Tab goes to the next control and Shift+Tab to the one before; a blue line shows which one has the
keyboard. In a text field or a spin box they select what is there, so that typing replaces it. Space
or Enter presses a button or turns a check box. The arrow keys move a slider by a hundredth of its
range, Home and End to its ends, and Enter goes to the number beside it, to type another; Enter or
Escape goes back. In a spin box, up and down go a step, and what is typed counts at once: a number
outside the range as the nearest one inside, and a text that is no number, such as `-`, not at all.
In a text field, the arrow keys, Home, End, Backspace and Delete do what they do elsewhere. Shift
with a key that moves selects, as does pulling the mouse across the text, and Control with A selects
all of it. A double click selects a word, or all of a number, and a triple click all. Control with
C, X and V copies, cuts and pastes, [also from and to other programs](window.md#the-clipboard); on a
Mac, Command does. A paste becomes one line of at most 10,000 characters. In a list, the arrow keys,
Home and End choose a row. They do so in a drop-down list too, and Space or Enter opens its rows and
those of a menu; there the arrow keys go to a row, Space or Enter chooses it, and Escape closes the
rows. A letter goes to the next row that begins with it, and letters typed within a second of each
other to the next that begins with them all.

### Controls with the same label

Two buttons with one label are two buttons, told apart by their order. In a list whose rows come and
go the order changes, so give each row a `key` of its own:

```python
for layer in layers:
    if ui.button("Delete", key=layer.name):
        gone = layer.name.copy()
```

Without it, deleting the second row hands the keyboard to the button of the third, which now comes
second, and pressing Space again deletes that one too.

## Everything else that happened

`ui.events` holds this turn's [events](window.md#events), for what no control covers: shortcuts, the
scroll wheel, painting on a picture. `gui.EventKind` and `gui.Event` are the `window` module's own.

```python
where = ui.picture("the photo", photo)
for event in ui.events:
    if event.kind == gui.EventKind.PRESS and where.holds(event.x, event.y):
        paint(photo, event.x - where.x, event.y - where.y)
    if event.kind == gui.EventKind.KEY_PRESS and event.control and event.key == "s":
        save(photo)
```

A turn can hold several movements of the mouse, and at most one press, release, key or character, so
no click is lost while a program is slow. A turn in which the window loses the keyboard ends there
too, so what the mouse does later is not taken for a part of a drag before it.

`ui.view` is the `window.Window`, for its `width`, `height`, `scale` and `set_title`, and for
[the clipboard](window.md#the-clipboard).

While a text field or a spin box has the keyboard, Control with A, C, X and V is for its text, and
`ui.is_typing()` is `True`. A program with shortcuts of its own on these keys asks that first:

```python
if event.control and event.key == "c" and not ui.is_typing():
    copy_the_layer()
```

## Large pictures

`ui.canvas` shows the part of a picture that fits in its place, and the program keeps a `View` that
says which part:

```python
view = gui.view()  # once, before the loop
while ui.frame():
    ui.canvas("The photo", photo, view)
```

The wheel scrolls, sideways with Shift, and zooms with Control, about the mouse. Dragging with the
middle button moves the picture. At first the whole picture is shown, not above life size.

| `View` | Meaning |
| --- | --- |
| `zoom` | Pixels of the window for each pixel of the picture. Setting it zooms |
| `x`, `y` | The picture's column and row at the top-left corner of the place. Setting them scrolls |
| `fit()` | Shows the whole picture again |
| `holds(event)` | Whether the mouse was over the picture |
| `at(event.x, event.y)` | The column and the row of the picture where the mouse was; `math.floor` gives the pixel |
| `column(event.x)`, `row(event.y)` | The same, one at a time, for a view that is not [turned](#turned-and-mirrored) |
| `shown_at(column, row)` | Where in the window a point of the picture is |
| `seen()` | The columns and rows that show, as a `Box`: `x` and `y` are the first ones |
| `place` | The `Box` of the window it was last shown in |
| `lines` | Lines over the picture, such as a frame with handles, each `(column, row, column, row)` from where it starts to where it ends. They stay one pixel of the window wide at any zoom, and the picture is not changed |
| `marks` | The same under `lines`, without their dark rim and each with a colour of its own as the last number: a grid, or guides |

| `angle`, `mirrored` | How the picture lies in the window: see [below](#turned-and-mirrored) |

The canvas takes the rest of the window, or `width=` by `height=` pixels.

Only the pixels that show are read, so a photograph of 24 million pixels scrolls like a small one.
When a program changes the picture it says where, with `changed=gui.Box(x, y, width, height)` in the
picture's columns and rows, and only that part is drawn again. A `Box` with a width of 0 says that
nothing changed, and without `changed` all that shows is drawn again. On 4 cores, in a place of 1600
by 1000 pixels, a touch of a brush of 40 by 40 pixels then takes about 3 ms to show, and drawing all
of it 7 to 20 ms.

### Turned and mirrored

An artist turns the paper to draw a line the easy way, and looks at a face in a mirror to see what
is wrong with it. A `View` does both to what the window shows, and the picture stays as it is:

```python
if ui.button("Turn"):
    view.turn(15.0)  # degrees clockwise
if ui.button("Mirror"):
    view.mirror()
for event in ui.events:
    if event.kind == gui.EventKind.PRESS and view.holds(event):
        column, row = view.at(event.x, event.y)
```

| `View` | Meaning |
| --- | --- |
| `turn(degrees)` | Turns what shows clockwise, about the middle of its place |
| `mirror()` | Changes left and right in the window, about its middle. With `turn(180.0)` it is top and bottom that change |
| `angle` | How far the picture is turned, from 0 to 360. After whole turns it is exactly 0 |
| `mirrored` | Whether left and right of the picture change places, before it is turned |
| `is_straight()` | Whether it is neither turned nor mirrored |
| `is_sideways()` | Whether its rows run up and down, or nearer to that than to level |

- **Only the program turns a view.** Nothing that a person does with the mouse does it, so a program
  that never turns one can go on with `column` and `row`.
- **On a turned view a column depends on both `event.x` and `event.y`.** So `view.at` takes both, and
  `view.column(event.x)` stops the program with a message that says so, but after a half turn.
- `lines`, `marks` and `changed` stay in the columns and rows of the picture and turn with it.
  `x` and `y` stay the column and the row at the top-left corner of the place.
- The rulers of `ui.ruled_canvas` count what meets them. Above a picture that lies sideways that is
  its rows.
- A slanted picture can be scrolled until its edge is in the middle, so that every corner can be.

Drawing all of a turned view again takes two to four times as long: for a photograph of 12 million
pixels in a place of 1427 by 745, on 4 cores, 37 ms in place of 11 where all of it fits, and 12 in
place of 3 at life size. A touch of a brush takes less than half a millisecond either way. Slanted
edges are smooth: each pixel is the mean of 2 by 2 samples at least.

## Asking for a file

| Call | What it gives |
| --- | --- |
| `gui.open_file(ui, title, folder="", endings=[])` | The path of a file the person chose, or `None` |
| `gui.open_file(ui, title, folder="", endings=[], preview=small)` | The same, and the dialog shows [pictures of the files](#pictures-of-the-files) |
| `gui.save_file(ui, title, name="", folder="")` | The path to save under, or `None`. Nothing is written yet |

Both show the folders and files in the program's own window until the person has chosen, as
`tkinter.filedialog` does in one of its own, and give `None` after Cancel, Escape or closing the
window. They start in `folder`, or where the program runs. `endings=[".png", ".jpg"]` leaves other
files out. A name that exists already has to be confirmed. `save_file` selects `name` up to its
ending, so that a new one can be typed at once.

```python
if ui.button("Open"):
    path = gui.open_file(ui, "Open a picture", endings=[".png", ".jpg"])
    if path is not None:
        photo = Image.open(path)
```

### Pictures of the files

`open_file` with `preview` shows a small picture before the name of each file, and at the right one
of the chosen file, up to 256 units of the desktop wide and high. `gui` reads no pictures itself, so
that a program without them stays small: `preview` is a function of the program's, which gets a path
and a number of pixels and gives the picture, no wider and no higher than that. A file for which it
raises an error has none.

```python
import gui
from images import Image


def small(path: str, side: int) -> Raises[Array[u8, 3], OSError | ValueError]:
    photo = Image.open(path)
    photo.thumbnail((side, side))
    return photo.convert("RGB").to_array(u8)


def main() -> Raises[None, gui.WindowError | ValueError]:
    ui = gui.open("Photographs", 900, 600)
    path = gui.open_file(ui, "Open a picture", endings=[".jpg", ".png"], preview=small)
    if path is not None:
        print(path)
```

The dialog makes the pictures one after another while the person does nothing, the chosen file's
first and then those of the rows that show, and keeps them until another folder shows. What the
person does meanwhile waits for the one picture that is being made: about 0.13 seconds for a JPEG
photograph of 12 million pixels in a release build, on 4 cores.

## A small photo editor

This program shows a picture, blurs it with a slider, paints on it where the mouse is dragged, and
saves it, with the [`images`](images.md) library:

```python
import gui
from images import Image
from images.filters import gaussian_blur


def main() -> Raises[None, gui.WindowError | OSError | RuntimeError | ValueError]:
    black: Array[u8, 2] = Array.zeros((300, 400), u8)
    photo = Image.fromarray(black).convert("RGB")
    photo.ellipse((150, 100, 250, 200), fill="#c89040")
    edited = photo.copy()
    blur = 0.0
    painting = False
    ui = gui.open("Photo", 420, 390)
    while ui.frame():
        radius = ui.slider("Blur", blur, 0.0, 30.0)
        if ui.button("Save"):
            edited.save("edited.png")
        where = ui.picture("the photo", edited.to_array(u8))
        changed = radius != blur
        blur = radius
        for event in ui.events:
            if event.kind == gui.EventKind.PRESS:
                painting = where.holds(event.x, event.y)
            elif event.kind == gui.EventKind.RELEASE:
                painting = False
            if painting:
                x = int(event.x - where.x)
                y = int(event.y - where.y)
                photo.ellipse((x - 5, y - 5, x + 5, y + 5), fill="#40c8ff")
                changed = True
        if changed:
            edited = gaussian_blur(photo, blur) if blur > 0.0 else photo.copy()
            ui.again()
```

`photo` stays sharp and `edited` is made from it each time, so moving the slider back takes the blur
away again.

### Rulers and lines to go by

`ui.ruled_canvas` is `ui.canvas` with a ruler above the picture and one left of it. They count the
picture's columns and rows, at any zoom, and a line on each follows the mouse. The `gui.Rulers` that
it gives have the places of the two, `top` and `left`, so a program sees a press on one:

```python
view.marks = [(320.0, 0.0, 320.0, 480.0, 0x2E9BFF)]  # a guide at column 320, 480 rows long
rulers = ui.ruled_canvas("The photo", photo, view)
for event in ui.events:
    if event.kind == gui.EventKind.PRESS and rulers.top.holds(event.x, event.y):
        print("a guide begins at row", view.row(event.y))
```

On a view that is [turned](#turned-and-mirrored) the ruler above counts rows when
`view.is_sideways()`, and a guide out of it runs along a column.

While a program shows a part of a large picture drawn small, `corner=(1200.0, 800.0), pixel=4.0`
keeps the numbers of the large one: the small picture begins at its column 1200 and row 800, and
each of its pixels is 4 of the large one's.

[`Guides`](image-layers.md#guides) of `images.layers` find what is near such lines, and
[`lining.byn`](../examples/photo_editor/lining.byn) of the example below does all of it.

### The example photo editor

[`photo_editor`](../examples/photo_editor/main.byn) among the example programs is a larger one, for
pictures in layers. What it does to a picture is [`images.editing`](image-editing.md), and the program
is the window around it:

| Control | What it does |
| --- | --- |
| File: New, Ctrl+N | A new picture beside the others, white, black or clear, of up to 100 million pixels |
| File: Open, Ctrl+O | Opens a PNG, JPEG or BMP file as the lowest layer chosen, with a clear one above it to paint on, or an `.xcf` file, GIMP's own, or a `.psd` or `.psb` file, Photoshop's, with its layers |
| File: Open as layer | Puts the picture of a file on a layer above the chosen one, in the middle, in place of beside this picture |
| File: Save as, Ctrl+S | Begins with the name of the file that was opened. A name that ends in `.xcf` keeps every layer, for this program and for GIMP, and one in `.psd` or `.psb` for Photoshop. Any other name saves what the window shows. A PNG file keeps all colours, or only greys, or 256, 64, 16 or any other number of colours up to 256, in which case it has 8 bits a sample and no notes of a camera; the size of the smaller file and its look show before Save, which Enter presses too. Its colours show as squares then, and a click on one, or on the picture, asks for another in its place, which every pixel of that colour gets |
| File: Close, Picture | Several pictures can be open. The list Picture turns to another, which keeps its layers, steps and place, and Close leaves the one that shows. One with changes since it was saved closes at the second time of asking |
| Edit: Undo and Redo, Ctrl+Z and Ctrl+Y | Take back a stroke or a change of the layers, and make it again |
| Brush, Soft | How far the brush reaches, in pixels of the picture, and how much of that is a soft edge, in percent. The keys `[` and `]` make it a fifth smaller or larger, past the 60 that the slider begins with, up to 500. An outline as large as the brush follows the mouse |
| Tip | For Paint and Erase: round, square or diamond, or a brush file of GIMP's, `.gbr` or `.gih`, which "Open a brush file" opens. Its marks are as wide as twice Brush says, and with the pen of a drawing tablet narrower the lighter it is pressed. "Brush from selection" makes a brush of what is selected on the chosen layer, and "Brush of all layers" one whose pictures, a layer each, take turns: in greys it paints with the colour chosen, black the most, else in its own colours. "Save this brush" writes it as a file for later or for GIMP |
| Brush does, Strength | In place of the colours while the tool is Retouch: clone, heal, smudge, make lighter or darker, blur or sharpen what is on the layer; or push it along, grow, shrink or swirl it, which goes on while the button is down. Clone and Heal copy from the cross, which a click with Control sets; each stroke begins there again |
| Threshold, Wherever it is | In place of the brush's two while the tool is Fill: how different from the place of the click a colour may look, 1 being the least an eye can see, and whether to fill it also where it does not hang together with the place |
| With | While the tool is Fill: what it lays, the colour or a pattern. "Keep what is selected" makes a pattern of that part of the picture, with all layers together, "The same without edges" one whose copies run into each other, and "Open a pattern" one of a `.pat` file or any picture. They are there for all open pictures until the program ends; Save as keeps one as a picture of its own |
| Shape, Fades, Past its end | In place of the brush's two while the tool is Gradient: how the colours run, whether to nothing and not to the second colour, and what comes after the end |
| Text, Size, Font | In place of the brush's two while the tool is Write: what to write, how large, in pixels of the picture, and in which of the installed fonts. The text gets a layer of its own where the button goes down, in the chosen colour, and dragging makes a box that it fills. A press on a text chooses it again, dragging pulls it into place, and these controls and the colours then change it |
| Typing on the picture | After a press with Write the keys are for the text: what is typed takes the place of a new text's words, or goes in where an old one was pressed, and a line in the picture shows where. Enter begins a new line, which the field Text shows as `¶`, the arrows go from letter to letter and from line to line, with Shift they select, and Escape ends the typing |
| A box of a text | Its lines break by themselves, and what does not fit is hidden. Dragging its lower right corner changes it |
| Left, Centre, Right, Justify | How the lines of a text lie: beginning together, each in the middle, ending together, or, in a box, all filling its width |
| Letters apart, Lines apart | How many pixels more than the font has lie between the letters of the text, and between its lines, or fewer below 0 |
| B, I | Bold and italic letters: the font of that kind in the same family. A family that has none leaves the text as it is, and the window says so |
| Path | In place of the brush's tip while the tool is Path: which of the picture's paths it is, or a new one. A click in the picture sets a point, and a pull while it is set bends the curve there. A click on the first point closes the curve. A point or one of its two handles can be pulled, Shift leaves the other handle where it is, a pull with Control gives a point new handles, a press on the line sets a point there, and Delete takes one out. "Select inside", or Enter, joins what the path goes round to the selection as Selects says, "Along edges" does so with an outline that follows the edges in the picture from each of 3 points or more to the next, "Paint along" goes round it with the brush, and "From selection" makes a path of the selection. Each change is a step, and files with layers keep the paths |
| The colours | A click chooses one, and a click with the right button the second one, which a gradient ends in. The square beside them shows both |
| The list of tools | What the left button does in the picture: paint on the chosen layer, erase from it, select a part, pick the colour under the mouse, pull the chosen layer about, write, retouch, fill all that looks like the place of a click, lay a gradient from where the button goes down to where it comes up, or draw a path. What is pulled over the edge is cut off, and comes back with another pull unless the picture was changed between |
| Edit: Cut, Copy and Paste, Ctrl+X, Ctrl+C and Ctrl+V | Take what is selected of the chosen layer, or all of it, and put it on a layer of its own, in this picture, in the next one opened, or in another program. Paste also takes a picture that another program copied, of at most 64 million pixels, and puts it in the middle. While the mask of a layer is painted, it goes into the mask |
| Edit: Fill, Clear | Lay the colour, or while the tool is Fill what With says, on the chosen layer, or make it clear, where the picture is selected, or everywhere when nothing is |
| Shape, Selects | In place of the text while the tool is Select: a box or an ellipse from corner to corner, a free line round what is wanted, or by a click what looks like that place and hangs together with it. The last four are boxes of a fixed shape, 3 to 2, 4 to 3, 16 to 9 and square, upright when the pull goes further down than across: with Crop to selection they cut a photograph for a print. That takes the place of what was selected, or with Shift is selected too, with Control is taken from it, and with both keys leaves what lies in both. "Selects" does the same without keys. A pull that begins inside the selection moves it |
| Change, Width | Select all (Ctrl+A), nothing, or what was not selected (Ctrl+I). Soften the edge of the selection, let it grow or shrink, or select only its border, as far as Width says, in pixels of the picture. "Fine edges" finds hair and soft edges: it works out from the colours what belongs to the thing, up to Width away from the edge of a rough selection. Thin parts, such as legs, stay when the rough line goes round them with the same room on both sides. "Uneven" bends the edge as if it were torn |
| Kept | "Keep this" keeps what is selected by a name, also in files with layers. The menu then has it to select again, joined as Selects says, and to drop |
| Edit: Crop to selection, Turn left, Turn right, Mirror, Upside down | Change the whole picture, every layer of it |
| Squares | Two greys in turn, where the picture is clear. They are in the window alone: a file keeps those places clear, or white when its format has no room for that, as JPEG |
| Edit: Scale, Canvas size | Ask for a width and a height, up to 100 million pixels. Scale brings all layers to that size, and one side follows the other unless "Keep its shape" is off. Canvas size leaves the layers as they are and moves the edges of the picture, which lies at one of nine places. What does not fit stays on its layer, [outside of the picture](image-editing.md#what-lies-outside-of-the-picture). The room is clear, or gets a colour as a layer of its own, "Rim", such as a white frame. Enter agrees and Escape leaves |
| Edit: Straighten | Shows the picture alone. A line drawn along the horizon, or along a wall, sets the angle that makes it level or upright, and a frame shows what is left. The angle can be typed too. "Cut off the corners" keeps only what is full to the corners |
| Layer: New, Copy, Delete, Raise, Lower | Put a clear layer or a copy above the chosen one, take that one out, and swap it with the one above or below it |
| Layers, Name | At the right of the window, the highest layer first, each with a small picture of itself and of its mask. A click chooses one, and the box before it hides or shows it. Pull a row to put the layer elsewhere, further right to put it into a group. Name is what the chosen one is called |
| Layer: Add mask, Apply mask, Delete mask, Select by mask | Hide what is not selected of the layer without losing it; clear what the mask hides, or show all of it again; select what the mask shows |
| Layer: Mask by brightness | A mask that shows the bright parts of the layer and hides the dark ones, as for two exposures of one place |
| Layer: Merge down, Flatten | Lay the chosen layer on the one below for good, or make one layer of all |
| Layer: Scale and turn | Shows a frame with handles round the layer, or round what is selected of it. Pull a corner or a side to scale, inside to move and outside to turn; Shift gives a corner any shape, and a turn steps of 15 degrees. With Control a corner goes anywhere alone, which straightens a wall photographed from below or from the side, and four lines in the frame show what is upright and level. The panel takes numbers, a slant and mirroring too, until Keep or Drop |
| A dashed yellow frame | Shows where the chosen layer ends when it is larger than the picture or lies partly outside. Pulls, Scale and turn and the filters take the part outside along; brushes, Fill, Cage and the effects work on what is in the picture. A blur ends sharply at the edge of such a layer |
| Mask, or a click on the second small picture, for a layer that has a mask | While it is ticked, the brush, Fill, Clear and the filters change the mask: white shows the layer and black hides it |
| Filter | 61 filters for the chosen layer: Levels, Curves, Brightness and contrast, Hue and saturation, Colour balance, Blur, Sharpen, Remove specks, Negative, Grey, Edges, Tiles, White balance, Warmth, Old photograph, Reduce noise, Smooth surfaces, Motion blur, Lens blur, Grain, Fine detail, Clear or solid, which leaves no half clear pixels, Ripples, Whirl and pinch, Lens, Ball, Relief, Newsprint, Mosaic, Wind, whose trails go to the left below 0, and Page curl. Negative and Grey act at once; the others show their settings |
| Filter: Animation | Plays the layers one after another, the lowest first, a group as one. How long one shows stands in its name, as in GIMP: `Wing up (80ms)`; "All like this" gives it to all. "Each on those before it" is for layers that hold only what is new, and a name with `(replace)` or `(combine)` says it for one layer. The pictures of a GIF or WebP file open as such layers. Saving under a name in `.gif` or `.webp` asks whether the file is to have them all |
| A filter's settings | Take the place of the tools. The picture follows them until Keep, or Enter, makes them a step, or Drop, or Escape, puts the layer back. "Show it on the picture" shows the layer as it was. Levels and Curves, for all colours or one, show how many pixels are dark and light, and Auto sets the levels from that. After Pick: Black, Grey or White, a click in the picture makes what is there black, white or without colour, by the levels of red, green and blue; White balance does so for a grey by the light of each colour, as if the lamp had been another. What counts is the mean of 5 by 5 pixels, and a line says why when a place cannot be that. A press on the curve sets a point, dragging pulls it, and a point pulled past the next one goes. In a picture above 1.5 million pixels the filter works on what the window shows, as small as it is shown, until the mouse lets go: a colour change of 24 million pixels then answers in less than a thirtieth of a second instead of up to half a second. Smooth surfaces, Motion blur and Lens blur take up to 13 seconds for that many, so the whole waits for Keep and only the small picture follows. "Split view" has the picture without the filter at the left of a line, which the mouse pulls, and with it at the right. The menu Settings keeps the settings of the filter under a name, for any picture: they are in `baryon/photo_editor/filters.json` in the folder that `XDG_CONFIG_HOME` names, or in `~/.config` |
| Adjust | Puts a layer above the chosen one that changes the colours of all below it, and none of their pixels: Levels, Curves, Brightness and contrast, Hue and saturation, Exposure, Black and white, One colour, Two shades, Few shades, Negative and Table from a file, which takes a look from a `.cube` file. When something is selected it works only there. Its settings show as those of a filter do |
| Layer: Settings | In place of Effects while such a layer is the chosen one: opens its settings again. One from a Photoshop file may do more than the panel can show, and is then left as it is |
| Layer: Effects | A shadow, a glow, an outline and one colour over the layer or the group, each with a colour, a strength and a size. They follow the layer when it is painted on or moved. A `.psd` file keeps them, and so it does adjustments; an `.xcf` file has no room for either |
| Opacity, Blending | How strongly the chosen layer shows, and which of the 33 [blend modes](image-filters.md#laying-one-picture-on-another) mixes it with what is below. A layer with effects has Fill too, which fades the layer and not its effects |
| More, beside Blending | Fill for any layer; Lies on, for a [knockout](image-layers.md#knockout): all that is below, what is below the group, the lowest layer, or nothing, so that a layer with Fill at 0 makes a hole; and "Mix as Photoshop does", which mixes the numbers of the colours and not their light, with the [gamma](image-layers.md#the-gamma-of-a-layer) that Photoshop gives the edges of texts. Colour marks the small picture in the list. Lock refuses to change the pixels, to pull or turn the layer, or to hide or show it; with Alpha locked, Paint, Retouch, Fill and Gradient colour only what is there, and Erase and Clear do nothing. A lock of a group goes for all it holds. An opened `.psd` file has these set |
| The rulers | Count the picture's columns and rows. A pull out of one puts a guide where the button comes up. With Move a guide goes to another place, and pulled off the picture it is gone. `.xcf` files keep them, as GIMP does |
| View | Hides or shows rulers, guides and grid, removes the guides, and sets a grid of 8 to 100 pixels. Select, Gradient, Paint and Erase go to a guide or a line of the grid within 8 pixels of the window, and a layer that is moved does so with its edges and its middle, unless "Do not snap" was chosen. "Histogram" shows above the steps how many pixels of the whole picture, or of what is selected, are dark and how many light, for each colour, and the shares of black and of white, where nothing more can be seen. Clear parts count as black |
| View: Look in print | Shows the picture as a printer and its paper make it: vivid colours duller, black a dark grey. The list has the printers' colour profiles that the computer holds, and "Open a profile" takes the one of a print shop. What ink cannot make becomes the nearest colour, or all colours move closer together; "Mark what ink cannot make" shows those places in magenta. Painting goes on meanwhile, "in print" stands beside the zoom, and files keep the picture's own colours. "Look on the screen" goes back |
| 0° | How the picture lies in the window: turned by 15, 90 or 180 degrees, mirrored, turned to any angle, or straight again, for which `!` is the key. Shift, Control and the middle button of the mouse turn it by steps of 15 degrees about the middle. The picture itself stays, and so does a file that is saved. Brushes, selections and guides go on in its own columns and rows. The menu bears the angle |
| Steps | Every change so far, the newest first. A click goes to the picture as it was after it |

The tools have the single keys of GIMP, which count while no line of text has the keyboard:

| Key | Tool | Key | Tool |
| --- | --- | --- | --- |
| P | Paint | Shift+E | Erase |
| R, E, F, U | Select a box, an ellipse, by a free line, one colour | O | Pick a colour |
| M | Move the layer | T | Write |
| C, H, S, W | Clone, heal, smudge, push | Shift+D, Shift+U | Make lighter or darker, blur or sharpen |
| Shift+B | Fill | G | Gradient |
| B | Path | | |

X swaps the two colours, D makes them black and white, `[` and `]` make the brush smaller or larger,
and Page Up and Page Down choose the layer above or below.

Once a part of the picture is selected, a dashed line runs around it, and the brush, the eraser, Fill,
Clear and the filters change that part alone. A click with Select ends the selection. The
line is not saved, and selecting is not a step that Undo takes back.

An `.xcf`, `.psd` or `.psb` file may hold more than the editor can show, such as the guides of a
Photoshop file. It then says "Opened as plain layers."; save
such a picture under a new name to keep the file as it was.
[`fits_viewer.byn`](../examples/fits_viewer.byn) shows a FITS image and measures its stars
([its page](../guide/astronomy-viewer.md)).

## Letters of other scripts

`gui` brings the letters of Europe's languages in Latin script, common signs and some Greek ones.
For any other, such as `背景` or `Слой`, it takes a font that is installed on the computer. The
program does nothing for that, and one that shows no such letter never looks for a font.

These folders are searched, with those inside them, for `.ttf`, `.otf` and `.ttc` files:

| System | Folders |
| --- | --- |
| Linux | `~/.local/share/fonts` (or `fonts` in `$XDG_DATA_HOME`), `~/.fonts`, `/usr/local/share/fonts` and `/usr/share/fonts` (or `fonts` in each folder of `$XDG_DATA_DIRS`) |
| macOS | `~/Library/Fonts`, `/Library/Fonts` and `/System/Library/Fonts` |

The font with most of a text's missing letters draws them; among equals, DejaVu Sans, then the one
nearest to an upright sans-serif of the usual weight. So the same program can look a little
different on two computers. A letter that no font has is an empty box. On Linux a package such as
`fonts-noto-cjk` on Debian and Ubuntu brings Chinese, Japanese and Korean; a font installed while
the program runs is seen when it starts again. Fonts of coloured pictures, as most for emoji are,
are passed over.

The first such letter takes about 5 ms with 230 fonts installed, and the font used stays in memory,
up to 20 megabytes for a Chinese one. Only what a window shows depends on the fonts: text written
into a picture has [the font the program names](image-text.md).

## Limits

- Letters that run from the right, join or change places, as in Arabic, Hebrew, Hindi or Thai, show
  as empty boxes, though a text field holds them correctly. For Cyrillic, Chinese and others see
  [Letters of other scripts](#letters-of-other-scripts).
- No menus inside menus, colours of the program's own or controls that scroll apart from lists and
  canvases yet.
- A screen reader is not told about the controls yet. What it needs, each control's role, label,
  value, place and whether it has the keyboard, is in `ui.controls` after the controls were named.
- Each turn draws every control again and shows the rows that changed: about 1.5 ms for a window of
  420 by 260 pixels, more for larger ones.
