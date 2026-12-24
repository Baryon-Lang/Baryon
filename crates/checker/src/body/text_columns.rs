//! pandas's work on a whole column of text (roadmap 3.13.39): `names.str.lower()`,
//! `names.str.contains("a", regex=False)`, `names.str.split(",").str.get(0)` and the rest, on an
//! array of `str` with or without missing values, and `values.replace(old, new)`.
//!
//! `names.str` is no value: it stands only before one of these methods, each of which gives a new
//! array. An element that is `None` stays `None`. pandas reads some texts as patterns, where
//! `.` stands for any character; here every text is looked for as it is written, so one a pattern
//! would read another way needs `regex=False` beside it, as it does in pandas.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use super::relations;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Integer, Mode, Parameter, Primitive, Signature, Type, TypeKind};

/// The methods of `names.str`, for the hint of one that is not built.
const METHODS: &str = "`lower`, `upper`, `title`, `capitalize`, `strip`, `lstrip`, `rstrip`, \
                       `replace`, `contains`, `startswith`, `endswith`, `len`, `count`, `find`, \
                       `get` and `split(...).str.get(i)`";

/// The characters a pattern gives a meaning of their own.
const SPECIAL: &[char] = &[
    '.', '^', '$', '*', '+', '?', '{', '}', '[', ']', '\\', '|', '(', ')',
];

/// What the elements of a method's result are.
#[derive(Clone, Copy)]
enum Gives {
    /// Text.
    Text,
    /// Text, or `None` for an element with nothing at the position asked for.
    TextOrNone,
    /// A `bool`.
    Bool,
    /// An `i64`.
    Whole,
}

/// How pandas reads the text a method looks for when the call has no `regex=`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reads {
    /// As it is written: `replace`.
    Written,
    /// As a pattern: `contains` and `count`.
    Pattern,
    /// As a pattern when it is longer than one character: `split`.
    LongPattern,
}

