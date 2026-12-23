//! The standard `warnings` module (decision 0082): `warn`, `simplefilter`, `filterwarnings` and
//! `resetwarnings`, which the compiler builds in, and the private functions that
//! `catch_warnings` in `<std>/warnings.byn` calls to save the filters and record warnings.
//!
//! Each call is checked against Python's parameters, positional or by keyword, and recorded
//! with one slot per parameter, empty for an argument left out, for lowering to read. A
//! category is written as a class name, never as a value: a class whose base is `Warning`, such
//! as `UserWarning` or a program's `class ErfaWarning(Warning)`, or `Warning` itself, which a
//! filter reads as every category.
//!
//! What is not built yet is reported by name rather than given another meaning: `stacklevel`
//! other than 1 (row 1.7.23's next slice), a warning passed as a value in place of a message,
//! and the other members of Python's module, such as `showwarning`.

use super::Body;
use super::calls::Arguments;
use super::parallel::Kind;
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Integer, Key, Primitive, Type, TypeKind};

/// The parameters of each function, in Python's order.
const PARAMETERS: [(&str, &[&str]); 5] = [
    ("warn", &["message", "category", "stacklevel"]),
    ("is_category", &["name", "category"]),
    ("simplefilter", &["action", "category", "lineno", "append"]),
    (
        "filterwarnings",
        &[
            "action", "message", "category", "module", "lineno", "append",
        ],
    ),
    ("resetwarnings", &[]),
];

/// What a call is told the module has.
const BUILT: &str = "`warnings` has `warn`, `simplefilter`, `filterwarnings`, `resetwarnings`, \
                     `is_category` and `catch_warnings` (decision 0082)";

impl<'db> Body<'db> {
    /// `warnings.member(arguments)`, the call `node`.
    pub(super) fn warnings_call(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let nothing = Type::new(self.db, TypeKind::None);
        if let Some(ty) = self.private_warnings_call(node, member, arguments) {
            return ty;
        }
        let Some(&(_, parameters)) = PARAMETERS.iter().find(|(name, _)| *name == member) else {
            self.untyped(arguments);
            let message = format!("`warnings.{member}` is not in Baryon yet");
            return self
                .lowerer
                .error(node, &message, "not built yet", Some(BUILT));
        };
        let Some(slots) = self.warnings_slots(node, member, parameters, arguments) else {
            return self.lowerer.unknown();
        };
        let mut sound = true;
        for (&parameter, &slot) in parameters.iter().zip(&slots) {
            if let Some(value) = slot {
                sound &= self.warnings_argument(member, parameter, value);
            }
        }
        if member == "warn" && self.parallel.iter().any(|open| open.kind == Kind::Vector) {
            return self.lowerer.error(
                node,
                "`warnings.warn` cannot run inside a `simd` loop",
                "in a vector loop",
                Some(
                    "count what you would warn about with a reduction, then warn once after the \
                     loop (decision 0082)",
                ),
            );
        }
        if member == "warn" && slots.first().copied().flatten().is_none() {
            return self.lowerer.error(
                node,
                "`warnings.warn` takes a message",
                "no message",
                Some("write `warnings.warn(\"what happened\", UserWarning)`"),
            );
        }
        if member == "is_category" {
            return self.category_test(node, &slots, sound);
        }
        if member != "resetwarnings" && slots.first().copied().flatten().is_none() {
            return self.lowerer.error(
                node,
                &format!("`warnings.{member}` takes an action"),
                "no action",
                Some(
                    "the actions are \"default\", \"error\", \"ignore\", \"always\", \"module\" \
                      and \"once\"",
                ),
            );
        }
        if !sound {
            return self.lowerer.unknown();
        }
        // `stacklevel` is passed only when it is 2, as the sign to blame the caller's line.
        let recorded = match (member, slots.get(2).copied().flatten()) {
            ("warn", Some(level)) if self.tree.text(level, self.text) == "2" => &slots[..],
            ("warn", _) => &slots[..2],
            _ => &slots[..],
        };
        let call = Call {
            callee: Callee::Builtin(format!("warnings.{member}")),
            type_arguments: Vec::new(),
            arguments: recorded.iter().map(|slot| slot.map(Key)).collect(),
        };
        self.typed.calls.insert(Key(node), call);
        nothing
    }

