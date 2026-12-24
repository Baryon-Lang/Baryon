//! Text files (decision 0036, parts 3 and 4): `open`, the `File` methods,
//! `with open(...) as f:` and `for line in f:`, each a call of a [`Builtin::File`] that can fail
//! with `OSError`.
//!
//! - `open(path, mode)` passes the mode as its number: 0 `"r"`, 1 `"w"`, 2 `"a"`, 3 `"x"`, and 4
//!   for `"r"` with `newline=""`, which changes nothing in the others.
//! - `f.read()`, `f.write(text)` and the other methods borrow the file; `f.close()` moves it in,
//!   so it is not dropped again.
//! - `with value as f:` stores the file in `f`, lowers the body, and where the body falls
//!   through, closes it as `f.close()` does, so a failure to write it out is an `OSError` from
//!   the `with` statement. A body that leaves early by `return`, `break` or an error leaves `f`
//!   to be dropped, which also closes it.
//! - `for line in f:` calls `f.readline()` at the top of each pass and leaves at the empty
//!   string, the end of the file. The loop variable owns each line.
//!
//! Each call's error edge goes where any failing call's does (the `errors` module).

use crate::builder::Builder;
use crate::loops::Pass;
use crate::managers::WithEnd;
use mir::{
    Argument, ArrayFile, BinaryOperator, Builtin, Callee, Constant, ConstantValue, FileMethod,
    Operand, Place, Rvalue, StatementKind, TerminatorKind,
};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Integer, Item, Primitive, StandardType, Type, TypeKind};

/// The modes `open` takes and the number each passes, as the checker accepts them.
const MODES: [(&str, i128); 4] = [("r", 0), ("w", 1), ("a", 2), ("x", 3)];

impl<'db> Builder<'db> {
    /// `open(path)` or `open(path, mode)` into `place`, a new `File`; `arguments` are the path
    /// and the mode, if given, as the checker recorded them.
    pub(crate) fn open(&mut self, place: Place, arguments: &[NodeId], node: NodeId) {
        let (path, mode) = match *arguments {
            [path] => (path, None),
            [path, mode] => (path, Some(mode)),
            _ => return self.unsupported(node, "these arguments of `open`"),
        };
        let written = mode.map_or(Some("r"), |mode| {
            let text = self.text_of(mode);
            text.get(1..text.len().checked_sub(1)?)
        });
        let Some(&(_, number)) = MODES.iter().find(|&&(known, _)| Some(known) == written) else {
            return self.unsupported(node, "this mode of `open`");
        };
        let (_, keywords) = self.call_arguments(node);
        let as_written = keywords.iter().any(|&(name, value)| {
            name == "newline" && self.tree.kind(value) == SyntaxKind::StringLiteral
        });
        let number = if number == 0 && as_written { 4 } else { number };
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let path = self.path_argument(path);
        let mode = Argument::Owned(Operand::Constant(Constant::integer(int, number)));
        self.file_call(FileMethod::Open, vec![path, mode], place, node);
    }

    /// `file.method(arguments)` into `place`, where `arguments` starts with the file.
    pub(crate) fn file_method(
        &mut self,
        place: Place,
        method: &str,
        arguments: &[NodeId],
        node: NodeId,
    ) {
        let method = match (method, arguments) {
            ("read", [_]) => FileMethod::Read,
            ("readline", [_]) => FileMethod::ReadLine,
            ("readlines", [_]) => FileMethod::ReadLines,
            ("write", [_, _]) => FileMethod::Write,
            ("flush", [_]) => FileMethod::Flush,
            ("_share", [_]) => FileMethod::Share,
            ("close", [_]) => FileMethod::Close,
            _ => return self.unsupported(node, &format!("the `File` method `{method}`")),
        };
        // A file that is not a variable, as in `open(path).read()`, is computed into a
        // temporary that the statement's end drops, which closes it.
        // `close` takes the file as any moved value is taken, so a field of a narrowed
        // `T | None`, `ob.f.close()`, moves the whole value out and the other fields are
        // dropped (roadmap 1.9.1151): a move of the field alone left them unfreed.
        let file = if method == FileMethod::Close {
            Argument::Owned(self.operand(arguments[0]))
        } else {
            Argument::Borrow(self.borrow(arguments[0]))
        };
        let mut passed = vec![file];
        if let [_, text] = arguments {
            passed.push(self.path_argument(*text));
        }
        self.file_call(method, passed, place, node);
    }

