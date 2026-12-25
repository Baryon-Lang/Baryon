//! pandas's work on a whole column of text (roadmap 3.13.39): `names.str.lower()` and the other
//! methods of `names.str`, and `values.replace(old, new)`.
//!
//! Each is one call of a function of the standard library's `<std>/text_columns.byn` (decision
//! 0038). An array that may hold `None` gives the function its values, and the result gets the
//! array's validity bitmap, so a `None` stays where it is. `get`, which finds nothing in an
//! element that is too short, makes a bitmap of its own, joined with the array's.

use crate::builder::Builder;
use crate::optional_arrays::{VALIDITY, VALUES};
use mir::{Local, Operand, Place, Projection, Rvalue};
use syntax::NodeId;
use types::{Type, TypeKind};

impl<'db> Builder<'db> {
    /// `array.str.method(rest)`, the call `node`, into `place`, with `method` the name the checker
    /// recorded, which says which arguments there are too.
    pub(crate) fn text_column(
        &mut self,
        place: Place,
        method: &str,
        (array, rest): (NodeId, &[NodeId]),
        node: NodeId,
    ) {
        let Some((column, bits)) = self.column_parts(array) else {
            return self.unsupported(node, "this method of an array of text");
        };
        let mut arguments = vec![column];
        for &argument in rest {
            let given = if matches!(self.ty(argument).kind(self.db), TypeKind::Str) {
                self.borrow(argument)
            } else {
                let int = self.int_type();
                let given = self.operand_as(argument, int);
                Place::from(self.held(int, given, node))
            };
            arguments.push(given);
        }
        let found = if matches!(method, "get" | "word" | "piece") {
            let function = format!("each_{method}_bits");
            let bitmap = self.bitmap_type();
            let found = self.frame_call(&function, Vec::new(), arguments.clone(), bitmap, node);
            let Some(found) = found else {
                return;
            };
            Some(found)
        } else {
            None
        };
        let element = self.elements_of(node);
        let function = format!("each_{method}");
        self.with_gaps(
            place,
            (&function, Vec::new()),
            arguments,
            (element, bits, found),
            node,
        );
    }

    /// `array.replace(changes)` or `array.replace(old, new)`, the call `node` with the arguments
    /// `rest`, into `place`.
    pub(crate) fn array_replace(
        &mut self,
        place: Place,
        (array, rest): (NodeId, &[NodeId]),
        node: NodeId,
    ) {
        let Some((column, bits)) = self.column_parts(array) else {
            return self.unsupported(node, "this `replace`");
        };
        let element = self.elements_of(node);
        let mut arguments = vec![column];
        let call = match (element.kind(self.db), rest) {
            (TypeKind::Str, &[changes]) => {
                arguments.push(self.borrow(changes));
                ("each_exchanged", Vec::new())
            }
            (TypeKind::Str, &[old, new]) => {
                arguments.extend([self.borrow(old), self.borrow(new)]);
                ("each_changed", Vec::new())
            }
            (_, &[old, new]) => {
                for value in [old, new] {
                    let value = self.operand_as(value, element);
                    arguments.push(Place::from(self.held(element, value, node)));
                }
                ("each_number_changed", vec![element])
            }
            _ => return self.unsupported(node, "this `replace`"),
        };
        self.with_gaps(place, call, arguments, (element, bits, None), node);
    }

    /// The place of the values of the array `array` and, when it may hold `None`, that of its
    /// validity bitmap. The array is borrowed.
    pub(crate) fn column_parts(&mut self, array: NodeId) -> Option<(Place, Option<Place>)> {
        self.typed.expression(array)?;
        let source = self.borrow(array);
        if self.optional_array_element(array).is_none() {
            return Some((source, None));
        }
        let values = source.clone().project(Projection::Field(VALUES));
        Some((values, Some(source.project(Projection::Field(VALIDITY)))))
    }

    /// The type of the elements that are there of the array the call `node` gives.
    pub(crate) fn elements_of(&self, node: NodeId) -> Type<'db> {
        if let Some(element) = self.optional_array_element(node) {
            element
        } else if self.is_text_array(node) {
            Type::new(self.db, TypeKind::Str)
        } else {
            self.element(self.ty(node))
        }
    }

    /// The library function `call`, with its type arguments, of `arguments`, whose result is an
    /// array of `element`s, into `place`. With `bits`, the bitmap of the array read, or `found`, a
    /// new one of the call's own, the result may hold `None`: where either has a 0.
    fn with_gaps(
        &mut self,
        place: Place,
        (function, type_arguments): (&str, Vec<Type<'db>>),
        arguments: Vec<Place>,
        (element, bits, found): (Type<'db>, Option<Place>, Option<Local>),
        node: NodeId,
    ) {
        let returns = self.values_type(element);
        let made = self.frame_call(function, type_arguments, arguments, returns, node);
        let Some(made) = made else {
            return;
        };
        let bitmap = self.bitmap_type();
        let there = match (bits, found) {
            (None, None) => {
                let made = Operand::Move(Place::from(made));
                return self.assign(place, Rvalue::Use(made), node);
            }
            (None, Some(found)) => found,
            (Some(bits), None) => {
                let copy = self.column_copy(bits, bitmap, node);
                self.held(bitmap, copy, node)
            }
            (Some(bits), Some(found)) => {
                self.drop_later(found);
                let arguments = vec![bits, Place::from(found)];
                let both = self.frame_call("both_bits", Vec::new(), arguments, bitmap, node);
                let Some(both) = both else {
                    return;
                };
                both
            }
        };
        let whole = self.with_bits(element, made, there, node);
        self.assign(place, Rvalue::Use(whole), node);
    }
}
