//! The methods of `str` (roadmap 1.13.12): `split`, `strip`, `lstrip`, `rstrip`, `join`,
//! `startswith`, `endswith`, `find`, `count`, `replace`, `lower`, `upper`, `title`, `isdigit`,
//! `splitlines`, `ljust`, `rjust`, `center` (roadmap 1.7.74), `rsplit`, `partition`,
//! `rpartition`, `removeprefix`, `removesuffix`, `rfind`, `index`, `rindex`, `capitalize`,
//! `swapcase`, `zfill` and the tests from `isalpha` to `isupper` (roadmap 1.7.91), `copy` and
//! `encode` (decision 0064), each checked against its signature like any other call and recorded as the built-in
//! `str.<name>`.
//!
//! Each method reads its text and returns a new value, so the receiver is borrowed. An argument
//! Python lets a call leave out, such as the separator of `split` or the fill of `ljust`, may be
//! left out here too; the call records the form it was written in, so no default is passed.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use super::methods::copy_signature;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Integer, Mode, Parameter, Primitive, Signature, Type, TypeKind};

/// What to write instead of `text.format(...)`, which reads its template as the program runs and
/// so could not check it when it is compiled.
const FORMAT_HINT: &str = "write the values inside an f-string: `f\"{name} is {mass:.2f}\"` for \
                           `\"{} is {:.2f}\".format(name, mass)`";

/// The methods of `str` a program can call, for the hint of an unknown one.
const METHODS: &str = "`split`, `rsplit`, `splitlines`, `partition`, `rpartition`, `strip`, \
                       `lstrip`, `rstrip`, `removeprefix`, `removesuffix`, `join`, \
                       `startswith`, `endswith`, `find`, `rfind`, `index`, `rindex`, `count`, \
                       `replace`, `lower`, `upper`, `title`, `capitalize`, `swapcase`, \
                       `ljust`, `rjust`, `center`, `zfill`, `isalpha`, `isalnum`, `isdigit`, \
                       `isdecimal`, `isnumeric`, `isspace`, `islower`, `isupper`, `istitle`, \
                       `isascii`, `isprintable`, `expandtabs`, `translate`, `encode` and `copy`";

