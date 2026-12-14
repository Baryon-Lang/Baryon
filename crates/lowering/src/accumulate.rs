//! Arrays a `prange` loop lists in `accumulate=` (decisions 0013 and 0024).
//!
//! `for i in prange(n, accumulate=forces):` passes `forces` to the outlined body as an `InOut`
//! parameter listed in the loop's [`accumulations`](mir::TerminatorKind::ParallelFor), after
//! the reductions. Inside the body, `forces[j] += f` and `forces[j] -= f` lower to the usual
//! bounds checks on the index, then one [`Accumulate`](mir::StatementKind::Accumulate)
//! statement: the backend adds `f` into the running chunk's private copy of the element, and the
//! copies combine into the array after the loop.
//!
//! A field of a variable, `accumulate=atoms.forces`, works the same way: the body still reaches
//! the struct through its own parameter, for every other field and for the array's lengths, and
//! an add whose target starts with `atoms.forces` goes to the accumulated parameter instead.
//!
//! A slice of the array, `forces[a:b] += v` or `forces[j, :] += f` (roadmap 1.12.7), becomes a
//! loop nest over the slice with one `Accumulate` per element, at the array's own index
//! `start + k * step` in each range dimension, so the backend sees only elements, as it does
//! for `forces[j] += f`. The slice's ranges are checked once, before the loop; an array on the
//! right is checked to have the slice's lengths and read element by element. A right side that
//! is neither a number nor an array variable, field or slice, such as `0.5 * f`, is computed
//! into a new array first, which costs an allocation per add.
//!
//! A number added into a `Fixed` element, `v[j] += 1.0`, adds into each of its lanes: one
//! `Accumulate` per lane at constant indices, as the backend adds a single lane for
//! `v[j][2] += 1.0`.
//!
//! The checker already allows nothing else on an accumulated array inside the loop: no read, no
//! `=`, no call, and it lists only variables and their fields. Not lowered yet: the whole array
//! as the target of the add.

use crate::builder::Builder;
use crate::parallel::Passed;
use database::Definition;
use mir::{
    AccumulateOperator, BinaryOperator, Check, Local, Operand, Place, Projection, Rvalue,
    SliceIndex, StatementKind, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Mode, Type, TypeKind};

/// One array a `prange` loop lists in `accumulate=`: a variable, `forces`, or a field of one,
/// `atoms.forces`.
pub(crate) struct Listed<'db> {
    /// The binding of the variable the entry starts from: `forces` or `atoms`.
    pub(crate) binding: NodeId,
    /// The field names after the variable, outermost first: empty for `forces`, `["forces"]`
    /// for `atoms.forces`.
    pub(crate) fields: Vec<&'db str>,
    /// The array, in the loop's own body.
    pub(crate) place: Place,
    /// How many of `place`'s projections reach the variable itself, before the fields: the
    /// steps after them reach the array, an embedded struct's included, so `o.forces` through
    /// `inner: Embed[Inner]` keeps both of its steps (roadmap 1.9.457, Neon's issue #1366).
    pub(crate) variable_length: usize,
    /// The array's type.
    pub(crate) ty: Type<'db>,
    /// The entry as written, which names the outlined body's parameter.
    pub(crate) name: String,
}

