# 0120. `baryon run` keeps the programs it builds

Status: Accepted (chief designer, 2026-12-24)
Date: 2026-12-24
Roadmap: 2.40

## Context

Of 31 everyday scripts, each runs faster than in Python once it is built. With `baryon run`, 27 of
them take longer than Python from start to finish, because every run builds the program first, also
when nothing has changed since the last one. Python keeps its compiled modules in `__pycache__`, and
`go run` keeps its programs in the user's cache folder.

Milliseconds from start to finish on four cores, debug builds:

| Program | First run | Second run | The same in Python |
| --- | --- | --- | --- |
| `print("hello")` | 144 | 4 | 21 |
| Seven lines with `SkyCoord` | 1,152 | 4 | not measured |
| `aperture_photometry` example | 1,111 | 5 | not measured |

[Decision 0050](0050-incremental-builds.md) chose `baryon watch` over a cache of object files on
disk, and named "no new files on the user's disk" as a consequence. It looked at the time of a
build after an edit, where a cache on disk spares little. This record is about a run after no edit
at all, where it spares everything. It leaves files on the disk all the same, so the chief designer
decided.

## Decision

1. `baryon run` keeps the finished program under the user's cache folder: `~/.cache/baryon/run`, or
   in `$XDG_CACHE_HOME` when that is set, and `~/Library/Caches/baryon/run` on macOS. It starts a
   kept program instead of building when nothing that could change the program differs.
2. The source is compared by its text and never by its time. `baryon`, its library, `clang`, the
   linker and the system's C library are compared by where they are on the disk, their size, and
   when they last changed. Where a build may read something that is not compared, as with `--blas`,
   nothing is kept. When in doubt, `baryon run` builds.
3. The programs take at most 512 MB together. The ones used longest ago go first.
4. A program is started only when it and its folders belong to the user and nobody else may write
   to them, and when no other user may rename a folder above them. The cache folder may itself be a
   link, as on clusters. Nothing is created in a folder of another user, which matters under `sudo`,
   or on a disk that cannot lock files. Any trouble with the files means a normal build, never an
   error.
5. There is no option and no command for it. Deleting the folder is safe at any time.
6. `baryon build`, `baryon test` and `baryon watch` keep working from nothing, as decision 0050
   says.

## Consequences

- The second run of a small script is faster than Python's. The first one is as slow as before.
- `baryon run` leaves files on the user's disk, up to 512 MB of them, with copies of the source in a
  folder that only the user can read.
- A build that starts to read something new, such as a library named by the program, must add it to
  what is compared, in `crates/driver/src/kept/inputs.rs`. Forgetting it would start an outdated
  program.
