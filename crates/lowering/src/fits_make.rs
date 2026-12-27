//! The HDUs a program makes (roadmap 4.2.19.4): `fits.PrimaryHDU`, `fits.ImageHDU` and
//! `fits.BinTableHDU`, each a call of a function of `<std>/fits_made.byn`.
//!
//! - An image: `made_image(raw, shape, kind, primary, cards, given, name, version)`, where `raw` is
//!   the array's bytes ([`Builtin::ToBytes`]), which the HDU keeps, `shape` its lengths, `kind` the
//!   name of its element type, `cards` the header's, which count when `given`, and `version` a list
//!   of one or none. An HDU without data passes no bytes and no lengths. It cannot fail.
//! - A table: the columns go through `<std>/frame_fits_put.byn` as `fits.writeto` of a frame
//!   sends them (the `fits_table` module), `fits_table_file` makes a FITS file of them in
//!   memory, and `made_table(file, cards, given, name, version)` takes the HDU out of it. The
//!   first two can fail, with the constructor's error edge.
//!
//! Cost at run time: the data is copied, as a file stores it.

use crate::builder::Builder;
use mir::TerminatorKind;
use mir::{Argument, Builtin, Callee, Constant, ConstantValue, Operand, Place, Projection};
use syntax::NodeId;
use types::{Declaration, Float, Integer, Primitive, Type, TypeKind};

/// The arguments of an HDU after its data: its header, name and version.
pub(crate) type Named = (Option<NodeId>, Option<NodeId>, Option<NodeId>);

impl<'db> Builder<'db> {
    /// `fits.PrimaryHDU(data, header)` when `primary`, else `fits.ImageHDU(data, header, name,
    /// ver=version)`, the call `node`, into `place`.
    pub(crate) fn fits_image_hdu(
        &mut self,
        place: Place,
        (data, primary): (Option<NodeId>, bool),
        named: Named,
        node: NodeId,
    ) {
        let int = self.int_type();
        let bytes = self.fits_bytes_type();
        let (raw, shape, kind) = if let Some(data) = data {
            let ty = self.ty(data);
            let Some(kind) = element_name(self.element(ty).kind(self.db)) else {
                return self.unsupported(node, "a FITS image of these values");
            };
            let array = self.borrow(data);
            let raw = self.temporary(bytes, node);
            self.then(node, |next| TerminatorKind::Call {
                callee: Callee::Builtin(Builtin::ToBytes),
                arguments: vec![Argument::Borrow(array.clone())],
                destination: raw.into(),
                target: next,
                error: None,
            });
            let lengths = (0..self.rank(ty))
                .map(|dimension| self.length(&array, ty, dimension, node))
                .collect();
            (Some(Place::from(raw)), lengths, kind)
        } else {
            (None, Vec::new(), "u8")
        };
        let mut given = Vec::with_capacity(7);
        if raw.is_some() {
            given.push(Place::from(self.table_list(int, shape, node)));
            let kind = self.table_text_constant(kind);
            let text = Type::new(self.db, TypeKind::Str);
            given.push(Place::from(self.held(text, kind, node)));
        }
        let primary = self.fits_told(primary, node);
        given.push(primary);
        given.extend(self.fits_named(named, node));
        let function = if data.is_some() {
            "made_image"
        } else {
            "made_empty"
        };
        let Some(hdu) = self.fits_hdu_type() else {
            return self.unsupported(node, "a FITS HDU without the standard library");
        };
        let Some(item) = self.frame_function(function) else {
            return self.unsupported(node, "a FITS HDU without the standard library");
        };
        let made = self.temporary(hdu, node);
        let raw = raw.map(|raw| Argument::Owned(Operand::Move(raw)));
        self.then(node, |next| TerminatorKind::Call {
            callee: Callee::Function {
                item,
                type_arguments: Vec::new(),
            },
            arguments: raw
                .into_iter()
                .chain(given.into_iter().map(Argument::Borrow))
                .collect(),
            destination: made.into(),
            target: next,
            error: None,
        });
        self.assign(place, mir::Rvalue::Use(Operand::Move(made.into())), node);
    }

    /// `fits.GroupData(images, bitpix, pardata, parnames)`, the call `node`, into `place`: the
    /// image HDU of `images`, then the call `groups_made(hdu, bitpix, pardata, parnames)` of
    /// `<std>/fits_groups.byn`, which can fail. An argument left out is 0 or an empty list.
    pub(crate) fn fits_group_data(
        &mut self,
        place: Place,
        images: NodeId,
        (bitpix, pardata, parnames): Named,
        node: NodeId,
    ) {
        let (Some(hdu), Some(item)) = (
            self.fits_hdu_type(),
            self.library_item("fits_groups", "groups_made"),
        ) else {
            return self.unsupported(node, "`fits.GroupData` without the standard library");
        };
        let made = self.temporary(hdu, node);
        self.fits_image_hdu(made.into(), (Some(images), true), (None, None, None), node);
        self.drop_later(made);
        let int = self.int_type();
        let bitpix = match bitpix {
            Some(bitpix) => self.operand_as(bitpix, int),
            None => Operand::Constant(Constant::integer(int, 0)),
        };
        let bitpix = Place::from(self.held(int, bitpix, node));
        let float = self.float_type();
        let column = TypeKind::Array {
            element: float,
            rank: 1,
        };
        let column = Type::new(self.db, column);
        let text = Type::new(self.db, TypeKind::Str);
        let mut listed = |list: Option<NodeId>, element| match list {
            Some(list) => self.borrow(list),
            None => Place::from(self.table_list(element, Vec::new(), node)),
        };
        let given = [
            Place::from(made),
            bitpix,
            listed(pardata, column),
            listed(parnames, text),
        ];
        let callee = Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        let given = given.map(Argument::Borrow).into();
        self.raising_callee(callee, given, place, node);
    }

