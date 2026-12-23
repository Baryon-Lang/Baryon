# FITS headers

The files here check `fits.Header` (roadmap 4.2.5.5) against AstroPy 8.0.3, in the tests of
[`tests/build/fits_headers.rs`](../../build/fits_headers.rs). [`record.py`](record.py) writes
them again with AstroPy: `python3 record.py` in this directory.

| File | Holds |
| --- | --- |
| `ops.txt` | 137 header edits in seven headers, one a line, tab-separated: appends, inserts, sets, renames and removals of each type of value, commentary and blank cards, long strings, HIERARCH keywords, counts, indexes, reads and the header's text |
| `edits.txt` | What AstroPy prints for them, its errors' messages included |
| `edits.byn` | The program that does the same edits on a `fits.Header` and prints the same |
| `cards.fits` | Two headers of every kind of card: numbers written every way AstroPy reads, strings, logical values, no value, unparsable text, a lower-case keyword, `=` out of place, commentary, HIERARCH and long strings on `CONTINUE` cards |
| `cards.txt` | What AstroPy reads from them: each header's keywords, each value with its type, and the header's text, its faulty cards fixed |
| `cards.byn` | The program that reads them with `fits.getheader` and prints the same |
| `access.txt` | What AstroPy prints for reads and writes by index, comments read and set, `Card`s made, appended, inserted, listed and read, and each card of `cards.fits` verified in three modes |
| `access.byn` | The program that does the same on a `fits.Header` and `fits.Card`s and prints the same |
| `cut.txt` | What AstroPy prints for comments of 47 to 100 characters, cut at their card's end, before and after a value that gives them room, and for long strings after HIERARCH keywords of 56 to 95 characters |
| `cut.byn` | The program that does the same with `fits.Header` and `fits.Card` and prints the same |

A Baryon header keeps its cards as text, so `record.py` reads AstroPy's header back from its
text after each edit, as a Baryon header always holds it: a float card then keeps the text it
was written with, as [FITS
headers](../../../../../docs/reference/fits-headers.md#differences-from-astropy) says.