    /// `with value as name:` and what is inside it, the items `rest` after it and the body of
    /// `statement`, the file closed on every way out of the body: where
    /// it falls through, and before `return`, `break`, `continue` or an error leaves it, as a
    /// context manager's `__exit__` is called (roadmap 1.9.369). A `NetCDF` `Dataset` is bound
    /// and left as it is, since its file is closed after each call.
    pub(crate) fn with_file(&mut self, statement: NodeId, item: NodeId, rest: &[NodeId]) {
        let (Some(value), Some(target)) = (
            self.tree.child(item, Role::Value),
            self.tree.child(item, Role::Target),
        ) else {
            return;
        };
        let Some(file) = self.target_variable(target) else {
            return self.unsupported(target, "this `with` target");
        };
        // A `NetCDF` `Dataset`, the other value `with` binds, has nothing to close.
        let is_file = matches!(
            self.ty(value).kind(self.db),
            TypeKind::Standard(StandardType::File)
        );
        self.enter();
        self.store(target, value);
        self.leave(statement);
        if !is_file {
            return self.with_items(statement, rest);
        }
        let file = self.held_part(file, self.ty(value));
        self.enter_with(WithEnd::close(file, statement));
        self.with_items(statement, rest);
        self.leave_with();
    }

    /// `for target in file: body`, or a comprehension's clause over a file. Each pass reads
    /// the next line into a temporary, as `file.readline()` does; an empty line is the end of
    /// the file and leaves the loop, and any other replaces the loop variable's value, which
    /// the variable owns, so the last line stays in it after the loop, as in Python. A read
    /// that fails takes the error edge the checker recorded at `statement`.
    ///
    /// Cost: one runtime call and one new `str` for each line, and no system call until the
    /// file's 64 KiB buffer runs out.
    pub(crate) fn file_loop(
        &mut self,
        statement: NodeId,
        target: NodeId,
        iterator: NodeId,
        pass: Pass<'_, 'db>,
    ) {
        if self.tree.kind(target) != SyntaxKind::Name {
            return self.unsupported(target, "this loop target over a file");
        }
        let Some((variable, wanted)) = self.target(target) else {
            return;
        };
        let file = self.borrow(iterator);
        let str = Type::new(self.db, TypeKind::Str);
        let (int, boolean) = (self.int_type(), self.boolean_type());
        let header = self.new_block();
        self.terminate(TerminatorKind::Goto(header), statement);
        self.start(header);
        let line = self.temporary(str, iterator);
        let read = vec![Argument::Borrow(file)];
        self.file_call(FileMethod::ReadLine, read, Place::from(line), statement);
        // Only the end of the file reads as the empty string: an empty line is `"\n"`.
        let order = self.temporary(int, iterator);
        let empty = Operand::Constant(Constant {
            ty: str,
            value: ConstantValue::Str(String::new()),
        });
        let compared = vec![Argument::Borrow(Place::from(line)), Argument::Owned(empty)];
        self.text_call(Place::from(order), Builtin::CompareStr, compared, iterator);
        let more = self.temporary(boolean, iterator);
        let zero = Operand::Constant(Constant::integer(int, 0));
        let order = Operand::Copy(Place::from(order));
        let differs = Rvalue::Binary(BinaryOperator::NotEqual, order, zero);
        self.assign(Place::from(more), differs, iterator);
        let (body, finished, end) = (self.new_block(), self.new_block(), self.new_block());
        self.branch(Operand::Copy(Place::from(more)), (body, finished), iterator);
        self.start(finished);
        self.push(StatementKind::Drop(Place::from(line)), iterator);
        self.terminate(TerminatorKind::Goto(end), statement);
        self.start(body);
        // A variable of a wider type, `line: str | None`, holds the line converted to it
        // (roadmap 1.9.390).
        let line = if wanted == str {
            line
        } else {
            let converted = self.temporary(wanted, target);
            let value = self.coerce(Operand::Move(Place::from(line)), str, wanted);
            self.assign(Place::from(converted), value, target);
            converted
        };
        self.replace(variable, Operand::Move(Place::from(line)), target);
        pass(self, header, end);
        self.start(end);
    }

