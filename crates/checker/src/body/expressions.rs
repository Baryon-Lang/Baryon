//! The type of each expression: literals, names, fields, indexing and conditionals. Operators
//! and comparisons are in the `operators` module, and collections in the `collections` module.

use super::{Body, numbers, relations};
use crate::constant::fits;
use crate::outline::{Kind, outline};
use database::Definition;
use syntax::{Flags, NodeId, Operator, Role, SyntaxKind};
use types::{Complex, Declaration, Float, Integer, Item, Primitive, Type, TypeKind, Value};

impl<'db> Body<'db> {
    /// [`expression`](Self::expression) without recording the result.
    pub(super) fn untracked_expression(
        &mut self,
        node: NodeId,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        let primitive = |kind| Type::new(self.db, TypeKind::Primitive(kind));
        match self.tree.kind(node) {
            _ if self.is_number_literal(node) => self.literal(node, expected),
            SyntaxKind::True | SyntaxKind::False => primitive(Primitive::Bool),
            SyntaxKind::None => Type::new(self.db, TypeKind::None),
            SyntaxKind::StringLiteral => {
                self.named_character(node);
                Type::new(self.db, TypeKind::Str)
            }
            SyntaxKind::Ellipsis => self.dots_as_value(node),
            SyntaxKind::FormattedString => {
                self.interpolations(node);
                Type::new(self.db, TypeKind::Str)
            }
            SyntaxKind::Name => self.receiver_or_name(node, expected),
            SyntaxKind::Attribute => self.attribute(node, expected),
            SyntaxKind::Subscript => match self.holder_class_value(node, expected) {
                Some(ty) => ty,
                None => self.subscript(node, expected),
            },
            SyntaxKind::Slice => self.slice_value(node),
            SyntaxKind::Call => {
                let ty = self.call(node, expected);
                self.fallible(node, ty)
            }
            SyntaxKind::BinaryOperation => self.binary(node, expected),
            SyntaxKind::UnaryOperation => self.unary(node),
            SyntaxKind::BooleanOperation => self.boolean(node),
            SyntaxKind::Compare => self.compare(node),
            SyntaxKind::Conditional => self.conditional(node, expected),
            SyntaxKind::Lambda => self.lambda(node, expected),
            SyntaxKind::Tuple | SyntaxKind::List | SyntaxKind::Dictionary
                if self.typed.is_cell_row(node) =>
            {
                self.cell_row(node)
            }
            SyntaxKind::Tuple | SyntaxKind::List | SyntaxKind::Dictionary
                if self.typed.is_json_display(node) =>
            {
                self.json_display(node)
            }
            SyntaxKind::Tuple if self.listed_tuples.contains(&node) => {
                self.list(node, self.inside_optional(expected))
            }
            SyntaxKind::Tuple => self.tuple(node, self.inside_optional(expected)),
            SyntaxKind::List => self.list(node, self.inside_optional(expected)),
            SyntaxKind::Dictionary => self.dictionary(node, self.inside_optional(expected)),
            SyntaxKind::ListComprehension => {
                let item = self.list_comprehension(node, self.inside_optional(expected));
                Type::new(self.db, TypeKind::List(item))
            }
            SyntaxKind::DictionaryComprehension => {
                self.dict_comprehension(node, self.inside_optional(expected))
            }
            SyntaxKind::Set => self.set_display(node, self.inside_optional(expected)),
            SyntaxKind::SetComprehension => {
                self.set_comprehension(node, self.inside_optional(expected))
            }
            SyntaxKind::Generator => self.generator(node),
            SyntaxKind::BytesLiteral => self.bytes_literal(node),
            _ => {
                // Constructs a later slice types, or the syntax check rejects: their parts are
                // still checked.
                let children: Vec<NodeId> = self.tree.children(node).collect();
                for child in children {
                    if self.tree.kind(child).is_expression()
                        && self.tree.kind(child) != SyntaxKind::Comprehension
                    {
                        self.expression(child, None);
                    }
                }
                self.lowerer.unknown()
            }
        }
    }

