# XML

The `xml.etree.ElementTree` module reads XML documents into a tree of elements and writes trees
back, with Python's names and, for a malformed document, Python's messages. XML holds the headers
of astronomical images, instrument settings and many exchange formats. It is written in Baryon
itself.

| Name | Gives |
| --- | --- |
| [`fromstring(text)`](#reading) | The root `Element` of a document held in a `str`, or in its bytes, an `Array[u8, 1]` |
| [`parse(source)`](#reading) | The `ElementTree` of the document in a file; its `root` is the root `Element` |
| [`iterparse(source, tag)`](#files-larger-than-memory) | The elements named `tag` in a file, one after another |
| [`tostring(element, default_namespace="")`](#writing) | The XML text of an element and all in it |
| [`ElementTree(element)`](#writing) | A document to write: `tree.write(file_or_filename, *, xml_declaration=False, default_namespace="")` |
| [`Element(tag, attrib=None)`](#elements) | An element with nothing in it |

```python
import xml.etree.ElementTree as ET


def main() -> Raises[None, ValueError]:
    root = ET.fromstring(
        "<star name='Vega'><mag band='V'>0.03</mag><mag band='B'>0.02</mag></star>"
    )
    for mag in root.children:
        print(root.get("name", "?"), mag.get("band", "?"), float(mag.text))
    note = ET.Element("note")
    note.text = "standard & bright"
    root.children.append(note)
    print(ET.tostring(root))
```

It prints:

```text
Vega V 0.03
Vega B 0.02
<star name="Vega"><mag band="V">0.03</mag><mag band="B">0.02</mag><note>standard &amp; bright</note></star>
```

## Elements

| Name | Type | Is |
| --- | --- | --- |
| `e.tag` | `str` | the name |
| `e.attrib` | `dict[str, str]` | the attributes, in the order written |
| `e.text` | `str` | the text before the first child, or `""` |
| `e.tail` | `str` | the text after the end tag and before the next tag, or `""` |
| `e.children` | `list[Element]` | the children, in order |
| `e.get(key)` | `str \| None` | the attribute `key`, or `None` when there is none |
| `e.get(key, default)` | `str` | the attribute `key`, or `default` |
| `e.findtext(path)` | `str \| None` | the text of the first element at `path`, as in `"table/name"`, or `None` when there is none |
| `e.findtext(path, default)` | `str` | the same, or `default` |

A path is read as in Python: names divided by `/` lead from the element to its children, theirs and
so on, `*` stands for any name, `.` for the element itself and `//` for any depth, so `".//mag"` is
the first `mag` anywhere below `e`. The first element is the one whose start tag comes first. Any
other form stops the program with a message, since it would otherwise look like a missing element:
`star[2]`, `star[@name]`, `..`, `{*}star`, `prefix:star`, and a path that starts with `/`, which
Python refuses too.

An element owns its children, so a tree is freed with its root. Copying a whole tree is not built
yet: read the document again, or `fromstring(tostring(e))`.

A name in a *namespace*, a web address that keeps one format's names apart from another's, is
written with it in braces, as in Python: `<v:TABLE xmlns:v="http://x.org/v1">` has the tag
`{http://x.org/v1}TABLE`.

## Reading

- **What is read** is well-formed XML 1.0 with namespaces, references such as `&lt;` and `&#176;`,
  and CDATA sections. Comments and processing instructions are checked and left out.
- **A malformed document raises `ValueError`** with Python's message and the place:
  `mismatched tag: line 1, column 5`. Lines count from 1 and columns from 0, in characters. The
  same documents are accepted and refused as by Python 3.13, apart from the limits below. In a
  document cut off or broken in more than one place, the message can name another of the faults, and
  for a fault inside a tag it can name another place in that tag.
- **Bytes are UTF-8 or ASCII.** A file that declares another encoding raises `ValueError`. The
  encoding a `str` declares means nothing and is passed over, as in Python.

Limits protect a program that reads files it did not make:

- A document type declaration, `<!DOCTYPE ...>`, raises `ValueError`. So a document cannot define
  entities, which can make a few lines stand for gigabytes of text.
- Elements nest at most 1,000 deep.
- Names with their namespaces written out may hold at most 8 MiB, or 100 times the bytes read when
  that is more. Real documents stay far below it.

Cost: one pass over the document, and one string for each name, value and text.

## Files larger than memory

`iterparse(source, tag)` gives each element named `tag` as soon as its end is read, with all that is
in it, and keeps no other. The file is read in parts of 1 MiB.

```python
import xml.etree.ElementTree as ET


def brightest(path: str) -> Raises[f64, ValueError | OSError]:
    least = 99.0
    for star in ET.iterparse(path, tag="star"):
        least = min(least, float(star.findtext("mag", "nan")))
    return least
```

An element inside another of the same name comes as part of that one.

## Writing

`tostring(e)` gives the text of Python's `tostring(e, encoding="unicode")`, and `tree.write(path)`
writes it to a file in UTF-8. Namespaces get the prefixes `ns0`, `ns1` and so on; the one given as
`default_namespace` gets none, which most formats with one namespace want.

Whatever is written reads back as the same tree: a name or a character XML cannot hold raises
`ValueError`, before a file is touched, where Python writes a document no parser accepts.

## Differences from Python

| Python | Baryon | Why |
| --- | --- | --- |
| `root[0]`, `len(root)`, `for child in root` | `root.children[0]`, `len(root.children)`, `for child in root.children` | The children are a field, a list like any other |
| `tree.getroot()` | `tree.root` | A method cannot give back a borrow of a field |
| `findtext` takes `[...]`, `..` and `{*}` in a path | It stops the program | Not built yet |
| `find`, `findall`, `iter`, `SubElement` | `findtext`, or a loop over `children`; build an element, then append it | They would give copies, and a change to a copy would not reach the tree |
| `e.text` and `e.tail` are `None` when there is none | `""` | XML does not tell them apart |
| `ET.ParseError`, with `position` | `ValueError`, with the place in its message | |
| `iterparse(source, events)` gives `(event, element)` | `iterparse(source, tag)` gives elements, and `tag` is required | The elements given are the program's own, so none is kept behind |
| `tostring` gives ASCII bytes unless told otherwise | Always a `str` | |
| `write` writes ASCII unless told otherwise | Always UTF-8 | |
| With `default_namespace`, an attribute without a namespace raises `ValueError` | It is written as it is; an element without one raises, as in Python | A default namespace covers elements, never attributes, so the text reads back as the same tree |
| A `\r` in text is written as it is, and read back as `\n` | Written `&#13;`, and read back as `\r` | |
