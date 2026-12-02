//! Writing HDF5 files with the `h5by` module (decision 0052, amendments of 2026-11-14 and
//! 2026-11-21): the built-in calls the checker records for a `File` opened to write.
//!
//! - `h5by.File(path, "w")` is two calls: the runtime makes the file and its writer
//!   ([`ArrayFile::Hdf5Create`]), and `<std>/h5by_writing.byn`'s `_created` wraps the writer,
//!   moved, in the `File`.
//! - `file._change(line)`, which only that file's functions make, passes the `File`'s writer,
//!   its field 1, and the line to the runtime ([`ArrayFile::Hdf5Change`]).
//! - `f.create_dataset(name, data=values, ...)` and `f[path].attrs[name] = values` of an array
//!   are three calls each, so the values go to the runtime as the program holds them: the
//!   library makes the change's line, the runtime makes the change with the values, and the
//!   library's `_record` keeps the lines that describe what it added.
//!
//! Each call that can fail raises through the errors the checker recorded where the program
//! wrote the write, so every library function lowering calls for it raises the same errors, in
//! the same order, or none.

use crate::builder::Builder;
use mir::{
    Argument, ArrayFile, Builtin, Callee, Constant, ConstantValue, Operand, Place, Projection,
    Rvalue, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, StandardType, Type, TypeKind};

/// The position of a `File`'s `_writer` field in `<std>/h5by.byn`.
const WRITER: u32 = 1;

