"""Writes the FITS header fixture again with AstroPy 8.0.3: `ops.txt`, the header edits
`edits.byn` makes, and `edits.txt`, what AstroPy prints for them; `cards.fits`, headers of
every kind of card, and `cards.txt`, what AstroPy reads from them; `access.txt`, what
AstroPy prints for `access.byn`'s reads and writes by index, comments and cards; and `cut.txt`,
what it prints for `cut.byn`'s cut comments and long strings.

Run from this directory: `python3 record.py`.
"""

import tempfile
import warnings

import numpy as np
from astropy.io import fits

warnings.simplefilter("ignore")

LONG = "the quick brown fox jumps over the lazy dog and keeps on running far away " * 2
WORDY = "x" * 150
QUOTES = "it's a 'quoted' value that is long enough to need more than one card, really it is"

# Each case is a list of operations, tab-separated fields:
# append kw type value comment useblanks bottom end; insert key kw type value comment useblanks
# after (key `#n` an index); set kw type value comment; remove kw ignore all; rename old new
# force; comment/history/blank text; count kw; index kw; get kw; keys; dump.
# Type s str, i int, f float, b bool, n none (keyword alone); comment `-` for none.
CASES = {
    "basic": [
        "append\tSIMPLE\tb\tT\tconforms to FITS standard\t1\t0\t0",
        "append\tBITPIX\ti\t16\t-\t1\t0\t0",
        "append\tOBJECT\ts\tM31\ttarget\t1\t0\t0",
        "append\tEXPTIME\tf\t30.0\t-\t1\t0\t0",
        "append\tRATIO\tf\t0.1\tratio\t1\t0\t0",
        "append\tBIG\tf\t1e+20\t-\t1\t0\t0",
        "append\tTINY\tf\t1.5e-300\t-\t1\t0\t0",
        "append\tLONGF\tf\t0.30000000000000004\t-\t1\t0\t0",
        "append\tNEGF\tf\t-123456.789e-120\t-\t1\t0\t0",
        "append\tEMPTY\ts\t\t-\t1\t0\t0",
        "append\tQUOTE\ts\tit's\t-\t1\t0\t0",
        "append\tUNDEF\tn\t\t-\t1\t0\t0",
        "append\tlower\ti\t5\tlower case keyword\t1\t0\t0",
        "dump",
        "keys",
        "get\tOBJECT",
        "get\tobject",
        "get\tQUOTE",
        "get\tEXPTIME",
        "get\tBITPIX",
        "get\tSIMPLE",
        "get\tLOWER",
        "get\tNOPE",
    ],
    "commentary": [
        "append\tA\ti\t1\t-\t1\t0\t0",
        "comment\tfirst comment",
        "history\tfirst history",
        "append\tB\ti\t2\t-\t1\t0\t0",
        "comment\tsecond comment",
        "blank\t",
        "append\tC\ti\t3\t-\t1\t0\t0",
        "history\t" + WORDY,
        "comment\t" + "y" * 72,
        "blank\tblank text",
        "dump",
        "count\tCOMMENT",
        "count\tHISTORY",
        "count\t",
        "count\tNOPE",
    ],
    "blanks": [
        "append\tA\ti\t1\t-\t1\t0\t0",
        "blank\t",
        "blank\t",
        "append\tB\ti\t2\t-\t1\t0\t0",
        "dump",
        "append\tC\ti\t3\t-\t0\t0\t0",
        "dump",
        "append\tD\ti\t4\t-\t1\t0\t1",
        "append\t\tn\t\t-\t1\t0\t0",
        "append\tE\ts\t" + LONG + "\t-\t1\t0\t0",
        "dump",
    ],
    "placement": [
        "append\tA\ti\t1\t-\t1\t0\t0",
        "comment\tc1",
        "history\th1",
        "append\tB\ti\t2\t-\t1\t0\t0",
        "append\tC\ti\t3\t-\t1\t1\t0",
        "append\tCOMMENT\ts\tbottom comment\t-\t1\t0\t0",
        "append\tHISTORY\ts\tnot bottom\t-\t1\t0\t0",
        "dump",
        "insert\t#0\tI0\ti\t0\t-\t1\t0",
        "insert\t#1\tI1\tn\t\t-\t1\t1",
        "insert\t#-1\tIM1\ts\tminus one\tc\t1\t0",
        "insert\t#99\tI99\tf\t2.5\t-\t1\t0",
        "insert\tB\tIB\tb\tF\tbefore B\t1\t0",
        "insert\tb\tIAB\ts\tafter b\t-\t1\t1",
        "insert\tNOPE\tINOPE\ti\t1\t-\t1\t0",
        "insert\t#-1\tIEND\ti\t9\t-\t1\t1",
        "insert\t#2\tCOMMENT\ts\tinserted comment\t-\t1\t0",
        "dump",
        "index\tB",
        "index\tCOMMENT",
        "index\tNOPE",
    ],
    "set": [
        "append\tEXPTIME\tf\t30.0\tseconds\t1\t0\t0",
        "append\tOBJECT\ts\tM31\ttarget\t1\t0\t0",
        "append\tNAXIS\ti\t2\tnumber of axes\t1\t0\t0",
        "comment\ttrailing comment",
        "set\tEXPTIME\tf\t60.0\t-",
        "set\tOBJECT\ts\tM33\tnew target",
        "set\tNAXIS\tf\t2.0\t-",
        "set\tNEW\ti\t7\t-",
        "set\tNEWC\ts\tcommented\tthe comment",
        "set\tCOMMENT\ts\tset comment\t-",
        "set\tHISTORY\ti\t5\t-",
        "set\tBOOL\tb\tT\t-",
        "set\tBOOL\tb\tF\t-",
        "set\tOBJECT\ts\tM33   \t-",
        "set\tEXPTIME\tf\t60.0\tsame value new comment",
        "set\tLONG\ts\t" + LONG + "\t" + "long comment " * 8,
        "set\tLONG\ts\tshort now\t-",
        "set\tQUOTES\ts\t" + QUOTES + "\t-",
        "set\tCWORDS\ts\t" + WORDY + "\t-",
        "set\tTRUNC\ti\t1\t" + "c" * 70,
        "dump",
        "get\tLONG",
        "get\tQUOTES",
        "get\tCWORDS",
        "get\tNAXIS",
    ],
    "hierarch": [
        "append\tESO DET DIT\tf\t1.5\tintegration time\t1\t0\t0",
        "append\tHIERARCH ESO OBS NAME\ts\tmy obs\tthe name\t1\t0\t0",
        "append\tHIERARCH ESO TEL\tb\tT\t-\t1\t0\t0",
        "append\tLONGKEYWORD\ti\t12\t-\t1\t0\t0",
        "append\tlower.case\ts\tdot\t-\t1\t0\t0",
        "append\tESO INS FILTER NAME AND MORE WORDS\ts\t" + "z" * 40 + "\tc\t1\t0\t0",
        "append\tESO A LONG STRING\ts\t" + LONG + "\t-\t1\t0\t0",
        "append\tTAB KEY \ti\t1\t-\t1\t0\t0",
        "set\teso det dit\tf\t2.5\t-",
        "set\tHIERARCH ESO TEL\tb\tF\t-",
        "dump",
        "keys",
        "get\tESO DET DIT",
        "get\thierarch eso det dit",
        "get\tESO A LONG STRING",
        "get\tlower.case",
        "count\tESO TEL",
        "index\tLONGKEYWORD",
    ],
    "edit": [
        "append\tA\ti\t1\tfirst\t1\t0\t0",
        "append\tB\tf\t2.5\tsecond\t1\t0\t0",
        "append\tA\ti\t3\tagain\t1\t0\t0",
        "comment\tc1",
        "append\tLONG\ts\t" + LONG + "\tlong\t1\t0\t0",
        "rename\tB\tBB\t0",
        "rename\tBB\tA\t0",
        "rename\tBB\tA\t1",
        "rename\tA\tCOMMENT\t0",
        "rename\tCOMMENT\tHISTORY\t0",
        "rename\tLONG\tCONTINUE\t0",
        "rename\tLONG\tLONGER\t0",
        "rename\tNOPE\tNEW\t0",
        "dump",
        "count\tA",
        "remove\tA\t0\t0",
        "dump",
        "remove\tNOPE\t1\t0",
        "remove\tNOPE\t0\t0",
        "append\tX\ti\t1\t-\t1\t0\t0",
        "append\tX\ti\t2\t-\t1\t0\t0",
        "remove\tx\t0\t1",
        "remove\tLONGER\t0\t0",
        "dump",
    ],
}


