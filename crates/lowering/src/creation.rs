//! Creating arrays (language reference, "Creating arrays"): `Array.zeros`, `Array.ones` and
//! `Array.fill` allocate an `Array` and set each element in a loop nest, except that `zeros` of
//! numbers or `bool`s asks for memory that holds zeros; the same functions on a
//! `Fixed` type, such as `Vec3.zeros()`, build the value from its elements. `zeros` of an array of
//! `Copy` structs zeroes every field.

use crate::builder::Builder;
use mir::{BinaryOperator, Constant, Local, Operand, Place, Projection, Rvalue, TerminatorKind};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Type, TypeKind};

impl<'db> Builder<'db> {
    /// `Array.zeros(shape)`, `Array.ones(shape)` and `Array.fill(shape, value)` into `place`:
    /// a new array of the call's type, then a loop nest that sets every element. `zeros` of
    /// numbers or `bool`s is a `ZeroedArray`, which costs no pass over its memory.
    pub(crate) fn new_array(
        &mut self,
        place: &Place,
        function: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let element = self.element(ty);
        let Some(&shape) = arguments.first() else {
            return;
        };
        let lengths = self.shape_lengths(shape);
        // The zero of every number type, and `False`, is all zero bytes.
        let plain = matches!(element.kind(self.db), TypeKind::Primitive(_))
            || self.is_number_parameter(element);
        if function == "zeros" && plain {
            return self.assign(place.clone(), Rvalue::ZeroedArray(ty, lengths), node);
        }
        let Some(value) = self.fill_value(function, element, arguments.get(1).copied(), node)
        else {
            return;
        };
        self.assign(place.clone(), Rvalue::NewArray(ty, lengths.clone()), node);
        self.loop_nest(&lengths, &mut Vec::new(), node, &mut |builder, indices| {
            let element = place.clone().project(Projection::Index(indices.to_vec()));
            builder.assign(element, Rvalue::Use(value.clone()), node);
        });
    }

