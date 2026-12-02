//! Deflating a gzip dataset's chunks before the runtime stores them (decision 0052, roadmap
//! 3.14.6.2): `f.create_dataset(name, data=values, compression="gzip")`.
//!
//! The runtime stores a gzip dataset's chunks as it is handed them, and the chunks are deflated
//! by `<std>/zlib.byn`, so one more call goes between the line and the change: the array's
//! bytes ([`Builtin::ToBytes`]), its element type as `NumPy` names it and its lengths go to
//! `<std>/h5by_deflate.byn`'s `_deflated`, which gives back a `_Deflated`, the change's line
//! with the chunks' sizes and the deflated chunks. The change then passes those chunks where
//! a dataset's values go.

use crate::builder::Builder;
use mir::{
    Argument, Builtin, Callee, Constant, ConstantValue, Operand, Place, Rvalue, TerminatorKind,
};
use syntax::{NodeId, SyntaxKind};
use types::{Integer, Nominal, Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The `_Deflated` the library makes from the dataset line at `line` and the values
    /// `data`, deflated at `level`, raising the write's errors with `KeyError` among them when
    /// `in_group`, the write being `f[group].create_dataset(...)`. `None` after reporting what
    /// lowering cannot build.
    pub(crate) fn deflated(
        &mut self,
        line: Place,
        data: NodeId,
        (level, in_group): (i128, bool),
        node: NodeId,
    ) -> Option<Place> {
        let function = if in_group {
            "_deflated_in_group"
        } else {
            "_deflated"
        };
        let (Some(item), Some((file, class))) = (
            self.library_item("h5by_deflate", function),
            self.library_definition("h5by_deflate", SyntaxKind::ClassDefinition, "_Deflated"),
        ) else {
            self.unsupported(node, "writing an HDF5 file without the standard library");
            return None;
        };
        let ty = self.ty(data);
        let Some(element) = numpy_name(self.element(ty).kind(self.db)) else {
            self.unsupported(node, "a gzip dataset of these values");
            return None;
        };
        let array = self.borrow(data);
        let byte = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        );
        let bytes = Type::new(
            self.db,
            TypeKind::Array {
                element: byte,
                rank: 1,
            },
        );
        let raw = self.temporary(bytes, node);
        self.drop_later(raw);
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::ToBytes),
            arguments: vec![Argument::Borrow(array.clone())],
            destination: raw.into(),
            target: next,
            error: None,
        });
        let int = self.int_type();
        let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
            .map(|dimension| self.length(&array, ty, dimension, node))
            .collect();
        let shape_type = Type::new(self.db, TypeKind::List(int));
        let shape = self.temporary(shape_type, node);
        self.drop_later(shape);
        self.assign(
            Place::from(shape),
            Rvalue::Aggregate(shape_type, lengths),
            node,
        );
        let text = Type::new(self.db, TypeKind::Str);
        let element = Constant {
            ty: text,
            value: ConstantValue::Str(element.to_owned()),
        };
        let given = vec![
            Argument::Borrow(line),
            self.borrowed_constant(element, node),
            Argument::Borrow(Place::from(shape)),
            self.borrowed_constant(Constant::integer(int, level), node),
            Argument::Borrow(Place::from(raw)),
        ];
        let made = Type::new(
            self.db,
            TypeKind::Struct(Nominal {
                file,
                name: class,
                arguments: Vec::new(),
            }),
        );
        let deflated = self.temporary(made, node);
        self.drop_later(deflated);
        let callee = Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        self.raising_callee(callee, given, Place::from(deflated), node);
        Some(Place::from(deflated))
    }
}

/// The name `NumPy` gives an element of the type `kind`, little-endian, as the runtime's
/// change lines spell it: `<f8`, `<i4`, `<u1`. `None` for a type that is not a number.
fn numpy_name(kind: &TypeKind<'_>) -> Option<&'static str> {
    Some(match kind {
        TypeKind::Primitive(Primitive::Integer(integer)) => match integer {
            Integer::I8 => "<i1",
            Integer::I16 => "<i2",
            Integer::I32 => "<i4",
            Integer::I64 => "<i8",
            Integer::U8 => "<u1",
            Integer::U16 => "<u2",
            Integer::U32 => "<u4",
            Integer::U64 => "<u8",
        },
        TypeKind::Primitive(Primitive::Float(float)) => match float.bits() {
            32 => "<f4",
            _ => "<f8",
        },
        _ => return None,
    })
}