def value(kind, text):
    """The value an operation names."""
    if kind == "s":
        return text
    if kind == "i":
        return int(text)
    if kind == "f":
        return float(text)
    if kind == "b":
        return text == "T"
    return None


def card(fields):
    """The card an `append` or `insert` names: a keyword, or a tuple."""
    keyword, kind, text, comment = fields
    if kind == "n":
        return keyword
    if comment == "-":
        return (keyword, value(kind, text))
    return (keyword, value(kind, text), comment)


def typed(found):
    """A value as `edits.byn` prints it, with its type."""
    if isinstance(found, bool):
        return f"bool:{found}"
    if isinstance(found, int):
        return f"int:{found}"
    if isinstance(found, float):
        return f"float:{found!r}"
    if isinstance(found, str):
        return f"str:{found}"
    return "other"


def run(header, fields, out):
    """Does one operation on `header`, printing what it prints."""
    op = fields[0]
    if op == "append":
        header.append(card(fields[1:5]), *(f == "1" for f in fields[5:8]))
    elif op == "insert":
        key = int(fields[1][1:]) if fields[1].startswith("#") else fields[1]
        header.insert(key, card(fields[2:6]), fields[6] == "1", fields[7] == "1")
    elif op == "set":
        if fields[4] == "-":
            header[fields[1]] = value(fields[2], fields[3])
        else:
            header[fields[1]] = (value(fields[2], fields[3]), fields[4])
    elif op == "remove":
        header.remove(fields[1], fields[2] == "1", fields[3] == "1")
    elif op == "rename":
        header.rename_keyword(fields[1], fields[2], fields[3] == "1")
    elif op == "comment":
        header.add_comment(fields[1])
    elif op == "history":
        header.add_history(fields[1])
    elif op == "blank":
        header.add_blank(fields[1])
    elif op == "count":
        out.append(f"count {header.count(fields[1])}")
    elif op == "index":
        out.append(f"index {header.index(fields[1])}")
    elif op == "get":
        out.append(f"get {typed(header[fields[1]])}")
    elif op == "keys":
        out.append("keys " + "|".join(header.keys()))
    elif op == "dump":
        out.append(header.tostring(sep="\n", endcard=False, padding=False) + "\n.")


