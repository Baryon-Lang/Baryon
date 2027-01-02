# Windows, the mouse and the keyboard

This chapter is a **preview**: a later release may change the `window` module, outside
[what 1.0.0 promises](README.md#what-100-promises). The module opens windows, shows pixels in them
and says what a person does with the mouse and the keyboard. It draws nothing itself: a picture is
an `Array[u8, 3]`, such as one the program computed. The
[`gui` module](gui.md) puts buttons and sliders in a window.

It works on Linux, where it needs the X11 library `libX11.so.6` that desktops install; a Wayland
desktop shows the windows through its XWayland. It works on a Mac through AppKit, tested by programs
on a screen where a unit is one pixel; no person has yet tried it on a Retina screen or with a touch
pad, so expect faults there. A program that never opens a window needs no such library to build or
to start.

```python
import window


def main() -> Raises[None, window.WindowError | ValueError]:
    view = window.open("Press a key", 256, 128)
    picture: Array[u8, 3] = Array.zeros((128, 256, 3), dtype=u8)
    for column in range(256):
        picture[:, column, 0] = u8(column)
    view.show(picture)
    while True:
        for event in view.events():
            if event.kind == window.EventKind.CLOSE:
                return
            if event.kind == window.EventKind.TEXT:
                view.set_title(f"You typed {event.text}")
```

Two differences from Python's toolkits, such as tkinter: nothing is called behind the program's
back, so there are no callbacks to register, and the program holds its own data in its own
variables.

## Opening a window

`window.open(title, width, height)` opens a window with that many pixels inside it, black until the
program draws. Lengths outside 1 to 32767 are brought into that range. It raises
`window.WindowError`, whose `message` says what is missing, on a machine with no screen.

The `Window` it returns closes when it is dropped, at the latest at the end of the function that
opened it. It has:

| Name | What it is |
| --- | --- |
| `width`, `height` | The size inside the window, in pixels. A resize changes them in the call of `events` that reports it |
| `scale` | How many pixels the desktop wants for each unit of a design: 2.0 on many laptops. Multiply the sizes of buttons and text by it |
| `set_title(title)` | Names the window |
| `show(picture, left=0, top=0)` | Draws a picture |
| `events(wait=math.inf)` | What happened since the last call |
| `copy_text(text)`, `copy_png(data)` | Put a text or a picture on [the clipboard](#the-clipboard) |
| `pasted_text()`, `pasted_png()` | What another program, or this one, put there |

## Showing pixels

`view.show(picture)` draws rows of columns of red, green and blue, each 0 to 255. A fourth channel
is ignored, and fewer than three raise `ValueError`. What does not fit in the window is left out.

The window keeps what it shows, so it repairs itself after another window covered it, and a program
draws again only what changed. Pass a slice to draw a part, at the place it belongs:

```python
view.show(picture[top:bottom, left:right, :], left=left, top=top)
```

A whole window of 1920 by 1080 pixels takes about 2 ms, one of 3840 by 2160 about 12 ms, and a part
of 256 by 256 about 0.02 ms, measured on a screen in memory.

## Events

`view.events()` gives a `list[Event]` of what happened since the last call, in order. When nothing
has happened it waits, and the program sleeps, so a window nobody touches uses no processor time.
`view.events(wait=0.0)` does not wait, for a program that draws all the time, and
`view.events(wait=0.5)` waits at most half a second and then gives an empty list.

| `event.kind` | What happened | Fields that say more |
| --- | --- | --- |
| `CLOSE` | The person asked to close the window. It stays open until the program drops it, so the program can offer to save first | |
| `RESIZE` | The window has a new size. The part it grew by is black until the program draws | `across`, `down`: the width and height |
| `MOVE` | The mouse moved | |
| `LEAVE` | The mouse left the window | |
| `PRESS`, `RELEASE` | A mouse button went down or came up | `button`: 1 left, 2 middle, 3 right, 8 back, 9 forward, as Matplotlib numbers them |
| `SCROLL` | The wheel or touch pad scrolled | `across`, `down`: steps, `down` positive towards the end of a page |
| `KEY_PRESS`, `KEY_RELEASE` | A key went down or came up. A held key repeats `KEY_PRESS` | `key` |
| `TEXT` | A character was typed | `text` |
| `FOCUS`, `BLUR` | The window started or stopped receiving the keyboard | |
| `DROP` | The person dragged files from another program and [dropped](#dropped-files) them on the window | `files`: their paths, `x`, `y` |

Events of the mouse and the keyboard also say where the mouse was, in pixels from the window's top
left corner, as `x` and `y`, and whether `shift`, `control`, `alt` and `command` were down before
the event. `command` is a Mac's Command key, or the Windows key.

They also have `time`, when it happened in seconds. Only the difference between two such times means
something: the system chose the moment that counts as 0. It is 0 for a new size, the keyboard coming
or going, closing the window, a paste and a drop.

### A pen

The pen of a drawing tablet moves the mouse, so a program that knows nothing of pens works with one.
Three more fields say how it is held:

| Field | What it says |
| --- | --- |
| `pen` | Whether a pen did it, and no mouse |
| `pressure` | How hard the pen is pressed, from 0 to 1; 1.0 for a mouse |
| `tilt` | How far it leans, in degrees from upright; 0.0 for a mouse |

These and `time` are what a [`Touch`](image-brushes.md#a-pen) takes, so a brush can follow the hand:

```python
Touch(event.x, event.y, event.pressure, event.tilt, event.time)
```

On Linux this needs the library `libXi`, which desktops with GTK programs have. Without it, or
without a tablet, a pen is a mouse.

### Keys and text

**Use `key` for shortcuts and `text` for writing.** `key` names the key, the same with or without
Shift: `"a"`, `"7"`, `"é"`, `"space"`, `"enter"`, `"escape"`, `"backspace"`, `"tab"`, `"delete"`,
`"insert"`, `"left"`, `"right"`, `"up"`, `"down"`, `"home"`, `"end"`, `"pageup"`, `"pagedown"`,
`"shift"`, `"control"`, `"alt"`, `"command"`, `"capslock"`, `"f1"` to `"f12"`, and `"unknown"` for
any other. `text` is what the person meant to write, with Shift, dead keys and input methods
applied. A key pressed with Control, Alt or Command writes nothing.

```python
if event.kind == window.EventKind.KEY_PRESS and event.control and event.key == "s":
    save(document)
```

After `BLUR`, a key that was down is not reported when it comes up. A program that tracks held keys
forgets them all then.

## The clipboard

`view.copy_text(text)` puts a text on the clipboard that all programs share, and
`view.pasted_text()` gives the text there, or `None` when it holds none. A picture goes as the bytes
of a PNG file, the form that image editors and web browsers give and take. `images` makes and reads
them:

```python
from io import BytesIO
from images import Image

file = BytesIO()
photo.save(file, "PNG")
view.copy_png(file.getvalue())

data = view.pasted_png()
if data is None:
    print("no picture was copied")
else:
    photo = Image.open(BytesIO(data))
```

A copy takes the place of what was there, text or picture. A program reads the clipboard only in the
two `pasted_` calls, so call them when the person asks to paste, not in every turn of the loop.

What is pasted comes from another program, and may be anything. So:

- Text is checked to be UTF-8, and `Image.open` checks a picture. Its `max_pixels` keeps a small
  file that claims a huge picture from filling the memory.
- More than 256 MB raises `WindowError`.
- On Linux the program that copied has to answer. If all of it has not come within a second, as when
  that program is busy or still makes the picture, `WindowError` says so, and the person can try
  again.

On Linux a program keeps what it copied and gives it to others while it waits in `events`. It is
gone when the window closes, unless the desktop runs a clipboard manager. A Mac keeps it after the
program ends.

40 MB go from one program to another in about 0.1 seconds.

## Dropped files

When a person drags files from a file manager and drops them on the window, one `DROP` event brings
the whole path of each in `event.files`, in the order in which the other program names them. `x` and
`y` say where they were dropped. A folder comes as its own path, without what is in it.

```python
for event in view.events():
    if event.kind == window.EventKind.DROP:
        for path in event.files:
            print(path, "dropped at", event.x, event.y)
```

Another program chose the paths. Baryon checks that each is the whole path of a file on this
machine, as UTF-8, but not that the file is there, so open it as any file that a person names.

Only files are taken: a dragged text, a picture out of a web page or an address on the web brings no
event, nor does a list of more than 1 MB. While something is dragged over the window the mouse of
the other program shows whether a drop would do anything, but the window hears nothing until then.

`DROP` is newer than Baryon 1.0.0. A `match` that names every `EventKind` needs a case for it, or a
`case _:`, which also covers kinds that come later.

## Limits

- A Mac opens windows on the program's first thread only, so `window.open` inside `prange` raises
  `WindowError` there.
- `events` on one window does not wake for another. A program with several windows calls it on each
  with a short `wait`.
- The clipboard carries text and PNG pictures, not formatted text, files or other kinds of pictures.
- Mouse cursors of the program's own are not there yet, nor is the other end of a pen, which erases:
  it counts as the pen. Nothing can be dragged out of a window into another program.
- On Linux the program that files are dragged from has to speak version 5 of the protocol XDND or
  an earlier one, as GTK, Qt and the file managers do. No one has dropped a file on a window of a
  Mac by hand yet.
- No one has tried a real tablet yet. The pen was tested with events made for it.
- On Linux, a program whose screen goes away, such as when the desktop session ends, ends at once
  with the exit status 1. Nothing is raised and no `__del__` runs, so save work as it is done, not
  only when the window closes.
- `print` and errors go to the terminal that started the program, as always.
