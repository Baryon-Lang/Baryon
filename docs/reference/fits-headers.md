# FITS headers

A FITS header is a list of 80-character cards: a keyword, a value and a comment, such as
`EXPTIME =                 30.0 / seconds`. `fits.Header` holds one, read with
`fits.getheader(path, ext)` or made empty with `fits.Header()`, and reads, changes and writes
its cards as AstroPy 8.0.3's `Header` does (roadmap 4.2.5.5). Reading a value and setting one
with `header[key]` are under [FITS files](data-files.md#headers), and the `CHECKSUM` and
`DATASUM` cards under [Checksums](data-files.md#checksums); this page is the rest.

```python
import fits


def main() -> Raises[None, OSError | KeyError | ValueError]:
    header = fits.getheader("m31.fits")
    header.append(("OBSERVER", "Hubble", "who took it"))
    header.insert("EXPTIME", ("FILTER", "V"))
    header.add_history("divided by the exposure time")
    header["ESO DET DIT"] = 1.5
    header.rename_keyword("OBSERVER", "OBSERVR")
    header.remove("DATE", ignore_missing=True)
    header.totextfile("m31_header.txt", overwrite=True)
```

This adds a card at the end, before the commentary cards; puts `FILTER` before `EXPTIME`; adds
a `HISTORY` card; adds a HIERARCH card for a keyword longer than 8 characters; renames a card
in its place; removes one if it is there; and writes the header to a text file, a card a line,
as AstroPy writes it.

## Methods

| Method | Does |
| --- | --- |
| `fits.Header()`, `fits.Header(cards)` | an empty header, or one of the card images `cards`, each at most 80 characters, as a file holds them |
| `header.append(card, useblanks=True, bottom=False, end=False)` | adds `card` after the last card that is not commentary; with `bottom`, after the last that is not blank; with `end`, at the very end. `card` is a keyword alone, `(keyword, value)` or `(keyword, value, comment)`, the value a `str`, `int`, `float` or `bool` |
| `header.insert(key, card, useblanks=True, after=False)` | puts `card` before the card at the index `key`, or before the first card named `key`; after it with `after`. At or past the end it goes at the very end. An index counts from the end when negative, as `list.insert` counts |
| `header.remove(keyword, ignore_missing=False, remove_all=False)` | removes the first card `keyword`, or every one |
| `header.rename_keyword(oldkeyword, newkeyword, force=False)` | renames the first card `oldkeyword`, keeping its value, comment and place |
| `header.count(keyword)` | how many cards have the keyword |
| `header.index(keyword)` | the index of the first card `keyword` |
| `header.keys()` | each card's keyword, in order, as a `list[str]` |
| `header.add_comment(text)`, `add_history(text)`, `add_blank(text="")` | adds a commentary card after the last of its kind, or at the end; text longer than 72 characters goes on further cards |
| `header.tostring(sep="", endcard=True, padding=True)` | the header as text: each card's 80 characters joined by `sep`, `END`, and spaces to a whole number of 2,880, as a FITS file holds it |
| `header.totextfile(fileobj, endcard=False, overwrite=False)` | the header written to a text file, a card a line |

With `useblanks`, a blank card at the end of the header makes room for a new card, so the
header does not grow into another 2,880-byte block, as in AstroPy.

## Cards

- **Keywords.** A keyword of at most 8 characters, each a letter, digit, `_` or `-`, is a
  standard keyword, written upper case. Any other keyword of printable characters, such as
  `ESO DET DIT`, makes a HIERARCH card, `HIERARCH ESO DET DIT = 1.5`; a program may write
  `HIERARCH ` before it. A keyword with `=` in it, or `END`, stops the program, as
  [Errors](#errors) says. A header finds a keyword in any case.
- **Values** are written right-justified to column 30, a string in quotes at least 8
  characters wide, a float as Python's shortest text for it, so a file matches AstroPy's byte
  for byte.
- **Long strings.** A string too long for its card goes on over `CONTINUE` cards, each part but
  the last ending in `&`, broken between words where it can be, its comment on cards of its own,
  as AstroPy writes it. Reading joins the parts, so `header["LONGSTR"]` gives the whole string.
  `len(header.keys())` counts such a card once.
- **Commentary cards**, `COMMENT`, `HISTORY` and the blank keyword, hold text, not a value.
  `header["COMMENT"] = "text"` adds one, as in AstroPy.
- **A card that is too long** has its comment cut at 80 characters.

## Reading cards that bend the standard

`fits.getheader` reads every card as AstroPy reads it: numbers with `D` or a lower-case `e` for
the exponent or spaces inside them, `=` in a column other than 9, a lower-case keyword, a card
with no value, and a value that matches nothing, which reads as no type and raises `KeyError`
with AstroPy's message, `Unparsable card (BAD), fix it first with .verify('fix').` A card that
follows no convention AstroPy knows reads as a string, its text after column 8.

`header.tostring()` and `totextfile` write each such card fixed, as AstroPy fixes a card it read
before writing it: the keyword upper case, `=` in column 9, a number's exponent letter upper
case with no spaces, and a value that matched nothing written as a string.

## Errors

A value, keyword or comment that no FITS card can hold is a bug in the program, so it stops
the program, where AstroPy raises `ValueError` (the chief designer, card 207; decision 0065
says the same of nonsensical arguments). It does so wherever a program writes one:
`header[key] = value`, `append`, `insert`, `add_comment`, `add_history` and `add_blank`.

| Bad input | The panic's message |
| --- | --- |
| A float that is not a number, or is infinite | `"Floating point nan values are not allowed in FITS headers."`, or `inf` or `-inf` |
| Text or a comment that is not printable ASCII | AstroPy's message, `FITS header values must contain standard printable ASCII characters; {text!r} contains ...` |
| A keyword with `=` in it | AstroPy's message, `Illegal keyword name: {name!r}.` |
| The keyword `END` | `"Keyword 'END' not allowed."` |

A panic prints the failed `assert` as its source text, so where AstroPy's message names the
text or the keyword, the panic shows the placeholder, `{text!r}`, with the backtrace's line in
the program (idea I.28 prints the value). An error that depends on what the header holds is
raised, as in AstroPy:

| Error | Raised by | Message |
| --- | --- | --- |
| `KeyError` | `remove`, `count` and `insert` of a missing keyword | `Keyword 'NOPE' not found.` |
| `ValueError` | `index` and `rename_keyword` of a missing keyword | `The keyword 'NOPE' is not in the  header.` |
| `ValueError` | `rename_keyword` to a keyword the header has, without `force` | `Intended keyword A already exists in header.` |
| `ValueError` | `rename_keyword` between commentary and other keywords, or to `CONTINUE` | AstroPy's message |
| `OSError` | `totextfile` of a file that is there, without `overwrite` | AstroPy's message |

## Cost

A header keeps its cards as their text, as the file holds them, and each method walks them:
finding a keyword or placing a card reads each card's first 8 characters or so, once. A header
has tens or hundreds of cards, so each call takes microseconds.

## Differences from AstroPy

- **A changed card's float keeps its text.** Setting a card's comment, `header[key] = (value,
  comment)` with the value it has, keeps the number as the card writes it, as AstroPy does for
  a card it read. AstroPy writes a float it set itself, in the same session, afresh.
- **No warnings.** Where AstroPy warns, making a HIERARCH card for a long keyword, inserting a
  duplicate keyword or fixing a card, Baryon says nothing; Baryon has no warnings yet (roadmap
  1.7.23).
- **A record-valued keyword card**, such as `DP1 = 'AXIS.1: 1'`, reads as a string card;
  AstroPy reads it as a keyword `DP1.AXIS.1` holding a number.

## Not built yet

These wait on decisions or on parts of Baryon that are still to come:

- Reading or setting a card by its index, `header[0]`, `header.comments[key]`, `header.cards`
  and `Card`, with its `verify(option)`; the checks and fixes `tostring` uses are built, and an
  HDU's `verify` comes with `fits.open`.
- `Header.fromstring`, `fromfile`, `fromtextfile` and `fromkeys`, which wait for class methods;
  `len(header)` and `for card in header`.
- `header.set` and the `before` and `after` of `set`, `add_comment` and the like; `extend`,
  `update`, `pop`, `popitem`, `setdefault`, `copy`, `clear`, `strip`, `items`, `values`,
  `tofile`, wildcards and slices.
- Complex values in cards a program writes; they read as no type.
