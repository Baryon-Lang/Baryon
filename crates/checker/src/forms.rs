//! The built-in type forms: `Array[T, rank]`, `Fixed[T, shape]`, `Callable[[A], R]`,
//! `Raises[T, E]` and unions `A | B` (decision 0032), and the copy types an array may hold.

use crate::lower::Lowerer;
use crate::outline::{Base, Entry, Kind, outline};
use database::Definition;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Mode, Shape, Type, TypeDb, TypeKind, Value};

impl<'db> Lowerer<'db> {
    /// `DeviceArray[element, rank]` of the `gpu` module (decision 0093).
    pub(crate) fn device_array(&mut self, element: NodeId, rank_node: NodeId) -> Type<'db> {
        match *self.array(element, rank_node).kind(self.db) {
            TypeKind::Array { element, rank } => {
                Type::new(self.db, TypeKind::DeviceArray { element, rank })
            }
            TypeKind::Unknown => self.unknown(),
            _ => self.error(
                element,
                "a `DeviceArray` holds numbers, `bool`, `Fixed` arrays, enums and `Copy` structs",
                "cannot be on a GPU",
                None,
            ),
        }
    }

    /// `Array[element, rank]`.
    pub(crate) fn array(&mut self, element: NodeId, rank_node: NodeId) -> Type<'db> {
        let lowered = self.lower(element);
        if matches!(lowered.kind(self.db), TypeKind::Str) {
            return self.text_array(rank_node);
        }
        if matches!(lowered.kind(self.db), TypeKind::Optional(_)) {
            return self.optional_array(element, lowered, rank_node);
        }
        let element = self.element(element);
        let rank = match self.evaluate(rank_node) {
            Some(Value::Integer(rank)) if rank >= 1 => u32::try_from(rank).ok(),
            None => return self.unknown(),
            _ => None,
        };
        let Some(rank) = rank else {
            return self.error(
                rank_node,
                "an array's rank is a whole number of dimensions, at least 1",
                "not a valid rank",
                Some("for example `Array[f64, 1]` for a vector or `Array[f64, 2]` for a grid"),
            );
        };
        Type::new(self.db, TypeKind::Array { element, rank })
    }

    /// `Array[str, rank]`: a text array (decision 0045), the one array whose elements are not
    /// a copy type, which has one dimension only.
    fn text_array(&mut self, rank_node: NodeId) -> Type<'db> {
        match self.evaluate(rank_node) {
            Some(Value::Integer(1)) => Type::new(self.db, TypeKind::TextArray),
            None => self.unknown(),
            Some(_) => self.error(
                rank_node,
                "an array of `str` has one dimension",
                "not 1",
                Some("write `Array[str, 1]`; for a grid of text use a `list` of them"),
            ),
        }
    }

    /// The `T` of `ty` when it is `T | None` with `T` a number, a `bool` or `str`: what an
    /// array with missing values (decision 0045) may hold today.
    pub(crate) fn optional_element(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Optional(element)
                if matches!(
                    element.kind(self.db),
                    TypeKind::Primitive(_) | TypeKind::Str
                ) =>
            {
                Some(*element)
            }
            _ => None,
        }
    }

    /// `Array[T | None, rank]`: an array with missing values (decision 0045), which has one
    /// dimension and holds numbers, `bool`s or text. `element` is where `ty`, the `T | None`, is
    /// written.
    fn optional_array(&mut self, element: NodeId, ty: Type<'db>, rank_node: NodeId) -> Type<'db> {
        let Some(present) = self.optional_element(ty) else {
            let message = format!("an array cannot hold `{}` yet", ty.display(self.db));
            return self.error(
                element,
                &message,
                "not a number, a `bool` or `str`, or `None`",
                Some(
                    "an array with missing values holds numbers, `bool`s or `str` today, such \
                     as `Array[f64 | None, 1]`",
                ),
            );
        };
        match self.evaluate(rank_node) {
            Some(Value::Integer(1)) => Type::new(self.db, TypeKind::OptionalArray(present)),
            None => self.unknown(),
            Some(_) => self.error(
                rank_node,
                "an array with missing values has one dimension",
                "not 1",
                Some("write `Array[f64 | None, 1]`; more dimensions are roadmap item 3.24"),
            ),
        }
    }

    /// `Fixed[element, shape]`, where the shape is a tuple of constant lengths.
    pub(crate) fn fixed(&mut self, element: NodeId, shape: NodeId) -> Type<'db> {
        let element = self.element(element);
        let note = "a shape is a tuple of lengths, such as `(3,)` or `(3, 3)`";
        if self.tree.kind(shape) != SyntaxKind::Tuple {
            return self.error(shape, "expected a shape", "not a tuple", Some(note));
        }
        let mut lengths = Vec::new();
        for length in self.tree.children_with(shape, Role::Item) {
            match self.evaluate(length) {
                Some(Value::Integer(value)) if value >= 0 => lengths.push(value.cast_unsigned()),
                None => return self.unknown(),
                Some(_) => {
                    return self.error(
                        length,
                        "a length is a whole number, 0 or more",
                        "not a valid length",
                        None,
                    );
                }
            }
        }
        match Shape::new(lengths) {
            Some(shape) => Type::new(self.db, TypeKind::Fixed { element, shape }),
            None => self.error(
                shape,
                "this shape is empty or has more elements than fit in memory",
                "not a valid shape",
                Some(note),
            ),
        }
    }

    /// The element type of an array, which must be a copy type (language reference, "Arrays",
    /// "Element types"): a number, `bool`, a `Fixed` array, an enum or a struct declared
    /// `Copy`.
    fn element(&mut self, node: NodeId) -> Type<'db> {
        let element = self.lower(node);
        if is_copy(self.db, element) {
            return element;
        }
        let shown = element.display(self.db).to_string();
        let message = format!("an array's elements must be a copy type, found `{shown}`");
        let hint = if matches!(element.kind(self.db), TypeKind::Parameter { .. }) {
            format!(
                "a type parameter is a copy type only when bounded by `Copy`, `Number` or \
                 `Float`: `[{shown}: Copy]`"
            )
        } else {
            "a copy type is a number, `bool`, a `Fixed` array, an enum, or a struct declared \
             `Copy`; use a `list` for other values"
                .to_owned()
        };
        self.error(node, &message, "not a copy type", Some(&hint))
    }

    /// `Callable[[parameters], returns]`. A parameter written `InOut[T]` or `Owned[T]` takes its
    /// argument that way, as a `def`'s does; a bare type is a read-only borrow (decision 0077).
    pub(crate) fn callable(&mut self, parameters: NodeId, returns: NodeId) -> Type<'db> {
        if self.tree.kind(parameters) != SyntaxKind::List {
            return self.error(
                parameters,
                "a `Callable`'s parameter types go in a list",
                "not a list",
                Some("for example `Callable[[f64, Vec3], Vec3]`"),
            );
        }
        let (items, modes): (Vec<NodeId>, Vec<Mode>) = self
            .tree
            .children_with(parameters, Role::Item)
            .map(|item| self.mode_of(item))
            .unzip();
        let parameters = self.items(&items);
        let returns = self.lower(returns);
        Type::new(
            self.db,
            TypeKind::Callable {
                parameters,
                modes,
                returns,
            },
        )
    }

    /// The type inside `InOut[T]` or `Owned[T]` at `item`, a `def`'s or a `Callable`'s
    /// parameter, with the mode it writes; any other `item` is itself, a read-only borrow
    /// (decision 0077). A wrapper with the wrong
    /// number of types is left whole, for [`lower`](Self::lower) to report.
    pub(crate) fn mode_of(&self, item: NodeId) -> (NodeId, Mode) {
        if self.tree.kind(item) == SyntaxKind::Subscript
            && let Some(value) = self.tree.child(item, Role::Value)
            && let Some(Definition::Builtin(name @ ("InOut" | "Owned"))) = self.definition(value)
            && let [inner] = self.arguments(item).as_slice()
        {
            let mode = if *name == "InOut" {
                Mode::InOut
            } else {
                Mode::Owned
            };
            return (*inner, mode);
        }
        (item, Mode::Borrow)
    }

    /// The return type written at `annotation`, of the function `entry`, and whether it is a
    /// `Borrow[T]`, which only a class's `__getitem__` may return, alone or as
    /// `Raises[Borrow[T], E]` (decision 0101). Anywhere else [`lower`](Self::lower) reports it.
    pub(crate) fn returned(&mut self, annotation: NodeId, entry: &Entry) -> (Type<'db>, bool) {
        if entry.class.is_none() || self.tree.text(entry.name, self.text) != "__getitem__" {
            return (self.lower(annotation), false);
        }
        if let Some(inner) = self.wrapped_in(annotation, "Borrow") {
            return (self.lower(inner), true);
        }
        let raises = self.tree.kind(annotation) == SyntaxKind::Subscript
            && self
                .tree
                .child(annotation, Role::Value)
                .is_some_and(|value| {
                    matches!(self.definition(value), Some(Definition::Builtin("Raises")))
                });
        if raises
            && let [value, errors] = self.arguments(annotation)[..]
            && let Some(inner) = self.wrapped_in(value, "Borrow")
        {
            return (self.raises(inner, &[errors]), true);
        }
        (self.lower(annotation), false)
    }

    /// The `T` of `wrapper[T]` at `node`, where `wrapper` names a builtin; `None` for any other
    /// type.
    fn wrapped_in(&self, node: NodeId, wrapper: &str) -> Option<NodeId> {
        let value = self.tree.child(node, Role::Value)?;
        let builtin = match self.definition(value) {
            Some(Definition::Builtin(name)) => Some(*name),
            _ => None,
        };
        let named = self.tree.kind(node) == SyntaxKind::Subscript && builtin == Some(wrapper);
        match self.arguments(node)[..] {
            [inner] if named => Some(inner),
            _ => None,
        }
    }

    /// Reports `Raises[value, A, B]` at `node`, whose `errors` are written one after another as
    /// Python's own generic types take their arguments. The type is then read as if they were
    /// joined, so nothing else is reported for it.
    pub(crate) fn separate_errors(&mut self, node: NodeId, value: NodeId, errors: &[NodeId]) {
        let written: Vec<&str> = errors
            .iter()
            .map(|&error| self.tree.text(error, self.text))
            .collect();
        let hint = format!(
            "join them with `|`: `Raises[{}, {}]`",
            self.tree.text(value, self.text),
            written.join(" | ")
        );
        self.error(
            node,
            "`Raises` takes its error types as one union",
            "separated by commas",
            Some(&hint),
        );
    }

    /// `Raises[value, errors]`, where the errors are one error type or several joined by `|`.
    pub(crate) fn raises(&mut self, value: NodeId, errors: &[NodeId]) -> Type<'db> {
        let value = self.lower(value);
        let mut nodes = Vec::new();
        for &error in errors {
            self.union_members(error, &mut nodes);
        }
        let mut lowered = Vec::new();
        for node in nodes {
            let error = self.lower(node);
            // An alias of several error types, `IOErrors = ReadError | WriteError`, lists them.
            if let TypeKind::Union(members) = error.kind(self.db)
                && members.iter().all(|&member| self.is_error_type(member))
            {
                lowered.extend_from_slice(members);
                continue;
            }
            if !self.is_error_type(error) {
                let message = format!("`{}` is not an error type", error.display(self.db));
                self.error(
                    node,
                    &message,
                    "expected an error type",
                    Some("an error type is a class with the base `Exception`"),
                );
            }
            lowered.push(error);
        }
        // The error's tag is one byte, which tells 256 error types apart (roadmap 1.9.1091):
        // with more, the 257th would be taken for the first.
        let mut distinct: Vec<Type<'db>> = Vec::new();
        for &error in &lowered {
            if !distinct.contains(&error) {
                distinct.push(error);
            }
        }
        if distinct.len() > 256
            && let Some(&first) = errors.first()
        {
            let message = format!(
                "a function raises at most 256 error types, and this one raises {}",
                distinct.len()
            );
            self.error(
                first,
                &message,
                "too many error types",
                Some("join related errors into one error type with a field that tells them apart"),
            );
        }
        Type::new(
            self.db,
            TypeKind::Fallible {
                value,
                errors: lowered,
            },
        )
    }

    /// `A | B | C`: `T | None`, or a union of structs, enums, error types and `None`
    /// (decision 0032). Nested unions and aliases of unions are flattened, order and repeats
    /// do not matter, and [`types::union`] builds the one canonical type.
    ///
    /// Any type may be the `T` of `T | None`. A union with two or more members besides `None`
    /// takes only structs, error types and enums: a number, string, array or other type, or a
    /// type parameter, is an error at the first member that brings one in.
    pub(crate) fn union(&mut self, node: NodeId) -> Type<'db> {
        let mut nodes = Vec::new();
        self.union_members(node, &mut nodes);
        let written: Vec<(NodeId, Type<'db>)> = nodes
            .into_iter()
            .map(|member| (member, self.lower(member)))
            .collect();
        let union = types::union(self.db, written.iter().map(|&(_, ty)| ty));
        if !matches!(union.kind(self.db), TypeKind::Union(_)) {
            return union;
        }
        // The first member that cannot be in a union is reported; one mistake, one message.
        for (member, ty) in written {
            let parts = match ty.kind(self.db) {
                TypeKind::Union(members) => members.clone(),
                TypeKind::Optional(value) => vec![*value],
                _ => vec![ty],
            };
            if let Some(&bad) = parts.iter().find(|&&part| !self.is_union_member(part)) {
                let message = format!("`{}` cannot be a member of a union", bad.display(self.db));
                self.error(
                    member,
                    &message,
                    "not a struct, enum or error type",
                    Some(
                        "a union's members are structs, enums, error types and `None`; numbers, \
                         strings, arrays and type parameters are not supported in version 0 \
                         (decision 0032)",
                    ),
                );
                return self.unknown();
            }
        }
        union
    }

    /// Whether `ty` may be one of several members of a union: a struct or error type whose
    /// type arguments name no type parameter, an enum, or `None`. A type with an error already
    /// reported counts as one, so the error is not repeated.
    fn is_union_member(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::None | TypeKind::Unknown => true,
            TypeKind::Struct(nominal) | TypeKind::Enum(nominal) => !nominal
                .arguments
                .iter()
                .any(|&argument| crate::body::relations::is_open(self.db, argument)),
            _ => false,
        }
    }

    /// The members of `A | B | C`, in order, into `members`.
    pub(crate) fn union_members(&self, node: NodeId, members: &mut Vec<NodeId>) {
        if self.tree.kind(node) == SyntaxKind::BinaryOperation
            && self.tree.node(node).operator() == Operator::BitOr
        {
            for side in [Role::Left, Role::Right] {
                if let Some(side) = self.tree.child(node, side) {
                    self.union_members(side, members);
                }
            }
        } else {
            members.push(node);
        }
    }

    /// Whether `ty` is an error type, or unknown because of an error already reported.
    fn is_error_type(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Unknown => true,
            TypeKind::Struct(nominal) => matches!(
                outline(self.db, nominal.file).get(nominal.name).map(|entry| &entry.kind),
                Some(Kind::Class(class)) if class.base == Base::Error
            ),
            _ => false,
        }
    }
}