    /// The lengths a shape argument gives, `n`, `(nx, ny)` or a tuple held in a value such as
    /// `a.shape`, each computed once.
    pub(crate) fn shape_lengths(&mut self, shape: NodeId) -> Vec<Operand<'db>> {
        let int = self.int_type();
        if self.tree.kind(shape) != SyntaxKind::Tuple
            && let TypeKind::Tuple(items) = self.ty(shape).kind(self.db)
        {
            let tuple = self.borrow(shape);
            return (0..)
                .zip(items)
                .map(|(position, &item)| {
                    let length = tuple.clone().project(Projection::Field(position));
                    let length = self.convert(Operand::Copy(length), item, int, shape);
                    Operand::Copy(Place::from(self.held(int, length, shape)))
                })
                .collect();
        }
        let entries: Vec<NodeId> = if self.tree.kind(shape) == SyntaxKind::Tuple {
            self.tree.children_with(shape, Role::Item).collect()
        } else {
            vec![shape]
        };
        entries
            .into_iter()
            .map(|entry| {
                let operand = self.operand_as(entry, int);
                Operand::Copy(Place::from(self.held(int, operand, entry)))
            })
            .collect()
    }

    /// `Vec3.zeros()`, `Vec3.ones()` and `Vec3.fill(value)` into `place`: a `Fixed` array
    /// built from its elements.
    pub(crate) fn new_fixed(
        &mut self,
        place: Place,
        function: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let ty = self.ty(node);
        let TypeKind::Fixed { element, shape } = ty.kind(self.db) else {
            return self.unsupported(node, "this call");
        };
        let (element, count) = (*element, shape.elements());
        let Some(value) = self.fill_value(function, element, arguments.first().copied(), node)
        else {
            return;
        };
        let Ok(count) = usize::try_from(count) else {
            return;
        };
        self.assign(place, Rvalue::Aggregate(ty, vec![value; count]), node);
    }

    /// The value every element of a new array takes: 0 for `zeros`, 1 for `ones`, the argument
    /// `value` for `fill`, as the element type.
    fn fill_value(
        &mut self,
        function: &str,
        element: Type<'db>,
        value: Option<NodeId>,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let number = match function {
            "zeros" => 0,
            "ones" => 1,
            "fill" => return Some(self.operand_as(value?, element)),
            _ => {
                self.unsupported(node, &format!("`{function}`"));
                return None;
            }
        };
        self.filled(element, number, node)
    }

    /// A value of type `ty` with every number in it `number`, 0 or 1: the number itself, or a
    /// `Fixed` array or a struct built from such values, so `Array.zeros(n, dtype=Particle)`
    /// zeroes every field. `None` after reporting a type with no such value: an enum, whose
    /// members are names rather than numbers, a generic struct, and `ones` of a struct.
    pub(crate) fn filled(
        &mut self,
        ty: Type<'db>,
        number: i64,
        node: NodeId,
    ) -> Option<Operand<'db>> {
        let parts = match ty.kind(self.db) {
            TypeKind::Primitive(_) => {
                return Some(Operand::Constant(self.number_constant(ty, number)));
            }
            // A `Number` or `Float` type parameter's zero or one, which monomorphization writes
            // at the instance's number type, so `Array.zeros(n, T)` builds in a generic function.
            TypeKind::Parameter { .. } if self.is_number_parameter(ty) => {
                return Some(Operand::Constant(self.number_constant(ty, number)));
            }
            &TypeKind::Fixed { element, ref shape } => {
                let count = usize::try_from(shape.elements()).ok()?;
                let value = self.filled(element, number, node)?;
                vec![value; count]
            }
            TypeKind::Struct(nominal) if number == 0 && nominal.arguments.is_empty() => {
                let item = Item::new(self.db, self.package, nominal.file, nominal.name);
                let Declaration::Struct { fields, .. } = &self.db.declaration(item).declaration
                else {
                    return None;
                };
                // A field that is a quantity is filled as its number (decision 0078).
                let types: Vec<Type<'db>> = fields
                    .iter()
                    .map(|field| self.instantiate(field.ty, &[], &[]))
                    .collect();
                let mut values = Vec::new();
                for field in types {
                    values.push(self.filled(field, number, node)?);
                }
                values
            }
            _ => {
                let function = if number == 0 { "zeros" } else { "ones" };
                self.unsupported(
                    node,
                    &format!("`{function}` of an array of `{}`", ty.display(self.db)),
                );
                return None;
            }
        };
        let local = self.temporary(ty, node);
        self.assign(Place::from(local), Rvalue::Aggregate(ty, parts), node);
        Some(Operand::Copy(Place::from(local)))
    }

    /// Runs `each` once for every index into an array with `lengths`, in row-major order, one
    /// loop per dimension with the last innermost, so memory is visited in order (decision
    /// 0008). `each` gets one index local per dimension. `counters` holds the indices of the
    /// loops already open.
    pub(crate) fn loop_nest(
        &mut self,
        lengths: &[Operand<'db>],
        counters: &mut Vec<Local>,
        node: NodeId,
        each: &mut dyn FnMut(&mut Self, &[Local]),
    ) {
        let Some(length) = lengths.get(counters.len()) else {
            return each(self, counters);
        };
        let int = self.int_type();
        let counter = self.temporary(int, node);
        self.assign(
            Place::from(counter),
            Rvalue::Use(Operand::Constant(Constant::integer(int, 0))),
            node,
        );
        let header = self.new_block();
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(header);
        let condition = self.temporary(self.boolean_type(), node);
        self.assign(
            Place::from(condition),
            Rvalue::Binary(
                BinaryOperator::Less,
                Operand::Copy(Place::from(counter)),
                length.clone(),
            ),
            node,
        );
        let (body, end) = (self.new_block(), self.new_block());
        self.terminate(
            TerminatorKind::Branch {
                condition: Operand::Copy(Place::from(condition)),
                then: body,
                otherwise: end,
            },
            node,
        );
        self.start(body);
        counters.push(counter);
        self.loop_nest(lengths, counters, node, each);
        counters.pop();
        self.assign(
            Place::from(counter),
            Rvalue::Binary(
                BinaryOperator::Add,
                Operand::Copy(Place::from(counter)),
                Operand::Constant(Constant::integer(int, 1)),
            ),
            node,
        );
        self.terminate(TerminatorKind::Goto(header), node);
        self.start(end);
    }
}