    /// What a collection literal is expected to be when the context expects `expected`: the
    /// `T` of a `T | None`, since a literal is never `None` and is wrapped into the optional
    /// after, so `a: tuple[i64, f64] | None = (1, 2)` types its `2` as an `f64` (roadmap
    /// 1.9.306); any other expected type as it is.
    fn inside_optional(&self, expected: Option<Type<'db>>) -> Option<Type<'db>> {
        match expected.map(|ty| ty.kind(self.db)) {
            Some(TypeKind::Optional(value)) => Some(*value),
            _ => expected,
        }
    }

    /// The type of the child of `node` with `role`, or unknown if it is missing.
    pub(super) fn child_type(&mut self, node: NodeId, role: Role) -> Type<'db> {
        match self.tree.child(node, role) {
            Some(child) => self.expression(child, None),
            None => self.lowerer.unknown(),
        }
    }

    /// Whether `node` is a number literal, possibly signed: `3`, `-0.5`, `2j`.
    pub(super) fn is_number_literal(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Integer | SyntaxKind::Float | SyntaxKind::Imaginary => true,
            SyntaxKind::UnaryOperation => {
                matches!(
                    self.tree.node(node).operator(),
                    Operator::Negate | Operator::Plus
                ) && self
                    .tree
                    .child(node, Role::Value)
                    .is_some_and(|value| self.is_number_literal(value))
            }
            _ => false,
        }
    }

    /// The type of a number literal: the number type the context expects, if it can hold the
    /// literal, or the literal's default, `i64`, `f64` or `complex128`. Under a type parameter
    /// whose bound allows literals, the literal takes the type parameter.
    pub(super) fn literal(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        if let Some(parameter) = expected.filter(|&ty| self.trait_of(ty).is_some()) {
            return self.generic_literal_type(node, parameter);
        }
        let wanted = expected.and_then(|ty| match ty.kind(self.db) {
            TypeKind::Primitive(primitive) if numbers::is_number(*primitive) => Some(*primitive),
            TypeKind::Optional(value) => match value.kind(self.db) {
                TypeKind::Primitive(primitive) if numbers::is_number(*primitive) => {
                    Some(*primitive)
                }
                _ => None,
            },
            _ => None,
        });
        let primitive = if self.is_imaginary(node) {
            match wanted {
                Some(Primitive::Complex(complex)) => Primitive::Complex(complex),
                _ => Primitive::Complex(Complex::C128),
            }
        } else {
            match (self.lowerer.evaluate(node), wanted) {
                (None, _) => return self.lowerer.unknown(),
                (Some(Value::Integer(number)), Some(Primitive::Integer(integer))) => {
                    if !fits(integer, number) {
                        let message = format!("`{number}` does not fit in `{}`", integer.name());
                        return self.lowerer.error(node, &message, "out of range", None);
                    }
                    Primitive::Integer(integer)
                }
                (Some(_), Some(wanted @ (Primitive::Float(_) | Primitive::Complex(_)))) => wanted,
                (Some(Value::Integer(_)), _) => Primitive::Integer(Integer::I64),
                (Some(Value::Float(_)), _) => Primitive::Float(Float::F64),
            }
        };
        Type::new(self.db, TypeKind::Primitive(primitive))
    }

    /// Whether a number literal is imaginary, `2j` or `-2j`.
    pub(super) fn is_imaginary(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Imaginary => true,
            SyntaxKind::UnaryOperation => self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.is_imaginary(value)),
            _ => false,
        }
    }

    /// The type of a name read as a value; `expected` picks an overloaded function's overload.
    pub(super) fn name(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        match self.lowerer.definition(node) {
            Some(&Definition::Local(binding)) => {
                if let Some(error) = self.mixed_error_read(node, binding) {
                    return error;
                }
                // A read after a borrowing loop, or a `with` block that took the value, is
                // reported once, as that, even when the loop may also have run zero times or
                // the block's value may not have been bound (roadmap 1.9.368).
                let ended = self.state.moved.get(&binding).is_some_and(|site| {
                    self.loop_ends.contains(site) || self.with_ends.contains(site)
                });
                if ended {
                    self.state.assigned.insert(binding);
                } else {
                    self.read(node, binding);
                }
                self.read_moved(node, binding);
                self.state
                    .narrowed
                    .get(&binding)
                    .or_else(|| self.locals.get(&binding))
                    .copied()
                    .unwrap_or_else(|| self.lowerer.unknown())
            }
            Some(&Definition::Item(file, name)) => {
                if let Some(ty) = self.class_value(file, name, expected) {
                    return ty;
                }
                match self.overload_value(node, file, name, expected) {
                    Ok(name) => self.item_value(node, file, name),
                    Err(error) => error,
                }
            }
            Some(_) if self.lowerer.refused_import(node) => self.lowerer.unknown(),
            Some(Definition::Standard {
                module: "math",
                member: Some(member),
            }) if super::math::is_constant(member) => {
                Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
            }
            Some(Definition::Standard {
                module: module @ ("sys" | "os" | "subprocess"),
                member: Some(member),
            }) => {
                let (module, member) = (*module, member.clone());
                self.process_value(node, module, &member)
            }
            Some(Definition::Standard {
                module,
                member: Some(member),
            }) => {
                let (module, member) = (*module, member.clone());
                self.standard_value(node, (module, &member), expected)
            }
            Some(definition) => {
                let definition = definition.clone();
                if let Definition::Builtin(name) = &definition
                    && let Some(ty) = self.number_class_value(name, expected)
                {
                    return ty;
                }
                self.name_without_value(node, &definition)
            }
            None => self.lowerer.unknown(),
        }
    }

    /// The type of a module-level definition read as a value: a constant's type, or a
    /// function's own type, which matches a `Callable` with its signature (decision 0026). A
    /// class, an alias or a generic function read as a value is an error at `node`, the name as
    /// written.
    fn item_value(&mut self, node: NodeId, file: database::File, name: NodeId) -> Type<'db> {
        let kind = outline(self.db, file)
            .get(name)
            .map(|entry| entry.kind.clone());
        let item = Item::new(self.db, self.lowerer.package, file, name);
        match (kind, &self.db.declaration(item).declaration) {
            (Some(Kind::Constant), Declaration::Constant { ty, .. }) => *ty,
            (Some(Kind::Function), Declaration::Function(signature))
                if signature.type_parameters.is_empty() =>
            {
                // The modes are part of the type (decision 0077), so `eat(s: Owned[str])` is a
                // `Callable[[Owned[str]], i64]` and matches no `Callable[[str], i64]`.
                let callable = Type::new(
                    self.db,
                    TypeKind::Callable {
                        parameters: signature.parameters.iter().map(|p| p.ty).collect(),
                        modes: signature.parameters.iter().map(|p| p.mode).collect(),
                        returns: signature.returns,
                    },
                );
                if let Some(error) = self.named_parameter_in_value(node, item) {
                    return error;
                }
                Type::new(
                    self.db,
                    TypeKind::Function {
                        item,
                        type_arguments: Vec::new(),
                        callable,
                        captures: Vec::new(),
                    },
                )
            }
            (Some(Kind::Function), Declaration::Function(_)) => {
                let shown = self.tree.text(node, self.text);
                let message = format!(
                    "the generic function `{shown}` cannot be used as a value in version 0"
                );
                self.lowerer.error(
                    node,
                    &message,
                    "a generic function, not called",
                    Some(
                        "its type arguments cannot be worked out from a `Callable` yet \
                         (decision 0026); pass a function that is not generic, which may call \
                         this one",
                    ),
                )
            }
            (Some(Kind::Class(class)), _) => self.class_not_called(node, class.base),
            (Some(Kind::Alias), _) => self.alias_not_called(node),
            _ => self.lowerer.unknown(),
        }
    }

    /// `value[index]`: an element of a list, a string, a tuple, an `Array` or a `Fixed`.
    fn subscript(&mut self, node: NodeId, expected: Option<Type<'db>>) -> Type<'db> {
        if let Some(value) = self.tree.child(node, Role::Value)
            && self.is_environ(value)
        {
            return self.environ_item(node);
        }
        let library = self.file_item(node, expected);
        let special = library.or_else(|| self.h5by_item(node, expected));
        let special = special.or_else(|| self.npz_item(node, expected));
        let special = special.or_else(|| self.function_instance(node));
        if let Some(ty) = special.or_else(|| self.class_subscripted(node)) {
            return ty;
        }
        let base = self.child_type(node, Role::Value);
        // An element or a slice of a quantity's array is a quantity in its unit (0078).
        let (base, unit) = self.unit_view(base);
        let item = self.array_item(node, expected, base);
        self.with_unit(item, unit)
    }

    /// Checks each of `indices` into a value of type `base` but `None`, which adds a dimension,
    /// and the `...` of an array, which the checks of arrays report.
    fn each_index(&mut self, base: Type<'db>, indices: &[NodeId]) {
        let array = matches!(
            base.kind(self.db),
            TypeKind::Array { .. }
                | TypeKind::DeviceArray { .. }
                | TypeKind::Fixed { .. }
                | TypeKind::OptionalArray(_)
                | TypeKind::TextArray
        );
        for &index in indices {
            match self.tree.kind(index) {
                SyntaxKind::None => {}
                SyntaxKind::Ellipsis if array => {}
                _ => {
                    self.index(index);
                }
            }
        }
    }

    /// [`subscript`](Self::subscript) once the type of the indexed value, `base`, is known.
    fn array_item(
        &mut self,
        node: NodeId,
        expected: Option<Type<'db>>,
        base: Type<'db>,
    ) -> Type<'db> {
        if let Some(value) = self.tree.child(node, Role::Value) {
            if self.maybe_none(value, base) {
                return self.lowerer.unknown();
            }
            if let Some(ty) = self.fits_item(node, (value, base), expected) {
                return ty;
            }
            if let Some(ty) = self.class_item(node, value, base) {
                return ty;
            }
        }
        if let Some(ty) = self.frame_or_state_item(node, base) {
            return ty;
        }
        let Some(index) = self.tree.child(node, Role::Index) else {
            return self.lowerer.unknown();
        };
        let indices: Vec<NodeId> = if self.tree.kind(index) == SyntaxKind::Tuple
            && !self.tree.node(index).flags().contains(Flags::PARENTHESIZED)
        {
            self.tree.children_with(index, Role::Item).collect()
        } else {
            vec![index]
        };
        if let &TypeKind::Dict { key, value } = base.kind(self.db) {
            return self.keyed_item(node, base, (key, value), &indices);
        }
        let new_axes = (indices.iter()).any(|&index| self.tree.kind(index) == SyntaxKind::None);
        if let Some(error) = self.misfit_indices(node, base, &indices) {
            return error;
        }
        self.each_index(base, &indices);
        if let Some(error) = self.unbuilt_slice_index(base, &indices) {
            return error;
        }
        if let Some(element) = self.device_item(node, base, &indices) {
            return element;
        }
        let sliced = indices.iter().any(|&index| self.takes_range(index));
        if new_axes
            && !matches!(
                base.kind(self.db),
                TypeKind::Array { .. } | TypeKind::Fixed { .. }
            )
        {
            let message = format!("`None` cannot index a value of type `{}`", self.show(base));
            return self.lowerer.error(
                node,
                &message,
                "not an array",
                Some("`None` in a subscript adds a dimension of length 1 to an array"),
            );
        }
        if let Some(chosen) = self.selection(node, base, &indices) {
            return chosen;
        }
        let unknown = self.lowerer.unknown();
        // A list of positions on a rank-1 `Array` is the `selection` module's to give a
        // meaning; any other value that is not an integer cannot index (roadmap 1.9.53).
        let ranked = match base.kind(self.db) {
            TypeKind::Array { rank, .. } => *rank > 1,
            TypeKind::List(_) | TypeKind::Str | TypeKind::Tuple(_) | TypeKind::Fixed { .. } => true,
            _ => false,
        };
        if ranked && let Some(error) = self.whole_indices(&indices) {
            return error;
        }
        match (base.kind(self.db), indices.as_slice()) {
            (TypeKind::List(_), [_]) if sliced => {
                self.list_sliced(node, base);
                base
            }
            (TypeKind::List(item), [_]) => *item,
            (TypeKind::Str, [_]) => base,
            (TypeKind::TextArray, _) => self.text_array_index(node, sliced, &indices),
            (TypeKind::OptionalArray(element), _) => {
                self.optional_array_index(node, *element, sliced, &indices)
            }
            (TypeKind::Tuple(items), [index]) if sliced => self.tuple_sliced(node, items, *index),
            (TypeKind::Tuple(items), [index]) => self.item_at(node, items, *index),
            (TypeKind::Array { element, rank }, indices) => {
                self.array_index(node, base, *element, *rank as usize, indices)
            }
            (TypeKind::Fixed { element, shape }, indices) => {
                let ty = self.array_index(node, base, *element, shape.rank(), indices);
                self.fixed_constant_indices(shape.lengths(), indices)
                    .unwrap_or(ty)
            }
            // A struct, an enum member or a union of such holds no elements either (roadmap
            // 1.9.425).
            (kind, _)
                if matches!(kind, TypeKind::Primitive(_) | TypeKind::None)
                    || self.no_arithmetic(base) =>
            {
                let message = format!("a value of type `{}` cannot be indexed", self.show(base));
                let hint = self.no_items_hint(node, base);
                let label = "not a sequence";
                self.refused(node, (&message, label), hint.as_deref(), &[base])
            }
            _ => unknown,
        }
    }

    /// `a[i, j]` or `a[i, :]` on an array of `rank` dimensions: at most one index or slice per
    /// dimension (language reference, "Arrays", "Indexing"). All indices give the element; each
    /// slice keeps its dimension in the view the subscript gives, and each `None` adds a
    /// dimension of length 1 to it, which uses up no dimension of the array (roadmap 3.9). The
    /// dimensions left out at the end are read whole, `m[0]` as `m[0, :]` (roadmap 1.14.39);
    /// a `DeviceArray` needs every one written.
    pub(super) fn array_index(
        &mut self,
        node: NodeId,
        base: Type<'db>,
        element: Type<'db>,
        rank: usize,
        indices: &[NodeId],
    ) -> Type<'db> {
        let kind = |index: &&NodeId| self.tree.kind(**index);
        let new_axes = indices
            .iter()
            .filter(|index| kind(index) == SyntaxKind::None)
            .count();
        let taken = indices.len() - new_axes;
        // NumPy's `...` is not built: its error writes the `:`s it stands for.
        let dots = indices
            .iter()
            .any(|index| kind(&index) == SyntaxKind::Ellipsis);
        let device = matches!(base.kind(self.db), TypeKind::DeviceArray { .. });
        if taken > rank || ((device || dots) && taken < rank) {
            let message = format!(
                "`{}` takes {rank} ind{}, found {}",
                self.show(base),
                if rank == 1 { "ex" } else { "ices" },
                taken
            );
            return self.lowerer.error(
                node,
                &message,
                "one index per dimension",
                Some(&self.missing_slices(node, rank, indices, new_axes)),
            );
        }
        let slices = indices
            .iter()
            .filter(|&&index| self.takes_range(index))
            .count();
        match u32::try_from(slices + new_axes + rank - taken) {
            Ok(0) => element,
            Ok(rank) => Type::new(self.db, TypeKind::Array { element, rank }),
            Err(_) => self.lowerer.unknown(),
        }
    }

    /// Checks one index of a subscript: an integer, or a slice of integers.
    pub(super) fn index(&mut self, index: NodeId) {
        let parts: Vec<NodeId> = if self.tree.kind(index) == SyntaxKind::Slice {
            self.tree.children(index).collect()
        } else {
            vec![index]
        };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let whole = self.tree.kind(index) != SyntaxKind::Slice;
        for part in parts {
            let ty = self.expression(part, Some(int));
            // An index that may be `None` is reported as a dict key is (roadmap 1.9.438).
            if self.maybe_none(part, ty) {
                continue;
            }
            if !(self.indexes(ty, whole) || whole && self.is_slice(ty)) {
                let message = format!("an index must be an integer, found `{}`", self.show(ty));
                let hint = if self.divides(part)
                    && matches!(ty.kind(self.db), TypeKind::Primitive(Primitive::Float(_)))
                {
                    Some("`/` always gives a float; `//` divides whole numbers")
                } else {
                    self.index_hint(ty, whole)
                };
                self.lowerer.error(part, &message, "not an integer", hint);
            }
        }
    }

    /// Whether a value of type `ty` may index: an integer, or, as a whole index and not a
    /// slice bound, a list or array, which an `Array` takes as a choice of elements (the choice
    /// check reports a wrong element type). An enum member, a struct, a tuple or a dict is no
    /// index, as in Python (roadmap 1.9.426), and neither is a type parameter's value, which
    /// may be a float (1.9.432).
    fn indexes(&self, ty: Type<'db>, whole: bool) -> bool {
        match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Integer(_)) => true,
            _ if relations::is_unknown(self.db, ty) => true,
            TypeKind::List(_) | TypeKind::Array { .. } | TypeKind::OptionalArray(_) => whole,
            _ => false,
        }
    }

    /// Whether `ty` is a number, `bool`, `str` or `None`: a type whose operators this slice
    /// knows completely. Operators on other types, such as array arithmetic, are a later
    /// slice's.
    pub(super) fn is_scalar(&self, ty: Type<'db>) -> bool {
        matches!(
            ty.kind(self.db),
            TypeKind::Primitive(_) | TypeKind::Str | TypeKind::None
        )
    }
}