impl<'db> Builder<'db> {
    /// The type of a `File`'s `_writer` field: `_Writer | None`.
    pub(crate) fn optional_writer(&self) -> Type<'db> {
        let writer = Type::new(self.db, TypeKind::Standard(StandardType::Hdf5Writer));
        Type::new(self.db, TypeKind::Optional(writer))
    }

    /// `h5by.File(path, "w")`, the call `node`, into `place`.
    pub(crate) fn h5by_create(&mut self, place: Place, path: NodeId, node: NodeId) {
        let Some(created) = self.library_item("h5by_writing", "_created") else {
            return self.unsupported(node, "writing an HDF5 file without the standard library");
        };
        let writer = Type::new(self.db, TypeKind::Standard(StandardType::Hdf5Writer));
        let writer = self.temporary(writer, node);
        let given = vec![self.text_argument(path)];
        let create = Builtin::ArrayFile(ArrayFile::Hdf5Create);
        self.raising_call(create, given, Place::from(writer), node);
        let given = vec![
            Argument::Borrow(self.borrow(path)),
            Argument::Owned(Operand::Move(Place::from(writer))),
        ];
        self.plain_call(created, given, place, node);
    }

    /// `file._change(line)`, the call `node` inside `<std>/h5by_writing.byn`, into `place`: the
    /// lines that describe what the change added.
    pub(crate) fn h5by_change(&mut self, place: Place, file: NodeId, line: NodeId, node: NodeId) {
        let writer = self.borrow(file).project(Projection::Field(WRITER));
        let given = vec![Argument::Borrow(writer), self.text_argument(line)];
        let change = Builtin::ArrayFile(ArrayFile::Hdf5Change);
        self.raising_call(change, given, place, node);
    }

    /// `f.create_dataset(name, data=values, ...)` or `f[group].create_dataset(...)`, the call
    /// `node` with the arguments the checker recorded: the file, the group's path or `None`,
    /// the name, the values, then `chunks=`, `shuffle=`, `fletcher32=`, `compression=` and
    /// `compression_opts=`, each `None` when the program left it out.
    pub(crate) fn h5by_create_dataset(
        &mut self,
        place: Place,
        arguments: &[Option<NodeId>],
        node: NodeId,
    ) {
        let &[
            Some(file),
            group,
            Some(name),
            Some(data),
            chunks,
            shuffle,
            fletcher32,
            compression,
            level,
        ] = arguments
        else {
            return self.unsupported(node, "these arguments of `create_dataset`");
        };
        let function = if group.is_some() {
            "_group_dataset_line"
        } else {
            "_dataset_line"
        };
        let chunks = self.chunk_text(chunks);
        let text = Type::new(self.db, TypeKind::Str);
        let mut given = Vec::new();
        if let Some(group) = group {
            given.push(Argument::Borrow(self.borrow(file)));
            given.push(Argument::Borrow(self.borrow(group)));
        }
        given.push(Argument::Borrow(self.borrow(name)));
        let chunks = Constant {
            ty: text,
            value: ConstantValue::Str(chunks),
        };
        given.push(self.borrowed_constant(chunks, node));
        given.push(self.flag(shuffle, node));
        given.push(self.flag(fletcher32, node));
        // h5py's gzip level: `compression=6`, else `compression_opts=`, else its default, 4.
        let level = compression.map(|compression| {
            [Some(compression), level]
                .into_iter()
                .flatten()
                .find_map(|node| self.tree.text(node, self.text).parse::<i128>().ok())
                .unwrap_or(4)
        });
        self.h5by_write(
            (function, given, group.is_some()),
            (file, data, level),
            place,
            node,
        );
    }

    /// `f.attrs[name] = values` or `f[owner].attrs[name] = values` of an array of numbers, the
    /// assignment `node`.
    pub(crate) fn h5by_set_array(
        &mut self,
        place: Place,
        (file, owner, name): (NodeId, Option<NodeId>, NodeId),
        data: NodeId,
        node: NodeId,
    ) {
        let function = if owner.is_some() {
            "_object_array_line"
        } else {
            "_array_line"
        };
        let mut given = Vec::new();
        if let Some(owner) = owner {
            given.push(Argument::Borrow(self.borrow(file)));
            given.push(Argument::Borrow(self.borrow(owner)));
        }
        given.push(Argument::Borrow(self.borrow(name)));
        self.h5by_write(
            (function, given, owner.is_some()),
            (file, data, None),
            place,
            node,
        );
    }

    /// The three calls of a write of the values `data` to `file`: the library's `function`
    /// with `given` makes the line, raising the write's errors when `raising`, else none; the
    /// runtime makes the change; and `_record` keeps what it added. A dataset deflated at
    /// `level` takes one more call between the first two, which deflates its chunks
    /// ([`Self::deflated`]). `place`, of type `None`, is the write's result.
    fn h5by_write(
        &mut self,
        (function, given, raising): (&str, Vec<Argument<'db>>, bool),
        (file, data, level): (NodeId, NodeId, Option<i128>),
        place: Place,
        node: NodeId,
    ) {
        let (Some(line_function), Some(record)) = (
            self.library_item("h5by_writing", function),
            self.library_item("h5by_writing", "_record"),
        ) else {
            return self.unsupported(node, "writing an HDF5 file without the standard library");
        };
        let text = Type::new(self.db, TypeKind::Str);
        let line = self.temporary(text, node);
        self.drop_later(line);
        if raising {
            let callee = Callee::Function {
                item: line_function,
                type_arguments: Vec::new(),
            };
            self.raising_callee(callee, given, Place::from(line), node);
        } else {
            self.plain_call(line_function, given, Place::from(line), node);
        }
        let lines = Type::new(self.db, TypeKind::List(text));
        let added = self.temporary(lines, node);
        self.drop_later(added);
        let (line, values) = match level {
            Some(level) => match self.deflated(Place::from(line), data, (level, raising), node) {
                Some(deflated) => (
                    deflated.clone().project(Projection::Field(0)),
                    deflated.project(Projection::Field(1)),
                ),
                None => return,
            },
            None => (Place::from(line), self.borrow(data)),
        };
        let writer = self.borrow(file).project(Projection::Field(WRITER));
        let given = vec![
            Argument::Borrow(writer),
            Argument::Borrow(line),
            Argument::Borrow(values),
        ];
        let change = Builtin::ArrayFile(ArrayFile::Hdf5Change);
        self.raising_call(change, given, Place::from(added), node);
        let given = vec![
            Argument::InOut(self.borrow(file)),
            Argument::Borrow(Place::from(added)),
        ];
        self.plain_call(record, given, place, node);
    }

    /// A call of the library function `item` that cannot fail, its result written into
    /// `place`.
    fn plain_call(
        &mut self,
        item: types::Item<'db>,
        arguments: Vec<Argument<'db>>,
        place: Place,
        node: NodeId,
    ) {
        let next = self.new_block();
        let callee = Callee::Function {
            item,
            type_arguments: Vec::new(),
        };
        self.terminate(
            TerminatorKind::Call {
                callee,
                arguments,
                destination: place,
                target: next,
                error: None,
            },
            node,
        );
        self.start(next);
    }

    /// `chunks=` as the library's `_dataset_line` takes it: empty when left out, `True` for
    /// h5py's guess, else the chunk's lengths, literals the checker allowed, separated by
    /// commas.
    fn chunk_text(&self, chunks: Option<NodeId>) -> String {
        let Some(chunks) = chunks else {
            return String::new();
        };
        match self.tree.kind(chunks) {
            SyntaxKind::True => "True".to_owned(),
            SyntaxKind::Tuple => self
                .tree
                .children_with(chunks, Role::Item)
                .map(|item| self.tree.text(item, self.text).replace('_', ""))
                .collect::<Vec<_>>()
                .join(","),
            _ => self.tree.text(chunks, self.text).replace('_', ""),
        }
    }

    /// A `bool` keyword, `False` when the program left it out, borrowed as the library's
    /// parameter takes it.
    fn flag(&mut self, value: Option<NodeId>, node: NodeId) -> Argument<'db> {
        match value {
            Some(value) => Argument::Borrow(self.borrow(value)),
            None => self.borrowed_constant(
                Constant {
                    ty: Type::new(self.db, TypeKind::Primitive(Primitive::Bool)),
                    value: ConstantValue::Bool(false),
                },
                node,
            ),
        }
    }

    /// `constant` in a temporary, borrowed: a library function's parameter without `Owned`
    /// takes its argument by address, as a call the program wrote passes it.
    pub(crate) fn borrowed_constant(
        &mut self,
        constant: Constant<'db>,
        node: NodeId,
    ) -> Argument<'db> {
        let held = self.temporary(constant.ty, node);
        self.assign(
            Place::from(held),
            Rvalue::Use(Operand::Constant(constant)),
            node,
        );
        self.drop_later(held);
        Argument::Borrow(Place::from(held))
    }
}
