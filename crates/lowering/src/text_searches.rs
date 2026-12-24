//! The methods of `str` that look for a text between two positions, cut at most so many times or
//! try several texts (roadmap 1.7.91): `find`, `rfind`, `index` and `rindex` with `start` and
//! `end`, `split` and `rsplit` with `maxsplit`, and `startswith` and `endswith` of a tuple. The
//! `text_methods` module writes the others.

use crate::builder::Builder;
use mir::{
    Argument, Builtin, Constant, ConstantValue, Operand, Place, Projection, Rvalue, TerminatorKind,
    TextMethod,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::TypeKind;

impl<'db> Builder<'db> {
    /// Whether the value of `node` is a `str`.
    pub(crate) fn is_text(&self, node: NodeId) -> bool {
        matches!(self.ty(node).kind(self.db), TypeKind::Str)
    }

    /// The `int` that `given` writes, or `default` when a call leaves it out.
    pub(crate) fn number_or(&mut self, given: Option<&NodeId>, default: i64) -> Argument<'db> {
        let int = self.int_type();
        Argument::Owned(match given {
            Some(&given) => self.operand_as(given, int),
            None => Operand::Constant(Constant::integer(int, i128::from(default))),
        })
    }

    /// `text.find(sub, start, end)`, `rfind`, `index` or `rindex` into `place`, by `method`. A
    /// bound left out is an end of the text. `index` and `rindex` raise the `ValueError` the
    /// checker recorded for `node` when `sub` is not found.
    pub(crate) fn text_position(
        &mut self,
        place: Place,
        method: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let [text, sub, bounds @ ..] = arguments else {
            return;
        };
        let passed = vec![
            Argument::Borrow(self.borrow(*text)),
            Argument::Borrow(self.borrow(*sub)),
            self.number_or(bounds.first(), 0),
            self.number_or(bounds.get(1), i64::MAX),
        ];
        let method = match method {
            "find" => TextMethod::FindWithin,
            "rfind" => TextMethod::FindLast,
            "index" => TextMethod::Index,
            _ => TextMethod::IndexLast,
        };
        // `find` and `rfind` have no errors recorded, so their call gets no error edge.
        self.raising_call(Builtin::Text(method), passed, place, node);
    }

    /// `text.split(sep, maxsplit)` or `rsplit` into `place`, by `method`, `arguments` being the
    /// text, the separator unless it is left out, and the limit unless it is left out. A
    /// separator written as `None` splits at whitespace, as none does.
    pub(crate) fn split_at_most(
        &mut self,
        place: Place,
        method: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let Some((&text, rest)) = arguments.split_first() else {
            return;
        };
        let separator = rest.first().filter(|&&given| self.is_text(given));
        let whitespace = |given: &&NodeId| self.tree.kind(**given) == SyntaxKind::None;
        let named = separator.or_else(|| rest.first().filter(whitespace));
        let limit = rest.get(usize::from(named.is_some()));
        let mut passed = vec![Argument::Borrow(self.borrow(text))];
        passed.extend(separator.map(|&separator| Argument::Borrow(self.borrow(separator))));
        passed.push(self.number_or(limit, -1));
        let method = match (method, separator) {
            ("split", Some(_)) => TextMethod::SplitAtMost,
            ("split", None) => TextMethod::SplitWhitespaceAtMost,
            (_, Some(_)) => TextMethod::SplitEndAtMost,
            (_, None) => TextMethod::SplitEndWhitespaceAtMost,
        };
        self.text_call(place, Builtin::Text(method), passed, node);
    }

    /// `text.startswith(affixes)` or `endswith` into `place`, by `method`, with a tuple of
    /// texts: whether any of them matches, tried in order until one does. A tuple written in the
    /// call is not built: each of its texts is borrowed where it is.
    pub(crate) fn any_affix(
        &mut self,
        place: Place,
        method: &str,
        (text, affixes): (NodeId, NodeId),
        node: NodeId,
    ) {
        let source = self.borrow(text);
        let affixes: Vec<Place> = if self.tree.kind(affixes) == SyntaxKind::Tuple {
            let items: Vec<NodeId> = self.tree.children_with(affixes, Role::Item).collect();
            items.into_iter().map(|item| self.borrow(item)).collect()
        } else {
            let TypeKind::Tuple(items) = self.ty(affixes).kind(self.db) else {
                return self.unsupported(affixes, "this argument");
            };
            let tuple = self.borrow(affixes);
            (0..)
                .zip(items)
                .map(|(position, _)| tuple.clone().project(Projection::Field(position)))
                .collect()
        };
        let method = if method == "startswith" {
            TextMethod::StartsWith
        } else {
            TextMethod::EndsWith
        };
        if affixes.is_empty() {
            let never = Operand::Constant(Constant {
                ty: self.boolean_type(),
                value: ConstantValue::Bool(false),
            });
            return self.assign(place, Rvalue::Use(never), node);
        }
        let end = self.new_block();
        let last = affixes.len() - 1;
        for (index, affix) in affixes.into_iter().enumerate() {
            let arguments = vec![Argument::Borrow(source.clone()), Argument::Borrow(affix)];
            self.text_call(place.clone(), Builtin::Text(method), arguments, node);
            if index < last {
                let next = self.new_block();
                let condition = Operand::Copy(place.clone());
                let (then, otherwise) = (end, next);
                self.terminate(
                    TerminatorKind::Branch {
                        condition,
                        then,
                        otherwise,
                    },
                    node,
                );
                self.start(next);
            }
        }
        self.terminate(TerminatorKind::Goto(end), node);
        self.start(end);
    }
}