    /// `fits.BinTableHDU(frame, header, name, ver=version)`, the call `node`, into `place`.
    pub(crate) fn fits_table_hdu(
        &mut self,
        place: Place,
        frame: NodeId,
        named: Named,
        node: NodeId,
    ) {
        let Some(columns) = self.frame_columns(frame) else {
            return self.unsupported(node, "`fits.BinTableHDU` of a value that is not a frame");
        };
        let titles = self.fits_column_names(columns, node);
        let text = Type::new(self.db, TypeKind::Str);
        let units = Place::from(self.table_list(text, Vec::new(), node));
        let comments = Place::from(self.table_list(text, Vec::new(), node));
        let stored = self.borrow(frame);
        let named = self.fits_named(named, node);
        let Some((columns, rows)) = self.fits_columns_put((frame, stored), node) else {
            return;
        };
        let file = self.temporary(self.fits_bytes_type(), node);
        let given = [titles, units, columns, comments, rows].map(Argument::Borrow);
        if !self.csv_call("fits_table_file", given.into(), Place::from(file), node) {
            return;
        }
        self.drop_later(file);
        let given = [Place::from(file)].into_iter().chain(named);
        let given = given.collect();
        let Some(hdu) = self.fits_hdu_type() else {
            return self.unsupported(node, "a FITS HDU without the standard library");
        };
        if let Some(made) = self.frame_call("made_table", Vec::new(), given, hdu, node) {
            self.assign(place, mir::Rvalue::Use(Operand::Move(made.into())), node);
        }
    }

    /// The library's `fits.HDU`, the type `made_empty` gives; `None` without the library.
    pub(crate) fn fits_hdu_type(&self) -> Option<Type<'db>> {
        let item = self.frame_function("made_empty")?;
        match &self.db.declaration(item).declaration {
            Declaration::Function(signature) => Some(signature.returns),
            _ => None,
        }
    }

    /// The last four arguments of `made_image` and `made_table`: the header's cards, whether
    /// there is a header, the name, empty for none, and the version in a list, empty for none.
    fn fits_named(&mut self, (header, name, version): Named, node: NodeId) -> [Place; 4] {
        let text = Type::new(self.db, TypeKind::Str);
        let int = self.int_type();
        let cards = match header {
            Some(header) => self.borrow(header).project(Projection::Field(0)),
            None => Place::from(self.table_list(text, Vec::new(), node)),
        };
        let given = self.fits_told(header.is_some(), node);
        let name = if let Some(name) = name {
            self.borrow(name)
        } else {
            let empty = self.table_text_constant("");
            Place::from(self.held(text, empty, node))
        };
        let version = version.map(|version| self.operand_as(version, int));
        let version = self.table_list(int, version.into_iter().collect(), node);
        [cards, given, name, Place::from(version)]
    }

    /// The `bool` `value`, held in a temporary.
    pub(crate) fn fits_told(&mut self, value: bool, node: NodeId) -> Place {
        let ty = self.boolean_type();
        let value = Operand::Constant(Constant {
            ty,
            value: ConstantValue::Bool(value),
        });
        Place::from(self.held(ty, value, node))
    }

    /// `Array[u8, 1]`.
    pub(crate) fn fits_bytes_type(&self) -> Type<'db> {
        let byte = TypeKind::Primitive(Primitive::Integer(Integer::U8));
        let element = Type::new(self.db, byte);
        Type::new(self.db, TypeKind::Array { element, rank: 1 })
    }
}

/// The name of the element type `kind` as `<std>/fits_make.byn` takes it, `f32` for `f32`; `None`
/// for one that a FITS image does not hold.
fn element_name(kind: &TypeKind<'_>) -> Option<&'static str> {
    Some(match kind {
        TypeKind::Primitive(Primitive::Integer(integer)) => match integer {
            Integer::I8 => "i8",
            Integer::I16 => "i16",
            Integer::I32 => "i32",
            Integer::I64 => "i64",
            Integer::U8 => "u8",
            Integer::U16 => "u16",
            Integer::U32 => "u32",
            Integer::U64 => "u64",
        },
        TypeKind::Primitive(Primitive::Float(Float::F32)) => "f32",
        TypeKind::Primitive(Primitive::Float(Float::F64)) => "f64",
        _ => return None,
    })
}
