//! Expressions: each one either names a place, is a constant, or is computed into a place by
//! statements and, for `and`, `or`, conditionals and calls, blocks.

use crate::builder::Builder;
use crate::frames::erase;
use database::Definition;
use mir::{Constant, ConstantValue, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// Writes the value of the expression `node` into `place`, which has type `to`, converting
    /// it where the types differ: a `T` into a `T | None`, or one number type into another.
    pub(crate) fn write(&mut self, place: Place, to: Type<'db>, node: NodeId) {
        if self.write_early(&place, to, node) {
            return;
        }
        if let Some(step) = self.unit_step(node) {
            return self.unit_write(place, to, node, step);
        }
        if let Some(one) = self.unit_constant(node) {
            return self.assign(place, Rvalue::Use(one), node);
        }
        let (ty, kind) = (self.ty(node), self.tree.kind(node));
        if kind == SyntaxKind::Conditional {
            return self.conditional(&place, to, node);
        }
        if ty != to {
            let operand = self.operand(node);
            let (operand, ty) = self.through_union(operand, ty, to, node);
            let rvalue = self.coerce(operand, ty, to);
            return self.assign(place, rvalue, node);
        }
        if let Some(stream) = self.standard_stream(node) {
            return self.stream(place, stream, node);
        }
        match kind {
            _ if self.is_struct_operator(node) => self.struct_operator(place, node),
            SyntaxKind::Attribute if self.is_element_call(node) => self.elementwise(place, node),
            _ if self.is_library_access(node) => self.call(place, node),
            SyntaxKind::Call if self.is_class_length(node) => self.class_length(place, node),
            SyntaxKind::Call if self.is_class_conversion(node) => self.call(place, node),
            _ if self.is_literal(node) || self.is_array_view(node) => {
                let operand = self.operand(node);
                self.assign(place, Rvalue::Use(operand), node);
            }
            SyntaxKind::Attribute | SyntaxKind::Subscript if self.is_array_attribute(node) => {
                self.array_attribute(place, node);
            }
            _ if self.typed.is_json_display(node) => self.json_display(place, node),
            SyntaxKind::Slice => self.slice_value(place, node),
            SyntaxKind::Name | SyntaxKind::Subscript if self.is_class_value(node) => {
                self.assign(place, Rvalue::Aggregate(ty, Vec::new()), node);
            }
            SyntaxKind::Subscript if self.is_list_slice(node) => self.list_slice(&place, node),
            SyntaxKind::Subscript if self.is_selection(node) => self.selection(place, node),
            SyntaxKind::Name | SyntaxKind::Attribute if self.is_argv(node) => {
                self.argv(&place, node);
            }
            SyntaxKind::Attribute if self.is_path_part(node) => self.path_part(place, node),
            SyntaxKind::Attribute if self.is_member_read(node) => self.member_read(&place, node),
            SyntaxKind::Attribute if self.is_frame_attribute(node) => {
                self.frame_attribute(place, node);
            }
            SyntaxKind::Subscript if self.is_frame_row(node) => self.frame_row(place, node),
            SyntaxKind::Subscript if self.is_environ_item(node) => {
                self.environ_item(place, node);
            }
            SyntaxKind::Subscript if self.is_optional_text_item(node) => {
                self.optional_text_item(place, node);
            }
            SyntaxKind::Subscript if self.is_text_subscript(node) => {
                self.text_subscript(place, node);
            }
            SyntaxKind::Subscript if self.is_copied_from_tuple(node) => {
                self.copy_from_tuple(place, ty, node);
            }
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript => {
                let operand = self.operand(node);
                self.assign(place, Rvalue::Use(operand), node);
            }
            SyntaxKind::BinaryOperation | SyntaxKind::UnaryOperation
                if self.is_optional_mask_operation(node) =>
            {
                self.optional_mask_operation(place, node);
            }
            SyntaxKind::BinaryOperation | SyntaxKind::UnaryOperation
                if self.is_optional_arithmetic(node) =>
            {
                self.optional_arithmetic(place, node);
            }
            SyntaxKind::Compare if self.is_optional_text_comparison(node) => {
                self.optional_text_comparison(place, node);
            }
            SyntaxKind::Compare if self.is_optional_comparison(node) => {
                self.optional_comparison(place, node);
            }
            SyntaxKind::BinaryOperation | SyntaxKind::UnaryOperation | SyntaxKind::Compare
                if self.is_array(ty) =>
            {
                self.elementwise(place, node);
            }
            SyntaxKind::BinaryOperation if self.is_path_join(node) => self.path_join(place, node),
            SyntaxKind::BinaryOperation => self.binary(place, node),
            SyntaxKind::UnaryOperation => self.unary(place, node),
            SyntaxKind::Compare => self.compare(&place, node),
            SyntaxKind::BooleanOperation => self.boolean(&place, node),
            SyntaxKind::Call if self.is_element_call(node) => self.elementwise(place, node),
            SyntaxKind::Call => self.call(place, node),
            SyntaxKind::Lambda => self.lambda(place, node),
            SyntaxKind::Tuple => self.tuple_display(place, ty, node),
            _ => self.container(place, node),
        }
    }

    /// Writes the list, `dict` or set that the display or comprehension `node` builds, or the text
    /// of the f-string `node`, into `place`. Any other expression is one lowering does not handle.
    fn container(&mut self, place: Place, node: NodeId) {
        match self.tree.kind(node) {
            SyntaxKind::List => self.list_display(place, node),
            SyntaxKind::ListComprehension => self.list_comprehension(&place, node),
            SyntaxKind::Dictionary => self.dict_display(&place, node),
            SyntaxKind::DictionaryComprehension => self.dict_comprehension(&place, node),
            SyntaxKind::Set | SyntaxKind::SetComprehension => self.new_set(&place, node),
            SyntaxKind::FormattedString
            | SyntaxKind::FormatSpecification
            | SyntaxKind::Interpolation => self.formatted(place, node),
            _ => self.unsupported(node, "this expression"),
        }
    }

    /// The value of `node` as an operand: a constant, a copy or move of the place it names, or
    /// a temporary it is computed into. A value that does not copy moves.
    pub(crate) fn operand(&mut self, node: NodeId) -> Operand<'db> {
        // Before the literals, since a unit may be written as text, `q.to("km / s")`.
        if let Some(one) = self.unit_constant(node) {
            return one;
        }
        if self.is_literal(node) {
            return self.literal_operand(node);
        }
        if let Some(empty) = self.empty_value(node) {
            return empty;
        }
        if let Some(constant) = self.named_constant(node) {
            return Operand::Constant(constant);
        }
        let ty = self.ty(node);
        if self.unit_step(node).is_none()
            && !self.is_array_attribute(node)
            && !self.is_list_slice(node)
            && !self.is_copied_from_tuple(node)
            && !self.is_selection(node)
            && !self.is_text_subscript(node)
            && let Some(place) = self.place(node)
        {
            if place.is_view() {
                if let Some(array) = self.reshaped_array(node, &place) {
                    return array;
                }
                // A view is a borrow: where a value is needed, its elements are copied.
                let copy = self.copy_view(place, ty, node);
                return Operand::Move(Place::from(copy));
            }
            if !self.is_copy(ty) && self.body.lent.contains(&place.local) {
                self.unsupported(node, "lending a conditional expression here");
            }
            if self.characters.contains(&place.local) && matches!(ty.kind(self.db), TypeKind::Str) {
                return self.element_copy(place, ty, node);
            }
            if !self.is_copy(ty)
                && let Some(place) = self.unwrapped_field(node, &place)
            {
                return Operand::Move(place);
            }
            return self.take(place, ty);
        }
        if matches!(
            self.tree.kind(node),
            SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript
        ) && !self.is_array_attribute(node)
            && !self.is_list_slice(node)
            && !self.is_copied_from_tuple(node)
            && !self.is_selection(node)
            && !self.is_computed(node)
            && !self.is_text_subscript(node)
            && self.unit_step(node).is_none()
        {
            // A name of something lowering does not handle, already reported by `place`.
            return Operand::Constant(Constant {
                ty,
                value: ConstantValue::None,
            });
        }
        let temporary = self.temporary(ty, node);
        self.build_temporary(temporary, ty, node);
        self.take(Place::from(temporary), ty)
    }

    /// The value of `node` converted to the number type `to`.
    pub(crate) fn operand_as(&mut self, node: NodeId, to: Type<'db>) -> Operand<'db> {
        let ty = self.ty(node);
        let operand = self.operand(node);
        self.convert(operand, ty, to, node)
    }

    /// `operand`, of type `from`, converted to type `to`, through a temporary when it must be.
    pub(crate) fn convert(
        &mut self,
        operand: Operand<'db>,
        from: Type<'db>,
        to: Type<'db>,
        node: NodeId,
    ) -> Operand<'db> {
        if from == to {
            return operand;
        }
        let (operand, from) = self.through_union(operand, from, to, node);
        let rvalue = self.coerce(operand, from, to);
        let temporary = self.temporary(to, node);
        self.assign(Place::from(temporary), rvalue, node);
        self.drop_later(temporary);
        self.take(Place::from(temporary), to)
    }

    /// `operand`, of type `from`, made a value of the union `U` first when `to` is a generic's
    /// `T | None` with `T` fixed to `U` and `from` is one of its members, as a `Cat` stored in
    /// a `Box[Cat | Dog]`'s `T | None` field (roadmap 1.9.314): the member goes into the union,
    /// and [`coerce`](Self::coerce) puts the union into the optional. Unchanged otherwise.
    pub(crate) fn through_union(
        &mut self,
        operand: Operand<'db>,
        from: Type<'db>,
        to: Type<'db>,
        node: NodeId,
    ) -> (Operand<'db>, Type<'db>) {
        match self.optional_value(to) {
            Some(union)
                if self
                    .union_members(union)
                    .is_some_and(|members| members.contains(&from)) =>
            {
                (self.convert(operand, from, union, node), union)
            }
            _ => (operand, from),
        }
    }

    /// The rvalue that turns `operand`, of type `from`, into a value of type `to`: `None` or a
    /// `T` into a `T | None`, a member into its union (decision 0032), or a number into another
    /// number type.
    pub(crate) fn coerce(
        &self,
        operand: Operand<'db>,
        from: Type<'db>,
        to: Type<'db>,
    ) -> Rvalue<'db> {
        if from == to {
            return Rvalue::Use(operand);
        }
        if let Some(value) = self.optional_value(to) {
            if matches!(from.kind(self.db), TypeKind::None) {
                return Rvalue::Use(Operand::Constant(Constant {
                    ty: to,
                    value: ConstantValue::None,
                }));
            }
            if value == from {
                return Rvalue::Aggregate(to, vec![operand]);
            }
        }
        if self
            .union_members(to)
            .is_some_and(|members| members.contains(&from))
        {
            return Rvalue::Aggregate(to, vec![operand]);
        }
        // A union is the same value in its union with `None`: `None` is the last member, so
        // the others keep their tags, and the tag and payload keep their sizes (roadmap
        // 1.9.316).
        if self.without_none(to) == Some(from) {
            return Rvalue::Use(operand);
        }
        match (from.kind(self.db), to.kind(self.db)) {
            (TypeKind::Primitive(_), TypeKind::Primitive(_) | TypeKind::Parameter { .. }) => {
                Rvalue::Convert(operand, to)
            }
            _ => Rvalue::Use(operand),
        }
    }

    /// A copy of the value at `place` of type `ty`, or a move when the type does not copy.
    pub(crate) fn take(&self, place: Place, ty: Type<'db>) -> Operand<'db> {
        if self.is_copy(ty) {
            Operand::Copy(place)
        } else {
            Operand::Move(place)
        }
    }

    /// The place `node` names: a variable or parameter, or a field of a place. A read of a
    /// `T | None` variable the checker narrowed to `T` reads the value inside, and a loop
    /// variable that borrows an element reads the element.
    pub(crate) fn place(&mut self, node: NodeId) -> Option<Place> {
        if let Some(place) = self.evaluated_place(node) {
            return Some(place);
        }
        if let Some((substituted, place)) = &self.substituted
            && *substituted == node
        {
            return Some(place.clone());
        }
        if self.is_computed(node) {
            // `sys.argv` names no place: each read builds a new list. Neither does a standard
            // stream, a part of a `Path` or a variable of the environment.
            return None;
        }
        match self.tree.kind(node) {
            SyntaxKind::Name => {
                let (place, held) = if let Some(&Definition::Local(binding)) = self.definition(node)
                    && let Some((element, ty)) = self.aliases.get(&binding)
                {
                    (element.clone(), *ty)
                } else {
                    let Some(local) = self.variable(node) else {
                        self.unsupported(
                            node,
                            "names other than variables, parameters and constants",
                        );
                        return None;
                    };
                    (Place::from(local), self.local_type(local))
                };
                // A loop variable that borrows its element is narrowed as any variable is
                // (roadmap 1.9.35). The local holds the stored form of a frame, a text array
                // or an array with gaps, so the type read is compared in that form too
                // (roadmap 1.9.55).
                let read = self.typed.expression(node).map(|ty| erase(self.db, ty));
                Some(match read {
                    Some(read) if read != held && self.optional_value(held) == Some(read) => {
                        place.project(Projection::Value)
                    }
                    // A union narrowed past its `None` member is the same value (roadmap
                    // 1.9.305): `None` is the last member, so the others keep their tags, and
                    // the tag and payload keep their sizes.
                    Some(read) if read != held && self.without_none(held) == Some(read) => place,
                    _ => place,
                })
            }
            SyntaxKind::Attribute | SyntaxKind::Subscript
                if self
                    .tree
                    .child(node, Role::Value)
                    .is_some_and(|value| self.column_position(value, node).is_some()) =>
            {
                self.column(node)
            }
            SyntaxKind::Attribute | SyntaxKind::Call if self.is_array_view(node) => {
                self.array_view(node)
            }
            SyntaxKind::Attribute if self.is_kept_read(node) => self.kept_value(node),
            SyntaxKind::Attribute if self.initializer_field(node).is_some() => {
                self.initializer_field(node).map(Place::from)
            }
            SyntaxKind::Attribute => {
                let value = self.tree.child(node, Role::Value)?;
                let fields = self.field(value, node)?;
                // A field of a value that has no place of its own reads the value's temporary,
                // which the statement then drops: a call's result, `fitted().slope` (roadmap
                // 1.7.43), what a struct's operator gives, `(a - b).x` (roadmap 3.34), a part
                // of any complex value, `(z * w).real`, a library call's result,
                // `ds.dimensions["time"].size`, and a frame's row, `df[0].price`.
                let named = matches!(
                    self.tree.kind(value),
                    SyntaxKind::Name | SyntaxKind::Attribute | SyntaxKind::Subscript
                ) && !self.is_complex(self.ty(value))
                    && !self.is_library_access(value)
                    && !self.is_frame_row(value)
                    && !self.is_operator_call(value);
                let base = if named {
                    self.place(value)?
                } else {
                    self.borrow(value)
                };
                Some(
                    fields
                        .into_iter()
                        .fold(base, |place, field| place.project(Projection::Field(field))),
                )
            }
            SyntaxKind::Subscript => self.subscript(node),
            _ => None,
        }
    }

    /// For a move of a field out of a `T | None` variable narrowed to `T`, such as `ob.label`
    /// after `if ob is not None:`, the field's place in a temporary that holds the whole
    /// struct, taken out of the optional and dropped when the statement ends; `None` for any
    /// other place. Moving out of an optional's value consumes the whole optional (the checker
    /// reports a later read of `ob.tag`), so its drop is skipped, and the fields left behind
    /// were never freed (roadmap 1.9.105). In the temporary they are a struct partly moved,
    /// whose other fields the drop frees.
    fn unwrapped_field(&mut self, node: NodeId, place: &Place) -> Option<Place> {
        let mut root = node;
        while self.tree.kind(root) == SyntaxKind::Attribute {
            root = self.tree.child(root, Role::Value)?;
        }
        // A value the read computes, `u.m.physical_type`, is a field of nothing.
        if root == node || self.tree.kind(root) != SyntaxKind::Name || self.is_computed(node) {
            return None;
        }
        let unwrapped = self.place(root)?;
        let length = unwrapped.projections.len();
        if unwrapped.projections.last() != Some(&Projection::Value)
            || place.local != unwrapped.local
            || place.projections.get(..length) != Some(&unwrapped.projections[..])
            || !place.projections[length..]
                .iter()
                .all(|projection| matches!(projection, Projection::Field(_)))
        {
            return None;
        }
        let value = erase(self.db, self.ty(root));
        let whole = self.temporary(value, root);
        self.assign(
            Place::from(whole),
            Rvalue::Use(Operand::Move(unwrapped)),
            root,
        );
        self.drop_later(whole);
        let mut field = Place::from(whole);
        field.projections = place.projections[length..].to_vec();
        Some(field)
    }

    /// A place holding the value of `node`, for a borrow: the place it names, or a temporary
    /// it is computed into, dropped when the statement ends. `a.shape` and `a.size` name no place,
    /// so they are computed too. When `node` names a place this
    /// slice cannot lower, the error is reported once, and the value is not computed again.
    pub(crate) fn borrow(&mut self, node: NodeId) -> Place {
        // A slice or a character names no place, but one computed already is read where it is:
        // computing it again would run its calls again (roadmap 1.9.2237).
        if let Some(place) = self.evaluated_place(node) {
            return place;
        }
        let reported = self.reported();
        if !self.is_literal(node)
            && self.named_constant(node).is_none()
            && !self.is_array_attribute(node)
            && !self.is_list_slice(node)
            && !self.is_copied_from_tuple(node)
            && !self.is_selection(node)
            && !self.is_text_subscript(node)
            && let Some(place) = self.place(node)
        {
            return place;
        }
        let ty = self.ty(node);
        let temporary = self.temporary(ty, node);
        if self.reported() > reported {
            return Place::from(temporary);
        }
        self.lend_temporary(temporary, ty, node);
        Place::from(temporary)
    }

    /// The place a changing use of `node` works on: an `InOut` argument, or the receiver of a
    /// method that changes it, such as `append`, `pop` or `d[k] = v`. A place, such as `xs`,
    /// is changed where it is. Anything else, such as `numbers(3)` in `numbers(3).pop()`, is
    /// computed into a temporary that the change works on and the statement then drops, as
    /// Python changes the new object and discards it ("The procedure" in the reference's
    /// "Values and references": a temporary cannot conflict). Before, lowering skipped the
    /// call, and its result was never written.
    ///
    /// A conditional expression, `(a if c else b).pop()` or `bump(a if c else b)`, would
    /// change the variable its branch names, of any type; lowering does not build that yet and
    /// reports it, rather than change a temporary and lose the change.
    pub(crate) fn changed_place(&mut self, node: NodeId) -> Option<Place> {
        if self.tree.kind(node) == SyntaxKind::Conditional {
            self.unsupported(node, "changing the value of a conditional expression");
            return None;
        }
        Some(self.borrow(node))
    }

    /// The positions of the fields to step through for `attribute` on the struct `value`
    /// holds: the embedded fields the checker found the name through (decision 0031), then the
    /// field itself, so `ion.m` is `ion.particle.m`; or the part `attribute` names of a complex
    /// number. `None` with an error when `value` is neither.
    pub(crate) fn field(&mut self, value: NodeId, attribute: NodeId) -> Option<Vec<u32>> {
        let name = self.tree.child(attribute, Role::Attribute)?;
        if self.is_complex(self.ty(value)) {
            return Self::complex_part(self.text_of(name)).map(|part| vec![part]);
        }
        let TypeKind::Struct(nominal) = self.ty(value).kind(self.db) else {
            self.unsupported(attribute, "attributes other than struct fields");
            return None;
        };
        let mut path = self.typed.promotion(attribute).to_vec();
        let mut class = (nominal.file, nominal.name);
        for &step in &path {
            let fields = self.fields(class)?;
            let TypeKind::Struct(inner) = fields.get(usize::try_from(step).ok()?)?.ty.kind(self.db)
            else {
                return None;
            };
            class = (inner.file, inner.name);
        }
        let wanted = self.text_of(name);
        let position = self
            .fields(class)?
            .iter()
            .position(|field| field.name == wanted)?;
        path.push(u32::try_from(position).ok()?);
        Some(path)
    }

    /// The fields of the struct declared by the class whose `Name` node is `class.1` in the
    /// file `class.0`.
    pub(crate) fn fields(
        &self,
        class: (database::File, NodeId),
    ) -> Option<&'db [types::Field<'db>]> {
        let item = Item::new(self.db, self.package, class.0, class.1);
        match &self.db.declaration(item).declaration {
            Declaration::Struct { fields, .. } => Some(fields),
            _ => None,
        }
    }

    /// The `bool` type.
    pub(crate) fn boolean_type(&self) -> Type<'db> {
        Type::new(self.db, TypeKind::Primitive(Primitive::Bool))
    }
}
