# 0105. A program that builds with 1.0.0 keeps building through every 1.x release

Status: Accepted, amended 2026-12-24
Date: 2026-12-23
Roadmap: R.11

## Context

Every release so far could change the language or a library in a way that made an older program stop
building. People read the number 1.0.0 as "my programs will keep working", so the release has to
say what it promises. Four parts are too young for a promise: the image library, windows and
controls, whose designs are days old, and loops on a GPU, which have not run on a graphics card
yet.

## Decision

The chief designer decided on 2026-12-23:

1. **A program that builds with Baryon 1.0.0 keeps building with every 1.x release.**
2. **One exception:** a fix for a memory-safety bug may refuse a program that 1.0.0 accepted, when
   nothing less closes the bug.
3. **Previews are outside the promise.** Four parts may change in any release: the image library;
   the `gpu` module, with the `prange` loops that run on a graphics card; windows, the `window`
   module; and controls, the `gui` module. The first paragraph of a preview's reference page says
   that it is one.
4. **A union that a library defines, such as `Model1D`, may gain members in a 1.x release.** So a
   `match` on one should end with `case _:`, which handles a member added later. Without it, a
   program that names every member stops building when one is added.
5. **A program's own file wins over a standard module added after 1.0.0.** Today an import of a
   standard module's name is an error in a program that has a file of that name, so a release that
   added a module `audio` would stop every program with an `audio.byn` of its own. For a module
   that came after 1.0.0, the program's file is imported instead, and `baryon check` notes that a
   standard module of that name now exists. The standard library's own imports always mean the
   standard module, whatever files the program has. For the modules of 1.0.0 nothing changes.
6. **The promise covers the names the reference describes.** A name that starts with an underscore,
   or a library field, function or module that no reference page lists, may change in any release.
   A program can reach many such names, and without this rule no library could change how it works
   inside, not even to become faster.

The [language reference](../reference/README.md#what-100-promises) states the same for readers.

Point 5 was settled by the coordinator on the same day, as what point 1 needs; the chief designer
can change it. It is built with the first module that a 1.x release adds (roadmap 1.5.1).

## Consequences

- From 1.0.0 on, a rule that refuses more programs, or a changed or removed name in a library
  outside the previews, waits for 2.0.0 unless it is a memory-safety fix. Additions stay free.
- The reference is the contract, so every name a program is meant to use is on a page. A public name
  that is missing there is a mistake in the documentation.
- A design that is not ready to be kept ships as a preview or not at all.
- The promise is about building. A fix for a wrong result still changes the result, and the release
  notes list it.
- A release whose fix refuses programs says so in its notes, with the change a program needs.

## Amendment, 2026-12-24: `constants` follows point 5 one release early

The chief designer accepted this amendment on 2026-12-24.

1.0.0 has a module `constants`, SciPy's physical constants as plain numbers (roadmap 3.36.6). Many
physics programs have a `constants.byn` of their own, which the rule for the modules of 1.0.0
([decision 0046](0046-plotting.md), amendment of 2026-11-13) would refuse. So for this one module
the rule of point 5 holds from 1.0.0 on: the program's own file wins, `baryon check` notes that the
library has a module of that name, and the library's own imports always mean the standard module.
Every other module of 1.0.0 keeps the rule of decision 0046.

## Amendment, 2026-12-26: a fifth preview

The chief designer accepted [decision 0126](0126-large-arrays-on-disk.md) on 2026-12-26. Its point 8
makes the `scratch` module, which came after 1.0.0, a fifth preview beside the four of point 3. By
point 5 a program's own `scratch.byn` wins over it.