    /// `warnings.is_category(name, Category)`, the call `node` with its two `slots`: whether
    /// `name`, a recorded warning's `category`, is the bare name of `Category`, a class the
    /// compiler checks is a warning category, so a misspelt class is an error where a string
    /// comparison would quietly be false (decision 0082). `sound` says whether both arguments
    /// checked.
    fn category_test(&mut self, node: NodeId, slots: &[Option<NodeId>], sound: bool) -> Type<'db> {
        let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
        if slots.iter().any(Option::is_none) {
            return self.lowerer.error(
                node,
                "`warnings.is_category` takes a recorded category and a category class",
                "missing argument",
                Some("write `warnings.is_category(w.category, RuntimeWarning)`"),
            );
        }
        if sound {
            let call = Call {
                callee: Callee::Builtin("warnings.is_category".to_owned()),
                type_arguments: Vec::new(),
                arguments: slots.iter().map(|slot| slot.map(Key)).collect(),
            };
            self.typed.calls.insert(Key(node), call);
        }
        boolean
    }

    /// Warns at `function`, the function written in the call `node`, when what the call
    /// calls is marked `@deprecated` (decision 0082, rule 7).
    pub(super) fn deprecated_call(&mut self, node: NodeId, function: NodeId) {
        let item = match self.typed.calls.get(&Key(node)).map(|call| &call.callee) {
            Some(Callee::Function(item) | Callee::Method(item) | Callee::Constructor(item)) => {
                *item
            }
            _ => return,
        };
        let (file, name) = (item.file(self.db), item.name(self.db));
        if let Some(message) = crate::deprecated::deprecation(self.db, file, name) {
            let written = self
                .db
                .parse(file)
                .tree()
                .text(name, file.source(self.db).text());
            let warning = crate::deprecated::warning(self.tree, function, written, &message);
            self.lowerer.diagnostics.push(warning);
        }
    }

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
    /// `<std>/bytest.byn` only, whose `WarningsChecker` keeps a log as `catch_warnings` does; `None`
    /// for any other call.
    fn private_warnings_call(
        &mut self,
        node: NodeId,
        member: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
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

    /// The arguments of the call `node` of `member`, one slot per parameter of `parameters`,
    /// or `None` after reporting too many, an unknown keyword or one given twice.
    fn warnings_slots(
        &mut self,
        node: NodeId,
        member: &str,
        parameters: &[&str],
        arguments: &Arguments,
    ) -> Option<Vec<Option<NodeId>>> {
        let mut slots = vec![None; parameters.len()];
        if arguments.positional.len() > parameters.len() {
            self.untyped(arguments);
            let message = format!(
                "`warnings.{member}` takes at most {} arguments",
                parameters.len()
            );
            self.lowerer
                .error(node, &message, "too many arguments", None);
            return None;
        }
        for (slot, &argument) in slots.iter_mut().zip(&arguments.positional) {
            *slot = Some(argument);
        }
        for &(name, value) in &arguments.keywords {
            let written = self.tree.text(name, self.text).to_owned();
            match parameters
                .iter()
                .position(|&parameter| parameter == written)
            {
                Some(index) if slots[index].is_none() => slots[index] = Some(value),
                found => {
                    self.untyped(arguments);
                    let message = match found {
                        Some(_) => format!("`{written}=` is given twice"),
                        None => format!("`warnings.{member}` has no parameter `{written}`"),
                    };
                    self.lowerer.error(name, &message, "wrong keyword", None);
                    return None;
                }
            }
        }
        Some(slots)
    }

    /// Checks `value`, the argument of `parameter` of `member`. Returns whether it is sound.
    fn warnings_argument(&mut self, member: &str, parameter: &str, value: NodeId) -> bool {
        let str = Type::new(self.db, TypeKind::Str);
        let (expected, context) = match parameter {
            "category" if member == "is_category" && self.tree.kind(value) == SyntaxKind::Tuple => {
                self.lowerer.error(
                    value,
                    "`warnings.is_category` takes one category",
                    "a tuple",
                    Some("test each category with its own `is_category` call"),
                );
                return false;
            }
            "category" if member != "warn" && self.tree.kind(value) == SyntaxKind::Tuple => {
                let items: Vec<NodeId> = self.tree.children_with(value, Role::Item).collect();
                // Each item is checked, so every one that is not a category is reported.
                let checked: Vec<bool> = items
                    .iter()
                    .map(|&item| self.warning_category(item))
                    .collect();
                let sound = checked.into_iter().all(|sound| sound);
                return sound && !items.is_empty();
            }
            "category" => return self.warning_category(value),
            "stacklevel" => return self.warning_stacklevel(value),
            "lineno" => (
                Type::new(
                    self.db,
                    TypeKind::Primitive(Primitive::Integer(Integer::I64)),
                ),
                "a line is",
            ),
            "append" => (
                Type::new(self.db, TypeKind::Primitive(Primitive::Bool)),
                "`append` is",
            ),
            "message" if member == "warn" => (str, "a warning's message is"),
            "message" => (str, "a message to match is"),
            "name" => (str, "a recorded category is"),
            "module" => (str, "a module to match is"),
            _ => (str, "an action is"),
        };
        let found = self.expression(value, Some(expected));
        self.expect(value, expected, found, context);
        true
    }

    /// Checks that `value` names a warning category: `Warning`, or a class whose base is
    /// `Warning`. Returns whether it does.
    pub(super) fn warning_category(&mut self, value: NodeId) -> bool {
        let name = match self.tree.kind(value) {
            SyntaxKind::Attribute => self.tree.child(value, Role::Attribute),
            SyntaxKind::Name => Some(value),
            _ => None,
        };
        let found = match name.and_then(|name| self.lowerer.definition(name)) {
            Some(Definition::Builtin("Warning")) => true,
            Some(&Definition::Item(file, class)) => is_category(self.db, file, class),
            _ => false,
        };
        if !found {
            let text = self.tree.text(value, self.text).to_owned();
            self.lowerer.error(
                value,
                &format!("`{text}` is not a warning category"),
                "not a category",
                Some(
                    "a category is a class with the base `Warning`, such as `UserWarning` or \
                     `class ErfaWarning(Warning)` (decision 0082)",
                ),
            );
        }
        found
    }

    /// Checks `stacklevel`: 1, which blames the line of the `warn` call, or 2, which blames the
    /// line that called this function and makes the function take that line as a hidden
    /// argument (decision 0082, rule 2). Returns whether it is sound.
    fn warning_stacklevel(&mut self, value: NodeId) -> bool {
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let found = self.expression(value, Some(int));
        self.expect(value, int, found, "`stacklevel` is");
        let level = (self.tree.kind(value) == SyntaxKind::Integer)
            .then(|| self.tree.text(value, self.text));
        match level {
            Some("1") => true,
            Some("2") => match self.callerless() {
                None => {
                    self.typed.caller_location = true;
                    true
                }
                Some(place) => {
                    self.lowerer.error(
                        value,
                        &format!("`stacklevel=2` {place} is not in Baryon yet"),
                        "not built yet",
                        Some(
                            "a function warns at its caller's line when ordinary calls reach \
                             it: a top-level function or a method of a struct (roadmap 1.7.23)",
                        ),
                    );
                    false
                }
            },
            _ => {
                self.lowerer.error(
                    value,
                    "`stacklevel` other than 1 or 2 is not in Baryon yet",
                    "not built yet",
                    Some(
                        "a warning names the line of its `warnings.warn` call, or with \
                         `stacklevel=2` the line that called the function (roadmap 1.7.23)",
                    ),
                );
                false
            }
        }
    }

    /// Where this body is, when no ordinary call can give it its caller's line: inside a
    /// `prange` or `simd` loop, whose body runs as a function of its own; in `main` or a
    /// `@test` function, which the program starts at; in a special method, which the language
    /// calls for you; or in a method of a class that implements a trait, which a generic
    /// function can call through the trait. `None` for a body `stacklevel=2` can use.
    fn callerless(&self) -> Option<&'static str> {
        if !self.parallel.is_empty() {
            return Some("inside a `prange` or `simd` loop");
        }
        let name = self.tree.child(self.function, Role::Name)?;
        let entry = crate::outline::outline(self.db, self.lowerer.file).get(name)?;
        let written = self.tree.text(name, self.text);
        let Some(class) = entry.class else {
            if written == "main" {
                return Some("in `main`");
            }
            let test = self
                .tree
                .children_with(self.function, Role::Decorator)
                .any(|decorator| {
                    self.tree
                        .child(decorator, Role::Value)
                        .is_some_and(|value| self.tree.text(value, self.text) == "test")
                });
            return test.then_some("in a `@test` function");
        };
        if written.starts_with("__") {
            return Some("in a special method");
        }
        let statement = crate::outline::outline(self.db, self.lowerer.file)
            .get(class)?
            .statement;
        let traits = self
            .tree
            .child(statement, Role::Arguments)
            .into_iter()
            .flat_map(|bases| self.tree.children(bases))
            .any(|base| !matches!(self.tree.text(base, self.text), "Struct" | "Copy"));
        traits.then_some("in a method of a class that implements a trait")
    }
}

/// Whether the class named by the node `class` of `file` has the base `Warning`.
fn is_category(db: &dyn types::TypeDb, file: database::File, class: NodeId) -> bool {
    let tree = db.parse(file).tree();
    let text = file.source(db).text();
    tree.children_with(tree.root(), Role::Body)
        .filter(|&statement| tree.kind(statement) == SyntaxKind::ClassDefinition)
        .filter(|&statement| tree.child(statement, Role::Name) == Some(class))
        .filter_map(|statement| tree.child(statement, Role::Arguments))
        .flat_map(|arguments| tree.children_with(arguments, Role::Item))
        .any(|base| tree.kind(base) == SyntaxKind::Name && tree.text(base, text) == "Warning")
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
