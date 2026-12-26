# 0089. The standard library may call system and GPU vendor libraries, hidden from users

Status: Accepted
Date: 2026-12-13 (points 3 and 4 added 2026-12-23, point 5 on 2026-12-25; point 6
proposed 2026-12-26)
Roadmap: D.30, 4.5.2, 4.6.1, 4.8.99, 4.8.136

## Context

[Decision 0012](0012-no-ffi-in-mvp.md) gives Baryon no foreign function interface that users
can reach. Its second point lets the standard library reach libm, BLAS and LAPACK "through an
internal mechanism that user code cannot name". The opt-in system BLAS of `--blas` (roadmap
3.10.2) is such a call.

On 2026-12-06 the chief designer decided D.30: Baryon's windowing, GUI, plotting and shader
libraries are written in Baryon and call the operating system's and GPU vendors' own libraries
directly (Cocoa, X11 and Wayland, Metal, Vulkan and OpenGL, CUDA). No third-party toolkit such as
GLFW, Tk or Qt is wrapped, and users see no interop. The GPU backends of roadmap row 4.5 need the
same, whichever D.28 picks first; the first one is in release 0.5.0.

That goes beyond 0012 in two ways. The libraries are not libm or BLAS, and the code that calls
them is Baryon standard-library code, not only the Rust runtime that
[decision 0021](0021-runtime-crate-and-unsafe-code.md) allows `unsafe` in. On 2026-12-13 the
chief designer answered card 173 with "Standard library, hidden from users", which states the
two points below, so the answer approves them.

## Decision

1. **The standard library may declare system and vendor functions.** Baryon code in the
   standard library may declare functions of the operating system's libraries and of GPU
   vendors' drivers and call them, through a mechanism that user code cannot name. The Rust
   runtime keeps its own way to call them under decision 0021.
2. **Decision 0012 stands for users.** A user's program cannot declare or call a foreign
   function, in any form. Users get safe Baryon APIs, such as a window or a device array, and
   never a raw system call. A user-facing interface stays where 0012 puts it, in Phase 4.

3. **The first GPU backend calls the driver from the runtime** (added 2026-12-23, card 241). The
   functions of Vulkan that row 4.5.2 needs are declared in one module of the Rust runtime,
   `crates/runtime/src/gpu`, from the Vulkan specification, and not in Baryon. Three rules keep
   the calls safe:
   - They follow [decision 0021](0021-runtime-crate-and-unsafe-code.md)'s rules for `unsafe`: each
     block does one unsafe thing and says why it is sound.
   - No Vulkan type leaves the module. Compiled code calls a few `baryon_rt_gpu_...` functions with
     integers and pointers, as it calls the rest of the runtime.
   - Nothing is linked. The runtime opens `libvulkan.so.1` when a program first asks for a device,
     so a program runs on a machine without it, and asking for a device there is a `DeviceError`.

4. **Windows are called from the runtime too** (accepted by the chief
   designer on 2026-12-23, for the preview in 1.0.0; D.30, roadmap 4.6.6). The
   functions of Xlib, and later of AppKit, are declared in `crates/runtime/src/window`, one module
   for each system behind one `Window`, under the three rules of point 3. Xlib comes first because
   every Linux desktop accepts it, a Wayland one through XWayland. `<std>/window.byn` reaches it
   through a few functions declared with `@builtin`
   ([0072](0072-builtin-declarations.md)), which take numbers, a `str` and arrays.

5. **Windows may use the system's clipboard** (accepted by the chief designer on 2026-12-25, for the
   preview). `Window` copies and pastes text and PNG pictures through the same libraries as point 4,
   and no new one. Baryon reads the clipboard only when the program asks for what is on it. As
   programs in other languages can, a program may ask at any time; Baryon shows no question to the
   person. What is pasted comes from another program and is not trusted:
   - At most 256 MB are read, in pieces that are counted as they come.
   - On Linux another program has one second from the question to the last byte. A Mac's system
     answers itself, and has a limit of its own.
   - The runtime hands over plain bytes. Text is checked to be UTF-8, and pictures are read by
     Baryon's own PNG reader, which in the photo editor takes at most 64 million pixels.

   GitHub's Mac tests the Mac side. Wayland's own protocol is not used: there it goes through
   XWayland, and that has not been tried.

6. **Windows may use X11's input extension** (proposed on 2026-12-26, for the preview; card 303). On
   Linux the pressure and the tilt of a tablet's pen come only through the functions of `libXi`, a
   library of the X.Org project as Xlib is. `crates/runtime/src/window/x11/pen.rs` declares the four
   that it needs, under the three rules of point 3. A window asks only the pens of tablets, and only
   for what they do in the window itself. Without the library or a tablet a window works as before.
   AppKit tells the same on a Mac, with no new library.

How calls that the standard library declares in Baryon are kept safe is not decided here. No row
needs them before the graphics rows (4.6), and they come to the chief designer by card.

**Proposed, for the chief designer's next card.** How the calls are kept safe, as decision 0021
keeps the runtime safe: the unchecked part is contained in the standard library, every use of it
is visible and explained, and it is reviewed and tested like the runtime, so the ownership
checker's guarantees hold for every program that passes `baryon check`. Concretely:

- Declarations live only in standard-library files, and each one says what it calls and why.
- Each declared function is reached only through a Baryon wrapper in the standard library. That
  wrapper is the only code that passes pointers, lengths or handles across, and it documents
  what it relies on, as a `// SAFETY:` comment does in the runtime.
- Users call only the wrappers.
- Each wrapper is tested like the runtime: unit tests, and a run under Valgrind on Linux where
  the library exists there.

**Left to later cards as well.** How a declaration is written and how the compiler checks it, which
types may cross the boundary and how they map onto C's, and how a declared library is found and
linked are not decided here. They come to the chief designer by card, with the rules proposed above,
before the first row that needs them (in 4.6) writes code. This record is amended with the
answers.

## Consequences

- The first GPU backend (4.5.2) and the 4.6 rows can be written in Baryon with no change to what
  users may do. 0012's rule for users is unchanged.
- The standard library takes on part of the runtime's job, so its foreign calls get the same
  review: a reviewer can list every one of them by its declarations.
- The first GPU backend adds no linked library: a program that uses no GPU never opens the driver.
- Until the cards above are answered, no standard-library file declares a foreign function.
- `--blas` (3.10.2) and the runtime's libm calls stay as they are, under 0012 and 0021. A later
  record may move them to this mechanism.