# Headers of every kind of card, one an HDU, as `cards.fits` holds them.
HEADERS = [
    [
        "INT     =                   42 / an integer",
        "NEGINT  =                   -7",
        "FLT     =                1.5D3",
        "FLT2    =              -1.5e-3 / lower-case exponent",
        "SPACED  = -  1.5 E + 3 / spaces inside",
        "LEAD0   =                 0012",
        "PLUS    =                   +5",
        "DOT     =                   .5",
        "TRAILDOT=                   5.",
        "BOOLT   =                    T",
        "BOOLF   = F / short",
        "UNDEF   =",
        "UNDEF2  =                      / comment only",
        "SNAME   = 'O''Neil'",
        "SLEAD   = '  lead'",
        "STRAIL  = 'trail   '           / kept spaces",
        "SEMPTY  = ''",
        "SSLASH  = 'a/b'               / slash inside",
        "SQUOTE  = 'it''s' / c'omment",
        "lower   =                    1 / lower-case keyword",
        "SHORT= 5",
        "KEY      = 5 / equals at column 10",
        "BAD     = abc / unparsable",
        "COMMENT   a comment card",
        "HISTORY a history card",
        "        blank keyword text",
        "",
    ],
    [
        "HIERARCH ESO DET DIT = 1.5 / integration time",
        "HIERARCH ESO OBS NAME= 'obs'",
        "HIERARCH lower key = 3",
        "HIERARCH ESO LONG = 'a long string that goes on and on past one card &'",
        "CONTINUE  'and ends here'",
        "LONG    = 'first part, &'",
        "CONTINUE  'second part, &'",
        "CONTINUE  'third part&'",
        "CONTINUE  '&' / comment one",
        "CONTINUE  '' / comment two",
        "LONGQ   = 'it''s &'",
        "CONTINUE  'quoted'",
        "PLAIN   = 'no ampersand'",
        "CONTINUE  'joined anyway'",
        "AFTER   =                    1",
    ],
]


