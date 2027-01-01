//! Signature help: what the call being written at the cursor takes, and which of its parameters
//! comes next.

use super::hover::{around_parameters, item_documentation, parameter};
use super::{Target, outline};
use crate::Session;
use database::{File, Package};
use std::ops::Range;
use types::{Declaration, Item, TypeDb};

/// What [`Session::signatures`] shows for a call: one way of calling the function, and the
/// parameter that the argument at the cursor is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CallSignature {
    /// The function as one line of code, `def step(dt: f64, count: i64 = ...) -> None`, without
    /// the `self` that a call does not write; or a class with what makes one of it,
    /// `Body(mass: f64)`.
    pub label: String,
    /// Where each parameter stands in `label`, as byte offsets, in order.
    pub parameters: Vec<Range<usize>>,
    /// Which of `parameters` the argument at the cursor is for, or `None` when it has no place:
    /// one argument too many, or the name of no parameter.
    pub active: Option<usize>,
    /// The documentation string of the function or the class, as
    /// [`Hover::documentation`](super::Hover::documentation) gives it.
    pub documentation: Option<String>,
}

impl Session {
    /// The ways to call the function whose arguments are being written at byte `offset` of
    /// `file`, with the parameter that the argument there is for. A function with overloads has
    /// one for each, and those that take the argument come first. Empty when the cursor is in no
    /// call, or in one of something whose signature the program cannot read: a name the language
    /// provides, such as `print`, or a method of an array, a list or a `str`.
    ///
    /// The innermost call counts, and a list or a tuple among its arguments is part of it.
    ///
    /// Cost: one pass over the text before the cursor, and lookups in cached results.
    ///
    /// ```
    /// use driver::Session;
    ///
    /// let mut session = Session::new();
    /// let text = "def step(dt: f64, count: i64 = 1) -> f64:\n    return dt * f64(count)\n\n\n\
    ///             def main():\n    print(step(0.1, ))\n";
    /// let file = session.add_file("main.byn", text)?;
    /// let second = u32::try_from(text.rfind("))").unwrap()).unwrap();
    ///
    /// let signatures = session.signatures(file, second);
    /// assert_eq!(signatures[0].label, "def step(dt: f64, count: i64 = ...) -> f64");
    /// let active = signatures[0].parameters[signatures[0].active.unwrap()].clone();
    /// assert_eq!(&signatures[0].label[active], "count: i64 = ...");
    /// # Ok::<(), source::SourceError>(())
    /// ```
    #[must_use]
    pub fn signatures(&self, file: File, offset: u32) -> Vec<CallSignature> {
        let here = self.cursor(file, offset);
        let Some(call) = open_call(&here.text[..here.offset as usize]) else {
            return Vec::new();
        };
        // An offset into a source file fits, as the file is smaller than 4 GiB.
        let callee = self.cursor(file, u32::try_from(call.callee).unwrap_or(u32::MAX));
        let Some((_, target)) = callee.target() else {
            return Vec::new();
        };
        let mut signatures: Vec<CallSignature> = ways(callee.db, callee.package, &target)
            .into_iter()
            .map(|way| way.at(&call))
            .collect();
        signatures.sort_by_key(|signature| signature.active.is_none());
        signatures
    }
}

/// The call whose arguments the cursor is in.
#[derive(Debug, PartialEq, Eq)]
struct OpenCall<'a> {
    /// The byte offset where what is called ends, just before the parenthesis.
    callee: usize,
    /// How many arguments stand before the cursor's.
    before: usize,
    /// The name in front of the cursor's argument, `dt` in `dt=0.1`.
    keyword: Option<&'a str>,
}

/// One bracket that is open at the cursor.
struct Bracket {
    /// Its offset.
    at: usize,
    /// Whether it opens a call's arguments: a parenthesis right after a name.
    call: bool,
    /// The commas right inside it so far.
    commas: usize,
    /// Where the part after the last of them starts.
    part: usize,
}

