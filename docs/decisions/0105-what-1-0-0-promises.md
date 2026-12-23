# 0105. A program that builds with 1.0.0 keeps building through every 1.x release

Status: Accepted
Date: 2026-12-23
Roadmap: R.11

## Context

Every release so far could change the language or a library in a way that made an older program stop
building. People read the number 1.0.0 as "my programs will keep working", so the release has to say
what it promises. Two parts are too young for a promise: the image library, whose design is days
old, and loops on a GPU, which have not run on a graphics card yet.

## Decision

The chief designer decided on 2026-12-23:

1. **A program that builds with Baryon 1.0.0 keeps building with every 1.x release.**
2. **One exception:** a fix for a memory-safety bug may refuse a program that 1.0.0 accepted, when
   nothing less closes the bug.
3. **Previews are outside the promise.** The image library and the `gpu` module, with the `prange`
   loops that run on a graphics card, may change in any release. The first paragraphs of a
   preview's reference page say that it is one.
4. **A union that a library defines, such as `Model1D`, may gain members in a 1.x release.** So a
   `match` on one should end with `case _:`, which handles a member added later. Without it, a
   program that names every member stops building when one is added.

The [language reference](../reference/README.md#what-100-promises) states the same for readers.

## Consequences

- From 1.0.0 on, a rule that refuses more programs, or a changed or removed name in a library
  outside the previews, waits for 2.0.0 unless it is a memory-safety fix. Additions stay free.
- A design that is not ready to be kept ships as a preview or not at all.
- The promise is about building. A fix for a wrong result still changes the result, and the release
  notes list it.
- A release whose fix refuses programs says so in its notes, with the change a program needs.
