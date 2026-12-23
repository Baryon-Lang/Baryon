# 0106. Baryon draws its buttons, menus and fields itself

Status: Accepted for the preview in 1.0.0 (the chief designer, 2026-12-23)
Date: 2026-12-23
Roadmap: D.33, 4.6.10

## Context

A program with a window needs buttons, sliders and text fields.
[Decision 0089](0089-system-libraries-hidden-from-users.md) rules out wrapping Tk, GTK or Qt. Linux
has no controls of its own: X11 and Wayland give a window and input. A Mac has them, in AppKit.

## Decision

1. **Baryon draws its controls**, in Baryon, into the picture that a window shows. A program looks
   and lays out the same on Linux and on a Mac.
2. **Every control has a label in words**, also one that shows only a picture, and the library keeps
   for each frame what every control is, its label, its value, its place and whether it has the
   keyboard. That list is what a screen reader asks for (AT-SPI on Linux, NSAccessibility on a Mac),
   so it can be added later without changing a call a program makes.
3. **Every control works from the keyboard**: Tab moves between them, Space or Enter presses, and
   the arrows move a slider. A screen reader's "press this" is handled as the same press.
4. **Dialogs of the system may stay the system's**: choosing a file, the clipboard.

## Alternatives

**The system's controls on a Mac, Baryon's on Linux.** Mac programs look native. Baryon's set has to
be built for Linux anyway, so this is two sets to build, document and test, and programs that lay
out differently.

**One of the toolkits.** Ruled out by 0089.

## Consequences

- The special controls of an image editor, such as curves, colour wheels and layer lists, are made
  the same way as a button.
- On a Mac the controls do not look or feel quite native.
- Until the screen reader's side is built, a person who needs one cannot use these programs. Nobody
  has sized that work.