impl<'db> Builder<'db> {
    /// The arrays the `prange` call `iterator` lists in `accumulate=`, in the order listed.
    /// Empty without the argument; `None` after reporting an entry lowering does not handle.
    pub(crate) fn accumulated_arrays(&mut self, iterator: NodeId) -> Option<Vec<Listed<'db>>> {
        let mut arrays = Vec::new();
        for value in self.keyword_values(iterator) {
            let entries: Vec<NodeId> = if self.tree.kind(value) == SyntaxKind::Tuple {
                self.tree.children_with(value, Role::Item).collect()
            } else {
                vec![value]
            };
            for entry in entries {
                let Some((binding, fields)) = self.field_path(entry) else {
                    // The checker lists only variables and their fields.
                    self.unsupported(entry, "this `accumulate=` entry");
                    return None;
                };
                let place = self.place(entry)?;
                let mut variable = entry;
                while self.tree.kind(variable) == SyntaxKind::Attribute {
                    variable = self.tree.child(variable, Role::Value)?;
                }
                let variable_length = self.place(variable)?.projections.len();
                arrays.push(Listed {
                    binding,
                    fields,
                    place,
                    variable_length,
                    ty: self.ty(entry),
                    name: self.text_of(entry).to_owned(),
                });
            }
        }
        Some(arrays)
    }

    /// The variable, by binding, and the field names that the expression `node` reaches,
    /// such as `atoms` and `["forces"]` for `atoms.forces`. `None` when `node` is anything else
    /// than a variable or fields of one. Reports nothing.
    pub(crate) fn field_path(&self, node: NodeId) -> Option<(NodeId, Vec<&'db str>)> {
        match self.tree.kind(node) {
            SyntaxKind::Name => match self.definition(node)? {
                &Definition::Local(binding) => Some((binding, Vec::new())),
                _ => None,
            },
            SyntaxKind::Attribute => {
                let (binding, mut fields) = self.field_path(self.tree.child(node, Role::Value)?)?;
                fields.push(self.text_of(self.tree.child(node, Role::Attribute)?));
                Some((binding, fields))
            }
            _ => None,
        }
    }

    /// The place in the running chunk's copy that `place`, the target of an in-place
    /// operator in an outlined body, adds into: `place` moved onto the accumulated parameter
    /// when it starts with the path of an array the loop lists in `accumulate=`, and `None`
    /// otherwise.
    pub(crate) fn accumulated_place(&self, place: &Place) -> Option<Place> {
        self.accumulated.iter().find_map(|(prefix, parameter)| {
            let rest = place
                .projections
                .strip_prefix(prefix.projections.as_slice())?;
            (place.local == prefix.local).then(|| Place {
                local: *parameter,
                projections: rest.to_vec(),
            })
        })
    }

    /// The values of the keyword arguments of the call `call`, such as `forces` in
    /// `prange(n, accumulate=forces)`, in order.
    pub(crate) fn keyword_values(&self, call: NodeId) -> Vec<NodeId> {
        self.tree
            .child(call, Role::Arguments)
            .into_iter()
            .flat_map(|list| self.tree.children_with(list, Role::Item))
            .filter(|&item| self.tree.kind(item) == SyntaxKind::Keyword)
            .filter_map(|item| self.tree.child(item, Role::Value))
            .collect()
    }

    /// `target op= value` where `place`, the target, is an element of an accumulated array:
    /// adds the value into the running chunk's copy with an `Accumulate` statement. `place`
    /// already holds the index's bounds checks; `ty` is the element's type.
    pub(crate) fn accumulate(
        &mut self,
        place: Place,
        operator: BinaryOperator,
        ty: Type<'db>,
        value: NodeId,
        statement: NodeId,
    ) {
        let operator = match operator {
            BinaryOperator::Add => AccumulateOperator::Add,
            BinaryOperator::Subtract => AccumulateOperator::Subtract,
            _ => {
                return self
                    .unsupported(statement, "this in-place operator on an accumulated array");
            }
        };
        if place.is_view() {
            return self.accumulate_view(place, operator, ty, value, statement);
        }
        let indexed = place
            .projections
            .iter()
            .any(|projection| matches!(projection, Projection::Index(_)));
        if !indexed || matches!(ty.kind(self.db), TypeKind::Array { .. }) {
            return self.unsupported(statement, "adding into a whole accumulated array");
        }
        if let Some((scalar, lengths)) = self.broadcast_lanes(ty, self.ty(value)) {
            let value = self.operand_as(value, scalar);
            return self.accumulate_lanes(&place, operator, &lengths, &value, statement);
        }
        let value = self.operand_as(value, ty);
        self.push(
            StatementKind::Accumulate {
                place,
                operator,
                value,
            },
            statement,
        );
    }

    /// The scalar type and lengths of `element` when a value of type `value` added into it is
    /// broadcast: `element` is a `Fixed` array and the value a number, as in `v[j] += 1.0`.
    fn broadcast_lanes(
        &self,
        element: Type<'db>,
        value: Type<'db>,
    ) -> Option<(Type<'db>, Vec<u64>)> {
        match element.kind(self.db) {
            TypeKind::Fixed { element, shape } if !self.is_array(value) => {
                Some((*element, shape.lengths().to_vec()))
            }
            _ => None,
        }
    }

    /// Adds the number `value` into every lane of the `Fixed` element at `place`, whose lengths
    /// are `lengths`: one `Accumulate` per lane, at constant indices, in row-major order. A
    /// single `Accumulate` of the number would hand the backend a number where it adds a whole
    /// `Fixed` value (roadmap 1.9.140).
    fn accumulate_lanes(
        &mut self,
        place: &Place,
        operator: AccumulateOperator,
        lengths: &[u64],
        value: &Operand<'db>,
        statement: NodeId,
    ) {
        let int = self.int_type();
        let lanes: u64 = lengths.iter().product();
        for lane in 0..lanes {
            let mut rest = lane;
            let mut indices = vec![Local::new(0); lengths.len()];
            for (slot, &length) in indices.iter_mut().zip(lengths).rev() {
                let index = self.temporary(int, statement);
                let position = i128::from(rest % length.max(1));
                self.assign(
                    Place::from(index),
                    Rvalue::Use(Operand::Constant(mir::Constant::integer(int, position))),
                    statement,
                );
                *slot = index;
                rest /= length.max(1);
            }
            self.push(
                StatementKind::Accumulate {
                    place: place.clone().project(Projection::Index(indices)),
                    operator,
                    value: value.clone(),
                },
                statement,
            );
        }
    }
}