def block(cards):
    """`cards` as one HDU's header: 80 characters each, `END`, padded to 2,880 bytes."""
    text = "".join(f"{card:<80}" for card in cards) + f"{'END':<80}"
    return (text + " " * (-len(text) % 2880)).encode("ascii")


def record_cards():
    """Writes `cards.fits` and what AstroPy reads from it, `cards.txt`."""
    out = []
    data = b""
    for ext, cards in enumerate(HEADERS):
        first = "SIMPLE  =                    T" if ext == 0 else "XTENSION= 'IMAGE   '"
        rest = ["BITPIX  =                    8", "NAXIS   =                    0"]
        if ext > 0:
            rest += ["PCOUNT  =                    0", "GCOUNT  =                    1"]
        data += block([first] + rest + cards)
    with open("cards.fits", "wb") as file:
        file.write(data)
    for ext in range(len(HEADERS)):
        header = fits.Header.fromstring(data[ext * 2880 : ext * 2880 + 2880].decode("ascii"))
        out.append(f"hdu {ext}")
        out.append("keys " + "|".join(header.keys()))
        for key in header.keys():
            if key in ("COMMENT", "HISTORY", ""):
                continue
            try:
                found = header[key]
                out.append(f"get {key} {typed(found)}")
            except Exception as error:
                out.append(f"get {key} error: {error.args[0]}")
        out.append(header.tostring(sep="\n", endcard=False, padding=False) + "\n.")
    with open("cards.txt", "w") as file:
        file.write("\n".join(out) + "\n")


def record_access():
    """Writes `access.txt`, what AstroPy prints for the steps `access.byn` takes: reads and
    writes by index, comments read and set, `Card`s made, listed, appended, inserted and read,
    and each card of `cards.fits`'s first header verified."""
    out = []
    header = fits.Header()
    header["NAXIS"] = 2
    header["EXPTIME"] = (30.0, "seconds")
    header["OBJECT"] = "M31"
    header.add_history("made here")
    out.append(f"{header[0]} {header[1]} {header[-1]} {header[-4]}")
    out.append(f"{header.comments['EXPTIME']} {header.comments[1]} [{header.comments[-1]}]")
    header.comments["OBJECT"] = "the target"
    header[0] = 3
    header[2] = ("M33", "changed")
    header[-1] = "made again"
    header.comments[0] = "axes"
    # Baryon holds a header as its card text, as if read back: the float keeps its value as
    # written when its comment changes, so the header is read back first, as `edits` does.
    header = fits.Header.fromstring(header.tostring())
    header.comments[1] = "s"
    card = fits.Card("FILTER", "V", "band")
    header.append(card)
    header.insert(0, fits.Card("SIMPLE", True))
    header.insert("OBJECT", fits.Card("RATIO", 0.5, "half"), after=True)
    header.append(fits.Card("NOTE"))
    header.append(fits.Card("COMMENT", "a comment"))
    for each in header.cards:
        out.append(f"{each.keyword}|{each.comment}|{each.image.rstrip()}")
    out.append(f"{card.value} {header.cards[0].value} {header.cards[2].value}")
    out.append(header.tostring(sep="\n", endcard=False, padding=False))
    out.append("|".join(fits.Header(header.cards).keys()))
    for step in [lambda: header[99], lambda: header.comments[-99], lambda: header.comments["NOPE"]]:
        try:
            step()
        except (IndexError, KeyError) as error:
            out.append(f"{type(error).__name__} {error.args[0]}")
    try:
        header[99] = 1
    except IndexError as error:
        out.append(f"IndexError {error.args[0]}")
    with open("cards.fits", "rb") as file:
        text = file.read(2880).decode("ascii")
    for each in fits.Header.fromstring(text).cards:
        for option in ["exception", "fix+ignore", "silentfix"]:
            try:
                each.verify(option)
                out.append(f"{option} ok {each.image.rstrip()}")
            except Exception as error:
                message = str(error).replace("\n", "|")
                out.append(f"{option} {type(error).__name__} {message}")
    with open("access.txt", "w") as file:
        file.write("\n".join(out) + "\n")


