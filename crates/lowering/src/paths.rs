//! Paths and directories (decision 0036, parts 1 and 7): `pathlib.Path` and the directory
//! functions of `os`, each a call of a [`Builtin::Path`].
//!
//! A `Path` is a struct of the standard library's own source that holds one `str`, the path's
//! text (decision 0038). So every operation here passes that field, or a `str` as it is, to the
//! runtime ([`Builder::path_argument`]), and a result that is a `Path` is the new text wrapped
//! in the struct:
//!
//! - `Path(text)`, `path / other` and `path.parent` make a new `Path`; `path.name`, `path.stem`
//!   and `path.suffix` a new `str`. None can fail.
//! - `path.exists()`, `path.is_file()` and `path.is_dir()` give a `bool` and cannot fail.
//! - `path.iterdir()`, `path.glob(pattern)`, `path.mkdir()` and `os.listdir`, `os.remove`, `os.rename`, `os.mkdir`, `os.makedirs`,
//!   `os.getcwd` and `os.path.getsize` can fail with `OSError`, so each call has an error edge
//!   (the `errors` module).
//! - `path.read_text()` and `path.write_text(text)` are `open`, a read or a write, and a close:
//!   the calls `with open(path) as f:` makes, so they need no built-in of their own.
//! - Where text is wanted, in `print`, in an f-string and in `str(path)`, a `Path` gives its
//!   text ([`Builder::text_place`]), as Python's `str(path)` does.

use crate::builder::Builder;
use mir::{Argument, Builtin, Constant, ConstantValue, FileMethod, Operand, PathMethod};
use mir::{Piece, Place, Projection, Rvalue};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{FormatSpec, StandardType, Type, TypeKind};

/// The path of the standard library's file that defines `Path`.
const PATHLIB: &str = "<std>/pathlib.byn";
/// The path of the standard library's file that defines `TableInfo`.
const TABLE_INFO: &str = "<std>/astrobaryon_table_info.byn";

impl<'db> Builder<'db> {
    /// Whether `ty` is `pathlib.Path`: the struct `Path` of the library's `pathlib` file.
    pub(crate) fn is_path(&self, ty: Type<'db>) -> bool {
        self.is_library_struct(ty, PATHLIB, "Path")
    }

