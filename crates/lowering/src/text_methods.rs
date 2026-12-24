//! `str`'s methods and its indexing and slicing (roadmap 1.13.12). Each is one call of
//! [`Builtin::Text`] with the text borrowed where it is; the backend and the runtime do the work.
//!
//! `text[i]` and `text[i:j:k]` count characters, as Python's do, and follow the rules of a list:
//! a negative literal counts from the end, an index or a bound outside the text panics, and a
//! slice is a new `str`. The text's length comes from [`Builtin::LengthStr`], then the index or
//! range is checked against it exactly as an array's is, then [`TextMethod::Take`] copies the
//! characters out.
//!
//! `text.encode()` and `data.decode()` (decision 0064) are [`TextMethod::Encode`] and
//! [`TextMethod::Decode`] calls; `decode` can fail as `int(text)` does.
//!
//! `int(text)` and `float(text)` (decision 0037) are [`TextMethod::ParseInt`] and
//! [`TextMethod::ParseFloat`] calls that can fail: the checker records the library's
//! `ValueError` as the call's error, and the call gets an error edge like any fallible call.

use crate::builder::Builder;
use mir::{
    Argument, BinaryOperator, Builtin, Callee, Constant, ConstantValue, Operand, Place, Rvalue,
    SliceIndex, TerminatorKind, TextMethod,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Whether `node` indexes or slices a `str`, which makes a new `str` rather than naming a
    /// place.
    pub(crate) fn is_text_subscript(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Subscript
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| matches!(self.ty(value).kind(self.db), TypeKind::Str))
    }

    /// `text[i]` or `text[i:j:k]` into `place`: a new `str` of the characters taken, after the
    /// checks that keep the index or range inside the text.
    ///
    /// Cost: one pass to count the characters, and one to copy the ones taken.
    pub(crate) fn text_subscript(&mut self, place: Place, node: NodeId) {
        let (Some(text), Some(index)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Index),
        ) else {
            return;
        };
        let source = self.borrow(text);
        let int = self.int_type();
        let length = self.temporary(int, node);
        let borrowed = vec![Argument::Borrow(source.clone())];
        self.text_call(Place::from(length), Builtin::LengthStr, borrowed, node);
        let length = Operand::Copy(Place::from(length));
        let copy = |local| Operand::Copy(Place::from(local));
        let (start, count, step) = if self.takes_range(index) {
            let SliceIndex::Range {
                start,
                length,
                step,
            } = self.range_within(&length, 0, index)
            else {
                return;
            };
            (copy(start), copy(length), copy(step))
        } else if self.tree.kind(index) == SyntaxKind::Tuple {
            return self.unsupported(index, "more than one index into a `str`");
        } else {
            let one = Operand::Constant(Constant::integer(int, 1));
            let at = self.index_within(Some(length), 0, index, false);
            (copy(at), one.clone(), one)
        };
        let arguments = vec![
            Argument::Borrow(source),
            Argument::Owned(start),
            Argument::Owned(count),
            Argument::Owned(step),
        ];
        self.text_call(place, Builtin::Text(TextMethod::Take), arguments, node);
    }

    /// The text `text[::-1]` of the borrowed `text`, in a new temporary the statement drops.
    ///
    /// Cost: one pass to count the characters, and one to copy them.
    pub(crate) fn turned_text(&mut self, text: &Place, node: NodeId) -> Place {
        let int = self.int_type();
        let borrowed = || Argument::Borrow(text.clone());
        let length = self.temporary(int, node);
        let count = vec![borrowed()];
        self.text_call(Place::from(length), Builtin::LengthStr, count, node);
        // The last character is at `length - 1`; an empty text takes none, from any start.
        let last = self.temporary(int, node);
        let length = || Operand::Copy(Place::from(length));
        let one = |sign| Operand::Constant(Constant::integer(int, sign));
        let before = Rvalue::Binary(BinaryOperator::Subtract, length(), one(1));
        self.assign(Place::from(last), before, node);
        let arguments = vec![
            borrowed(),
            Argument::Owned(Operand::Copy(Place::from(last))),
            Argument::Owned(length()),
            Argument::Owned(one(-1)),
        ];
        let turned = Place::from(self.temporary(self.ty(node), node));
        let take = Builtin::Text(TextMethod::Take);
        self.text_call(turned.clone(), take, arguments, node);
        self.drop_later(turned.local);
        turned
    }

    /// `text.method(arguments…)` into `place`, `arguments` starting with the text. Most methods
    /// are one call with each argument borrowed. `copy` builds a new `str`; a method that takes
    /// a number too is written by [`text_with_defaults`](Self::text_with_defaults) or the
    /// `text_searches` module. `split` and the strips without an argument work on whitespace.
    pub(crate) fn text_method(
        &mut self,
        place: Place,
        method: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let text_method = match (method, arguments.len()) {
            // `text[i]` is a new `str` already, so `text[i].copy()` is that one, not a second. One
            // that holds a call, `xs.pop()[1:3]`, may be computed by now: `write` takes it as it
            // is, where computing it here would run the call again (roadmap 1.9.2236).
            ("copy", 1) if self.is_text_subscript(arguments[0]) => {
                let ty = self.ty(arguments[0]);
                return self.write(place, ty, arguments[0]);
            }
            ("copy", 1) => return self.joined(place, arguments, node),
            ("split" | "rsplit", 1) => TextMethod::SplitWhitespace,
            ("split", 2) if self.is_text(arguments[1]) => TextMethod::Split,
            ("split" | "rsplit", _) => return self.split_at_most(place, method, arguments, node),
            ("partition", _) => TextMethod::Partition,
            ("rpartition", _) => TextMethod::PartitionEnd,
            ("strip", _) => TextMethod::Strip,
            ("lstrip", _) => TextMethod::StripStart,
            ("rstrip", _) => TextMethod::StripEnd,
            ("join", _) => TextMethod::Join,
            ("removeprefix", _) => TextMethod::RemovePrefix,
            ("removesuffix", _) => TextMethod::RemoveSuffix,
            ("startswith" | "endswith", 2) if !self.is_text(arguments[1]) => {
                return self.any_affix(place, method, (arguments[0], arguments[1]), node);
            }
            ("startswith", _) => TextMethod::StartsWith,
            ("endswith", _) => TextMethod::EndsWith,
            ("find", 2) => TextMethod::Find,
            ("find" | "rfind" | "index" | "rindex", _) => {
                return self.text_position(place, method, arguments, node);
            }
            ("replace", 3) => TextMethod::Replace,
            ("lower", _) => TextMethod::Lower,
            ("upper", _) => TextMethod::Upper,
            ("title", _) => TextMethod::Title,
            ("capitalize", _) => TextMethod::Capitalize,
            ("swapcase", _) => TextMethod::SwapCase,
            ("isdigit", _) => TextMethod::IsDigit,
            ("isdecimal", _) => TextMethod::IsDecimal,
            ("isnumeric", _) => TextMethod::IsNumeric,
            ("isalpha", _) => TextMethod::IsAlphabetic,
            ("isalnum", _) => TextMethod::IsAlphanumeric,
            ("isspace", _) => TextMethod::IsWhitespace,
            ("islower", _) => TextMethod::IsLower,
            ("isupper", _) => TextMethod::IsUpper,
            ("encode", _) => TextMethod::Encode,
            ("count" | "splitlines" | "ljust" | "rjust" | "center" | "zfill" | "replace", _) => {
                return self.text_with_defaults(place, method, arguments, node);
            }
            _ => return self.unsupported(node, &format!("the `str` method `{method}`")),
        };
        let arguments = arguments
            .iter()
            .map(|&argument| Argument::Borrow(self.borrow(argument)))
            .collect();
        self.text_call(place, Builtin::Text(text_method), arguments, node);
    }

    /// `text.method(arguments…)` into `place`, for a method that takes a number or a `bool`
    /// beside its text (roadmap 1.7.74): `count(sub, start, end)`, `splitlines(keepends)`,
    /// `ljust`, `rjust` and `center` of `(width, fillchar)`, `zfill(width)` and
    /// `replace(old, new, count)`. An argument left out has Python's default: the whole text, no
    /// line ends, a space, and every occurrence.
    fn text_with_defaults(
        &mut self,
        place: Place,
        method: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let Some((&text, rest)) = arguments.split_first() else {
            return;
        };
        let mut passed = vec![Argument::Borrow(self.borrow(text))];
        let text_method = match method {
            "count" => {
                passed.extend(rest.first().map(|&sub| Argument::Borrow(self.borrow(sub))));
                passed.push(self.number_or(rest.get(1), 0));
                passed.push(self.number_or(rest.get(2), i64::MAX));
                TextMethod::Count
            }
            "splitlines" => {
                passed.push(Argument::Owned(match rest.first() {
                    Some(&keep) => self.operand(keep),
                    None => Operand::Constant(Constant {
                        ty: self.boolean_type(),
                        value: ConstantValue::Bool(false),
                    }),
                }));
                TextMethod::SplitLines
            }
            "zfill" => {
                passed.push(self.number_or(rest.first(), 0));
                TextMethod::ZeroFill
            }
            "replace" => {
                let texts = rest.iter().take(2);
                passed.extend(texts.map(|&text| Argument::Borrow(self.borrow(text))));
                passed.push(self.number_or(rest.get(2), -1));
                TextMethod::ReplaceAtMost
            }
            _ => {
                passed.push(self.number_or(rest.first(), 0));
                passed.push(match rest.get(1) {
                    Some(&fill) => Argument::Borrow(self.borrow(fill)),
                    None => Argument::Owned(Operand::Constant(Constant {
                        ty: self.ty(text),
                        value: ConstantValue::Str(" ".to_owned()),
                    })),
                });
                match method {
                    "ljust" => TextMethod::PadEnd,
                    "rjust" => TextMethod::PadStart,
                    _ => TextMethod::Center,
                }
            }
        };
        self.text_call(place, Builtin::Text(text_method), passed, node);
    }

    /// `data.decode()` into `place` (decision 0064): a new `str` of the borrowed bytes, or the
    /// `ValueError` the checker recorded for `node` when they are not UTF-8. An `encoding`
    /// argument, which the checker allows only as `"utf-8"`, is not passed on.
    pub(crate) fn decode(&mut self, place: Place, data: NodeId, node: NodeId) {
        let data = Argument::Borrow(self.borrow(data));
        self.raising_call(Builtin::Text(TextMethod::Decode), vec![data], place, node);
    }

    /// `int(text)` or `float(text)` into `place`, of the number type `to`: a call that reads the
    /// borrowed text, and fails with the `ValueError` the checker recorded for `node`, which goes
    /// where any error of a call goes. A literal for which the checker recorded no error,
    /// `float("nan")`, writes a number, and is that constant.
    pub(crate) fn parse_number(&mut self, place: Place, to: Type<'db>, text: NodeId, node: NodeId) {
        let method = if matches!(to.kind(self.db), TypeKind::Primitive(Primitive::Float(_))) {
            TextMethod::ParseFloat
        } else {
            TextMethod::ParseInt
        };
        let errors = self.typed.errors(node);
        if errors.is_empty() {
            return self.number_in_literal(place, to, text, node);
        }
        let text = Argument::Borrow(self.borrow(text));
        let edge = self.error_edge(errors, node);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::Text(method)),
                arguments: vec![text],
                destination: place,
                target: next,
                error: edge.clone(),
            },
            node,
        );
        if let Some(edge) = edge {
            self.dispatch(&edge, errors, node);
        }
        self.start(next);
    }

    /// The number of type `to` that the string literal `text` writes, as a constant in `place`. The
    /// checker has read the same text (`number_conversions`), so it is a number.
    fn number_in_literal(&mut self, place: Place, to: Type<'db>, text: NodeId, node: NodeId) {
        let ConstantValue::Str(written) = self.literal(text).value else {
            return self.unsupported(node, "this conversion");
        };
        let number = if let Ok(whole) = written.parse::<i64>()
            && to == self.int_type()
        {
            Constant::integer(to, i128::from(whole))
        } else if let Ok(number) = written.parse::<f64>() {
            Constant::float(to, number)
        } else {
            return self.unsupported(node, "this conversion");
        };
        self.assign(place, Rvalue::Use(Operand::Constant(number)), node);
    }
}