impl<'db> Builder<'db> {
    /// `view op= value` where `view` is a slice of an accumulated array, of type `ty`: one
    /// `Accumulate` per element of the slice, as the module documentation describes.
    fn accumulate_view(
        &mut self,
        view: Place,
        operator: AccumulateOperator,
        ty: Type<'db>,
        value: NodeId,
        statement: NodeId,
    ) {
        let mut base = view;
        let Some(Projection::Slice(dimensions)) = base.projections.pop() else {
            return;
        };
        let element = self.element(ty);
        let lengths: Vec<Operand<'db>> = dimensions
            .iter()
            .filter_map(|dimension| match dimension {
                SliceIndex::Range { length, .. } => Some(Operand::Copy(Place::from(*length))),
                SliceIndex::NewAxis => Some(Operand::Constant(mir::Constant::integer(
                    self.int_type(),
                    1,
                ))),
                SliceIndex::Index(_) => None,
            })
            .collect();
        let right_type = self.ty(value);
        let broadcast = self.broadcast_lanes(element, right_type);
        let converted = broadcast.as_ref().map_or(element, |(scalar, _)| *scalar);
        let right = self.accumulated_value(value, converted, &lengths, statement);
        let right_element = self.element(right_type);
        self.loop_nest(
            &lengths,
            &mut Vec::new(),
            statement,
            &mut |builder, counters| {
                let positions = counters.to_vec();
                let mut counters = counters.iter();
                let int = builder.int_type();
                let mut indices = Vec::with_capacity(dimensions.len());
                for dimension in &dimensions {
                    indices.push(match dimension {
                        SliceIndex::Index(index) => *index,
                        // A new axis has length 1 and indexes no dimension of the base.
                        SliceIndex::NewAxis => {
                            counters.next();
                            continue;
                        }
                        SliceIndex::Range { start, step, .. } => {
                            let Some(&counter) = counters.next() else {
                                return;
                            };
                            // start + counter * step: inside the dimension, as the slice's check
                            // proved for every counter below the range's length.
                            let index = builder.temporary(int, statement);
                            builder.assign(
                                Place::from(index),
                                Rvalue::Binary(
                                    BinaryOperator::Multiply,
                                    Operand::Copy(Place::from(counter)),
                                    Operand::Copy(Place::from(*step)),
                                ),
                                statement,
                            );
                            builder.assign(
                                Place::from(index),
                                Rvalue::Binary(
                                    BinaryOperator::Add,
                                    Operand::Copy(Place::from(*start)),
                                    Operand::Copy(Place::from(index)),
                                ),
                                statement,
                            );
                            index
                        }
                    });
                }
                let value = match &right {
                    Ok(number) => number.clone(),
                    Err(array) => {
                        let at = array.clone().project(Projection::Index(positions));
                        builder.convert(Operand::Copy(at), right_element, element, statement)
                    }
                };
                let place = base.clone().project(Projection::Index(indices));
                if let Some((_, lanes)) = &broadcast {
                    return builder.accumulate_lanes(&place, operator, lanes, &value, statement);
                }
                builder.push(
                    StatementKind::Accumulate {
                        place,
                        operator,
                        value,
                    },
                    statement,
                );
            },
        );
    }

