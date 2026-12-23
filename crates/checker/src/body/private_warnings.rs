//! The private functions of the `warnings` module (decision 0082), which only files of the
//! standard library may call: those `catch_warnings` in `<std>/warnings.byn` and `warns` in
//! `<std>/bytest.byn` save the filters, record warnings and fail a test with, and
//! `_warn_counted`, which a port such as `erfa` warns with about one of many values.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Call, Callee, Integer, Key, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// The private functions of `<std>/warnings.byn` that `catch_warnings` calls, each taking
    /// that many `int` arguments and giving an `int`, nothing, or a `str`: save and restore
    /// the filters around a block, start a log, count its warnings, read one's text or line,
    /// and free the log.
    const PRIVATE: [(&'static str, usize, Private); 7] = [
        ("_save", 0, Private::Int),
        ("_restore", 1, Private::Nothing),
        ("_record", 0, Private::Int),
        ("_recorded", 1, Private::Int),
        ("_record_text", 3, Private::Text),
        ("_record_line", 2, Private::Int),
        ("_close", 1, Private::Nothing),
    ];

    /// A call of one of [`PRIVATE`](Self::PRIVATE), inside `<std>/warnings.byn` and
    /// `<std>/bytest.byn` only, whose `WarningsChecker` keeps a log as `catch_warnings` does,
    /// or of `_warn_counted`, in any file of the standard library; `None` for any other call.
    pub(super) fn private_warnings_call(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let library = database::library_module(self.lowerer.file.source(self.db).name()).is_some();
        if member == "_warn_counted" && library {
            return Some(self.counted_warning(node, arguments));
        }
        let modules = database::modules(self.db, self.lowerer.package);
        let file = Some(self.lowerer.file);
        if modules.library("warnings") != file && modules.library("bytest") != file {
            return None;
        }
        if member == "_fail" {
            return Some(self.warns_failure(node, arguments));
        }
        let &(_, count, result) = Self::PRIVATE.iter().find(|(name, ..)| *name == member)?;
        if arguments.positional.len() != count || !arguments.keywords.is_empty() {
            return Some(self.untyped(arguments));
        }
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        for &argument in &arguments.positional {
            let found = self.expression(argument, Some(int));
            self.expect(argument, int, found, "a log, position or field is");
        }
        let call = Call {
            callee: Callee::Builtin(format!("warnings.{member}")),
            type_arguments: Vec::new(),
            arguments: arguments
                .positional
                .iter()
                .map(|&slot| Some(Key(slot)))
                .collect(),
        };
        self.typed.calls.insert(Key(node), call);
        Some(match result {
            Private::Int => int,
            Private::Nothing => Type::new(self.db, TypeKind::None),
            Private::Text => Type::new(self.db, TypeKind::Str),
        })
    }

    /// `warnings._fail(message)`, the call `node`, which `bytest`'s `WarningsChecker` makes to
    /// fail its test with pytest's text: one `str`, and no result, since it panics.
    fn warns_failure(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let nothing = Type::new(self.db, TypeKind::None);
        let [message] = arguments.positional[..] else {
            return self.untyped(arguments);
        };
        if !arguments.keywords.is_empty() {
            return self.untyped(arguments);
        }
        let str = Type::new(self.db, TypeKind::Str);
        let found = self.expression(message, Some(str));
        self.expect(message, str, found, "a failure's message is");
        let call = Call {
            callee: Callee::Builtin("warnings._fail".to_owned()),
            type_arguments: Vec::new(),
            arguments: vec![Some(Key(message))],
        };
        self.typed.calls.insert(Key(node), call);
        nothing
    }

    /// `warnings._warn_counted(before, after, Category)`, the call `node`: a warning about one
    /// of many values, whose text is `before`, the number of values, then `after`. In a
    /// `prange` loop the runtime adds the issues up and shows one warning with their number
    /// (decision 0082, rule 8).
    fn counted_warning(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let nothing = Type::new(self.db, TypeKind::None);
        let [before, after, category] = arguments.positional[..] else {
            return self.untyped(arguments);
        };
        if !arguments.keywords.is_empty() || !self.warning_category(category) {
            return self.untyped(arguments);
        }
        let str = Type::new(self.db, TypeKind::Str);
        for part in [before, after] {
            let found = self.expression(part, Some(str));
            self.expect(part, str, found, "a counted warning's text is");
        }
        let call = Call {
            callee: Callee::Builtin("warnings._warn_counted".to_owned()),
            type_arguments: Vec::new(),
            arguments: [before, after, category]
                .map(|slot| Some(Key(slot)))
                .to_vec(),
        };
        self.typed.calls.insert(Key(node), call);
        nothing
    }
}

/// What a private function of `<std>/warnings.byn` gives.
#[derive(Clone, Copy)]
enum Private {
    /// An `int`.
    Int,
    /// Nothing.
    Nothing,
    /// A `str`.
    Text,
}
