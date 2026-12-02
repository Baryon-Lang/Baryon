//! Writing HDF5 files with the `h5by` module (decision 0052, amendments of 2026-11-14 and
//! 2026-11-21), with h5py's names: `h5by.File(path, "w")`, then `create_group`,
//! `create_dataset(name, data=values, chunks=..., shuffle=..., fletcher32=...)` and
//! `attrs[name] = value`.
//!
//! Every write goes through the `File` (the chief designer, 2026-11-26, card 74):
//! `f.create_group("runs")`, `f.create_dataset("runs/t", data=t)`, `f["runs"].create_dataset(
//! "t", data=t)` and `f["runs/t"].attrs["units"] = "K"`. A `Group` or a `Dataset` kept in a
//! variable is a copy of what the file held when it was read, so a write through one is a
//! compile error that shows the `f[...]` form. `create_group` and `create_dataset` give
//! nothing, where h5py gives the new object.
//!
//! A write is a call of a function of `<std>/h5by_writing.byn`, recorded where the program
//! wrote it, with the `File` passed `InOut`: `f["runs"].create_group("a")` is
//! `_group_create_group(f, "runs", "a")`. Writing an array's values, `create_dataset` or an
//! attribute set to an array, is a built-in call, `h5by.create_dataset` or `h5by.set_array`,
//! which lowering builds so the values go to the runtime without a copy. A change h5py refuses
//! raises h5py's `ValueError`, and a lookup of a group that is not there its `KeyError`.

use super::Body;
use super::calls::Arguments;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Float, Integer, Key, Primitive, Type, TypeKind};

/// The errors of a write through the file itself, in the runtime's order.
const WRITE_ERRORS: [&str; 2] = ["OSError", "ValueError"];

/// The errors of a write through `f[path]`, which also looks the object up.
const LOOKUP_ERRORS: [&str; 3] = ["OSError", "ValueError", "KeyError"];

/// The keyword arguments `create_dataset` takes so far.
const DATASET_KEYWORDS: [&str; 4] = ["data", "chunks", "shuffle", "fletcher32"];

impl<'db> Body<'db> {
    /// `value.create_group(...)` or `value.create_dataset(...)`, the call `node`, when `value`
    /// is a lookup in a `File`, `f[path]`, or a `Group` or a `Dataset` kept in a variable,
    /// which is reported. `None` for any other call, including one on a `File` itself, which
    /// [`Self::h5by_method`] types.
    pub(super) fn h5by_create(
        &mut self,
        node: NodeId,
        value: NodeId,
        method: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if method != "create_group" && method != "create_dataset" {
            return None;
        }
        match self.names_h5by(value)? {
            "lookup" => {}
            "File" => return None,
            class => return Some(self.kept_object_written(node, value, class, method, arguments)),
        }
        let (file, path) = self.file_lookup(value)?;
        let ty = self.expression(file, None);
        if !self.is_h5by(ty, "File") {
            self.untyped(arguments);
            return Some(self.through_the_file(node, method));
        }
        Some(self.h5by_write_call(node, (file, ty), Some(path), method, arguments))
    }