impl<'db> Body<'db> {
    /// The type of the call `node` of `function` with `arguments` when it is
    /// `names.str.method(...)` on an array of text. `None` for any other call.
    pub(super) fn text_column_call(
        &mut self,
        node: NodeId,
        function: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let (receiver, method) = self.text_accessor(function)?;
        // `names.str.split(",").str.get(0)` is one method, since the lists `split` alone gives
        // are no column.
        let split = (self.tree.kind(receiver) == SyntaxKind::Call)
            .then(|| self.tree.child(receiver, Role::Function))
            .flatten()
            .and_then(|function| self.text_accessor(function))
            .filter(|(_, inner)| self.tree.text(*inner, self.text) == "split");
        let (value, pieces) = match split {
            Some((value, _)) => (value, Some(self.arguments(receiver))),
            None => (receiver, None),
        };
        let base = self.expression(value, None);
        let optional = match base.kind(self.db) {
            TypeKind::TextArray => false,
            TypeKind::OptionalArray(element) if matches!(element.kind(self.db), TypeKind::Str) => {
                true
            }
            TypeKind::Unknown => {
                self.untyped(arguments);
                return Some(base);
            }
            _ => return None,
        };
        let name = self.tree.text(method, self.text).to_owned();
        let text = Type::new(self.db, TypeKind::Str);
        let whole = self.int_type();
        let written = arguments.positional.len() + arguments.keywords.len();
        let mut called = arguments.clone();
        let (recorded, parameters, gives): (&str, &[(&str, Type<'db>)], Gives) =
            match (name.as_str(), pieces) {
                ("get", Some(pieces)) => {
                    // The separator stands before the position, as the two calls are written.
                    let Ok(separator) = self.split_separator(receiver, &pieces) else {
                        self.untyped(arguments);
                        return Some(self.lowerer.unknown());
                    };
                    called.positional.splice(0..0, separator);
                    if separator.is_some() {
                        ("piece", &[("pat", text), ("i", whole)], Gives::TextOrNone)
                    } else {
                        ("word", &[("i", whole)], Gives::TextOrNone)
                    }
                }
                ("split", None) => return Some(self.split_alone(node, arguments)),
                ("lower" | "upper" | "title" | "capitalize", None) => (&name, &[], Gives::Text),
                ("strip" | "lstrip" | "rstrip", None) if written == 0 => (&name, &[], Gives::Text),
                ("strip", None) => ("strip_of", &[("to_strip", text)], Gives::Text),
                ("lstrip", None) => ("lstrip_of", &[("to_strip", text)], Gives::Text),
                ("rstrip", None) => ("rstrip_of", &[("to_strip", text)], Gives::Text),
                ("replace", None) => ("replace", &[("pat", text), ("repl", text)], Gives::Text),
                ("contains", None) => ("contains", &[("pat", text)], Gives::Bool),
                ("startswith" | "endswith", None) => (&name, &[("pat", text)], Gives::Bool),
                ("len", None) => ("len", &[], Gives::Whole),
                ("count", None) => ("count", &[("pat", text)], Gives::Whole),
                ("find", None) => ("find", &[("sub", text)], Gives::Whole),
                ("get", None) => ("get", &[("i", whole)], Gives::TextOrNone),
                _ => return Some(self.unbuilt_text_method(node, &name, arguments)),
            };
        let reads = match recorded {
            "contains" | "count" => Some(Reads::Pattern),
            "replace" => Some(Reads::Written),
            _ => None,
        };
        if reads.is_some_and(|reads| !self.taken_as_written(&mut called, reads)) {
            return Some(self.lowerer.unknown());
        }
        let signature = Signature {
            type_parameters: Vec::new(),
            parameters: std::iter::once(("self", base))
                .chain(parameters.iter().copied())
                .map(|(name, ty)| Parameter {
                    name: name.to_owned(),
                    ty,
                    mode: Mode::Borrow,
                    default: false,
                })
                .collect(),
            returns: self.text_result(gives, optional),
            borrows: false,
        };
        let receiver = Passed {
            node: value,
            mode: Mode::Borrow,
            ty: base,
        };
        let builtin = Callee::Builtin(format!("Array.str_{recorded}"));
        Some(self.check_call(node, &name, &signature, Some(receiver), builtin, &called))
    }

    /// `names` and `method` when `function` is `names.str.method`, read from the syntax alone.
    fn text_accessor(&self, function: NodeId) -> Option<(NodeId, NodeId)> {
        let method = self.tree.child(function, Role::Attribute)?;
        let accessor = self.tree.child(function, Role::Value)?;
        let named = self.tree.kind(accessor) == SyntaxKind::Attribute
            && self
                .tree
                .text(self.tree.child(accessor, Role::Attribute)?, self.text)
                == "str";
        Some((
            self.tree.child(accessor, Role::Value).filter(|_| named)?,
            method,
        ))
    }

    /// The array a method gives whose elements are what `gives` says, `None` among them when the
    /// receiver's are `optional`.
    fn text_result(&self, gives: Gives, optional: bool) -> Type<'db> {
        let element = match gives {
            Gives::Text | Gives::TextOrNone => TypeKind::Str,
            Gives::Bool => TypeKind::Primitive(Primitive::Bool),
            Gives::Whole => TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        };
        let is_text = matches!(element, TypeKind::Str);
        let element = Type::new(self.db, element);
        let kind = if optional || matches!(gives, Gives::TextOrNone) {
            TypeKind::OptionalArray(element)
        } else if is_text {
            TypeKind::TextArray
        } else {
            TypeKind::Array { element, rank: 1 }
        };
        Type::new(self.db, kind)
    }

    /// Takes `regex=` out of `arguments`, whose first is the text a method looks for. False after
    /// reporting `regex=True`, or for a method that `reads` a pattern in pandas, a text that is
    /// not written out, or has a character with a meaning in a pattern, with no `regex=False`.
    fn taken_as_written(&mut self, arguments: &mut Arguments, reads: Reads) -> bool {
        let named = |name: &str, keyword: NodeId| self.tree.text(keyword, self.text) == name;
        let regex = arguments
            .keywords
            .iter()
            .position(|&(keyword, _)| named("regex", keyword))
            .map(|at| arguments.keywords.remove(at));
        if let Some((keyword, value)) = regex {
            if self.tree.text(value, self.text) == "False" {
                return true;
            }
            self.untyped(arguments);
            self.lowerer.error(
                keyword,
                "a pattern over an array of text is not built yet",
                "only `regex=False`",
                Some(
                    "search each element with the module `re`: \
                     `Array([re.search(pattern, name) is not None for name in names])`",
                ),
            );
            return false;
        }
        let looked = arguments.positional.first().copied().or_else(|| {
            let mut keywords = arguments.keywords.iter();
            let found = keywords.find(|&&(keyword, _)| named("pat", keyword));
            found.map(|&(_, value)| value)
        });
        let Some(looked) = looked.filter(|_| reads != Reads::Written) else {
            return true;
        };
        if self.literal_text(looked).is_some_and(|text| {
            !text.contains(SPECIAL) || reads == Reads::LongPattern && text.chars().count() == 1
        }) {
            return true;
        }
        self.untyped(arguments);
        self.lowerer.error(
            looked,
            "pandas reads this text as a pattern, and Baryon as it is written",
            "may mean something else",
            Some("write `regex=False` after it, which means the same in both"),
        );
        false
    }

    /// The separator of the call `split`, `names.str.split(...)` with `arguments`: `None`
    /// for one that splits at spaces, and `Err` after reporting any argument but one text and
    /// `regex=False`.
    fn split_separator(
        &mut self,
        split: NodeId,
        arguments: &Arguments,
    ) -> Result<Option<NodeId>, ()> {
        let mut arguments = arguments.clone();
        if !self.taken_as_written(&mut arguments, Reads::LongPattern) {
            return Err(());
        }
        match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            ([], []) => return Ok(None),
            (&[separator], []) => return Ok(Some(separator)),
            ([], &[(name, separator)]) if self.tree.text(name, self.text) == "pat" => {
                return Ok(Some(separator));
            }
            _ => {}
        }
        self.untyped(&arguments);
        self.lowerer.error(
            split,
            "`split` of an array of text takes the text to split at, or nothing",
            "wrong arguments",
            Some("for example `names.str.split(\",\").str.get(0)`"),
        );
        Err(())
    }

    /// Reports the call `node`, `names.str.split(...)` with nothing taken from the lists it gives.
    fn split_alone(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        self.untyped(arguments);
        self.lowerer.error(
            node,
            "`split` of an array of text gives a list for each element, which no array holds",
            "lists of `str`",
            Some(
                "take one piece of each, `names.str.split(\",\").str.get(0)`, or keep the lists in \
                 a list, `[name.split(\",\") for name in names]`",
            ),
        )
    }

    /// Reports the call `node` of `names.str.name(...)`, which is not built.
    fn unbuilt_text_method(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.untyped(arguments);
        let message = format!("`str.{name}` of an array of text is not built yet");
        let hint = format!(
            "there are {METHODS}; for any other work, go through the elements: \
             `Array([name[:3] for name in names])`"
        );
        self.lowerer
            .error(node, &message, "not built yet", Some(&hint))
    }

    /// The call `node` of the method `name` with `arguments` on an array of type `base`: the
    /// array's own type when it is `replace`, which gives a new array with one value in place of
    /// another, and `None`, with nothing checked, for any other method. The values are the whole
    /// of an element, as in pandas: `replace(old, new)`, or for text a dict of them.
    pub(super) fn array_replace(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if name != "replace" {
            return None;
        }
        let element = match base.kind(self.db) {
            TypeKind::Array { element, rank: 1 } | TypeKind::OptionalArray(element) => *element,
            TypeKind::TextArray => Type::new(self.db, TypeKind::Str),
            _ => return None,
        };
        let is_text = matches!(element.kind(self.db), TypeKind::Str);
        let is_number = matches!(
            element.kind(self.db),
            TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_))
        );
        if !is_text && !is_number {
            return None;
        }
        match *arguments.positional.as_slice() {
            [old, new] if arguments.keywords.is_empty() => {
                for value in [old, new] {
                    let found = self.expression(value, Some(element));
                    self.expect(value, element, found, "`replace` takes the elements' type,");
                }
            }
            [changes] if arguments.keywords.is_empty() && is_text => {
                let kind = TypeKind::Dict {
                    key: element,
                    value: element,
                };
                let dict = Type::new(self.db, kind);
                let found = self.expression(changes, Some(dict));
                if !relations::is_unknown(self.db, found) {
                    self.expect(changes, dict, found, "`replace` takes");
                }
            }
            _ => {
                self.untyped(arguments);
                let hint = if is_text {
                    "for example `df[\"sex\"].replace({\"male\": \"M\", \"female\": \"F\"})` or \
                     `df[\"sex\"].replace(\"male\", \"M\")`"
                } else {
                    "for example `df[\"a\"].replace(-999, 0)`; for several values, call it once for \
                     each"
                };
                let message = "`replace` takes a value and what to put in its place";
                self.lowerer
                    .error(node, message, "wrong arguments", Some(hint));
                return Some(self.lowerer.unknown());
            }
        }
        Some(base)
    }
}
