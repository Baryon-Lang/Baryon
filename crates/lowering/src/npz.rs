//! `NumPy`'s `.npz` archives (decision 0043): `Array.load(path)["x"]`, `Array.savez` and
//! `Array.savez_compressed`.
//!
//! `<std>/npz_files.byn` reads and writes the zip file. For a read its `_member` gives the bytes
//! of the `.npy` file inside, which the runtime turns into the array as it does a file on disk.
//! For a write each array's bytes ([`Builtin::ToBytes`]), its element type as `NumPy` names it
//! and its lengths go to `_add`, between `_start` and `_finish`.

use crate::builder::Builder;
use mir::{
    Argument, ArrayFile, Builtin, Callee, Constant, ConstantValue, Operand, Place, Rvalue,
    TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Complex, Float, Integer, Primitive, Type, TypeKind};

/// The library file these lines call.
const LIBRARY: &str = "npz_files";

impl<'db> Builder<'db> {
    /// `Array.load(path)[name]`, the subscript `node`, into `place`: the member's bytes, then the
    /// array they hold.
    pub(crate) fn npz_load(&mut self, place: Place, path: NodeId, name: NodeId, node: NodeId) {
        let Some(member) = self.library_item(LIBRARY, "_member") else {
            return self.unsupported(node, "reading a `.npz` file without the standard library");
        };
        let path = Argument::Borrow(self.borrow(path));
        let name = Argument::Borrow(self.borrow(name));
        let bytes = self.temporary(self.byte_array(), node);
        self.drop_later(bytes);
        let callee = Callee::Function {
            item: member,
            type_arguments: Vec::new(),
        };
        let given = vec![path.clone(), name.clone()];
        self.raising_callee(callee, given, Place::from(bytes), node);
        let given = vec![path, name, Argument::Borrow(Place::from(bytes))];
        self.raising_call(
            Builtin::ArrayFile(ArrayFile::LoadMember),
            given,
            place,
            node,
        );
    }

    /// `Array.savez(file, *arrays, **named)`, or `Array.savez_compressed` when `compressed`, the
    /// call `node`. Its arguments are computed in the order they are written, before anything
    /// is.
    pub(crate) fn array_savez(&mut self, place: Place, compressed: bool, node: NodeId) {
        let (Some(start), Some(add), Some(finish), Some(archive_type)) = (
            self.library_item(LIBRARY, "_start"),
            self.library_item(LIBRARY, "_add"),
            self.library_item(LIBRARY, "_finish"),
            self.library_class(LIBRARY, "_Archive"),
        ) else {
            return self.unsupported(node, "writing a `.npz` file without the standard library");
        };
        let mut path = None;
        let mut arrays = Vec::new();
        for (name, value, by_position) in self.savez_arguments(node) {
            let held = self.borrow(value);
            match name {
                Some(name) => arrays.push((by_position, name, value, held)),
                None => path = Some(held),
            }
        }
        let Some(path) = path else {
            return self.unsupported(node, "a `.npz` file without a path");
        };
        // `NumPy` writes the arrays given by keyword first.
        arrays.sort_by_key(|&(by_position, ..)| by_position);
        let archive = self.temporary(archive_type, node);
        self.drop_later(archive);
        let function = |item| Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        let flag = Constant {
            ty: Type::new(self.db, TypeKind::Primitive(Primitive::Bool)),
            value: ConstantValue::Bool(compressed),
        };
        let given = vec![Argument::Borrow(path), self.borrowed_constant(flag, node)];
        self.raising_callee(function(start), given, Place::from(archive), node);
        let nothing = Type::new(self.db, TypeKind::None);
        for (_, name, value, array) in arrays {
            let ty = self.ty(value);
            let Some(element) = numpy_name(self.element(ty).kind(self.db)) else {
                return self.unsupported(value, "a `.npz` file of these values");
            };
            let raw = self.temporary(self.byte_array(), node);
            self.then(node, |next| TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::ToBytes),
                arguments: vec![Argument::Borrow(array.clone())],
                destination: raw.into(),
                target: next,
                error: None,
            });
            let lengths: Vec<Operand<'db>> = (0..self.rank(ty))
                .map(|dimension| self.length(&array, ty, dimension, node))
                .collect();
            let shape_type = Type::new(self.db, TypeKind::List(self.int_type()));
            let shape = self.temporary(shape_type, node);
            self.drop_later(shape);
            self.assign(
                Place::from(shape),
                Rvalue::Aggregate(shape_type, lengths),
                node,
            );
            let given = vec![
                Argument::InOut(Place::from(archive)),
                self.borrowed_text(&name, node),
                self.borrowed_text(element, node),
                Argument::Borrow(Place::from(shape)),
                Argument::Owned(Operand::Move(Place::from(raw))),
            ];
            let added = self.temporary(nothing, node);
            self.raising_callee(function(add), given, Place::from(added), node);
        }
        let given = vec![Argument::InOut(Place::from(archive))];
        self.raising_callee(function(finish), given, place, node);
    }

    /// The arguments of the `savez` call `node` as they are written, each array with its name:
    /// its keyword, or `arr_0`, `arr_1` and so on for those given by position, and
    /// whether it is given by position. The file has no name.
    fn savez_arguments(&self, node: NodeId) -> Vec<(Option<String>, NodeId, bool)> {
        let items: Vec<NodeId> = self
            .tree
            .child(node, Role::Arguments)
            .into_iter()
            .flat_map(|list| self.tree.children_with(list, Role::Item))
            .collect();
        let mut positions = 0..;
        let mut arguments = Vec::with_capacity(items.len());
        for item in items {
            if self.tree.kind(item) == SyntaxKind::Keyword {
                if let (Some(name), Some(value)) = (
                    self.tree.child(item, Role::Name),
                    self.tree.child(item, Role::Value),
                ) {
                    let name = self.tree.text(name, self.text);
                    arguments.push(((name != "file").then(|| name.to_owned()), value, false));
                }
            } else {
                let name = match positions.next() {
                    Some(0) | None => None,
                    Some(position) => Some(format!("arr_{}", position - 1)),
                };
                arguments.push((name, item, true));
            }
        }
        arguments
    }

    /// The type of a file's bytes, `Array[u8, 1]`.
    fn byte_array(&self) -> Type<'db> {
        let element = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::U8)),
        );
        Type::new(self.db, TypeKind::Array { element, rank: 1 })
    }
}

/// The name `NumPy` gives an element of the type `kind` in the header of a `.npy` file, as the
/// backend spells it for `Array.save`: `<f8`, `|b1`, `<c16`. `None` for a type no such file
/// holds.
fn numpy_name(kind: &TypeKind<'_>) -> Option<&'static str> {
    let TypeKind::Primitive(primitive) = kind else {
        return None;
    };
    Some(match primitive {
        Primitive::Bool => "|b1",
        Primitive::Integer(integer) => match integer {
            Integer::I8 => "|i1",
            Integer::I16 => "<i2",
            Integer::I32 => "<i4",
            Integer::I64 => "<i8",
            Integer::U8 => "|u1",
            Integer::U16 => "<u2",
            Integer::U32 => "<u4",
            Integer::U64 => "<u8",
        },
        Primitive::Float(Float::F32) => "<f4",
        Primitive::Float(Float::F64) => "<f8",
        Primitive::Complex(Complex::C64) => "<c8",
        Primitive::Complex(Complex::C128) => "<c16",
    })
}
