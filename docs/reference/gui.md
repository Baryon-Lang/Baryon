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
| `ui.slider(label, value, low, high)` | The number it has now, always from `low` to `high` |
| `ui.text_field(label, value)` | The text it holds now |
| `ui.picture(label, picture)` | The `Box` it was drawn in; `picture` is an `Array[u8, 3]`, and `label` says what it shows for a person who cannot see it |

Each goes below the last. `ui.beside()` puts the next one to the right of the last instead:

```python
if ui.button("Undo"):
    undo(history)
ui.beside()
if ui.button("Redo"):
    redo(history)
```

A button counts as pressed when the mouse is let go over it, so a person who pressed the wrong one
can slide off it.

### The keyboard

Tab goes to the next control and Shift+Tab to the one before; a blue line shows which one has the
keyboard. Space or Enter presses a button or turns a check box. The arrow keys move a slider by a
hundredth of its range, Home and End to its ends. In a text field, the arrow keys, Home, End,
Backspace and Delete do what they do elsewhere.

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
no click is lost while a program is slow.

`ui.view` is the `window.Window`, for its `width`, `height`, `scale` and `set_title`.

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

## Limits

- Letters come from the font that plots use, which has the Latin alphabet without accents, Greek and
  common signs. Any other character shows as an empty box, though a text field holds it correctly.
- A text field has no selection, copying or pasting yet.
- No menus, scrolling lists, colours of the program's own, or dialogs to choose a file yet.
- A screen reader is not told about the controls yet. What it needs, each control's role, label,
  value, place and whether it has the keyboard, is in `ui.controls` after the controls were named.
- Each turn draws the whole window and shows the rows that changed: about 1.5 ms for a window of 420
  by 260 pixels, more for larger ones.