/// Whether `ty` is a copy type, one an array may hold: a number, `bool`, a `Fixed` array, an
/// enum, a struct declared `Copy` (a generic one with type arguments that make its fields
/// copy types, decision 0090), a type parameter bounded by `Copy`, `Number` or `Float`,
/// or a union whose members are all of these or `None` (decision 0032). An unknown type
/// counts as one, so an error is reported once, where it was made. An unbounded type
/// parameter does not (card 100): a `str` or a list may stand for it, and copying one by its
/// bits would free it twice.
pub(crate) fn is_copy<'db>(db: &'db dyn TypeDb, ty: Type<'db>) -> bool {
    match ty.kind(db) {
        TypeKind::Primitive(_) | TypeKind::Fixed { .. } | TypeKind::Enum(_) | TypeKind::Unknown => {
            true
        }
        &TypeKind::Parameter { file, name } => crate::traits::copies_by_bound(db, file, name),
        TypeKind::Struct(nominal) => matches!(
            outline(db, nominal.file).get(nominal.name).map(|entry| &entry.kind),
            Some(Kind::Class(class))
                if class.copy && crate::copy_types::copies_with(db, class, &nominal.arguments)
        ),
        TypeKind::Union(members) => members
            .iter()
            .all(|&member| matches!(member.kind(db), TypeKind::None) || is_copy(db, member)),
        _ => false,
    }
}