    /// `f.create_group(...)`, `f.create_dataset(...)` or, inside `<std>/h5by_writing.byn`,
    /// `f._change(line)`: the call `node` of `method` on the `File` `file` of type `ty`.
    /// `None` for any other method. A write needs `file` to be a name, because lowering reads
    /// the `File` more than once for one write, and a call there would make the file again.
    pub(super) fn h5by_file_write(
        &mut self,
        node: NodeId,
        (file, ty): (NodeId, Type<'db>),
        method: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        match method {
            "create_group" | "create_dataset" if self.tree.kind(file) != SyntaxKind::Name => {
                self.untyped(arguments);
                Some(self.through_the_file(node, method))
            }
            "create_group" | "create_dataset" => {
                Some(self.h5by_write_call(node, (file, ty), None, method, arguments))
            }
            "_change" => self.h5by_change(node, file, arguments),
            _ => None,
        }
    }

    /// The `File` and the path of the lookup `value`, `f[path]`, when `f` is a name.
    fn file_lookup(&self, value: NodeId) -> Option<(NodeId, NodeId)> {
        let file = self.tree.child(value, Role::Value)?;
        let path = self.tree.child(value, Role::Index)?;
        (self.tree.kind(value) == SyntaxKind::Subscript && self.tree.kind(file) == SyntaxKind::Name)
            .then_some((file, path))
    }

    /// `create_group` or `create_dataset`, the call `node` of `method` on the `File` `file`,
    /// or on its lookup `f[path]` when `path` is given.
    fn h5by_write_call(
        &mut self,
        node: NodeId,
        (file, ty): (NodeId, Type<'db>),
        path: Option<NodeId>,
        method: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        if method == "create_dataset" {
            return self.create_dataset(node, file, path, arguments);
        }
        let [name] = arguments.positional[..] else {
            self.untyped(arguments);
            return self.wrong_arguments(node, "`create_group` takes a name");
        };
        if !arguments.keywords.is_empty() {
            self.untyped(arguments);
            return self.wrong_arguments(node, "`create_group` takes a name");
        }
        let (function, positional) = match path {
            Some(path) => ("_group_create_group", vec![path, name]),
            None => ("_create_group", vec![name]),
        };
        let arguments = Arguments {
            positional,
            keywords: Vec::new(),
        };
        self.library_method(
            node,
            ("h5by_writing", "File", function),
            (file, ty),
            &arguments,
        )
    }

    /// `create_dataset(name, data=values, ...)`, the call `node` on the `File` `file`, or on
    /// `f[path]` when `path` is given: a built-in call, `h5by.create_dataset`, whose recorded
    /// arguments are the file, the path or `None`, the name, the values, then `chunks=`,
    /// `shuffle=` and `fletcher32=`, each `None` when left out.
    fn create_dataset(
        &mut self,
        node: NodeId,
        file: NodeId,
        path: Option<NodeId>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let mut given: [Option<NodeId>; 4] = [None; 4];
        let mut wrong = arguments.positional.len() != 1;
        for &(keyword, value) in &arguments.keywords {
            let text = self.tree.text(keyword, self.text);
            if text == "compression" {
                self.untyped(arguments);
                return self.lowerer.error(
                    keyword,
                    "`compression` is not written yet",
                    "not built yet",
                    Some("gzip datasets come later in roadmap row 3.14.6.2"),
                );
            }
            match DATASET_KEYWORDS.iter().position(|&known| known == text) {
                Some(position) => wrong |= given[position].replace(value).is_some(),
                None => wrong = true,
            }
        }
        let [data, chunks, shuffle, fletcher32] = given;
        let (Some(data), false) = (data, wrong) else {
            self.untyped(arguments);
            return self.wrong_arguments(
                node,
                "`create_dataset` takes a name, `data=`, and `chunks=`, `shuffle=` and \
                 `fletcher32=`",
            );
        };
        let text = Type::new(self.db, TypeKind::Str);
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        let name = arguments.positional[0];
        self.change(file);
        if let Some(path) = path {
            let found = self.expression(path, Some(text));
            self.expect(path, text, found, "a path is");
        }
        let found = self.expression(name, Some(text));
        self.expect(name, text, found, "a name is");
        self.numbers_array(data, "a dataset");
        if let Some(chunks) = chunks {
            self.chunks(chunks);
        }
        for flag in [shuffle, fletcher32].into_iter().flatten() {
            let found = self.expression(flag, Some(boolean));
            self.expect(flag, boolean, found, "a filter is");
        }
        let call = Call {
            callee: Callee::Builtin("h5by.create_dataset".to_owned()),
            type_arguments: Vec::new(),
            arguments: [
                Some(file),
                path,
                Some(name),
                Some(data),
                chunks,
                shuffle,
                fletcher32,
            ]
            .into_iter()
            .map(|node| node.map(Key))
            .collect(),
        };
        self.typed.calls.insert(Key(node), call);
        let nothing = Type::new(self.db, TypeKind::None);
        let errors: &[&str] = if path.is_some() {
            &LOOKUP_ERRORS
        } else {
            &WRITE_ERRORS
        };
        self.raises_library_errors(node, nothing, errors)
    }

    /// Checks `chunks=`, which lowering reads as written: `True` for h5py's guess, a length,
    /// or a tuple of lengths, each an integer literal.
    fn chunks(&mut self, chunks: NodeId) {
        let literal = |node: NodeId| self.tree.kind(node) == SyntaxKind::Integer;
        let fits = match self.tree.kind(chunks) {
            SyntaxKind::True | SyntaxKind::Integer => true,
            SyntaxKind::Tuple => self.tree.children_with(chunks, Role::Item).all(literal),
            _ => false,
        };
        self.expression(chunks, None);
        if !fits {
            self.lowerer.error(
                chunks,
                "`chunks=` is written as `True` or as lengths",
                "not lengths written out",
                Some("for example `chunks=(100, 10)` or `chunks=True` for h5py's guess"),
            );
        }
    }

    /// Checks `value` as an array of numbers that `what` is written from.
    fn numbers_array(&mut self, value: NodeId, what: &str) -> bool {
        let found = self.expression(value, None);
        let numbers = match found.kind(self.db) {
            TypeKind::Array { element, .. } => matches!(
                element.kind(self.db),
                TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_))
            ),
            TypeKind::Unknown => return false,
            _ => false,
        };
        if !numbers {
            let message = format!(
                "{what} is written from an array of numbers, found `{}`",
                self.show(found)
            );
            self.lowerer.error(
                value,
                &message,
                "not an array of numbers",
                Some("write an array of integers or floats, such as `Array[f64, 2]`"),
            );
        }
        numbers
    }

