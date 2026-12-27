# Regular expressions: `re`

[What builds today](status.md#regular-expressions) says which parts of this chapter the compiler
builds into programs yet.

A *regular expression*, or pattern, describes text: `\d+` is one or more digits. The `re` module
finds the parts of a text that a pattern describes, takes them out, replaces them or splits the text
at them. It has Python's names, reads Python's patterns and finds the match Python finds.

```python
import re


def main() -> Raises[None, ValueError]:
    line = "2026-12-23 exposure 0042 took 30.125 s"
    m = re.search(r"exposure (?P<number>\d+) took ([\d.]+) s", line)
    if m is not None:
        print(m.group(), m.span())
        print(m["number"], float(m[2]) / 2.0, m.groups())
    print(re.findall(r"\d+", line))
    print(re.sub(r"(\d+)-(\d+)-(\d+)", r"\3.\2.\1", line))
    print(re.split(r"\s+", "a  b c"))
```

This prints:

```text
exposure 0042 took 30.125 s (11, 38)
0042 15.0625 ['0042', '30.125']
['2026', '12', '23', '0042', '30', '125']
23.12.2026 exposure 0042 took 30.125 s
['a', 'b', 'c']
```

Write a pattern as a raw string, `r"\d"`, so that its backslashes reach `re` as they are.

## Functions

| Function | What it gives |
| --- | --- |
| `re.search(pattern, string, flags=0)` | The first match anywhere in `string`, a `Match`, or `None` |
| `re.match(pattern, string, flags=0)` | The match that starts at the start of `string`, or `None` |
| `re.fullmatch(pattern, string, flags=0)` | The match that takes the whole of `string`, or `None` |
| `re.findall(pattern, string, flags=0)` | The texts of all matches, a `list[str]`; for a pattern with one group, the texts of that group, `""` where it took no part |
| `re.finditer(pattern, string, flags=0)` | All matches, a `list[Match]` |
| `re.sub(pattern, repl, string, *, count=0, flags=0)` | `string` with `repl` in place of each match, or of the first `count` |
| `re.subn(pattern, repl, string, *, count=0, flags=0)` | What `sub` gives, and how many matches were replaced |
| `re.split(pattern, string, *, maxsplit=0, flags=0)` | The texts between the matches, with those of the pattern's groups between them |
| `re.escape(text)` | `text` with a backslash before each character that has a meaning in a pattern, so that it matches itself |
| `re.compile(pattern, flags=0)` | A `Pattern`, ready to use many times |
| `re.try_compile(pattern, flags=0)` | The same, but raises `re.PatternError` for a pattern that breaks the rules |

Matches are found from left to right, and none lies over another. In `sub`, `repl` is a text in
which `\1` or `\g<1>` stands for the text of a group and `\g<name>` for that of a named one, or a
function that takes the `Match` and gives the text to put there:

```python
import re


def doubled(m: re.Match) -> str:
    return f"{2 * m.end() - 2 * m.start()}"


def main():
    print(re.sub("a+", doubled, "a-aa-aaa"))  # 2-4-6
```

## `Pattern` and `Match`

Preparing a pattern takes several times as long as using it on a line of text, and Baryon keeps no
hidden store of patterns it has seen, as Python does. So call `re.compile` once, before a loop, and
use the `Pattern` in it. It has the functions above as methods, without `pattern` and `flags`:
`search`, `match`, `fullmatch`, `findall`, `finditer`, `sub`, `subn` and `split`. The first five
also take `pos` and `endpos`, between which to look. `p.pattern`, `p.flags`, `p.groups` and
`p.groupindex` say what it was made from, how many groups it has and what their names are.

A `Match` says where the pattern matched. A group is given by its number or its name, and group 0 is
the whole match.

| Member | What it gives |
| --- | --- |
| `m.group()` | The text of the whole match, a `str` |
| `m[1]`, `m["name"]` | The text of a group, a `str`. It stops the program and names the group when the group took no part, as an index past the end of a list does |
| `m.group(1)`, `m.group("name")` | The same text, for a group that may be absent: a `str \| None`, which is `None` when it took no part, as the first group of `(a)\|b` when `b` matches |
| `m.groups()`, `m.groupdict()` | The texts of all groups, and of the named ones by name, `None` for one that took no part; `m.groups("")` puts `""` there, and gives a `list[str]` |
| `m.start(g)`, `m.end(g)`, `m.span(g)` | Where a group starts and ends, in characters, or -1 when it took no part; the whole match without `g` |
| `m.lastindex`, `m.lastgroup` | The number and the name of the group that was completed last, or `None` |
| `m.pos`, `m.endpos` | Between which places the search looked |

Use `m[1]` for a group that every match has, such as the fields of a line, and `m.group(1)` for one
in `(...)?` or beside a `|`: the compiler then asks for the test that its text is there.

```python
import re


def main() -> Raises[None, ValueError]:
    entry = re.compile(r"(?P<star>\w+) V=(?P<mag>[\d.]+)( variable)?")
    for line in ["Vega V=0.03", "Mira V=3.04 variable"]:
        m = entry.fullmatch(line)
        if m is not None:
            print(m["star"], float(m["mag"]) + 1.0, m.group(3) is not None)
```

This prints `Vega 1.03 False`, then `Mira 4.04 True`. `m[3]` would stop the program at the first
line:

```text
panic: assertion failed: the group 3 matched nothing: `group(3)` gives `None`
```

`m.lastgroup` tells which of several named alternatives matched, which makes a tokenizer short:

```python
import re


def main():
    token = re.compile(r"(?P<number>\d+(\.\d*)?)|(?P<name>[a-z]\w*)|(?P<sign>[-+*/=])")
    for m in token.finditer("flux = 2.5*counts"):
        print(m.lastgroup, m.group())
```

This prints `name flux`, `sign =`, `number 2.5`, `sign *` and `name counts`, a line each.

## Patterns

The syntax is that of
[Python's `re`](https://docs.python.org/3.13/library/re.html#regular-expression-syntax), all of it
but `\N{name}`:

- **One character:** `.`, sets such as `[a-z]` and `[^,]`, `\d`, `\s`, `\w` and their opposites
  `\D`, `\S`, `\W`, and the escapes `\n`, `\t`, `\x41`, `\u00e9` and the like.
- **Repeats:** `*`, `+`, `?`, `{2,5}`; with `?` after them as few as possible, and with `+` never
  giving back what they took.
- **Places:** `^`, `$`, `\A`, `\Z`, `\b` and `\B`.
- **Groups:** `(...)`, `(?P<name>...)`, and `(?:...)`, which is not kept; the alternatives `a|b`;
  the same text again, `\1` or `(?P=name)`.
- **Looking around:** `(?=...)`, `(?!...)`, `(?<=...)` and `(?<!...)`, which test the text before or
  after a place without taking it; and `(?>...)`, which is never tried another way.
- **Choices by a group:** `(?(1)yes|no)`.

| Flag | What it does |
| --- | --- |
| `re.IGNORECASE`, `re.I` | Large and small letters match each other |
| `re.MULTILINE`, `re.M` | `^` and `$` also match at the start and end of each line |
| `re.DOTALL`, `re.S` | `.` matches a newline too |
| `re.VERBOSE`, `re.X` | Spaces and `#` comments in the pattern are skipped |
| `re.ASCII`, `re.A` | `\w`, `\d`, `\s` and `\b` go by ASCII alone, not all of Unicode |
| `re.UNICODE`, `re.U` | They go by all of Unicode, as every pattern does by itself |
| `re.NOFLAG` | No flag, the default: 0 |

Join flags with `|`, as in `re.I | re.M`, or write them in the pattern, `(?im)...`.
`re.A` together with `re.U`, which asks for all of Unicode as every pattern does by itself, breaks the
rules, and so does Python's flag for `bytes`, 4.

## A pattern that breaks the rules

A pattern written in a program is right or wrong for good, so a wrong one stops the program, with
Python's message:

```text
panic: assertion failed: re.PatternError: missing ), unterminated subpattern at position 0, in the pattern '(a'
```

For a pattern that a user types, use `re.try_compile`, which raises instead. The error has Python's
`msg`, `pattern` and `pos`, and `message`, the whole of it. `pos` is -1, where Python has `None`,
when the message is about no single place:

```python
import re


def main():
    try:
        p = re.try_compile("[a-")
        print(p.groups)
    except re.PatternError as error:
        print(error.message)  # unterminated character set at position 0
```

## Cost

A search reads the whole text into characters first, 5 bytes for each, or up to 16 when the text
holds more than ASCII, and then takes a time that grows with the text's length times the pattern's.
Patterns such as `(a+)+$`, which make Python take twice as long for each further letter, end at
once; the
[design note](../design/regular-expressions-design.md#patterns-that-explode) says how. A pattern
that names a group again, `\1`, is the exception, as in Python.

Since each call reads the text again, walking through a long text with `p.match(text, pos)` in a
loop takes a time that grows with the square of its length. Use `finditer`, which reads it once.

Times with `--release`, on one core of a shared machine, the text being the line
`2026-12-23T19:21:16.250 INFO  exposure 0042 took 30.125 s` or 20,000 of them:

| Use | Baryon | Python 3.13 |
| --- | --- | --- |
| `p.search(line)` with three groups | 2.7 µs | 1.7 µs |
| `p.search(line)` with none | 1.5 µs | not measured |
| `re.findall(r"\w+", text)`, 240,001 words | 28 ms | 31 ms |
| `re.sub(r"(\d+)-(\d+)", r"\2/\1", text)` | 41 ms | 31 ms |
| `re.split(r"\s+", text)` | 13 ms | 26 ms |

## Differences from Python

| Python | Baryon | Why |
| --- | --- | --- |
| A bad pattern raises `re.PatternError` everywhere | It stops the program; `re.try_compile` raises | An error that a function can raise is handled at every call, and `re.search(r"\d+", line)` should need no `try` |
| `re.A \| re.U`, or the flag 4, raises `ValueError` | It is an error like any other in a pattern, `re.PatternError` | One kind of error to catch |
| `m.group(1)` is a `str`, or `None` | It has the type `str \| None`, so check it before use, or write `m[1]`; `m.group(0)` too, so write `m.group()` | The compiler points out where a group may be absent |
| `m[1]` is the same, and gives `None` for a group that took no part | It is a `str`, and stops the program when the group took no part | A line's fields are read without a test for each, and a mistake is never silent |
| `findall` gives tuples for a pattern with two groups or more | It stops the program: use `finditer` | A function has one result type, and the pattern is read when the program runs |
| `split` puts `None` in the list for a group that took no part | It stops the program: write `(?:...)`, or use `finditer` | The list is a `list[str]` |
| `if m:` | `if m is not None:` | A condition is a `bool` |
| `m.groups()` is a tuple | A list | The number of groups is not known when compiling |
| `finditer` finds the next match when the loop asks | It gives a list of all matches | Baryon has generators only [inside a call that uses them up](built-in-functions.md#generators) |
| `m.string`, `m.re`, `m.regs`, `m.expand(...)` | Left out: `m` holds the texts of its groups alone | A list of matches would hold as many copies of the text |
| `m.group(1, 2)` | `m.group(1)` and `m.group(2)` | |
| `re.sub(p, r, s, 1)`, which Python 3.13 warns about | `count=1`, `maxsplit=1` and `flags=...` are written with their names | A flag in the place of `count` is a silent bug |
| `re.search(compiled, text)` | `compiled.search(text)` | |
| Patterns are kept in a hidden store | `re.compile` once, before a loop | A module holds no changing state |
| `re.I \| re.M` prints `re.IGNORECASE\|re.MULTILINE` | `10`: flags are whole numbers | |
| Patterns in `bytes`, `re.LOCALE`, `re.DEBUG`, `\N{name}` | Not built | No use found in the libraries ported so far |

Three limits are Baryon's own: parentheses nest 400 deep, a pattern may expand to a million numbers
of instructions, and there is no `FutureWarning` for a set such as `[[a]`.

## Validation

The matches, groups and messages of 3,324 patterns and texts, and the results of 1,200 in every
function above, are those of Python 3.13.18, and are tests. Outside the repository the module agreed
with Python on 100,000 more random cases, and the engine on the 534 patterns of AstroPy, Photutils,
Matplotlib and SciPy.