impl<'db> Body<'db> {
    /// The call `text.name(arguments)` on a `str`, `function` being `text.name` and `receiver`
    /// the text. An unknown name is an error that lists the methods there are.
    pub(super) fn text_method(
        &mut self,
        node: NodeId,
        function: NodeId,
        receiver: Passed<'db>,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        if let Some(result) = self.library_text_method(node, receiver, name, arguments) {
            return result;
        }
        let text = receiver.ty;
        let given = arguments.positional.len() + arguments.keywords.len();
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let bool = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let words = Type::new(self.db, TypeKind::List(text));
        let counted = [("sub", text), ("start", int), ("end", int)];
        let separator = self.separator_type(text, arguments);
        let cut = [("sep", separator), ("maxsplit", int)];
        let replaced = [("old", text), ("new", text), ("count", int)];
        let (lines, padded) = ([("keepends", bool)], [("width", int), ("fillchar", text)]);
        let (parameters, returns): (&[(&str, Type<'db>)], Type<'db>) = match name {
            "copy" => {
                let signature = copy_signature(text);
                let builtin = Callee::Builtin("str.copy".to_owned());
                return self.check_call(node, name, &signature, Some(receiver), builtin, arguments);
            }
            "encode" => return self.encode(node, receiver, arguments),
            "split" | "rsplit" if self.only_limited(arguments) => (&cut[1..], words),
            "split" | "rsplit" => (optional(&cut, 0, given), words),
            "partition" | "rpartition" => {
                let parts = Type::new(self.db, TypeKind::Tuple(vec![text; 3]));
                (&[("sep", text)], parts)
            }
            "strip" | "lstrip" | "rstrip" if given == 0 => (&[], text),
            "strip" | "lstrip" | "rstrip" => (&[("chars", text)], text),
            "join" => (&[("iterable", words)], text),
            "startswith" | "endswith" => {
                let affix = self.affix_type(text, arguments);
                let name = if name == "startswith" {
                    "prefix"
                } else {
                    "suffix"
                };
                (&[(name, affix)], bool)
            }
            "removeprefix" => (&[("prefix", text)], text),
            "removesuffix" => (&[("suffix", text)], text),
            "find" | "rfind" | "count" => (optional(&counted, 1, given), int),
            "index" | "rindex" => {
                let found = self.raises_library_error(node, int, "ValueError");
                (optional(&counted, 1, given), found)
            }
            "replace" => (optional(&replaced, 2, given), text),
            "lower" | "upper" | "title" | "capitalize" | "swapcase" => (&[], text),
            "isdigit" | "isdecimal" | "isnumeric" | "isalpha" | "isalnum" | "isspace"
            | "islower" | "isupper" => (&[], bool),
            "zfill" => (&padded[..1], text),
            "splitlines" => (optional(&lines, 0, given), words),
            "ljust" | "rjust" | "center" => (optional(&padded, 1, given), text),
            _ => {
                self.untyped(arguments);
                let message = format!("`str` has no method `{name}`");
                let hint = if name == "format" {
                    FORMAT_HINT.to_owned()
                } else {
                    format!("a `str` has the methods {METHODS}")
                };
                return self
                    .lowerer
                    .error(function, &message, "not defined on `str`", Some(&hint));
            }
        };
        let signature = Signature {
            type_parameters: Vec::new(),
            parameters: std::iter::once(("self", text))
                .chain(parameters.iter().copied())
                .map(|(name, ty)| Parameter {
                    name: name.to_owned(),
                    ty,
                    mode: Mode::Borrow,
                    default: false,
                })
                .collect(),
            returns,
            borrows: false,
        };
        let builtin = Callee::Builtin(format!("str.{name}"));
        self.check_call(node, name, &signature, Some(receiver), builtin, arguments)
    }

    /// Whether `split` or `rsplit` is given `maxsplit` alone, by its name: the limit of a split
    /// at whitespace.
    fn only_limited(&self, arguments: &Arguments) -> bool {
        arguments.positional.is_empty()
            && matches!(arguments.keywords.as_slice(), [(name, _)]
                if self.tree.text(*name, self.text) == "maxsplit")
    }

    /// The type of the `sep` that `split` or `rsplit` is given: `text`, a `str`, or `None` when
    /// it is written as `None`, which splits at whitespace as leaving it out does.
    fn separator_type(&self, text: Type<'db>, arguments: &Arguments) -> Type<'db> {
        let named = |&&(name, _): &&(NodeId, NodeId)| self.tree.text(name, self.text) == "sep";
        let given = arguments.positional.first().or_else(|| {
            arguments
                .keywords
                .iter()
                .find(named)
                .map(|(_, value)| value)
        });
        match given {
            Some(&value) if self.tree.kind(value) == SyntaxKind::None => {
                Type::new(self.db, TypeKind::None)
            }
            _ => text,
        }
    }

    /// The type of what `startswith` or `endswith` is given to look for: `text`, a `str`, or a
    /// tuple of them, any of which will do, written out or in a variable.
    fn affix_type(&mut self, text: Type<'db>, arguments: &Arguments) -> Type<'db> {
        let &[affix] = arguments.positional.as_slice() else {
            return text;
        };
        match self.tree.kind(affix) {
            SyntaxKind::Tuple => {
                let count = self.tree.children_with(affix, Role::Item).count();
                Type::new(self.db, TypeKind::Tuple(vec![text; count]))
            }
            SyntaxKind::Name => {
                let found = self.expression(affix, None);
                match found.kind(self.db) {
                    TypeKind::Tuple(items) if items.iter().all(|&item| item == text) => found,
                    _ => text,
                }
            }
            _ => text,
        }
    }

    /// Reports the bytes literal `node`, `b"abc"`: there is no `bytes` type yet, and bytes are an
    /// `Array[u8, 1]` (decision 0036).
    pub(super) fn bytes_literal(&mut self, node: NodeId) -> Type<'db> {
        let written = self.tree.text(node, self.text);
        let text = written.trim_start_matches(['b', 'B']);
        let plain = text.starts_with(['"', '\'']) && !text.contains(['\\', '\n']);
        let hint = if plain {
            format!("bytes are an `Array[u8, 1]`: write `{text}.encode()`")
        } else {
            "bytes are an `Array[u8, 1]`: write a text's as `text.encode()`, and any others as \
             numbers, `Array([137, 80]).astype(u8)`"
                .to_owned()
        };
        self.lowerer.error(
            node,
            "there is no type `bytes` yet",
            "a bytes literal",
            Some(&hint),
        )
    }

    /// `text.encode()` (decision 0064): an `Array[u8, 1]` of the text's UTF-8 bytes. The one
    /// argument it may take, `encoding`, by position or keyword, must be `"utf-8"`, and is not
    /// passed on: the call is recorded with the text alone.
    fn encode(&mut self, node: NodeId, receiver: Passed<'db>, arguments: &Arguments) -> Type<'db> {
        let encoding = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            ([], []) => None,
            ([encoding], []) => Some(*encoding),
            ([], [(name, encoding)]) if self.tree.text(*name, self.text) == "encoding" => {
                Some(*encoding)
            }
            _ => {
                self.untyped(arguments);
                return self.lowerer.error(
                    node,
                    "`encode` takes only `encoding=\"utf-8\"`",
                    "wrong arguments",
                    Some("text is encoded as UTF-8: write `text.encode()` (decision 0064)"),
                );
            }
        };
        if let Some(encoding) = encoding {
            self.encoding(encoding);
        }
        let byte = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        );
        let bytes = Type::new(
            self.db,
            TypeKind::Array {
                element: byte,
                rank: 1,
            },
        );
        let signature = Signature {
            type_parameters: Vec::new(),
            parameters: vec![Parameter {
                name: "self".to_owned(),
                ty: receiver.ty,
                mode: Mode::Borrow,
                default: false,
            }],
            returns: bytes,
            borrows: false,
        };
        let builtin = Callee::Builtin("str.encode".to_owned());
        let only_text = Arguments {
            positional: Vec::new(),
            keywords: Vec::new(),
        };
        self.check_call(
            node,
            "encode",
            &signature,
            Some(receiver),
            builtin,
            &only_text,
        )
    }

    /// `data.decode()` (decision 0064) on an array: a `str` of the bytes of an `Array[u8, 1]`,
    /// which raises the library's `ValueError` when they are not UTF-8. Its one optional
    /// argument, `encoding`, must be `"utf-8"`.
    pub(super) fn decode(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let encoding = match (
            arguments.positional.as_slice(),
            arguments.keywords.as_slice(),
        ) {
            ([], []) => None,
            ([encoding], []) => Some(*encoding),
            ([], [(name, encoding)]) if self.tree.text(*name, self.text) == "encoding" => {
                Some(*encoding)
            }
            _ => {
                self.untyped(arguments);
                return self.lowerer.error(
                    node,
                    "`decode` takes only `encoding=\"utf-8\"`",
                    "wrong arguments",
                    Some("bytes are decoded as UTF-8: write `data.decode()` (decision 0064)"),
                );
            }
        };
        if let Some(encoding) = encoding {
            self.encoding(encoding);
        }
        let u8 = TypeKind::Primitive(Primitive::Integer(Integer::U8));
        let bytes = matches!(base.kind(self.db), TypeKind::Array { element, rank: 1 }
            if *element.kind(self.db) == u8);
        if !bytes {
            let message = format!(
                "`decode` needs an `Array[u8, 1]`, found `{}`",
                self.show(base)
            );
            return self.lowerer.error(
                node,
                &message,
                "not bytes",
                Some("`decode` reads UTF-8 bytes, as `gzip.decompress` gives them"),
            );
        }
        let text = Type::new(self.db, TypeKind::Str);
        self.raises_library_error(node, text, "ValueError")
    }
}

/// The first `given` of `parameters`, at least `needed` of them: the form of a method that lets
/// the rest be left out which a call of `given` arguments is checked against.
fn optional<'p, 'db>(
    parameters: &'p [(&'p str, Type<'db>)],
    needed: usize,
    given: usize,
) -> &'p [(&'p str, Type<'db>)] {
    &parameters[..given.clamp(needed, parameters.len())]
}