    /// `f._change(line)`, the call `node` inside `<std>/h5by_writing.byn` only: makes the
    /// change `line` to the file `file` and gives the lines that describe what it added, a
    /// `list[str]`, or fails with `OSError` or h5py's `ValueError`. `None` anywhere else.
    fn h5by_change(
        &mut self,
        node: NodeId,
        file: NodeId,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let library = database::modules(self.db, self.lowerer.package).library("h5by_writing");
        if library != Some(self.lowerer.file) {
            return None;
        }
        let &[line] = &arguments.positional[..] else {
            return Some(self.untyped(arguments));
        };
        let text = Type::new(self.db, TypeKind::Str);
        let found = self.expression(line, Some(text));
        self.expect(line, text, found, "a change is");
        let call = Call {
            callee: Callee::Builtin("h5by.change".to_owned()),
            type_arguments: Vec::new(),
            arguments: vec![Some(Key(file)), Some(Key(line))],
        };
        self.typed.calls.insert(Key(node), call);
        let lines = Type::new(self.db, TypeKind::List(text));
        Some(self.raises_library_errors(node, lines, &WRITE_ERRORS))
    }

    /// `owner.attrs[name] = value`, the assignment of `value` to the subscript `target`, when
    /// `owner` is a `File`, a lookup in one, or a `Group` or a `Dataset` kept in a variable,
    /// which is reported; returns whether it was. A `str`, an `int` or a `float` is set by a
    /// function of `<std>/h5by_writing.byn`, an array of numbers by the built-in call
    /// `h5by.set_array`.
    pub(super) fn h5by_store(&mut self, target: NodeId, value: NodeId) -> bool {
        if self.tree.kind(target) != SyntaxKind::Subscript {
            return false;
        }
        let (Some(attributes), Some(name)) = (
            self.tree.child(target, Role::Value),
            self.tree.child(target, Role::Index),
        ) else {
            return false;
        };
        let Some(owner) = self.attrs_owner(attributes) else {
            return false;
        };
        let (file, path) = match self.names_h5by(owner) {
            Some("File") => (owner, None),
            Some("lookup") => {
                let Some((file, path)) = self.file_lookup(owner) else {
                    self.expression(name, None);
                    self.expression(value, None);
                    self.through_the_file(target, "attrs");
                    return true;
                };
                (file, Some(path))
            }
            Some(class) => {
                let arguments = Arguments {
                    positional: vec![name, value],
                    keywords: Vec::new(),
                };
                self.kept_object_written(target, owner, class, "attrs", &arguments);
                return true;
            }
            None => return false,
        };
        let ty = self.expression(file, None);
        if !self.is_h5by(ty, "File") {
            self.expression(name, None);
            self.expression(value, None);
            self.through_the_file(target, "attrs");
            return true;
        }
        let found = self.expression(value, None);
        let kind = match found.kind(self.db) {
            TypeKind::Str => Some("str"),
            TypeKind::Primitive(Primitive::Integer(Integer::I64)) => Some("int"),
            TypeKind::Primitive(Primitive::Float(Float::F64)) => Some("float"),
            _ => None,
        };
        let ty = if let Some(kind) = kind {
            let function = match path {
                Some(_) => format!("_object_set_{kind}"),
                None => format!("_set_{kind}"),
            };
            let arguments = Arguments {
                positional: path.into_iter().chain([name, value]).collect(),
                keywords: Vec::new(),
            };
            let receiver = (file, ty);
            self.library_method(
                target,
                ("h5by_writing", "File", &function),
                receiver,
                &arguments,
            )
        } else {
            if !matches!(found.kind(self.db), TypeKind::Array { .. }) {
                let message = format!(
                    "an HDF5 attribute is written from a `str`, an `int`, a `float` or an \
                     array of numbers, found `{}`",
                    self.show(found)
                );
                self.lowerer
                    .error(value, &message, "not an attribute's type", None);
                return true;
            }
            if !self.numbers_array(value, "an attribute") {
                return true;
            }
            self.h5by_array_attribute(target, file, path, (name, value))
        };
        self.raised_value(target, ty, "writing an HDF5 attribute can fail with");
        true
    }

