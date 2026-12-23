# Regular expressions: design note

How Baryon's `re` module will work (roadmap 3.26): which engine matches the text, what happens
with the patterns that make other engines hang, what is built first, and how it is checked. The
module has Python's names, Python's pattern syntax and Python's choice of match. It is written in
Baryon.

A *regular expression* is a pattern that describes text: `\d+` is one or more digits. A *group* is
a part of a pattern in parentheses, whose text can be read on its own afterwards.

Every figure below was measured on 2026-12-23 with Python 3.13.18, on a shared cloud machine.

## What is needed

The patterns written out in the source of four libraries, tests left out, counted by a script:

| Library | Patterns |
| --- | --- |
| AstroPy 8.0.3 | 105 |
| Matplotlib | 27 |
| SciPy 1.18.1 | 22 |
| Photutils 3.1.1 | 2 |

- **Used:** sets, `\d \s \w`, greedy and lazy repeats, groups with and without names,
  alternatives, `^ $ \A \Z`, and a few lookaheads and lookbehinds, which test the text before or
  after a position without taking it.
- **Not used by any:** backreferences (`\1`, "the same text again"), atomic groups, possessive
  repeats and conditional groups. Three patterns work on bytes.
- **Flags:** `VERBOSE` (18 times in AstroPy), `IGNORECASE`, `MULTILINE`, `DOTALL`.
- **Groups that may take no part.** In `(a)|b` the group is absent when `b` matches. Of the 181
  groups in AstroPy's written-out patterns, 84 may be absent, in 32 patterns.

## The engine

There are two families of engine:

| | Follows one path, and backs up when it fails | Follows every path at once |
| --- | --- | --- |
| Examples | Python, Perl, Java | RE2, Go, Rust's `regex` |
| Which match | The first in the pattern's order | The same, with extra bookkeeping |
| Lookaround, backreferences, atomic groups | Yes | No |
| Worst case | Time that doubles with each character | Text length times pattern length |

Python's syntax includes lookaround, and AstroPy uses it, so the second family alone cannot do the
job. Baryon takes the first and removes its worst case.

The module works in three steps, each in its own file:

1. **The parser** turns the pattern into a tree and reports Python's messages for a bad one, such
   as `missing ), unterminated subpattern at position 0`.
2. **The compiler** turns the tree into a list of simple instructions. A counted repeat, `x{2,4}`,
   becomes copies of `x`. A repeat of one character or set, by far the commonest, stays one
   instruction.
3. **The matcher** runs the instructions over the text's characters. The positions to go back to
   are in a list, not in nested calls, so a long text cannot overflow the stack.

## Patterns that explode

`(a+)+$` on a run of `a`s and a final `!` cannot match, and an engine that backs up tries every way
to divide the `a`s first. Python takes 0.003 s for 16 of them, 0.04 s for 20 and 0.7 s for 24. A
commoner case is milder: searching for `\s+$` in a line of spaces that ends in a letter takes four
times as long for twice the spaces, 52 ms for 4,000.

The matcher avoids both by remembering. A path's future depends only on the instruction it is at
and the position in the text, not on how it got there. So when the same pair comes up a second
time, the first visit has failed already, and the path is dropped at once. No pair is followed
twice, so the time is at most the text's length times the pattern's. The result is unchanged: only
paths known to fail are dropped.

- **It costs nothing until it is needed.** The memory, one bit for each pair, is made only when a
  search has taken many more steps than the text and pattern have characters.
- **A repeat whose body can be empty,** such as `(a*)*`, also depends on whether the current pass
  has moved. That is part of the pair.
- **Lookaround and atomic groups** run as small searches of their own. What such a search learns
  is kept only when it fails, since a success may be needed again. The bound is then a power of
  the length, never a doubling. Without nesting it is the square.
- **Backreferences are the exception.** Their future does depend on the past, and no engine is
  known that avoids the doubling. A pattern with one runs without the memory, as in Python.
- **Very large counts,** such as `(\d\d){1,1000000}`, would make a very long instruction list.
  Past a fixed limit the pattern is refused with a message. Python accepts it.

## The engine as built

The engine agreed with Python on every case tried: 900,000 random patterns and texts, 19,000 longer
texts, and 79,331 texts for the 534 patterns of the libraries. Building it settled some points:

- **A possessive repeat of a group** keeps each pass as it first matches, so `(?:a+){2}+` never
  matches `aa`. Python's manual says otherwise, but Python 3.13 does this, and so does Baryon.
- **`\B` fails in an empty text,** as in Python 3.13. Python 3.14 changes that.
- **Limits.** Parentheses nest 400 deep, where Python stops near 500. A pattern may have a million
  numbers of instructions. States are not marked when their marks would take more than 1 GB.
- **No `FutureWarning`** for a set such as `[[a]`, whose meaning Python may change one day.

Times of one use, in microseconds, with `--release`, on one core of a shared machine that varies by
half between runs. Python's include making its `Match`; Baryon's include reading the text:

| Pattern | Text | Baryon | Python 3.13 |
| --- | --- | --- | --- |
| A number with an exponent | 13 characters | 0.5 | 0.7 |
| The value of a FITS card, AstroPy's own | 68 characters | 3.2 | 4.5 |
| An ISO date and time | 23 characters | 0.4 | 0.4 |
| All words, `\w+` | 32,500 characters | 300 | 1,840 |
| All of `lazy` | 32,500 characters | 75 | 55 |
| `\s+$`, no match | 4,000 spaces and a letter | 450 | 90,000 |
| `(a+)+$`, no match | 4,000 letters and `!` | 1,400 | never ends |

Preparing a pattern takes 3 to 130 microseconds, where Python takes 10 to 300.

## What comes first

| Step | Contents |
| --- | --- |
| 0 | The engine, for all of the syntax for text but `\N{name}`: built, in internal files |
| 1 | Built: `compile`, `try_compile`, `match`, `search`, `fullmatch`, `findall`, `finditer`, `sub`, `split`, `escape`; `Pattern` and `Match`; the flags `I`, `M`, `S`, `X` and `A` |
| 2 | `m[1]`, with indexing on classes (roadmap 3.34.3), and what the first users ask for |
| 3 | Patterns and text in bytes, `\N{name}`, and `warnings` and `bytest` filters that take patterns |

Step 1 runs every written-out text pattern found in AstroPy, Photutils, Matplotlib and SciPy.

Differences from Python that follow from Baryon itself:

- **No hidden cache.** `re.search(pattern, text)` prepares the pattern on every call, since a
  module holds no changing state. A loop should call `re.compile` once, before it starts.
- **Flags are plain integers** with Python's values. `re.I | re.M` works, and prints as `10`.
- **Positions count characters,** as in Python.

## What was settled

Three questions had more than one good answer. They were settled on 2026-12-23, and the chief
designer may still change them.

1. **A bad pattern stops the program, with Python's message.** Python raises `re.PatternError`. In
   Baryon an error that a function can raise must be handled at every call, so
   `re.search(r"\d+", line)` would need a `try`, though its pattern is written in the program and is
   right or wrong for good. For a pattern that a user types there is one function Python lacks,
   `re.try_compile(pattern)`, which raises `re.PatternError`.
2. **`m.group(1)` gives `str | None`,** `None` for a group that took no part, so the compiler points
   out the check where absence matters. Python's second spelling, `m[1]`, gives `str` and stops the
   program when the group is absent, so `float(m[1])` stays short where that cannot happen. It
   needs indexing on classes (roadmap 3.34.3) and comes with it.
3. **`findall` gives a list of texts.** For a pattern with two groups or more, where Python gives
   tuples, the program stops with a message that points to `finditer`.

## How it is checked

- **Python's own results.** A script runs patterns and texts through Python 3.13's `re` and
  records the match, every group's position, and the message for a bad pattern. The tests compare
  3,324 recorded cases: random patterns, and written ones for each message.
- **Every function of the module** is compared with Python in the same way, on 1,200 recorded cases,
  and on 100,000 outside the repository.
- **The patterns the libraries use** are compared outside the repository, on texts made to fit or
  nearly fit them: 534 patterns, those written out in the four libraries and those that AstroPy
  and Photutils build when they are imported.
- **Explosions.** Known bad patterns run on long texts with a limit on the steps taken, not on the
  time, so the test gives the same answer on every machine.
- **Speed.** Release builds are timed against Python on AstroPy's patterns. Results go in the
  module's reference page.
- **Character tables.** Which characters are letters, digits and spaces, and which pairs differ
  only in case, come from the Unicode version Python 3.13 uses, 15.1.0.