    /// Whether `ty` is the struct `name` of the library's file `file`.
    fn is_library_struct(&self, ty: Type<'db>, file: &str, name: &str) -> bool {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return false;
        };
        let source = nominal.file.source(self.db);
        source.name() == file
            && self
                .db
                .parse(nominal.file)
                .tree()
                .text(nominal.name, source.text())
                == name
    }

    /// The place to read as text where `place`, holding a value of type `ty`, is printed or
    /// formatted: a `Path`'s text, the listing a `TableInfo` of `astrobaryon.table` holds (decision
    /// 0100), and any other value as it is. Both structs keep the text in their first field.
    pub(crate) fn text_place(&self, place: Place, ty: Type<'db>) -> Place {
        if self.is_path(ty) || self.is_library_struct(ty, TABLE_INFO, "TableInfo") {
            place.project(Projection::Field(0))
        } else {
            place
        }
    }

    /// A path argument, a `str` or a `Path`, as the text a [`Builtin::Path`] or `open` takes: a
    /// literal passed `Owned`, a `str` borrowed, and a `Path`'s text borrowed from it.
    pub(crate) fn path_argument(&mut self, path: NodeId) -> Argument<'db> {
        if self.tree.kind(path) == SyntaxKind::StringLiteral {
            return Argument::Owned(self.operand(path));
        }
        let ty = self.ty(path);
        let place = self.borrow(path);
        Argument::Borrow(self.text_place(place, ty))
    }

    /// Whether `node` is `path.name`, `path.stem`, `path.suffix` or `path.parent`: an attribute
    /// of a `Path`, which names no place, since each is computed.
    pub(crate) fn is_path_part(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Attribute
            && self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.is_path(self.ty(value)))
    }

    /// Whether `node` is `left / right` joining paths, which the checker gave the type `Path`.
    pub(crate) fn is_path_join(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::BinaryOperation
            && self.tree.node(node).operator() == Operator::Divide
            && self.is_path(self.ty(node))
    }

    /// `path.name`, `path.stem`, `path.suffix` or `path.parent` into `place`.
    pub(crate) fn path_part(&mut self, place: Place, node: NodeId) {
        let (Some(value), Some(attribute)) = (
            self.tree.child(node, Role::Value),
            self.tree.child(node, Role::Attribute),
        ) else {
            return;
        };
        let method = match self.text_of(attribute) {
            "name" => PathMethod::Name,
            "stem" => PathMethod::Stem,
            "suffix" => PathMethod::Suffix,
            "parent" => PathMethod::Parent,
            other => return self.unsupported(node, &format!("the `Path` attribute `{other}`")),
        };
        let arguments = vec![self.path_argument(value)];
        self.path_text(place, method, arguments, node);
    }

    /// `left / right`, where either is a `Path`, into `place`: the two texts joined.
    pub(crate) fn path_join(&mut self, place: Place, node: NodeId) {
        let (Some(left), Some(right)) = (
            self.tree.child(node, Role::Left),
            self.tree.child(node, Role::Right),
        ) else {
            return;
        };
        let arguments = vec![self.path_argument(left), self.path_argument(right)];
        self.path_text(place, PathMethod::Join, arguments, node);
    }

    /// `Path(text, more, ...)` into `place`: the text in the form `pathlib` keeps, with each of the
    /// others joined to it in turn; `.` for `Path()`.
    pub(crate) fn path_new(&mut self, place: Place, arguments: &[NodeId], node: NodeId) {
        let mut texts: Vec<_> = arguments
            .iter()
            .map(|&text| self.path_argument(text))
            .collect();
        let last = if texts.len() > 1 { texts.pop() } else { None };
        let mut texts = texts.into_iter();
        let first = texts.next().unwrap_or_else(|| self.text_constant("."));
        let Some(last) = last else {
            return self.path_text(place, PathMethod::New, vec![first], node);
        };
        let str = Type::new(self.db, TypeKind::Str);
        let mut whole = first;
        for text in texts {
            let joined = self.temporary(str, node);
            let both = vec![whole, text];
            let place = Place::from(joined);
            self.raising_call(Builtin::Path(PathMethod::Join), both, place.clone(), node);
            self.drop_later(joined);
            whole = Argument::Borrow(place);
        }
        self.path_text(place, PathMethod::Join, vec![whole, last], node);
    }

    /// `path.method(arguments)` into `place`, where `arguments` starts with the path.
    pub(crate) fn path_method(
        &mut self,
        place: Place,
        method: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let question = match (method, arguments) {
            ("exists", [_]) => PathMethod::Exists,
            ("is_file", [_]) => PathMethod::IsFile,
            ("is_dir", [_]) => PathMethod::IsDirectory,
            ("iterdir", [_]) => PathMethod::IterateDirectory,
            ("glob", [_, _]) => PathMethod::Glob,
            ("mkdir", [path]) => return self.path_mkdir(place, *path, node),
            ("copy", [path]) => return self.path_copy(place, *path, node),
            ("read_text", [path]) => return self.read_text(place, *path, node),
            ("write_text", [path, text]) => return self.write_text(place, *path, *text, node),
            _ => return self.unsupported(node, &format!("the `Path` method `{method}`")),
        };
        // The runtime writes the paths of `iterdir` and `glob` as a list of their texts, which is
        // how a `list[Path]` is laid out: a `Path` is its text and nothing more.
        let passed = arguments
            .iter()
            .map(|&argument| self.path_argument(argument))
            .collect();
        self.raising_call(Builtin::Path(question), passed, place, node);
    }

    /// `path.mkdir(parents=False, exist_ok=False)`, the call `node`, its `None` into `place`: the
    /// flags in the order they are written, each `False` when left out.
    fn path_mkdir(&mut self, place: Place, path: NodeId, node: NodeId) {
        let path = self.path_argument(path);
        let (mut parents, mut exist_ok) = (
            Argument::Owned(self.truth(false)),
            Argument::Owned(self.truth(false)),
        );
        for (name, value) in self.call_arguments(node).1 {
            let value = Argument::Owned(self.operand(value));
            if name == "parents" {
                parents = value;
            } else {
                exist_ok = value;
            }
        }
        let passed = vec![path, parents, exist_ok];
        self.raising_call(Builtin::Path(PathMethod::MakePath), passed, place, node);
    }

    /// `os.member(arguments)` for a directory function of `os`, or for `os.path.getsize`, whose
    /// member is `path.getsize`, into `place`. Returns whether
    /// `member` with these arguments is one.
    pub(crate) fn directory_call(
        &mut self,
        place: &Place,
        member: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) -> bool {
        let method = match (member, arguments.len()) {
            ("listdir", 0 | 1) => PathMethod::ListDirectory,
            ("_entries", 1) => PathMethod::ListEntries,
            ("remove", 1) => PathMethod::Remove,
            ("rename", 2) => PathMethod::Rename,
            ("mkdir", 1) => PathMethod::MakeDirectory,
            ("makedirs", 1 | 2) => PathMethod::MakeDirectories,
            ("rmdir", 1) => PathMethod::RemoveDirectory,
            ("_remove_tree", 1) => PathMethod::RemoveTree,
            ("_copy", 3) => PathMethod::Copy,
            ("getcwd", 0) => PathMethod::CurrentDirectory,
            ("path.getsize", 1) | ("_fact", 2) => PathMethod::FileFact,
            _ => return false,
        };
        let passed = match (method, arguments) {
            // `os.listdir()` lists the current directory.
            (PathMethod::ListDirectory, []) => vec![self.text_constant(".")],
            (PathMethod::MakeDirectories, [path]) => {
                vec![
                    self.path_argument(*path),
                    Argument::Owned(self.truth(false)),
                ]
            }
            (PathMethod::MakeDirectories, [path, exist_ok]) => {
                let path = self.path_argument(*path);
                vec![path, Argument::Owned(self.operand(*exist_ok))]
            }
            // `os.path.getsize` is the first of the facts.
            (PathMethod::FileFact, [path, rest @ ..]) => {
                let path = self.path_argument(*path);
                let int = self.int_type();
                let what = match rest.first() {
                    Some(&what) => self.operand(what),
                    None => Operand::Constant(Constant::integer(int, 0)),
                };
                vec![path, Argument::Owned(what)]
            }
            (PathMethod::Copy, [source, destination, what]) => {
                let source = self.path_argument(*source);
                let destination = self.path_argument(*destination);
                vec![source, destination, Argument::Owned(self.operand(*what))]
            }
            _ => arguments
                .iter()
                .map(|&path| self.path_argument(path))
                .collect(),
        };
        self.raising_call(Builtin::Path(method), passed, place.clone(), node);
        true
    }

    /// The call of the path method `method`, which gives text, with `arguments`, its result
    /// written into `place`: as it is when `place` holds a `str`, and wrapped in the struct
    /// when it holds a `Path`.
    fn path_text(
        &mut self,
        place: Place,
        method: PathMethod,
        arguments: Vec<Argument<'db>>,
        node: NodeId,
    ) {
        let ty = self.ty(node);
        if !self.is_path(ty) {
            return self.raising_call(Builtin::Path(method), arguments, place, node);
        }
        let str = Type::new(self.db, TypeKind::Str);
        let text = self.temporary(str, node);
        self.raising_call(Builtin::Path(method), arguments, Place::from(text), node);
        let wrapped = Rvalue::Aggregate(ty, vec![Operand::Move(Place::from(text))]);
        self.assign(place, wrapped, node);
    }

    /// `path.copy()` into `place`: a new `Path` around a copy of the text.
    fn path_copy(&mut self, place: Place, path: NodeId, node: NodeId) {
        let ty = self.ty(path);
        let borrowed = self.borrow(path);
        let copy = self.copy_of_path(borrowed, ty, node);
        self.assign(place, Rvalue::Use(copy), node);
    }

    /// A copy of the `Path` at `from`, whose type is `ty`: a new one around a copy of the text.
    pub(crate) fn copy_of_path(
        &mut self,
        from: Place,
        ty: Type<'db>,
        node: NodeId,
    ) -> Operand<'db> {
        let piece = Piece::Value(self.text_place(from, ty), FormatSpec::default());
        let text = self.temporary(Type::new(self.db, TypeKind::Str), node);
        self.assign(Place::from(text), Rvalue::Format(vec![piece]), node);
        let copy = self.temporary(ty, node);
        let wrapped = Rvalue::Aggregate(ty, vec![Operand::Move(Place::from(text))]);
        self.assign(Place::from(copy), wrapped, node);
        Operand::Move(Place::from(copy))
    }

    /// `path.read_text()` into `place`: the file opened to read, read to its end, and closed
    /// when the temporary that holds it is dropped, which cannot fail for a file only read.
    fn read_text(&mut self, place: Place, path: NodeId, node: NodeId) {
        let file = self.open_path(path, 0, node);
        let arguments = vec![Argument::Borrow(Place::from(file))];
        self.raising_call(Builtin::File(FileMethod::Read), arguments, place, node);
    }

    /// `path.write_text(text)` into `place`, the number of characters written: the file opened
    /// to write, written, and closed by a call, so a failure to write it out is an `OSError`
    /// here, as it is from `with open(path, "w") as f:`.
    fn write_text(&mut self, place: Place, path: NodeId, text: NodeId, node: NodeId) {
        let file = self.open_path(path, 1, node);
        let text = self.path_argument(text);
        let arguments = vec![Argument::Borrow(Place::from(file)), text];
        self.raising_call(Builtin::File(FileMethod::Write), arguments, place, node);
        let nothing = Type::new(self.db, TypeKind::None);
        let closed = self.temporary(nothing, node);
        let arguments = vec![Argument::Owned(Operand::Move(Place::from(file)))];
        let close = Builtin::File(FileMethod::Close);
        self.raising_call(close, arguments, Place::from(closed), node);
    }

    /// Opens the file at `path` in the mode numbered `mode`, as `open` numbers them, into a
    /// temporary `File` that the end of the statement drops unless a close moves it first.
    fn open_path(&mut self, path: NodeId, mode: i128, node: NodeId) -> mir::Local {
        let file_type = Type::new(self.db, TypeKind::Standard(StandardType::File));
        let file = self.temporary(file_type, node);
        self.drop_later(file);
        let mode = Operand::Constant(Constant::integer(self.int_type(), mode));
        let arguments = vec![self.path_argument(path), Argument::Owned(mode)];
        let open = Builtin::File(FileMethod::Open);
        self.raising_call(open, arguments, Place::from(file), node);
        file
    }

    /// The `str` constant `text`, passed `Owned`.
    pub(crate) fn text_constant(&self, text: &str) -> Argument<'db> {
        Argument::Owned(Operand::Constant(Constant {
            ty: Type::new(self.db, TypeKind::Str),
            value: ConstantValue::Str(text.to_owned()),
        }))
    }
}