    /// `f.attrs[name] = values` or `f[path].attrs[name] = values` of an array of numbers, the
    /// assignment to `target`: the built-in call `h5by.set_array`, whose recorded arguments are
    /// the file, the path or `None`, the name and the values.
    fn h5by_array_attribute(
        &mut self,
        target: NodeId,
        file: NodeId,
        path: Option<NodeId>,
        (name, value): (NodeId, NodeId),
    ) -> Type<'db> {
        let text = Type::new(self.db, TypeKind::Str);
        self.change(file);
        if let Some(path) = path {
            let found = self.expression(path, Some(text));
            self.expect(path, text, found, "a path is");
        }
        let found = self.expression(name, Some(text));
        self.expect(name, text, found, "a name is");
        let call = Call {
            callee: Callee::Builtin("h5by.set_array".to_owned()),
            type_arguments: Vec::new(),
            arguments: vec![
                Some(Key(file)),
                path.map(Key),
                Some(Key(name)),
                Some(Key(value)),
            ],
        };
        self.typed.calls.insert(Key(target), call);
        let nothing = Type::new(self.db, TypeKind::None);
        let errors: &[&str] = if path.is_some() {
            &LOOKUP_ERRORS
        } else {
            &WRITE_ERRORS
        };
        self.raises_library_errors(target, nothing, errors)
    }

    /// The error for a write, `method` (`create_group`, `create_dataset` or `attrs`), through
    /// `value`, a `Group` or a `Dataset` kept in a variable, at `node`; the arguments are
    /// checked for their own errors.
    fn kept_object_written(
        &mut self,
        node: NodeId,
        value: NodeId,
        class: &str,
        method: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        self.expression(value, None);
        self.untyped(arguments);
        let name = self.tree.text(value, self.text).to_owned();
        let message = format!(
            "`{name}` is an HDF5 {} read from the file, which is not written through",
            class.to_lowercase()
        );
        let example = if method == "attrs" {
            "f[\"runs/t\"].attrs[\"units\"] = \"K\"".to_owned()
        } else {
            format!("f[\"runs\"].{method}(...)")
        };
        let help = format!("write through the file, as `{example}` (decision 0052)");
        self.lowerer
            .error(node, &message, "a copy of what was read", Some(&help))
    }

    /// The error for a write, `method`, through a lookup whose file is not a `File` held in a
    /// variable, at `node`.
    fn through_the_file(&mut self, node: NodeId, method: &str) -> Type<'db> {
        let help = if method == "attrs" {
            "for example `f[\"runs/t\"].attrs[\"units\"] = \"K\"` (decision 0052)".to_owned()
        } else {
            format!("for example `f[\"runs\"].{method}(...)` (decision 0052)")
        };
        self.lowerer.error(
            node,
            "an HDF5 file is written through the `File` a variable holds, one name deep",
            "not written through a file",
            Some(&help),
        )
    }

    /// The error for a write call `node` whose arguments are wrong, `message` saying which it
    /// takes.
    fn wrong_arguments(&mut self, node: NodeId, message: &str) -> Type<'db> {
        self.lowerer.error(
            node,
            message,
            "wrong arguments",
            Some("for example `f.create_dataset(\"t\", data=t, chunks=(100,))` (decision 0052)"),
        )
    }
}
