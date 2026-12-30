# 0126. A program may keep large arrays on disk when it asks to

Status: Accepted (chief designer, 2026-12-26)
Date: 2026-12-26
Roadmap: 4.8.184

## Context

The chief designer decided on 2026-12-26 (card 302, "Only when asked"): a program may use the disk
for large arrays that do not fit in memory, only when the program asks for it or the person running
it sets a folder, and never more than half of the free disk. All other programs stay as they are.
This record settles the details.

## Decision

1. **How a program asks.** `import scratch`, then `scratch.allow()`, or `scratch.allow("/data")`
   with a folder. It raises `OSError` when the folder cannot be used. It holds for every array the
   program makes afterwards.
2. **How a person sets the folder.** `BARYON_SCRATCH=/data ./program`. This turns it on for a
   program that does not ask, and wins over the folder a program names. Set to nothing,
   `BARYON_SCRATCH= ./program`, it forbids the disk to a program that asks. A folder that cannot be
   used stops the program at the start with a message, rather than go on without it.
3. **Which arrays go there.** Only one of 64 MiB or more that is larger than what is left of the
   memory, or of the limit a container sets, less one eighth of the whole. It then lies in a file
   that the system reads and writes as parts of it are used. All else in the language stays the
   same.
4. **Which folder, when nobody names one.** `/var/tmp`, which Linux keeps on a disk. `/tmp` is held
   in memory on some systems, so it is never picked. A folder that is held in memory, or lies on
   another computer, is refused, but for one case: a folder on another computer that the person
   names with `BARYON_SCRATCH`, such as the `/scratch` of a computing cluster, when the blocks can
   be reserved there. If the connection is lost, the program waits for it.
5. **The limit.** All of a program's arrays on disk together never take more than half of what was
   free there before the first. The blocks of a file are reserved before the array is used. When an
   array does not fit in the free memory and the disk cannot take it either, because the limit is
   reached or the disk is full, the program stops at that line. The message says how much the array
   needs, which folder was tried, how much of the limit is left, and that `BARYON_SCRATCH` names
   another folder. Asking the memory for it all the same would mostly end in silence: Linux grants
   memory that it does not have, and kills the program without a word when the array is filled.
6. **Who can read it.** The file has no name in the folder and only the user's own rights, so no
   other user can open it; the computer's administrator can. It is not encrypted. It is gone when
   the array is freed or the program ends, also when it crashes or is killed. As with every deleted
   file, what was in it can stay on the disk until something else is written there. On another
   computer the file may have a name while the program runs, and stay if this computer loses its
   power. The reference says all of this.
7. **On a Mac** the call does nothing and the variable is ignored: macOS already moves memory to its
   own disk space when it runs short.
8. **It is a preview**, a fifth beside the four that decision 0105 names, outside the promise of
   1.x. A program's own file `scratch.byn` wins over the module, by point 5 of the same record.

## Consequences

- Many arrays that are each a little smaller than 64 MiB can still fill the memory together, and
  Linux then kills the program as it does today.
- A large array of zeros that is hardly written to may fit in memory, as Linux finds a page only
  when it is written. With the disk allowed and full, the program stops where it might have gone on.
- A program that does not ask pays one comparison for an array of 64 MiB or more. This is measured
  before the change goes in.
- Reading and writing go at the speed of the disk. A loop that jumps about in an array on disk can
  take hundreds of times as long as in memory. The reference shows which loops suit it.
- A disk that fails while it is read stops the program, as it would a program whose own code is read
  from it.
- New `unsafe` code in `crates/runtime/src/large_blocks/`: reserving, mapping and freeing the file,
  through functions of the C library that the runtime links already. No new library.
