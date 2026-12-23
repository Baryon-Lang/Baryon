//! The steps of dropping a struct that holds itself, in the order Python runs them: what the
//! `release` loop of the `chains` module walks.
//!
//! Python drops an object when its last reference goes: its `__del__` runs, then its attributes
//! are dropped in the order they were set, each object among them dropped whole, its own
//! `__del__` and attributes, before the next. For a struct that holds itself, decision 0076 and
//! the language reference promise that order: a link's whole chain is dropped where the link is
//! declared, before the fields after it (roadmap 1.9.283), and a struct held by value runs its
//! `__del__` before any of its fields, its links included, are dropped (roadmap 1.9.281).
//!
//! A value of such a struct is a list of [`Step`]s: a `__del__` to run, a field with no link
//! inside to drop whole, a link to follow, and a group of steps that runs only for one member
//! of a union or a `T | None` that holds a value (roadmap 1.9.282). A field whose drop runs no
//! `__del__` and closes no file is *quiet*: nothing can tell when it is dropped, so it is
//! dropped right after the `__del__` of the struct that holds it, before any link. That leaves
//! a link last in most structs, which the loop follows with no entry on its worklist.

use crate::function::Function;
use types::{Type, TypeKind};

/// One move from a value's address to a part of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Hop<'db> {
    /// The field or item at this position of a struct or tuple of the type.
    Field(Type<'db>, u32),
    /// The payload of a union of the type, whatever member it holds.
    Payload(Type<'db>),
    /// The value inside a `T | None` of the type that is not boxed.
    Inside(Type<'db>),
}

/// The hops from a value's address to a part of it.
pub(crate) type Path<'db> = Vec<Hop<'db>>;

/// What must hold for a group of steps to run.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Guard<'db> {
    /// The union of the type at the path holds the member at this position.
    Member(Path<'db>, Type<'db>, usize),
    /// The `T | None` of the type at the path, not boxed, holds a value.
    Present(Path<'db>, Type<'db>),
}

/// One step of dropping a value of a struct that holds itself.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) enum Step<'db> {
    /// Run the `__del__` of the struct of the type at the path.
    Destroy(Path<'db>, Type<'db>),
    /// Drop the value of the type at the path whole: it holds no link.
    Drop(Path<'db>, Type<'db>),
    /// Follow the link at the path, a boxed `T | None` of this `T`.
    Link(Path<'db>, Type<'db>),
    /// Run these steps when the guard holds.
    Guarded(Guard<'db>, Vec<Step<'db>>),
}

impl<'db> Function<'_, '_, 'db> {
    /// The steps of dropping a value of `ty`, a struct that holds itself, in Python's order.
    pub(crate) fn chain_steps(&self, ty: Type<'db>) -> Vec<Step<'db>> {
        let mut steps = Vec::new();
        self.struct_steps(ty, &mut Vec::new(), &mut steps);
        steps
    }

    /// Adds the steps of the struct or tuple of `ty` at `path` to `steps`: its `__del__`, its
    /// quiet fields, then its other fields in order.
    fn struct_steps(&self, ty: Type<'db>, path: &mut Path<'db>, steps: &mut Vec<Step<'db>>) {
        if self.has_destructor(ty) {
            steps.push(Step::Destroy(path.clone(), ty));
        }
        let mut later = Vec::new();
        let mut position = 0;
        while let Ok(field) = self.types.field(ty, position) {
            path.push(Hop::Field(ty, position));
            if !self.holds_link(field) && self.owns_memory(field) && self.quiet(field) {
                steps.push(Step::Drop(path.clone(), field));
            } else {
                self.value_steps(field, path, &mut later);
            }
            path.pop();
            position += 1;
        }
        steps.extend(later);
    }

    /// Adds the steps of dropping the value of `ty` at `path` to `steps`.
    fn value_steps(&self, ty: Type<'db>, path: &mut Path<'db>, steps: &mut Vec<Step<'db>>) {
        if !self.holds_link(ty) {
            if self.owns_memory(ty) {
                steps.push(Step::Drop(path.clone(), ty));
            }
            return;
        }
        match ty.kind(self.types.db) {
            TypeKind::Optional(value) if self.types.boxed(ty) => {
                steps.push(Step::Link(path.clone(), *value));
            }
            TypeKind::Optional(value) => {
                path.push(Hop::Inside(ty));
                let mut inside = Vec::new();
                self.value_steps(*value, path, &mut inside);
                path.pop();
                steps.push(Step::Guarded(Guard::Present(path.clone(), ty), inside));
            }
            TypeKind::Union(members) => {
                for (position, &member) in members.iter().enumerate() {
                    path.push(Hop::Payload(ty));
                    let mut inside = Vec::new();
                    self.value_steps(member, path, &mut inside);
                    path.pop();
                    if !inside.is_empty() {
                        let guard = Guard::Member(path.clone(), ty, position);
                        steps.push(Step::Guarded(guard, inside));
                    }
                }
            }
            _ => self.struct_steps(ty, path, steps),
        }
    }

    /// Whether a value of `ty` holds a link, a boxed `T | None`, without passing another one:
    /// in a field or item, a member of a union or a `T | None` that is not boxed.
    pub(crate) fn holds_link(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.types.db) {
            TypeKind::Optional(_) if self.types.boxed(ty) => true,
            TypeKind::Optional(value) => self.holds_link(*value),
            TypeKind::Union(members) => members.iter().any(|&member| self.holds_link(member)),
            TypeKind::Tuple(_) | TypeKind::Struct(_) => (0..)
                .map_while(|position| self.types.field(ty, position).ok())
                .any(|field| self.holds_link(field)),
            _ => false,
        }
    }

    /// Whether dropping a value of `ty` runs no `__del__` and closes no file, so that nothing a
    /// program does can tell when it is dropped.
    fn quiet(&self, ty: Type<'db>) -> bool {
        self.quiet_within(ty, &mut Vec::new())
    }

    /// [`quiet`](Self::quiet), where `open` holds the structs being looked through: one met
    /// again inside itself adds nothing.
    fn quiet_within(&self, ty: Type<'db>, open: &mut Vec<Type<'db>>) -> bool {
        match ty.kind(self.types.db) {
            TypeKind::Standard(standard) => !standard.owns_resources(),
            TypeKind::Struct(_) if self.has_destructor(ty) => false,
            TypeKind::Struct(_) if open.contains(&ty) => true,
            TypeKind::Optional(value) | TypeKind::List(value) => self.quiet_within(*value, open),
            TypeKind::Dict { key, value } => {
                self.quiet_within(*key, open) && self.quiet_within(*value, open)
            }
            TypeKind::Union(members) => members
                .iter()
                .all(|&member| self.quiet_within(member, open)),
            TypeKind::Tuple(_) | TypeKind::Struct(_) => {
                open.push(ty);
                let quiet = (0..)
                    .map_while(|position| self.types.field(ty, position).ok())
                    .all(|field| self.quiet_within(field, open));
                open.pop();
                quiet
            }
            _ => true,
        }
    }
}