    /// The right side `value` of an add into a slice of an accumulated array whose lengths are
    /// `lengths`: a number, converted to `element`, or the place of an array, checked to have
    /// those lengths. An array that is not a place is computed into a new one first.
    fn accumulated_value(
        &mut self,
        value: NodeId,
        element: Type<'db>,
        lengths: &[Operand<'db>],
        statement: NodeId,
    ) -> Result<Operand<'db>, Place> {
        let ty = self.ty(value);
        if !self.is_array(ty) {
            return Ok(self.operand_as(value, element));
        }
        let place = if let Some(place) = self.place(value) {
            place
        } else {
            let copy = self.temporary(ty, value);
            self.write(Place::from(copy), ty, value);
            self.drop_later(copy);
            Place::from(copy)
        };
        for (dimension, expected) in (0u32..).zip(lengths) {
            let found = self.length(&place, ty, dimension, value);
            let same = self.temporary(self.boolean_type(), value);
            self.assign(
                Place::from(same),
                Rvalue::Binary(BinaryOperator::Equal, found.clone(), expected.clone()),
                value,
            );
            self.then(statement, |target| TerminatorKind::Assert {
                condition: Operand::Copy(Place::from(same)),
                check: Check::SameLength {
                    dimension,
                    expected: expected.clone(),
                    found,
                },
                target,
            });
        }
        Err(place)
    }
}

/// Adds one `InOut` parameter per array in `accumulated` to `passed`, the outlined body's
/// parameters so far, and returns the arrays' places in the loop's body, for
/// [`accumulations`](mir::TerminatorKind::ParallelFor), with the outlined body's
/// [`accumulated`](Builder::accumulated) entries. A variable's parameter stands for the variable
/// in the body; a field's root struct keeps its own parameter, and an add into the field moves
/// onto the new one.
pub(crate) fn pass_accumulated<'db>(
    accumulated: Vec<Listed<'db>>,
    passed: &mut Vec<Passed<'db>>,
) -> (Vec<Place>, Vec<(Place, Local)>) {
    let mut accumulations = Vec::new();
    let mut targets = Vec::new();
    for listed in accumulated {
        let parameter = Local::new(passed.len() + 1);
        let prefix = if listed.fields.is_empty() {
            passed.push((listed.name, listed.ty, Mode::InOut, Some(listed.binding)));
            Place::from(parameter)
        } else {
            passed.push((listed.name, listed.ty, Mode::InOut, None));
            // The body reaches the struct through its own parameter; an add into the
            // field moves onto `parameter`.
            let Some(root) = passed
                .iter()
                .position(|passed| passed.3 == Some(listed.binding))
            else {
                accumulations.push(listed.place);
                continue;
            };
            let fields = listed
                .place
                .projections
                .iter()
                .skip(listed.variable_length)
                .cloned()
                .collect();
            Place {
                local: Local::new(root + 1),
                projections: fields,
            }
        };
        targets.push((prefix, parameter));
        accumulations.push(listed.place);
    }
    (accumulations, targets)
}
