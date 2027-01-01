//! The errors for lines of the small programs people write in their first month of Python, a word
//! counter, a list of things to do or a page read from disk, each tested by its full text: the
//! note shows what works instead (roadmap 1.7.175).

use driver::Session;

/// Checks `main.byn` and returns every diagnostic, rendered and joined by blank lines. The
/// program's first newline, which only lets a test start it on its own line, is dropped.
fn check_one(text: &str) -> String {
    let mut session = Session::new();
    if let Err(error) = session.add_file("main.byn", text.strip_prefix('\n').unwrap_or(text)) {
        return error.to_string();
    }
    session
        .check()
        .iter()
        .map(|diagnostic| diagnostics::render(diagnostic, &session).to_string())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// A new value for a loop's variable takes a name of its own: a copy, which the note once
/// asked for, gives the same error again.
#[test]
fn a_loop_variable_given_a_new_value_shows_a_name_of_its_own() {
    let program = r#"
def show(words: list[str]):
    for word in words:
        word = word.strip()
        print(word)
    for word in words:
        word += "!"
        print(word)


def main():
    show([" a "])
"#;
    let expected = r#"
error: `word` borrows an element of `words`, so it cannot be changed
 --> main.byn:3:9
  |
3 |         word = word.strip()
  |         ^^^^ changed here
  = note: give the new value a name of its own: `new_word = word.strip()`; to change the element, loop over the indices, `for i in range(len(words)):`, and assign to `words[i]`

error: `word` borrows an element of `words`, so it cannot be changed
 --> main.byn:6:9
  |
6 |         word += "!"
  |         ^^^^ changed here
  = note: give the new value a name of its own: `new_word = ...`; to change the element, loop over the indices, `for i in range(len(words)):`, and assign to `words[i]`
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// `x.__init__()` names the class of `x`, and `super().__init__()` what stands in for a base class.
#[test]
fn init_called_by_name_shows_the_class_of_the_value() {
    let program = r#"
class Account(Struct):
    owner: str


class Savings(Struct):
    owner: str

    def __init__(self, owner: str):
        super().__init__(owner)
        self.owner = owner.copy()


def main():
    saved = Savings("Ana")
    saved.__init__("Ben")
    print(saved.owner)
"#;
    let expected = r#"
error: undefined name `super`
 --> main.byn:9:9
  |
9 |         super().__init__(owner)
  |         ^^^^^ not defined in this scope
  = note: a class inherits from no other class (reference, "Structs, enums and unions")

error: `__init__` runs when the class is called, never by name
 --> main.byn:9:9
  |
9 |         super().__init__(owner)
  |         ^^^^^^^^^^^^^^^^ called here
  = note: set the fields here, or keep a value of the other class in a field, `account: Embed[Account]`, which lends its fields and methods

error: `__init__` runs when the class is called, never by name
  --> main.byn:15:5
   |
15 |     saved.__init__("Ben")
   |     ^^^^^^^^^^^^^^ called here
   = note: call the class instead, which gives a new value: `Savings(...)` (decision 0068)
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// A module of Python's that Baryon has not gets what does its job, and `import urllib`, which
/// only holds modules, one of them.
#[test]
fn a_python_module_is_answered_with_what_does_its_job() {
    let program = r#"
import bs4
import decimal
import html
import pickle
import timeit
import tkinter
import urllib
import xml.etree
from html.parser import HTMLParser


def main():
    print(html.escape("<b>"))
"#;
    let expected = r#"
error: no module named `bs4`
 --> main.byn:1:8
  |
1 | import bs4
  |        ^^^ no such module
  = note: `re.findall` finds the parts of a page: `re.findall(r'href="([^"]*)"', page)` gives its links, after `import re`

error: no module named `decimal`
 --> main.byn:2:8
  |
2 | import decimal
  |        ^^^^^^^ no such module
  = note: count money in whole cents, an `int`, and write it as `f"{cents / 100:.2f}"`

error: no module named `pickle`
 --> main.byn:4:8
  |
4 | import pickle
  |        ^^^^^^ no such module
  = note: `json.dump` keeps a value in a file and `json.load` reads it back, a class that names `json.Record` too (reference, "JSON")

error: no module named `timeit`
 --> main.byn:5:8
  |
5 | import timeit
  |        ^^^^^^ no such module
  = note: `time.perf_counter()` before and after gives the time between, after `import time`

error: no module named `tkinter`
 --> main.byn:6:8
  |
6 | import tkinter
  |        ^^^^^^^ no such module
  = note: `gui` puts buttons, text fields and pictures in a window: `import gui`

error: no module named `urllib`
 --> main.byn:7:8
  |
7 | import urllib
  |        ^^^^^^ no such module
  = note: `urllib` only holds other modules, so import the one you need: `import urllib.request`

error: no module named `xml.etree`
 --> main.byn:8:8
  |
8 | import xml.etree
  |        ^^^^^^^^^ no such module
  = note: `xml.etree` only holds other modules, so import the one you need: `import xml.etree.ElementTree`

error: the standard library module `html` has no submodules
 --> main.byn:9:6
  |
9 | from html.parser import HTMLParser
  |      ^^^^^^^^^^^ no such module
  = note: `re.findall` finds the parts of a page: `re.findall(r'href="([^"]*)"', page)` gives its links, after `import re`
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// `return []` with no return type asks for one, and so does `return {}`, which once stopped in
/// the backend with "values of type `unknown`" (issue #3899).
#[test]
fn an_empty_list_or_dict_returned_asks_for_the_return_type() {
    let program = r#"
def load(found: bool):
    if not found:
        return []
    return ["a"]


def counts():
    return {}


def main():
    load(True)
    counts()
"#;
    let expected = r#"
error: this function has no return type, so it cannot return an empty list
 --> main.byn:3:16
  |
3 |         return []
  |                ^^ the types of its items are unknown
  = note: declare what it returns, for example `-> list[str]`

error: this function has no return type, so it cannot return `list[str]`
 --> main.byn:4:12
  |
4 |     return ["a"]
  |            ^^^^^ returns a value
  = note: declare what it returns: `-> list[str]`

error: this function has no return type, so it cannot return an empty dict
 --> main.byn:8:12
  |
8 |     return {}
  |            ^^ the types of its items are unknown
  = note: declare what it returns, for example `-> dict[str, int]`
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// `Value`, as messages print it, is `json.Value`, and one that stands where a list is asked for
/// is read as that list.
#[test]
fn a_json_value_is_named_and_read_as_a_type() {
    let program = r"
import json


def settings(text: str) -> Raises[Value, ValueError]:
    return json.loads(text)


def names(text: str) -> Raises[list[str], ValueError]:
    data = json.loads(text)
    return data


def main():
    pass
";
    let expected = r"
error: undefined name `Value`
 --> main.byn:4:35
  |
4 | def settings(text: str) -> Raises[Value, ValueError]:
  |                                   ^^^^^ not defined in this scope
  = note: what `json.loads` gives is a `json.Value`, after `import json`

error: expected `list[str]`, found `Value`
  --> main.byn:10:12
   |
10 |     return data
   |            ^^^^ the function returns `list[str]`
   = note: a `json.Value` holds whatever the text held; `json.loads(text, list[str])` and `json.load(file, list[str])` read that type, where a class of yours names `json.Record`
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// A text given where a function takes a list of any type, as `rng.choice` does.
#[test]
fn a_text_where_a_list_is_asked_for_shows_its_characters() {
    let program = r#"
import random


def total(letters: list[str]) -> int:
    return len(letters)


def main():
    rng = random.Random()
    print(rng.choice("abc"), total("abc"))
"#;
    let expected = r#"
error: `seq` has type `list[T]` here, found `str`
  --> main.byn:10:22
   |
10 |     print(rng.choice("abc"), total("abc"))
   |                      ^^^^^ type `str`
   = note: `list("abc")` is the list of its characters, and `["abc"]` a list of one text

error: `letters` has type `list[str]`, found `str`
  --> main.byn:10:36
   |
10 |     print(rng.choice("abc"), total("abc"))
   |                                    ^^^^^ type `str`
   = note: `list("abc")` is the list of its characters, and `["abc"]` a list of one text
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// A parameter whose name says that it is a text is shown with `str`.
#[test]
fn a_parameter_named_after_a_text_is_shown_as_one() {
    let program = r#"
def show(tag, letter):
    print(tag, letter)


def main():
    show("a", "b")
"#;
    let expected = r"
error: parameter `tag` needs a type
 --> main.byn:1:10
  |
1 | def show(tag, letter):
  |          ^^^ no type annotation
  = note: every parameter's type is written: `tag: str`

error: parameter `letter` needs a type
 --> main.byn:1:15
  |
1 | def show(tag, letter):
  |               ^^^^^^ no type annotation
  = note: every parameter's type is written: `letter: str`
";
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}

/// After `import urllib.parse` the name `urllib` stands for what holds the modules: a name it has
/// not is no module, and it is no value (roadmap 1.7.179).
#[test]
fn what_only_holds_modules_has_no_other_names() {
    let program = r#"
import urllib.parse
from xml import dom


def main():
    print(urllib.robotparser.parse("x"))
    print(urllib)
"#;
    let expected = r#"
error: module `xml` has no `dom`
 --> main.byn:2:17
  |
2 | from xml import dom
  |                 ^^^ not defined there

error: module `urllib` has no `robotparser`
 --> main.byn:6:18
  |
6 |     print(urllib.robotparser.parse("x"))
  |                  ^^^^^^^^^^^ not defined there

error: the module `urllib` cannot be used as a value
 --> main.byn:7:11
  |
7 |     print(urllib)
  |           ^^^^^^ a module
  = note: name something in it: `urllib.NAME`
"#;
    assert_eq!(check_one(program), expected.trim_matches('\n'));
}
