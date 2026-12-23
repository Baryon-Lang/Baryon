"""Records what Python's `xml.etree.ElementTree` does with the documents of the XML tests.

Run `python3 record.py` here to write `documents.txt`, each document as base64, and `python.txt`,
for each what Python gives: its text written back, or `!` and the error. The documents written
here come first, then random changes of them.

Python writes a `\\r` in text as it is, where Baryon writes `&#13;`; the script writes Baryon's.
"""

import base64
import random
import xml.etree.ElementTree as ElementTree
from pathlib import Path

DOCUMENTS = [
    "<a>", "<a></b>", "<a/><b/>", '<a b="1" b="2"/>', "<a>&x;</a>", "<a>&#0;</a>", "<x:a/>",
    "<a>]]></a>", ' <?xml version="1.0"?><a/>', "<a><![CDATA[x", "<a b=<", "<a",
    '<a xmlns:p=""/>', '<a xmlns:xml="q"/>', '<a xmlns:xmlns="q"/>',
    '<a xmlns="http://www.w3.org/2000/xmlns/"/>', "<!-- x -->\n<a><!-- y -- z --></a>",
    '<a xmlns:p="u" xmlns:q="u" p:b="1" q:b="2"/>', '<?xml version="1.1"?><a/>',
    "<?XML a?><a/>", "<a>\n &#xD800;&#38;</a>", "<a>&#38;&#x1F600;&#x41;</a>",
    '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n<a/>',
    '<?xml version="1.0" standalone="maybe"?><a/>', "<a/>x", "x", "<a>\u00e9\x01</a>",
    '<a b="&lt;\n\t &#10;\r\n"/>', "\ufeff<a>1</a>", "<a b='\"' c=\"'\">\"'</a>",
    '<a xmlns="u" b="1"><b xmlns=""><c/></b><p:d xmlns:p="v" p:e="\u00e9&amp;"/>t\r\nx\ry</a>\n'
    "<!--e-->\n<?pi x?>",
    "<a>x<![CDATA[]]]]><![CDATA[>]]>y<?q?>z<?q r?></a>",
    '<a xml:lang="en"><b xmlns:x="q"/><x:c/></a>', '<\u00e9:\u00fc xmlns:\u00e9="\u00f1"/>',
    "<a>\U0001f600\u2028\ufffd</a>", "<a:b:c/>", '<a b="1"c="2"/>', "<a >x</a >", '<a b = "1" />',
    "<a>&lt;&gt;&amp;&quot;&apos;&#13;</a>", "<a><b>1</b>2<b/>3</a>",
    '<a xmlns:s="http://www.w3.org/2001/XMLSchema-instance" s:nil="1"/>',
]
PIECES = [
    "<", ">", "/", "&", '"', "'", "=", " ", "\n", "\r", "\t", "]]>", "<![CDATA[", "<!--", "-->",
    "<?", "?>", "&#", "&#x", ";", "x", "a", ":", 'xmlns:p="u"', "p:", "1", "-", "--", "\u00e9",
    "\x01", "\ufffe", "<b>", "</b>", "</a>", "<a>", ".", "&amp;",
]


def changed(document: bytes) -> bytes:
    """`document` with a piece put in or taken out, or cut short."""
    at = random.randrange(len(document) + 1)
    choice = random.random()
    if choice < 0.6:
        return document[:at] + random.choice(PIECES).encode() + document[at:]
    if choice < 0.9:
        return document[:at] + document[at + random.randint(1, 3) :]
    return document[: max(at, 1)]


def result(document: bytes) -> str:
    """What Python gives for `document`."""
    try:
        root = ElementTree.fromstring(document)
    except ElementTree.ParseError as error:
        return f"! {error}"
    return ElementTree.tostring(root, encoding="unicode").replace("\r", "&#13;")


def main() -> None:
    """Writes both files."""
    random.seed(3281)
    documents = [text.encode() for text in DOCUMENTS]
    while len(documents) < 1500:
        documents.append(changed(random.choice(documents[: len(DOCUMENTS)])))
    lines = [base64.b64encode(document).decode() for document in documents]
    Path("documents.txt").write_text("\n".join(lines) + "\n")
    results = [result(document).replace("\n", "~") for document in documents]
    Path("python.txt").write_text("\n".join(results) + "\n")


if __name__ == "__main__":
    main()
