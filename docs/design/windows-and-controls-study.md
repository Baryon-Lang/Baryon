# Windows, drawing and controls: a study

Roadmap 4.6.1, December 2026. What the image editor (4.8.27 on), interactive plots (4.6.9) and the
black hole programs (4.6.11 and 4.6.12) need from windows, input, drawing and buttons, how it fits
ownership, and a recommendation for each open decision, D.30 to D.35. The times are measured on a
4-core Linux machine, on an X11 screen kept in memory, so they leave out what a real display adds.

## Summary

| Decision | Recommendation | Holds up |
| --- | --- | --- |
| D.30, system libraries | Decided on 2026-12-06 and in [0089](../decisions/0089-system-libraries-hidden-from-users.md). What was left, who makes the calls: the Rust runtime, as for the GPU driver. X11 first on Linux, AppKit on a Mac, Wayland's own protocol later | 4.6.6 |
| D.31, drawing API | The processor first. On a GPU: Vulkan on Linux and Metal on a Mac | 4.6.7 |
| D.32, shaders | Written in Baryon, `prange` loops first | 4.6.7 |
| D.33, controls | Drawn by Baryon ([0106](../decisions/0106-baryon-draws-its-controls.md), Proposed) | 4.6.10 |
| D.34, image library | Answered: [0102](../decisions/0102-image-library-named-images.md) | Nothing |
| D.35, event handlers | A program asks what happened; nothing is stored ([0107](../decisions/0107-a-program-asks-its-controls.md), Proposed) | 4.6.9 and 4.6.10 |

## An editor does not have to wait for GPU drawing

Showing a picture the processor made:

| Picture | Time |
| --- | --- |
| 1920 by 1080, whole | 1.9 ms |
| 3840 by 2160, whole | 12 ms |
| 256 by 256, a part | 0.02 ms |

A screen shows a new frame every 16.7 ms, and an editor redraws only what changed. So GPU drawing
(4.6.7) can follow the first editor, and D.31 and D.32 with it.

Shared memory between the program and the X server saves about a fifth of the time (9.9 ms for the
4K picture). It is left out: it needs a second library and does not work over a network.

## Windows (D.30)

**Who calls the system.** The runtime can, under the rules
[0021](../decisions/0021-runtime-crate-and-unsafe-code.md) and
[0089](../decisions/0089-system-libraries-hidden-from-users.md) already have, or Baryon library
files could through a new form of declaration. The second needs C's types and callbacks in the
compiler, for AppKit's sake, and buys nothing a user sees. The runtime's part stays small: open,
close, show pixels, next event. Everything above it is Baryon.

**X11 before Wayland.** An X11 program runs on every Linux desktop, through XWayland where the
desktop is Wayland's. On a Wayland screen with scaling it can look soft, which is the reason to add
Wayland's own protocol later (4.6.6.3).

**What a window gives.** Events as plain values, in a list. A program that waits for them sleeps.

## Drawing on a GPU (D.31 and D.32)

OpenGL is deprecated on a Mac and stops there at 4.1, without compute shaders. Vulkan on a Mac needs
another party's layer over Metal, and [0093](../decisions/0093-gpu-backends-and-device-arrays.md)
already plans a Metal backend. So: Vulkan on Linux and Metal on a Mac, each reusing the backend that
computes. The price is two drawing backends.

A `prange` loop over an image on a GPU is what a compute shader does, and it exists. Triangles need
two more kinds of shader. Those come as marked Baryon functions, with a record of their own.

## Controls (D.33) and how a program reacts (D.35)

The records give the reasons. In short: Linux has no controls of its own, so Baryon has to draw a
set anyway; and a function stored in a button cannot also reach the document that the rest of the
program changes, because every value has one owner.

A program with controls looks like this:

```python
import gui


def main() -> Raises[None, WindowError]:
    ui = gui.open("Orbit", 400, 300)
    mass = 1.0
    while ui.frame():
        mass = ui.slider("Mass", mass, 0.1, 10.0)
        if ui.button("Reset"):
            mass = 1.0
```

## What nobody has checked

- Any of this on a Mac. The AppKit code compiles for one; nobody has run it.
- A real display, tablets, several screens at once, and input methods for Chinese or Japanese.
- How much work a screen reader's side is. 0106 keeps what one needs.
