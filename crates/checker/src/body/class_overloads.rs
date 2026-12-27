//! Generic overloads of a library function told apart by the class a call passes (decision 0110,
//! which amends point 6 of decision 0067).
//!
//! A function has one generic overload among its concrete ones, since a call could not choose
//! between two. `json.loads(text, Star)` and `json.loads(text, list[Star])` are the exception: both
//! are generic, one takes `type[S]` where `S` is a record and the other `type[list[S]]`, and no
//! class fits both.

use super::Body;
use super::overloads::Given;
use syntax::NodeId;
use types::{Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// Those of `generic`, the generic overloads a call may run, that take the classes among its
    /// arguments `given`, or all of `generic` when it has only one. `signatures` are the signatures
    /// of every overload.
    pub(super) fn kept_for_classes(
        &self,
        mut generic: Vec<NodeId>,
        signatures: &[(NodeId, Signature<'db>)],
        given: &[(Option<String>, Given<'db>)],
    ) -> Vec<NodeId> {
        if generic.len() > 1 {
            generic.retain(|overload| {
                signatures.iter().any(|(named, signature)| {
                    named == overload && self.takes_classes(signature, given)
                })
            });
        }
        generic
    }

    /// The `T` of `type[T]`, when `ty` is one: the class passed as a value.
    pub(super) fn class_passed(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Struct(nominal) if crate::fields::is_class_type(self.db, ty) => {
                nominal.arguments.first().copied()
            }
            _ => None,
        }
    }

    /// Whether this generic overload and the generic one with the signature `first` have a
    /// parameter in the same place that takes a class, and no class fits both: `type[S]` of a
    /// record and `type[list[S]]` (decision 0110).
    pub(super) fn separated_by_classes(&self, first: &Signature<'db>) -> bool {
        self.signature
            .parameters
            .iter()
            .zip(&first.parameters)
            .filter_map(|(mine, theirs)| {
                Some((self.class_passed(mine.ty)?, self.class_passed(theirs.ty)?))
            })
            .any(|(mine, theirs)| !self.unifies(mine, theirs) && !self.unifies(theirs, mine))
    }

    /// Whether a generic overload with `signature` takes the classes among the arguments `given`,
    /// at least one: `type[list[S]]` takes `list[Star]`, and `type[S]` takes `Star` when `S`'s
    /// bound does (decision 0110). A class is the one argument that tells generic overloads
    /// apart.
    fn takes_classes(
        &self,
        signature: &Signature<'db>,
        given: &[(Option<String>, Given<'db>)],
    ) -> bool {
        let mut taken = 0;
        for (position, (keyword, argument)) in given.iter().enumerate() {
            let Some(passed) = self.class_passed(argument.ty) else {
                continue;
            };
            let parameter = match keyword {
                Some(name) => signature
                    .parameters
                    .iter()
                    .find(|found| &found.name == name),
                None => signature.parameters.get(position),
            };
            let wanted = parameter.and_then(|parameter| self.class_passed(parameter.ty));
            if !wanted.is_some_and(|wanted| self.unifies(wanted, passed)) {
                return false;
            }
            taken += 1;
        }
        taken > 0
    }
}
