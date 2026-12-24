# 0107. A program asks its controls what happened, and no control stores a function

Status: Accepted for the preview in 1.0.0 (the chief designer, 2026-12-23)
Date: 2026-12-23
Roadmap: D.35, 4.6.8, 4.6.10

## Context

In Python a button gets a function to call later, `command=self.save`, and that function can change
anything it can see. In Baryon every value has one owner. A function stored in a button cannot also
hold on to the document that the rest of the program changes. Rust programs meet the same wall and
wrap their data in shared boxes checked while the program runs, which Baryon does not have.

## Decision

1. **Events are values, and a control says when it was used.** The data stays in the program's own
   variables:

   ```python
   while ui.frame():
       if ui.button("Blur"):
           picture = blurred(picture, radius)
       radius = ui.slider("Radius", radius, 0.0, 50.0)
   ```

   This is called immediate mode; Dear ImGui is its best-known library. It needs nothing new in the
   language.
2. **`ui.frame()` sleeps** until something happens in the window, then gives `True` for one more
   turn of the loop, and `False` once the person has closed the window. A program that draws all the
   time says so, `ui.frame(wait=0.0)`, and one with a clock to show gives the time to wait at most.
   After a control was used, the loop turns once more without waiting, so that what comes earlier in
   the window shows the new values.
3. **Controls are told apart by kind and label, and by order among equals.** Two buttons named
   "Delete" are two buttons. In a list whose rows come and go, the program gives each a `key`,
   `ui.button("Delete", key=layer.name)`, so the keyboard and a drag stay with the right one.
4. **Row 4.6.10's "tkinter's names where they map" is dropped**, since few would. The names are the
   library's own.
5. The deep learning library (4.4) decides its own form of stored functions.

## Alternatives

**Stored plain functions that get the program's data**, `button.command = blur` with
`blur(app: InOut[App])`. Closest to tkinter. It needs functions in struct fields and makes every
program put its data in one struct. It can be added beside this, for Matplotlib's `mpl_connect`.

**Functions that carry their own data**, closures or a struct with `__call__` behind `Dyn`. Closest
to Python. It needs trait objects (3.5), and two handlers still could not change one document.

## Consequences

- The first controls do not wait for stored handlers (4.6.8) or trait objects (3.5).
- A tkinter program is reshaped to become a Baryon one, not renamed.
- A layout in which a control's size depends on what comes after it is harder in this style.
- Changing this later keeps windows and the drawing of controls. The calls would change, and every
  program that uses them.
