//! `NumPy`'s `.npz` archives (decision 0043): `Array.load(path)["x"]`, `Array.savez(path, x=x)`
//! and `Array.savez_compressed(path, x=x)`, with `NumPy`'s names and argument order.
//!
//! The type of an archive's array comes from the context, as a `.npy` file's does. An archive
//! has no type of its own yet, so `Array.load(path)` is an array unless a text subscript follows
//! it, and an archive's path with no subscript is an error that shows the subscript.

use super::Body;
use super::calls::Arguments;
use database::Definition;
use std::path::Path;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// `Array.load(path)[name]` with a text `name`, the subscript `node`: the array `name` of
    /// the archive at `path`, which can fail with `OSError` or `KeyError`. `None` for a
    /// subscript of anything else, and for one that is not text.
    pub(super) fn npz_item(
        &mut self,
        node: NodeId,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let value = self.tree.child(node, Role::Value)?;
        let index = self.tree.child(node, Role::Index)?;
        let arguments = self.array_load_arguments(value)?;
        if matches!(
            self.tree.kind(index),
            SyntaxKind::Slice | SyntaxKind::Tuple | SyntaxKind::Ellipsis
        ) {
            return None;
        }
        let path = self.npy_arguments(value, &arguments, &["file"], "Array.load");
        let str = Type::new(self.db, TypeKind::Str);
        let mut early = vec![index];
        if let Some([path]) = path {
            self.check_early(path, Some(str));
            early.push(path);
        }
        let found = self.check_early(index, None);
        let item = matches!(found.kind(self.db), TypeKind::Str).then(|| {
            let Some([path]) = path else {
                return self.lowerer.unknown();
            };
            let found = self.expression(path, Some(str));
            self.expect(path, str, found, "a path is");
            let Ok(array) = self.npy_array(node, expected) else {
                return self.lowerer.unknown();
            };
            self.record_npy(node, "Array.load[...]", vec![path, index]);
            let ty = self.raises_library_errors(node, array, &["OSError", "KeyError"]);
            self.raised_value(node, ty, "reading an array of an archive can fail with")
        });
        self.forget_early(&early);
        item
    }

    /// The arguments of `value` when it is a call of `Array.load`.
    pub(super) fn array_load_arguments(&self, value: NodeId) -> Option<Arguments> {
        if self.tree.kind(value) != SyntaxKind::Call {
            return None;
        }
        let function = self.tree.child(value, Role::Function)?;
        let class = self.tree.child(function, Role::Value)?;
        let name = self.tree.child(function, Role::Attribute)?;
        (self.tree.text(name, self.text) == "load"
            && matches!(
                self.lowerer.definition(class),
                Some(Definition::Builtin("Array"))
            ))
        .then(|| self.arguments(value))
    }

    /// `Array.savez(file, *arrays, **named)` or `Array.savez_compressed(...)`, whichever `name`
    /// is: arrays given by position are called `arr_0`, `arr_1` and so on, and the others by
    /// their keywords, as `NumPy` names them.
    pub(super) fn array_savez(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let callee = format!("Array.{name}");
        let mut file = arguments.positional.first().copied();
        let mut arrays: Vec<NodeId> = arguments.positional.iter().skip(1).copied().collect();
        let mut problem = None;
        for &(keyword, value) in &arguments.keywords {
            let written = self.tree.text(keyword, self.text);
            let position = written.strip_prefix("arr_");
            if written == "file" && file.is_none() {
                file = Some(value);
            } else if written == "file" {
                problem = Some((keyword, "the file is given twice".to_owned()));
            } else if written == "allow_pickle" {
                problem = Some((keyword, format!("`{callee}` does not take `allow_pickle`")));
            } else if (1..arguments.positional.len())
                .any(|index| position == Some((index - 1).to_string().as_str()))
            {
                let message = format!("two arrays are called `{written}`");
                problem = Some((keyword, message));
            } else {
                arrays.push(value);
            }
        }
        let example = format!("for example `{callee}(\"run.npz\", x=x, y=y)`");
        if file.is_none() && problem.is_none() {
            problem = Some((node, format!("`{callee}` needs the file to write")));
        }
        if let Some((at, message)) = problem {
            self.untyped(arguments);
            return self
                .lowerer
                .error(at, &message, "wrong arguments", Some(&example));
        }
        let str = Type::new(self.db, TypeKind::Str);
        let mut given: Vec<NodeId> = file.into_iter().chain(arrays).collect();
        given.sort_by_key(|&argument| self.tree.span(argument).start());
        let mut wrong = false;
        for &argument in &given {
            if Some(argument) == file {
                let found = self.expression(argument, Some(str));
                self.expect(argument, str, found, "a path is");
            } else {
                let found = self.expression(argument, None);
                wrong |= !self.is_saved(argument, found, &callee);
            }
        }
        if wrong {
            return self.lowerer.unknown();
        }
        self.record_npy(node, &callee, given);
        let nothing = Type::new(self.db, TypeKind::None);
        self.raises_library_error(node, nothing, "OSError")
    }

    /// Reports `Array.load` of the literal path of an archive, which holds several arrays, with
    /// the form that asks for one; whether it did.
    pub(super) fn loads_whole_archive(&mut self, node: NodeId, path: NodeId) -> bool {
        let Some(written) = self
            .literal_text(path)
            .filter(|text| {
                Path::new(text)
                    .extension()
                    .is_some_and(|ending| ending.eq_ignore_ascii_case("npz"))
            })
            .map(str::to_owned)
        else {
            return false;
        };
        self.lowerer.error(
            node,
            "a `.npz` archive holds several arrays, so the program names the one it reads",
            "which array?",
            Some(&format!(
                "for example `x = Array.load(\"{written}\")[\"x\"]`; arrays saved without a \
                 name are called `arr_0`, `arr_1` and so on"
            )),
        );
        true
    }
}