/// The innermost call that is open at the end of `text`, or `None` outside every call.
///
/// The text is read rather than the tree, since the parser makes of a call without its closing
/// parenthesis whatever fits the lines after it. A `def` or a `class` at the start of a line
/// begins anew, so a bracket left open further up does not reach it.
fn open_call(text: &str) -> Option<OpenCall<'_>> {
    let bytes = text.as_bytes();
    let mut open: Vec<Bracket> = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'#' => at = text[at..].find('\n').map_or(text.len(), |end| at + end),
            b'"' | b'\'' => at = string_end(text, at),
            b'(' | b'[' | b'{' => {
                open.push(Bracket {
                    at,
                    call: bytes[at] == b'(' && called(text, at),
                    commas: 0,
                    part: at + 1,
                });
                at += 1;
            }
            b')' | b']' | b'}' => {
                open.pop();
                at += 1;
            }
            b',' => {
                if let Some(bracket) = open.last_mut() {
                    bracket.commas += 1;
                    bracket.part = at + 1;
                }
                at += 1;
            }
            b'\n' => {
                at += 1;
                if ["def ", "class ", "@"]
                    .iter()
                    .any(|start| text[at..].starts_with(start))
                {
                    open.clear();
                }
            }
            _ => at += 1,
        }
    }
    let call = open.into_iter().rfind(|bracket| bracket.call)?;
    let keyword = text[call.part..]
        .split_once('=')
        .filter(|(_, value)| !value.starts_with('='))
        .map(|(name, _)| name.trim())
        .filter(|name| is_name(name));
    Some(OpenCall {
        callee: call.at,
        before: call.commas,
        keyword,
    })
}

/// Where the string that starts with the quote at `start` ends: after its closing quote, or at
/// the end of the line for one that is not closed yet, or of the text for a triple-quoted one.
fn string_end(text: &str, start: usize) -> usize {
    let bytes = text.as_bytes();
    let quote = &text[start..=start];
    let triple = quote.repeat(3);
    let (closing, lines) = if text[start..].starts_with(&triple) {
        (triple.as_str(), true)
    } else {
        (quote, false)
    };
    let mut at = start + closing.len();
    while at < bytes.len() {
        if bytes[at..].starts_with(closing.as_bytes()) {
            return at + closing.len();
        }
        match bytes[at] {
            b'\n' if !lines => return at,
            b'\\' => at += 2,
            _ => at += 1,
        }
    }
    bytes.len()
}

/// Whether the parenthesis at `at` in `text` opens the arguments of a call: it follows a name
/// that is no keyword, and not the one a `def` or `class` defines.
fn called(text: &str, at: usize) -> bool {
    let before = &text[..at];
    let name = last_word(before);
    let kept = [
        "in", "and", "or", "not", "if", "else", "return", "is", "lambda", "yield",
    ];
    !name.is_empty()
        && !kept.contains(&name)
        && !["def", "class"].contains(&last_word(before[..at - name.len()].trim_end()))
}

/// The word that `text` ends in, which may be empty.
fn last_word(text: &str) -> &str {
    let start = text
        .char_indices()
        .rev()
        .take_while(|(_, letter)| letter.is_alphanumeric() || *letter == '_')
        .last()
        .map_or(text.len(), |(index, _)| index);
    &text[start..]
}

/// Whether `text` is one name and nothing else.
fn is_name(text: &str) -> bool {
    !text.is_empty()
        && last_word(text) == text
        && !text.starts_with(|first: char| first.is_ascii_digit())
}

/// One way to call something: the text of each parameter with its name, and what stands before
/// and after them.
struct Way {
    /// What stands before the parameters, `def step(`.
    head: String,
    /// Each parameter's name, and the parameter as it is written.
    parameters: Vec<(String, String)>,
    /// What stands after them, `) -> f64`.
    tail: String,
    /// What the function or the class says of itself.
    documentation: Option<String>,
}

impl Way {
    /// A call of the function or method `item`, without its `self`. `None` when `item` is no
    /// function.
    fn of(db: &dyn TypeDb, item: Item<'_>) -> Option<Self> {
        let Declaration::Function(signature) = &db.declaration(item).declaration else {
            return None;
        };
        let (head, tail) = around_parameters(db, name(db, item), signature);
        let written = signature.parameters.iter().enumerate();
        Some(Self {
            head,
            parameters: written
                .filter(|(index, one)| *index > 0 || one.name != "self")
                .map(|(_, one)| (one.name.clone(), parameter(db, one)))
                .collect(),
            tail,
            documentation: item_documentation(db, item),
        })
    }

    /// A call that makes a value of the class `class`: from `parameters`, those of its
    /// `__init__` or its fields.
    fn made(db: &dyn TypeDb, class: Item<'_>, parameters: Vec<(String, String)>) -> Self {
        Self {
            head: format!("{}(", name(db, class)),
            parameters,
            tail: ")".to_owned(),
            documentation: item_documentation(db, class),
        }
    }

    /// The signature as the editor shows it for `call`.
    fn at(self, call: &OpenCall<'_>) -> CallSignature {
        let mut label = self.head;
        let mut places = Vec::new();
        for (_, written) in &self.parameters {
            if !places.is_empty() {
                label.push_str(", ");
            }
            places.push(label.len()..label.len() + written.len());
            label.push_str(written);
        }
        label.push_str(&self.tail);
        let active = match call.keyword {
            Some(keyword) => self.parameters.iter().position(|(name, _)| name == keyword),
            None => (call.before < places.len()).then_some(call.before),
        };
        CallSignature {
            label,
            parameters: places,
            active,
            documentation: self.documentation,
        }
    }
}