    /// A `str` argument: a literal passed `Owned`, anything else borrowed.
    pub(crate) fn text_argument(&mut self, text: NodeId) -> Argument<'db> {
        if self.tree.kind(text) == SyntaxKind::StringLiteral {
            Argument::Owned(self.operand(text))
        } else {
            Argument::Borrow(self.borrow(text))
        }
    }

    /// A call of the file operation `method`, its result written into `place`, with the error
    /// edge for the errors the checker recorded at `node`.
    pub(crate) fn file_call(
        &mut self,
        method: FileMethod,
        arguments: Vec<Argument<'db>>,
        place: Place,
        node: NodeId,
    ) {
        self.raising_call(Builtin::File(method), arguments, place, node);
    }

    /// A call of the array file operation `method`, which gives a list of texts, and then into
    /// `place` the struct that holds that list as its first field, a `fits.Header`, a
    /// `netCDF4.Dataset` or an `h5by.File`, with `rest` as its other fields.
    ///
    /// The list is a temporary until the call has returned, and then the whole struct is
    /// written at once. Written straight into the field, it would never be freed where nothing
    /// binds the struct: a struct is dropped only once it has been written whole (roadmap
    /// 1.9.1290, Neon's issue #1828).
    pub(crate) fn wrapped_call(
        &mut self,
        method: ArrayFile,
        arguments: Vec<Argument<'db>>,
        rest: Vec<Operand<'db>>,
        place: Place,
        node: NodeId,
    ) {
        let text = Type::new(self.db, TypeKind::Str);
        let texts = Type::new(self.db, TypeKind::List(text));
        let texts = Place::from(self.temporary(texts, node));
        self.raising_call(Builtin::ArrayFile(method), arguments, texts.clone(), node);
        let mut fields = vec![Operand::Move(texts)];
        fields.extend(rest);
        let ty = self.ty(node);
        self.assign(place, Rvalue::Aggregate(ty, fields), node);
    }

    /// A call of `builtin`, its result written into `place`, with the error edge for the errors
    /// the checker recorded at `node`: none for a built-in that cannot fail.
    pub(crate) fn raising_call(
        &mut self,
        builtin: Builtin,
        arguments: Vec<Argument<'db>>,
        place: Place,
        node: NodeId,
    ) {
        self.raising_callee(Callee::Builtin(builtin), arguments, place, node);
    }

    /// A call of `callee`, a built-in or a function, its result written into `place`, with an
    /// error edge. A built-in raises the errors the checker recorded at `node`, as
    /// [`Self::raising_call`] says; a library function that lowering calls for the program raises
    /// those its own signature declares, in that order, and has no edge when it declares none.
    /// The checker must have recorded each of them at `node`, so that something handles it.
    pub(crate) fn raising_callee(
        &mut self,
        callee: Callee<'db>,
        arguments: Vec<Argument<'db>>,
        place: Place,
        node: NodeId,
    ) {
        let errors = match &callee {
            Callee::Function { item, .. } => self.declared_errors(*item),
            _ => self.typed.errors(node).to_vec(),
        };
        self.call_raising(callee, arguments, place, &errors, node);
    }

    /// A call of `callee` that raises `errors`, its result written into `place`, with an error edge
    /// unless there are none.
    pub(crate) fn call_raising(
        &mut self,
        callee: Callee<'db>,
        arguments: Vec<Argument<'db>>,
        place: Place,
        errors: &[Type<'db>],
        node: NodeId,
    ) {
        let edge = self.error_edge(errors, node);
        let next = self.new_block();
        self.terminate(
            TerminatorKind::Call {
                callee,
                arguments,
                destination: place,
                target: next,
                error: edge.clone(),
            },
            node,
        );
        if let Some(edge) = edge {
            self.dispatch(&edge, errors, node);
        }
        self.start(next);
    }

    /// The errors that the library function `item` declares, in its order.
    fn declared_errors(&self, item: Item<'db>) -> Vec<Type<'db>> {
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return Vec::new();
        };
        match signature.returns.kind(self.db) {
            TypeKind::Fallible { errors, .. } => errors.clone(),
            _ => Vec::new(),
        }
    }
}