def record_cut():
    """Writes `cut.txt`: what AstroPy prints for the steps of `cut.byn`, comments cut at the end
    of their card and long strings after HIERARCH keywords."""
    out = []

    def text_of(header):
        return header.tostring(sep="\n", endcard=False, padding=False)

    value = "a" * 80
    for length in [47, 48, 50, 80, 100]:
        comment = ("0123456789" * 10)[:length]
        header = fits.Header()
        header.append(("SIZE", length))
        header.append(("OBSID", False, comment))
        header.insert(0, ("FIRST", 1.5, comment))
        header["LATER"] = (2, comment)
        header.append("", end=True)
        header.add_history("made here")
        out.append(text_of(header))
        comments = header.comments
        out.append(f"{comments['OBSID']} {comments[0]} {comments['LATER']}")
        header["OBSID"] = value
        header.rename_keyword("FIRST", "RENAMED")
        header.comments["LATER"] = header.comments["LATER"] + "!"
        out.append(text_of(header))
        header["OBSID"] = 3
        header["LATER"] = "short"
        header["RENAMED"] = value
        out.append(text_of(header))
        kept = header.copy()
        kept["OBSID"] = value
        out.append(text_of(kept))
        card = fits.Card("ALONE", 7, comment)
        out.append(f"{card.image} {card.comment}")
        card.verify("exception")
        added = fits.Header()
        added.append(card)
        added["ALONE"] = value
        out.append(text_of(added))
        with tempfile.TemporaryDirectory() as directory:
            path = f"{directory}/cut.fits"
            fits.writeto(path, np.zeros(2, dtype=np.int16), header)
            read = fits.getheader(path)
        out.append(text_of(read))
        out.append(f"{header.comments['OBSID']} {read.comments['OBSID']}")
    for length in range(56, 96):
        for text in ["x" * 30, "x y " * 20, "it's " * 9]:
            out.append(fits.Card("A" * length, text).image)
            out.append(fits.Card("A" * length, text, "a note").image)
    with open("cut.txt", "w") as file:
        file.write("\n".join(out) + "\n")


def main():
    record_cards()
    record_access()
    record_cut()
    ops = []
    out = []
    for name, case in CASES.items():
        ops.append(f"case\t{name}")
        out.append(f"case {name}")
        header = fits.Header()
        for line in case:
            ops.append(line)
            fields = line.split("\t")
            try:
                run(header, fields, out)
            except Exception as error:
                message = error.args[0] if error.args else ""
                out.append(f"error {type(error).__name__}: {message}")
            # A Baryon header keeps its cards as text, so each edit finds the cards as AstroPy
            # reads them back: a float card keeps the text it was written with.
            header = fits.Header.fromstring(header.tostring())
    with open("ops.txt", "w") as file:
        file.write("\n".join(ops) + "\n")
    with open("edits.txt", "w") as file:
        file.write("\n".join(out) + "\n")


main()
