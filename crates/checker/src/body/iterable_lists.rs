//! `list(values)` and `sorted(values)` of anything a `for` loop goes over (language reference,
//! "Lists", roadmap 1.7.66): a `dict` and its views, `range`, `enumerate`, `zip`, `reversed`, a
//! rank-1 array, a tuple of one type, the characters of a `str` and a list. Each makes a new
//! list, whose elements are copies.

use super::calls::Arguments;
use super::{Body, relations};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The types of `all` the arguments of the built-in `name`, the positional ones first. The
    /// first positional one of `list` and `sorted` may be a call that only a loop reads, and the
    /// `key=` of `sorted` a built-in function.
    pub(super) fn builtin_arguments(
        &mut self,
        name: &str,
        arguments: &Arguments,
        all: &[NodeId],
    ) -> Vec<Type<'db>> {
        let values = match name {
            "list" | "sorted" => arguments.positional.first(),
            _ => None,
        };
        let key = self.key_keyword(name, arguments);
        let mut types = Vec::with_capacity(all.len());
        for argument in all {
            if key == Some(*argument) {
                types.push(self.sort_key(*argument));
                continue;
            }
            let walked = (values == Some(argument))
                .then(|| self.walked_call(*argument))
                .flatten();
            types.push(walked.unwrap_or_else(|| self.expression(*argument, None)));
        }
        types
    }

    /// The type of the call `list(values)`, whose arguments have `types`; `None` for any other
    /// call and when no list of the values is built. For `sorted(values)`, puts the type of the
    /// list it sorts first in `types`.
    pub(super) fn list_made(
        &mut self,
        name: &str,
        arguments: &Arguments,
        types: &mut [Type<'db>],
    ) -> Option<Type<'db>> {
        if !matches!(name, "list" | "sorted") {
            return None;
        }
        let &values = arguments.positional.first()?;
        let list = self.made_from(values, types[0])?;
        if name == "list" && types.len() == 1 {
            return Some(list);
        }
        types[0] = list;
        None
    }

    /// The list `argument` stands for as the values of `list` or `sorted`, when it is a call
    /// that only a loop reads: `d.items()`, `range(n)`, `zip(a, b)`. `None` for any other
    /// expression, which has a type of its own.
    pub(super) fn walked_call(&mut self, argument: NodeId) -> Option<Type<'db>> {
        if self.tree.kind(argument) != SyntaxKind::Call {
            return None;
        }
        let function = self.tree.child(argument, Role::Function)?;
        let element = if matches!(
            self.lowerer.definition(function),
            Some(Definition::Builtin(
                "range" | "enumerate" | "zip" | "reversed"
            ))
        ) {
            self.iteration(argument)
        } else {
            self.dict_iteration(argument)?
        };
        Some(self.list_of(element))
    }

    /// The type of `list(argument)`, or of the list `sorted(argument)` puts in order, where
    /// `argument` has type `ty`; `None` when no list of it is built. Reports elements that have
    /// no copy.
    pub(super) fn made_from(&mut self, argument: NodeId, ty: Type<'db>) -> Option<Type<'db>> {
        let element = match ty.kind(self.db) {
            TypeKind::Dict { key, .. } => *key,
            TypeKind::List(element) | TypeKind::Array { element, rank: 1 } => *element,
            TypeKind::Fixed { element, shape } if shape.rank() == 1 => *element,
            TypeKind::Tuple(items) if items.windows(2).all(|pair| pair[0] == pair[1]) => {
                *items.first()?
            }
            TypeKind::Str => ty,
            TypeKind::TextArray => Type::new(self.db, TypeKind::Str),
            TypeKind::OptionalArray(element) => Type::new(self.db, TypeKind::Optional(*element)),
            _ => return None,
        };
        // What a type parameter's value owns is known only at each call.
        if relations::is_open(self.db, element) && self.moves(element) {
            return None;
        }
        let list = self.list_of(element);
        self.refuse_no_copy(argument, list);
        Some(list)
    }

    /// The type of a list of `element`s.
    fn list_of(&self, element: Type<'db>) -> Type<'db> {
        Type::new(self.db, TypeKind::List(element))
    }
}