/// The ways to call `target`; none for what is not called, or whose signature is not known.
fn ways(db: &dyn TypeDb, package: Package, target: &Target<'_>) -> Vec<Way> {
    match target {
        Target::Item(item) => match &db.declaration(*item).declaration {
            // Each overload is a `def` of the same name.
            Declaration::Function(_) => {
                let file = item.file(db);
                let (tree, text) = (db.parse(file).tree(), file.source(db).text());
                let wanted = name(db, *item);
                outline::definitions(tree, text, tree.root())
                    .into_iter()
                    .filter(|defined| defined.text == wanted)
                    .filter_map(|defined| Way::of(db, Item::new(db, package, file, defined.name)))
                    .collect()
            }
            Declaration::Struct { fields, .. } => {
                let made = methods(db, *item, "__init__");
                if made.is_empty() {
                    let fields = fields.iter().map(|field| {
                        let default = if field.default { " = ..." } else { "" };
                        let ty = field.ty.display(db);
                        (field.name.clone(), format!("{}: {ty}{default}", field.name))
                    });
                    return vec![Way::made(db, *item, fields.collect())];
                }
                made.into_iter()
                    .map(|way| Way::made(db, *item, way.parameters))
                    .collect()
            }
            _ => Vec::new(),
        },
        Target::Member { class, name } => methods(db, *class, name),
        _ => Vec::new(),
    }
}

/// The ways to call the method `wanted` of a value of the class or trait `class`.
fn methods(db: &dyn TypeDb, class: Item<'_>, wanted: &str) -> Vec<Way> {
    let (Declaration::Struct { methods, .. } | Declaration::Trait { methods, .. }) =
        &db.declaration(class).declaration
    else {
        return Vec::new();
    };
    methods
        .iter()
        .filter(|&&method| name(db, method) == wanted)
        .filter_map(|&method| Way::of(db, method))
        .collect()
}

/// The name of a definition, as written.
fn name<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> &'db str {
    let file = item.file(db);
    db.parse(file)
        .tree()
        .text(item.name(db), file.source(db).text())
}

#[cfg(test)]
mod tests {
    use super::{OpenCall, open_call};

    /// The call open at the end of `text`, as what is called, the arguments before the last, and
    /// the last one's keyword.
    fn call(text: &str) -> Option<(&str, usize, Option<&str>)> {
        open_call(text).map(
            |OpenCall {
                 callee,
                 before,
                 keyword,
             }| { (super::last_word(&text[..callee]), before, keyword) },
        )
    }

    #[test]
    fn the_innermost_call_counts() {
        assert_eq!(call("f(1, g(2, 3, "), Some(("g", 2, None)));
        assert_eq!(call("f(1, g(2, 3), "), Some(("f", 2, None)));
        assert_eq!(call("f(1, g(2, 3))"), None);
        assert_eq!(call("x.move("), Some(("move", 0, None)));
    }

    #[test]
    fn brackets_among_the_arguments_are_part_of_the_call() {
        assert_eq!(call("f(a, [1, 2, "), Some(("f", 1, None)));
        assert_eq!(call("f([1, 2], (3 + "), Some(("f", 1, None)));
    }

    #[test]
    fn an_argument_may_have_a_name() {
        assert_eq!(call("f(1, step=0."), Some(("f", 1, Some("step"))));
        assert_eq!(call("f(1, a == "), Some(("f", 1, None)));
        assert_eq!(call("f(1, a <= "), Some(("f", 1, None)));
    }

    #[test]
    fn strings_and_comments_hold_no_brackets() {
        assert_eq!(call("f(\"(,\", "), Some(("f", 1, None)));
        assert_eq!(call("f('\\'(', "), Some(("f", 1, None)));
        assert_eq!(call("f(1,  # (one,\n  "), Some(("f", 1, None)));
        assert_eq!(call("\"\"\"(\n(\"\"\"\nf("), Some(("f", 0, None)));
        // A cursor in a string is still in the call, and a string that is not closed ends with
        // its line.
        assert_eq!(call("f(1, \"a, ("), Some(("f", 1, None)));
        assert_eq!(call("s = \"(\nf(ψ, "), Some(("f", 1, None)));
    }

    #[test]
    fn what_is_no_call_is_none() {
        assert_eq!(call("(1, "), None);
        assert_eq!(call("def f(a, "), None);
        assert_eq!(call("class A("), None);
        assert_eq!(call("x = a and (b, "), None);
        // The `def` after a call left open belongs to a function of its own.
        assert_eq!(call("f(1,\ndef g():\n    "), None);
    }
}
