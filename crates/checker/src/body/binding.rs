//! Assignment statements, `a = b = value`, `x: T = value` and `x += value`, and binding a
//! target to a value's type, which loops, comprehensions, `except ... as` and `case` share.

use super::{Body, relations};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// `a = b = value`.
    pub(super) fn assignment(&mut self, statement: NodeId) {
        let targets: Vec<NodeId> = self.tree.children_with(statement, Role::Target).collect();
        let Some(value) = self.tree.child(statement, Role::Value) else {
            return;
        };
        if let [target] = targets[..]
            && matches!(
                self.tree.kind(target),
                SyntaxKind::Attribute | SyntaxKind::Subscript
            )
        {
            self.place_assignment(target, value);
            // The value runs before the place it is stored in, as in Python, but the place is
            // checked first, since its type is the value's context. So a call in the place that
            // can fail, `xs[risky(k)] = keep(cat)`, fails after the value's moves, and its
            // handler must see them (roadmap 1.9.402).
            self.raise_again(target);
            return;
        }
        if targets.len() > 1 {
            return self.several_targets(&targets, value);
        }
        let expected = match targets.as_slice() {
            [target] => self.declared(*target).map(|ty| self.without_units(ty)),
            _ => None,
        };
        let ty = self.swap_or_value(&targets, value, expected);
        if !self.unpacks_copies(&targets, ty) {
            self.consume(value, ty);
        }
        for target in targets {
            self.bind(target, ty, Some(value));
        }
    }

    /// `target = value` for one attribute or subscript `target`: checks the place, then the
    /// value in its context.
    pub(super) fn place_assignment(&mut self, target: NodeId, value: NodeId) {
        {
            // The place's type is the value's context, so `p.mass = 2` on an `f32` field
            // makes `2` an `f32`, as `x: f32 = 2` does.
            // `path.name = "x"` is reported before `change`, which would add that a borrowed
            // `path` cannot change; a part reached through a field is reported once typed.
            if self.hdu_data_store(target, value) {
                return;
            }
            if self.path_part_changed(target) || self.property_changed(target) {
                self.expression(value, None);
                return;
            }
            if self.initializer_store(target, value) {
                return;
            }
            if self.header_store(target, value) {
                return;
            }
            if self.netcdf_store(target, value) || self.h5by_store(target, value) {
                return;
            }
            // The value is left unchecked: a lookup among them takes its type from the target.
            if self.file_item_assigned(target) {
                return;
            }
            if self.class_store(target, value) {
                return;
            }
            let reported = self.lowerer.diagnostics.len();
            let held = self.expression(target, None);
            self.advise_new_column(target, reported);
            self.advise_new_field(target, reported);
            if self.property_changed(target) {
                self.expression(value, None);
                return;
            }
            if self.unchanging_assigned(target) || self.unit_part_changed(target, held) {
                self.expression(value, None);
                return;
            }
            self.change(target);
            if self.frame_attribute_assigned(target) || self.device_slice_assigned(target, held) {
                self.expression(value, None);
                return;
            }
            if self.path_part_changed(target) {
                self.expression(value, None);
                return;
            }
            self.assigned_complex_part(target);
            self.assigned_state_element(target);
            self.assigned_module_member(target);
            if self.is_text_array_target(target) && !self.is_chosen_text(target) {
                // The array takes a copy of the text, so a variable given stays usable.
                let ty = self.expression(value, Some(held));
                self.expect(value, held, ty, "the elements hold");
                return;
            }
            // A slice takes a number for every element, `a[1:n] = 0.0` (reference, "Slices").
            // So do the elements an array chooses, `a[a < 0.0] = 0.0` (roadmap 3.13.1).
            let chosen = self.is_selection(target) || self.is_chosen_text(target);
            let filled = self.filled_element(target, held, chosen);
            let ty = self.expression(value, Some(filled.unwrap_or(held)));
            if let Some(element) = filled
                && chosen
            {
                self.chosen_values(value, (element, held), ty);
                return;
            }
            // An array is read element by element into an array slice, as `NumPy` copies it,
            // and a list slice takes copies of the elements of its list, `xs[i:j] = ys`, as
            // Python's does: nothing moves. A slice of an array quantity is an array slice
            // (roadmap 1.9.452).
            let read_into = self.is_view(target)
                && (matches!(held.kind(self.db), TypeKind::List(_))
                    || self.unit_view(held).1.is_some());
            if !read_into && filled.is_none() {
                self.consume(value, ty);
            } else if read_into && filled.is_none() {
                self.slice_takes_copies(target, held);
            }
            match filled {
                Some(element) if self.is_scalar(ty) => {
                    self.expect(value, element, ty, "each element of the slice holds");
                }
                // An array of lower rank broadcasts over the slice's leading dimensions, as
                // `NumPy`'s does: `grid[:, :] = row` writes `row` into every row.
                Some(_) => {
                    let ty = match (ty.kind(self.db), held.kind(self.db)) {
                        (
                            TypeKind::Array { element, rank },
                            TypeKind::Array {
                                rank: target_rank, ..
                            },
                        ) if rank < target_rank => Type::new(
                            self.db,
                            TypeKind::Array {
                                element: *element,
                                rank: *target_rank,
                            },
                        ),
                        _ => ty,
                    };
                    self.expect(value, held, ty, "the target holds");
                }
                None if self.one_value_for_all((value, ty), (target, held)) => {}
                None => self.expect(value, held, ty, "the target holds"),
            }
        }
    }

    /// Checks the value assigned to the elements an array chooses, `a[mask] = value`: one
    /// `element`, set in every chosen element, or, for an array of numbers, `bool`s or text, an
    /// array of the type `held` that `a` has, or of lower rank, which gives each chosen element
    /// or row its own value, as in `NumPy` (roadmap 1.14.11 and 1.14.20). The array is only
    /// read. `ty` is the value's type.
    fn chosen_values(
        &mut self,
        value: NodeId,
        (element, held): (Type<'db>, Type<'db>),
        ty: Type<'db>,
    ) {
        let several = matches!(
            element.kind(self.db),
            TypeKind::Primitive(_) | TypeKind::Str
        );
        if self.is_scalar(ty) || ty == element {
            self.expect(value, element, ty, "each chosen element holds");
        } else if several && !self.broadcasts_into(ty, held) && !relations::is_unknown(self.db, ty)
        {
            let message = format!(
                "the chosen elements take one `{}` or an `{}`, found `{}`",
                self.show(element),
                self.show(held),
                self.show(ty)
            );
            // A type parameter's value may stand for any type (roadmap 1.9.444).
            let note = match self.parameter_hint(ty, &self.show(element)) {
                Some(hint) => hint,
                None => "one value sets every chosen element, `a[a < 0.0] = 0.0`; an array of \
                         the same element type gives each its own"
                    .to_owned(),
            };
            self.lowerer
                .error(value, &message, "neither of them", Some(&note));
        } else if !several && !relations::is_unknown(self.db, ty) {
            let message = format!(
                "the chosen elements take one `{}`, found `{}`",
                self.show(element),
                self.show(ty)
            );
            self.lowerer.error(
                value,
                &message,
                "not a single value",
                Some("every chosen element is set to the same value, as in `a[a < 0.0] = 0.0`"),
            );
        }
    }

    /// Whether an array of type `ty` can be written into chosen units of type `held`: the
    /// same type, or an array of the same element and a lower rank, which broadcasts over the
    /// leading dimensions as `NumPy`'s does, `m[rows] = row` (roadmap 1.14.20). A `list`,
    /// nested or not, counts as the array it builds, `a[mask] = [1.0, 2.0]` (roadmap 1.14.22).
    fn broadcasts_into(&self, ty: Type<'db>, held: Type<'db>) -> bool {
        let (mut ty, mut rank) = (ty, 0);
        while let TypeKind::List(inner) = *ty.kind(self.db) {
            (ty, rank) = (inner, rank + 1);
        }
        if rank == 1 && matches!(ty.kind(self.db), TypeKind::Str) {
            ty = Type::new(self.db, TypeKind::TextArray);
        } else if rank > 0 {
            ty = Type::new(self.db, TypeKind::Array { element: ty, rank });
        }
        match (ty.kind(self.db), held.kind(self.db)) {
            (
                TypeKind::Array { element, rank },
                TypeKind::Array {
                    element: wanted,
                    rank: target_rank,
                },
            ) => element == wanted && rank <= target_rank,
            _ => ty == held,
        }
    }

    /// The type each element takes when the assignment target `target`, of type `held`, is
    /// a slice of an array or, when `chosen`, the elements an array chooses: the element
    /// type, `a[1:n] = 0.0`, or a `T | None` for an array with missing values,
    /// `bids[mask] = None`. `None` for any other target.
    fn filled_element(&self, target: NodeId, held: Type<'db>, chosen: bool) -> Option<Type<'db>> {
        match held.kind(self.db) {
            TypeKind::Array { element, .. } if self.is_view(target) || chosen => Some(*element),
            &TypeKind::OptionalArray(element) if chosen => {
                Some(Type::new(self.db, TypeKind::Optional(element)))
            }
            TypeKind::TextArray if chosen => Some(Type::new(self.db, TypeKind::Str)),
            _ => None,
        }
    }

    /// `name: annotation = value`: the annotation fixes the variable's type.
    pub(super) fn annotated(&mut self, statement: NodeId) {
        let value = self.tree.child(statement, Role::Value);
        let ty = match self.tree.child(statement, Role::Annotation) {
            Some(annotation) => self.lowerer.local_annotation(annotation, value.is_some()),
            None => self.lowerer.unknown(),
        };
        if let (Some(target), Some(value)) = (self.tree.child(statement, Role::Target), value)
            && matches!(ty.kind(self.db), TypeKind::Callable { .. })
        {
            return self.annotated_function(target, value, ty);
        }
        // The value runs before the target is bound, as in an assignment, so `x: str = x`
        // reads the `x` from before the statement: unassigned, or moved, is an error there
        // (roadmap 1.9.932). Before, the target was bound first, and the value read an
        // uninitialised or freed `x` and freed it again.
        if let Some(value) = value {
            let found = self.expression(value, Some(ty));
            self.consume(value, found);
            self.expect(value, ty, found, "the annotation says");
        }
        if let Some(target) = self.tree.child(statement, Role::Target) {
            self.bind(target, ty, None);
            if value.is_none()
                && let Some(&Definition::Local(binding)) = self.lowerer.definition(target)
            {
                // `x: f64` declares the type, and assigns nothing.
                self.state.assigned.remove(&binding);
            }
        }
    }

    /// `target: Callable[...] = value`, such as `f: Callable[[f64], f64] = sq`. The local takes
    /// the type of the function assigned, `sq`'s own type, as `f = sq` does (decision 0026), so
    /// the function is known when compiling and passing `f` on calls `sq` directly. The
    /// annotation only checks the signature. Assigning another function later is then the
    /// usual "a variable keeps one type" error, as for `f = sq`.
    fn annotated_function(&mut self, target: NodeId, value: NodeId, ty: Type<'db>) {
        let found = self.expression(value, Some(ty));
        self.consume(value, found);
        self.expect(value, ty, found, "the annotation says");
        let held = match found.kind(self.db) {
            TypeKind::Function { .. } if relations::compatible(self.db, ty, found) => found,
            _ => ty,
        };
        self.bind(target, held, None);
    }

    /// `target += value` and the other in-place operators: the result must keep the target's
    /// type.
    pub(super) fn augmented(&mut self, statement: NodeId) {
        let (Some(target), Some(value)) = (
            self.tree.child(statement, Role::Target),
            self.tree.child(statement, Role::Value),
        ) else {
            return;
        };
        if self.path_part_changed(target)
            || self.file_item_assigned(target)
            || self.property_changed(target)
        {
            self.expression(value, None);
            return;
        }
        let current = self.expression(target, None);
        if self.is_class_item(target) || self.is_class_element(target) {
            return self.class_item_augmented(statement, (target, current), value);
        }
        // `q.value += 5.0` changes a quantity's part as `q.value = ...` does (roadmap
        // 1.9.1008, Neon's issue #1379).
        if self.property_changed(target)
            || self.unchanging_assigned(target)
            || self.unit_part_changed(target, current)
        {
            self.expression(value, None);
            return;
        }
        self.change(target);
        if self.path_part_changed(target) {
            self.expression(value, None);
            return;
        }
        // `words[0] += "!"` on an array of text is not built (roadmap 1.9.892, Neon's issue
        // #1350).
        if self.array_element_unassignable(target) {
            self.expression(value, None);
            return;
        }
        self.assigned_complex_part(target);
        self.assigned_state_element(target);
        self.augmented_value(statement, (target, current), value);
    }

    /// Checks the arithmetic of `target op= value`, the statement `statement`, once `target`, of
    /// type `current`, is known to be a place it can change: the result must keep that type.
    pub(super) fn augmented_value(
        &mut self,
        statement: NodeId,
        (target, current): (NodeId, Type<'db>),
        value: NodeId,
    ) {
        let operator = self.tree.node(statement).operator();
        if self.maybe_none(target, current) {
            self.expression(value, None);
            return;
        }
        let context = self.display_context(value, Some(current));
        let operand = self.expression(value, context.or_else(|| self.number_context(current)));
        if self.maybe_none(value, operand) {
            return;
        }
        if self.struct_augmented(statement, operator, (target, current), (value, operand)) {
            return;
        }
        if self.is_device_array(current) || self.is_device_array(operand) {
            self.not_on_host(statement, &format!("`{}=`", operator.symbol()));
            return;
        }
        let gaps = self.is_optional_array(current) || self.is_optional_array(operand);
        let replaceable = self.tree.kind(target) == SyntaxKind::Name || self.is_column_read(target);
        if gaps && !replaceable {
            // A variable or a column of a frame is given the new array; nothing else is yet.
            let what = format!(
                "`{}=` on anything but a variable or a column",
                operator.symbol()
            );
            self.optional_array_unbuilt(statement, &what);
            return;
        }
        // `n *= xs` repeats the list into the number's place (roadmap 1.9.439).
        if matches!(current.kind(self.db), TypeKind::Primitive(_)) && self.sequence(operand) {
            let message = format!(
                "`{}=` would turn the `{}` target into a `{}`",
                operator.symbol(),
                self.show(current),
                self.show(operand)
            );
            let hint =
                "a variable keeps one type for its whole scope; write `xs * n` into a new name";
            self.lowerer.error(
                statement,
                &message,
                "would change the target's type",
                Some(hint),
            );
            return;
        }
        if self.list_grown(statement, operator, current, (value, operand))
            || self.set_changed_in_place(operator, (target, current), (value, operand))
        {
            return;
        }
        // `bids += 1.0` is `bids = bids + 1.0` for an array with missing values.
        let sides = ((target, current), (value, operand));
        let result = if gaps {
            self.optional_array_arithmetic(statement, operator, current, operand)
        } else if let Some(result) = self.unit_binary(statement, operator, sides.0, sides.1) {
            // `span += 5.0 * u.cm` converts the value to the target's unit (decision 0078).
            result
        } else {
            self.combine(statement, operator, current, operand)
        };
        if !relations::compatible(self.db, current, result) {
            let message = format!(
                "`{}=` gives `{}`, but the target has type `{}`",
                operator.symbol(),
                self.show(result),
                self.show(current)
            );
            let fraction = matches!(
                result.kind(self.db),
                TypeKind::Primitive(Primitive::Float(_))
            );
            let start = self.starts_whole(target).filter(|_| fraction);
            let hint = start.as_deref().unwrap_or(
                "a variable keeps one type for its whole scope; convert the value, or use a new name",
            );
            self.lowerer.error(
                statement,
                &message,
                "would change the target's type",
                Some(hint),
            );
        }
    }

    /// The message for a variable `target` that holds one function, of type `held`, given
    /// another of the same signature, `ty` (roadmap 1.9.157): both types print as the same
    /// `Callable`, so the message names the functions. `None` unless both are functions.
    fn two_functions(&self, target: NodeId, held: Type<'db>, ty: Type<'db>) -> Option<String> {
        let (TypeKind::Function { item: first, .. }, TypeKind::Function { item: second, .. }) =
            (held.kind(self.db), ty.kind(self.db))
        else {
            return None;
        };
        let name = self.tree.text(target, self.text);
        Some(format!(
            "`{name}` holds the function `{}`, so it cannot hold the function `{}`",
            self.function_name(*first),
            self.function_name(*second)
        ))
    }

    /// Binds `target` to a value of type `ty`. A new variable takes the type; a variable that
    /// has one keeps it, and a value of another type is an error at `value`, or at the target
    /// when there is no value node, as in a `for` loop.
    pub(super) fn bind(&mut self, target: NodeId, ty: Type<'db>, value: Option<NodeId>) {
        match self.tree.kind(target) {
            SyntaxKind::Name => {
                let Some(&Definition::Local(binding)) = self.lowerer.definition(target) else {
                    return;
                };
                if self.held_by_with(target, "assigned") {
                    return;
                }
                self.change(target);
                self.state.assigned.insert(binding);
                self.state.moved.remove(&binding);
                match self.locals.get(&binding).copied() {
                    Some(held) if self.other_callable(binding, target, held, value) => {}
                    Some(held) => {
                        if relations::compatible(self.db, held, ty) {
                            self.assigned(binding, held, ty);
                        } else if let Some(message) = self.two_functions(target, held, ty) {
                            self.lowerer.error(
                                value.unwrap_or(target),
                                &message,
                                "another function",
                                Some(
                                    "each function is a value of its own type, compiled into \
                                     the code that calls it (decision 0026), so one variable \
                                     holds one function; choose between them where you call \
                                     them, or give each its own name",
                                ),
                            );
                        } else if self.other_unit(value.unwrap_or(target), held, ty) {
                        } else {
                            let name = self.tree.text(target, self.text);
                            let message = format!(
                                "`{name}` has type `{}`, so it cannot hold `{}`",
                                self.show(held),
                                self.show(ty)
                            );
                            let label = format!("type `{}`", self.show(ty));
                            // `y = None` then `y = 3`: the Python habit of a value that comes
                            // later, which an optional type writes.
                            let advice = if matches!(held.kind(self.db), TypeKind::None) {
                                format!(
                                    "a variable keeps one type for its whole scope; to fill it in later, declare it optional: `{name}: {} | None = None`",
                                    self.show(ty)
                                )
                            } else if let Some(note) = self.function_note(held, ty) {
                                note
                            } else {
                                "a variable keeps one type for its whole scope; give this value a new name".to_owned()
                            };
                            self.lowerer.error(
                                value.unwrap_or(target),
                                &message,
                                &label,
                                Some(&advice),
                            );
                        }
                    }
                    None => {
                        self.locals.insert(binding, ty);
                    }
                }
            }
            SyntaxKind::Tuple | SyntaxKind::List => {
                let targets: Vec<NodeId> = self.tree.children_with(target, Role::Item).collect();
                let items = match ty.kind(self.db) {
                    TypeKind::Tuple(items) if items.len() == targets.len() => items.clone(),
                    TypeKind::Fixed { element, shape }
                        if shape.rank() == 1
                            && usize::try_from(shape.elements()) == Ok(targets.len()) =>
                    {
                        vec![*element; targets.len()]
                    }
                    // The number of elements is checked at run time.
                    TypeKind::List(element) => vec![*element; targets.len()],
                    TypeKind::Array { .. }
                        if let Some(part) = self.unpacked_array(ty, value.is_some()) =>
                    {
                        vec![part; targets.len()]
                    }
                    TypeKind::Unknown => vec![ty; targets.len()],
                    // A number type parameter's value holds no parts (roadmap 1.9.430).
                    _ if relations::is_open(self.db, ty) && !self.scalar_parameter(ty) => {
                        vec![self.lowerer.unknown(); targets.len()]
                    }
                    _ => {
                        let message = format!(
                            "a value of type `{}` cannot be unpacked into {} names",
                            self.show(ty),
                            targets.len()
                        );
                        let hint = self.unpacking_hint(ty);
                        self.lowerer
                            .error(target, &message, "does not match the value", hint);
                        vec![self.lowerer.unknown(); targets.len()]
                    }
                };
                for (target, item) in targets.into_iter().zip(items) {
                    self.bind(target, item, None);
                }
            }
            SyntaxKind::Attribute | SyntaxKind::Subscript => self.bind_part(target, ty, value),
            _ => {}
        }
    }

    /// Binds `ty`, the value `value` when there is one, to the field or element `target` of a
    /// tuple of targets or a loop. Typed first, so `change` can tell a frame's column from an
    /// index (roadmap 1.9.109). Refuses the targets an assignment does (roadmap 1.9.882).
    fn bind_part(&mut self, target: NodeId, ty: Type<'db>, value: Option<NodeId>) {
        if self.file_item_assigned(target) {
            return;
        }
        let held = self.expression(target, None);
        if self.is_class_item(target) || self.is_class_element(target) {
            let message = "storing an item of a class this way is not built yet";
            let hint = "assign it on its own, `x[i] = value`";
            self.lowerer
                .error(target, message, "not built yet", Some(hint));
            return;
        }
        if self.property_changed(target)
            || self.unit_part_changed(target, held)
            || self.shared_part_target(target)
            || self.unchanging_assigned(target)
        {
            return;
        }
        self.change(target);
        if self.array_element_unassignable(target)
            || self.frame_attribute_assigned(target)
            || self.device_slice_assigned(target, held)
            || self.path_part_changed(target)
            || (value.is_none() && self.other_unit_unpacked(target, held, ty))
        {
            return;
        }
        self.assigned_complex_part(target);
        self.assigned_state_element(target);
        let found = value.map_or_else(|| self.respelled(held, ty), |_| ty);
        self.expect(value.unwrap_or(target), held, found, "the target holds");
    }
}
