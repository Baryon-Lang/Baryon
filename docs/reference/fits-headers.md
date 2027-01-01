# FITS headers

A FITS header is a list of 80-character cards: a keyword, a value and a comment, such as
`EXPTIME =                 30.0 / seconds`. `fits.Header` holds one, read with
`fits.getheader(path, ext)` or made empty with `fits.Header()`, and reads, changes and writes
its cards as AstroPy 8.0.3's `Header` does (roadmap 4.2.5.5). Reading a value and setting one
with `header[key]` are under [FITS files](data-files.md#headers), and the `CHECKSUM` and
`DATASUM` cards under [Checksums](fits-compressed.md#checksums); this page is the rest.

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
| `fits.Header()`, `fits.Header(cards)` | an empty header, or one of `cards`: a `list[fits.Card]`, or card images, each at most 80 characters, as a file holds them |
| `header.cards` | the header's cards, a `list[fits.Card]`, in order |
| `header.append(card, useblanks=True, bottom=False, end=False)` | adds `card` after the last card that is not commentary; with `bottom`, after the last that is not blank; with `end`, at the very end. `card` is a keyword alone, `(keyword, value)` or `(keyword, value, comment)`, the value a `str`, `int`, `float` or `bool`, or a `fits.Card` |
| `header.insert(key, card, useblanks=True, after=False)` | puts `card` before the card at the index `key`, or before the first card named `key`; after it with `after`. At or past the end it goes at the very end. An index counts from the end when negative, as `list.insert` counts |
| `header.remove(keyword, ignore_missing=False, remove_all=False)` | removes the first card `keyword`, or every one |
| `header.rename_keyword(oldkeyword, newkeyword, force=False)` | renames the first card `oldkeyword`, keeping its value, comment and place |
| `header.update(other)` | takes in every card of the header `other`: a keyword that is there gets its value and its comment, a new one is appended, and `COMMENT`, `HISTORY` and blank cards are added. The usual last step of a cutout, `header.update(cutout.wcs.to_header())` |
| `header.set(keyword, value=None, comment=None, before=None, after=None)` | sets a card, or adds one: without a `value` or a `comment` the card keeps its own; `before` or `after`, a keyword, puts a new card there, or moves one that is there already |
| `del header[key]` | takes out every card with the keyword `key`, every one a wildcard such as `"CR*"` fits, or the card at an index |
| `header.pop(key)`, `header.pop(key, default)` | the value, typed as `header[key]` and `header.get` are, and every card `key` taken out. `exposure: float = header.pop("EXPTIME")` |
| `header + other` | a new header with the cards of both, as `copy` and `extend` make it, such as a primary header before that of an extension. Raises `ValueError` for a card that cannot be read |
| `header.extend(cards, strip=True, unique=False, update=False, update_first=False, useblanks=True, bottom=False, end=False)` | appends the cards of a header or a `list[fits.Card]`, without those `strip()` takes out; with `unique`, only those whose keyword is new; with `update`, a keyword that is there gets the value and comment instead; a `COMMENT` or `HISTORY` that is there already is then left out. `useblanks`, `bottom` and `end` place them as `append` does |
| `header.clear()` | takes out every card |
| `for keyword in header:` | goes over the keyword of each card, in order |
| `header.count(keyword)` | how many cards have the keyword |
| `header.index(keyword)` | the index of the first card `keyword` |
| `len(header)` | how many cards it has |
| `header.copy()`, `header.copy(strip=True)` | a new header of the same cards; with `strip`, without those `strip()` takes out |
| `header.strip()` | takes out the cards that say how an HDU's data is laid out, such as `NAXISn` and `TFORMn`, so that the header can serve another HDU |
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
- **A card that is too long** has its comment cut at 80 characters where it is written, in
  `tostring`, a file or `card.image`. The header keeps the whole comment, as AstroPy's does:
  `header.comments[key]` gives it, and a longer string set later, which goes on over `CONTINUE`
  cards, writes it in full. A header read from a file has what the file holds.

## Index access, comments and cards

A card is found by its keyword or by its index, counted from 0, and from the end when negative,
as a list counts. Reading by index takes its type from where the value goes, as reading by
keyword does ([decision 0044](../decisions/0044-fits-images-and-headers.md), amended for card
206):

```python
import fits


def main() -> Raises[None, KeyError | IndexError | ValueError]:
    header = fits.Header()
    header["EXPTIME"] = (30.0, "seconds")
    exposure: float = header[0]
    header[0] = (60.0, "doubled")
    header.comments["EXPTIME"] = "seconds, doubled"
    note: str = header.comments[-1]
    card = fits.Card("FILTER", "V", "band")
    header.append(card)
    name: str = card.value
    for each in header.cards:
        print(f"{each.keyword} {each.comment}")
    print(f"{exposure} {note} {name}")
```

- **`header[index]`** reads or sets the card at `index`. A commentary card reads as its text,
  and setting it replaces its text.
- **Several cards at once** come from a read whose type says so: `places: fits.Header =
  header["CR*"]` is a new header of the cards whose keyword the wildcard fits, where `*` is any
  text, `?` one character and `...` at the end any text without a space; `notes: list[str] =
  header["HISTORY"]` is the text of each `HISTORY`, `COMMENT` or blank card, none when there is no
  such card.
- **`header.comments[key]`** reads or sets a card's comment, `key` a keyword or an index. A
  commentary card has no comment: it reads as `""`, and setting one leaves the card as it is.
- **A value or a comment is set by a plain `=` of its own.** `header["N"] += 1` and
  `header["N"], n = 2, 1` are compile errors: read the value with a type, `n: int = header["N"]`,
  then write `header["N"] = n + 1`.
- **A header held elsewhere** works as one in a variable does: `ccd.meta["EXPTIME"] = 30.0`,
  `"FILTER" in ccd.meta`, `frames[i].meta.comments["EXPTIME"] = "seconds"` and, for a header in
  a dict or a tuple, `named["dark"]["EXPTIME"] = 30.0` and `"FILTER" in pair[0]`. `in` tests the
  header a call returns too: `"BITPIX" in fits.getheader("m31.fits")`.
- **`fits.Card(keyword)`**, **`fits.Card(keyword, value, comment="")`** make a card, the value a
  `str`, `int`, `float` or `bool`, written as a header writes it. `card.keyword`,
  `card.comment` and `card.image`, its 80 characters, read it; **`card.value`** takes its type
  from where it goes, as `header[key]` does, and raises `KeyError` for a card of another type.
- **`card.verify(option="warn")`** checks the card against the standard, as AstroPy does for
  the options `"ignore"`, `"warn"`, `"exception"`, `"fix"` and `"silentfix"`, and `"fix"` or
  `"silentfix"` joined to `"+ignore"`, `"+warn"` or `"+exception"`. `"warn"` gives AstroPy's
  report of the faults as `fits.VerifyWarning`s, one a line. The `"fix"` options fix in the card
  what they can and warn that they did, `"silentfix"` without the warning; a fault they cannot
  fix, or any fault under `"exception"`, raises `fits.VerifyError` with the report, warns under
  `"+warn"` and is passed over under `"+ignore"`. Any other option raises
  `ValueError`, `Option 'bad' not recognized.`

## Reading cards that bend the standard

`fits.getheader` reads every card as AstroPy reads it: numbers with `D` or a lower-case `e` for
the exponent or spaces inside them, `=` in a column other than 9, a lower-case keyword, a card
with no value, and a value that matches nothing, which reads as no type and raises `KeyError`
with AstroPy's message, `Unparsable card (BAD), fix it first with .verify('fix').` A card that
follows no convention AstroPy knows reads as a string, its text after column 8.

`header.tostring()` and `totextfile` write each such card fixed, as AstroPy fixes a card it read
before writing it: the keyword upper case, `=` in column 9, a number's exponent letter upper
case with no spaces, and a value that matched nothing written as a string. A
`fits.VerifyWarning` for each line of AstroPy's report says what was fixed.

## Errors

A value, keyword or comment that no FITS card can hold is a bug in the program, so it stops
the program, where AstroPy raises `ValueError` (the chief designer, card 207; decision 0065
says the same of nonsensical arguments). It does so wherever a program writes one:
`header[key] = value`, `append`, `insert`, `add_comment`, `add_history` and `add_blank`.

| Bad input | The panic's message |
| --- | --- |
| A float that is not a number, or is infinite | `"Floating point nan values are not allowed in FITS headers."`, or `inf` or `-inf` |
| Text or a comment that is not printable ASCII | AstroPy's message, `FITS header values must contain standard printable ASCII characters; 'café' contains ...` |
| A keyword with `=` in it | AstroPy's message, `Illegal keyword name: 'KEY=BAD'.` |
| The keyword `END` | `"Keyword 'END' not allowed."` |

The backtrace under the message gives the line in the program. An error that depends on what the
header holds is raised, as in AstroPy:

| Error | Raised by | Message |
| --- | --- | --- |
| `KeyError` | `remove`, `count`, `insert`, `del`, `pop` and `set(..., before=)` of a missing keyword, and `header.comments[key]` | `Keyword 'NOPE' not found.` |
| `IndexError` | `header[index]` past the end | `Header index out of range.` when reading or deleting, `list index out of range` when setting |
| `IndexError` | `header.comments[index]` past the end | `Header index out of range.` |
| `fits.VerifyError` | `card.verify(option)` of a card with a fault it may not fix | AstroPy's report |
| `ValueError` | `index` and `rename_keyword` of a missing keyword | `The keyword 'NOPE' is not in the  header.` |
| `ValueError` | `rename_keyword` to a keyword the header has, without `force` | `Intended keyword A already exists in header.` |
| `ValueError` | `rename_keyword` between commentary and other keywords, or to `CONTINUE` | AstroPy's message |
| `OSError` | `totextfile` of a file that is there, without `overwrite` | AstroPy's message |

## Warnings

Where AstroPy warns, so does Baryon, with the same text ([Warnings](warnings.md)):

| Category | Given when |
| --- | --- |
| `fits.VerifyWarning` | A new card's keyword is longer than 8 characters, or has a character the standard does not allow, so it becomes a HIERARCH card; write `HIERARCH ` before the keyword to ask for one |
| `fits.VerifyWarning` | A card is too long, and its comment is cut |
| `fits.VerifyWarning` | `card.verify`, `tostring` or `totextfile` finds a fault |
| `AstropyUserWarning` | `insert`, or `rename_keyword` with `force=True`, gives the header a second card of a keyword that is not commentary |

## Cost

A header keeps its cards as their text, as the file holds them, and each method walks them:
finding a keyword or placing a card reads each card's first 8 characters or so, once. A header
has tens or hundreds of cards, so each call takes microseconds.

## Differences from AstroPy

- **A changed card's float keeps its text.** Setting a card's comment, `header[key] = (value,
  comment)` with the value it has, keeps the number as the card writes it, as AstroPy does for
  a card it read. AstroPy writes a float it set itself, in the same session, afresh.
- **`fits.VerifyWarning`** is `astropy.io.fits.verify.VerifyWarning`.
- **A cut comment warns when the card is made**, and a faulty card each time the header is
  written; AstroPy warns when a cut card is first written, and once of a faulty one.
- **`"fix"` raises for every fault it cannot fix.** AstroPy only warns when one it could fix
  comes after it in the report, as the last line decides.
- **`card.image`** is the card's text as it was made or read; AstroPy fixes a card it read
  when its image is read, and Baryon only when `verify` fixes it or the header is written.
- **`header.extend(other)` and `header.update(other)` copy the cards.** In AstroPy both headers
  hold the same new cards, so changing one changes the other.
- **`"CR???"`** fits three characters after `CR`, as AstroPy's documentation says of `?`; AstroPy
  8.0.3 reads three of them as `...`, any text.
- **`header.set` takes `before` and `after` as keywords**, not as indices: `insert` takes both.
- **A record-valued keyword card**, such as `DP1 = 'AXIS.1: 1'`, reads as a string card;
  AstroPy reads it as a keyword `DP1.AXIS.1` holding a number.

One thing AstroPy does that a program should avoid is the same here: a string too long for its
card after a HIERARCH keyword of more than 65 characters makes a card that no reader reads back,
because the keyword leaves no room for the string's opening quote and `&` in 80 characters.

## Coming

These wait on decisions or on parts of Baryon that are still to come:

- An HDU's `verify`; `Card.fromstring`, and setting
  `card.value` or `card.comment`.
- `Header.fromstring`, `fromfile`, `fromtextfile` and `fromkeys`, which wait for class methods.
- `before` and `after` of `add_comment` and the like; `popitem`, `setdefault`, `tofile`, slices,
  and `items` and `values`, whose values would have several types: loop over `header.cards`.
- Complex values in cards a program writes; they read as no type.
