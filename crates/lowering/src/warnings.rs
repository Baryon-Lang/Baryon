//! The `warnings` module (decision 0082): each call is one [`Builtin::Warnings`] call, which
//! the backend hands to the runtime.
//!
//! The checker records each call with one slot per parameter, in Python's order, empty for an
//! argument left out:
//!
//! | Call | Slots | Built-in |
//! | --- | --- | --- |
//! | `warn` | message, category | [`WarningsFunction::Warn`] |
//! | `simplefilter` | action, category, lineno, append | [`WarningsFunction::Filter`], with an empty message and module |
//! | `filterwarnings` | action, message, category, module, lineno, append | [`WarningsFunction::Filter`] |
//! | `resetwarnings` | none | [`WarningsFunction::Reset`] |
//! | `is_category` | name, category | none: a `str` comparison with the category's bare name |
//! | `bytest.warns` | category, match | none: the library's `WarningsChecker`, built field by field |
//! | `_fail` | message | [`WarningsFunction::Fail`], for `bytest.warns` |
//! | `_warn_counted` | before, after, category | [`WarningsFunction::WarnCounted`], for the standard library |
//! | `_save`, `_restore`, `_record`, `_recorded`, `_record_text`, `_record_line`, `_close` | `int`s | [`WarningsFunction::Save`], [`WarningsFunction::Restore`], [`WarningsFunction::Record`], [`WarningsFunction::Recorded`], [`WarningsFunction::RecordText`], [`WarningsFunction::RecordLine`], [`WarningsFunction::Close`], for `catch_warnings` |
//!
//! A category is written as a class name; lowering passes its qualified name as a `str`
//! constant, such as `"erfa.ErfaWarning"` or `"builtins.UserWarning"`, and `""` for `Warning`
//! itself in a filter, where it matches every category. A category left out is `UserWarning`
//! for `warn` and `Warning` for a filter, as in Python.

use crate::builder::Builder;
use database::Definition;
use mir::{Argument, Builtin, Constant, ConstantValue, Operand, Place, Rvalue, WarningsFunction};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, Type, TypeKind};

impl<'db> Builder<'db> {
    /// The call `node` of the `warnings` function `name`, such as `warnings.warn`, with the
    /// slots the checker recorded, its result written into `place`.
    pub(crate) fn warnings_call(
        &mut self,
        place: Place,
        name: &str,
        arguments: &[Option<NodeId>],
        node: NodeId,
    ) {
        let int = self.int_type();
        let (function, arguments) = match (name, arguments) {
            ("warnings.warn", &[Some(message), category, Some(_)]) => {
                let Some(caller) = self.caller else {
                    return self.unsupported(node, "`stacklevel=2` here");
                };
                let category = self.category(category, "builtins.UserWarning");
                let message = self.text_argument(message);
                let caller = Argument::Owned(Operand::Copy(caller.into()));
                (
                    WarningsFunction::WarnAtCaller,
                    vec![message, category, caller],
                )
            }
            ("warnings.warn", &[Some(message), category]) => {
                let category = self.category(category, "builtins.UserWarning");
                let message = self.text_argument(message);
                (WarningsFunction::Warn, vec![message, category])
            }
            ("warnings.simplefilter", &[Some(action), category, line, append]) => {
                let action = self.text_argument(action);
                let category = self.category(category, "");
                let (line, append) = (self.line(line), self.append(append));
                let empty = self.text("");
                let module = self.text("");
                let arguments = vec![action, empty, category, module, line, append];
                (WarningsFunction::Filter, arguments)
            }
            (
                "warnings.filterwarnings",
                &[Some(action), message, category, module, line, append],
            ) => {
                let action = self.text_argument(action);
                let message = match message {
                    Some(message) => self.text_argument(message),
                    None => self.text(""),
                };
                let category = self.category(category, "");
                let module = match module {
                    Some(module) => self.text_argument(module),
                    None => self.text(""),
                };
                let (line, append) = (self.line(line), self.append(append));
                let arguments = vec![action, message, category, module, line, append];
                (WarningsFunction::Filter, arguments)
            }
            ("warnings.resetwarnings", []) => (WarningsFunction::Reset, Vec::new()),
            ("warnings._fail", &[Some(message)]) => {
                (WarningsFunction::Fail, vec![self.text_argument(message)])
            }
            ("warnings._warn_counted", &[Some(before), Some(after), Some(category)]) => {
                let texts = vec![
                    self.text_argument(before),
                    self.text_argument(after),
                    self.category(Some(category), ""),
                ];
                (WarningsFunction::WarnCounted, texts)
            }
            ("bytest.warns", &[Some(category), start]) => {
                return self.warns_block(place, category, start, node);
            }
            ("warnings.is_category", &[Some(name), Some(category)]) => {
                return self.category_test(place, name, category, node);
            }
            (private, numbers) if numbers.iter().all(Option::is_some) => {
                let function = match private {
                    "warnings._save" => WarningsFunction::Save,
                    "warnings._restore" => WarningsFunction::Restore,
                    "warnings._record" => WarningsFunction::Record,
                    "warnings._recorded" => WarningsFunction::Recorded,
                    "warnings._record_text" => WarningsFunction::RecordText,
                    "warnings._record_line" => WarningsFunction::RecordLine,
                    "warnings._close" => WarningsFunction::Close,
                    _ => return self.unsupported(node, &format!("these arguments of `{name}`")),
                };
                let numbers = numbers
                    .iter()
                    .flatten()
                    .map(|&number| Argument::Owned(self.operand_as(number, int)))
                    .collect();
                (function, numbers)
            }
            _ => return self.unsupported(node, &format!("these arguments of `{name}`")),
        };
        self.call_builtin(Builtin::Warnings(function), arguments, place, node);
    }

    /// `warnings.is_category(name, category)` into the `bool` at `place`: whether the `str`
    /// `name` is the bare name of the class `category`, such as `ErfaWarning`, as a recorded
    /// warning's `category` holds it. Every name is a category for `Warning` itself, as every
    /// category matches a filter for `Warning`.
    fn category_test(&mut self, place: Place, name: NodeId, category: NodeId, node: NodeId) {
        let qualified = self.qualified_category(category);
        if qualified.is_empty() {
            let boolean = Type::new(self.db, TypeKind::Primitive(Primitive::Bool));
            let every = Operand::Constant(Constant {
                ty: boolean,
                value: ConstantValue::Bool(true),
            });
            return self.assign(place, Rvalue::Use(every), node);
        }
        let bare = qualified
            .rsplit('.')
            .next()
            .unwrap_or(&qualified)
            .to_owned();
        let name = Argument::Borrow(self.borrow(name));
        let bare = self.text(&bare);
        self.text_equal(place, vec![name, bare], node);
    }

    /// `bytest.warns(category, match=start)` into `place`: the library's `WarningsChecker`
    /// waiting for the bare class name of `category`, or `""` for `Warning`, and a message
    /// starting with `start`, `""` when it is left out, with no filters saved and no log yet.
    fn warns_block(&mut self, place: Place, category: NodeId, start: Option<NodeId>, node: NodeId) {
        let qualified = self.qualified_category(category);
        let bare = qualified.rsplit('.').next().unwrap_or_default().to_owned();
        let text = |value: String| {
            Operand::Constant(Constant {
                ty: Type::new(self.db, TypeKind::Str),
                value: ConstantValue::Str(value),
            })
        };
        let start = match start {
            Some(start) => self.operand(start),
            None => text(String::new()),
        };
        let int = self.int_type();
        let unset = Operand::Constant(self.number_constant(int, -1));
        let category = text(bare);
        let operands = vec![category, start, unset.clone(), unset];
        let ty = self.ty(node);
        self.assign(place, Rvalue::Aggregate(ty, operands), node);
    }

    /// The category the class name `category` names, as its qualified name in a `str`
    /// constant, or the tuple of them `category` writes out, their names joined by commas;
    /// `left_out` when the call leaves it out, and `""` for `Warning` itself.
    fn category(&self, category: Option<NodeId>, left_out: &str) -> Argument<'db> {
        let Some(category) = category else {
            return self.text(left_out);
        };
        let names: Vec<String> = if self.tree.kind(category) == SyntaxKind::Tuple {
            self.tree
                .children_with(category, Role::Item)
                .map(|item| self.qualified_category(item))
                .collect()
        } else {
            vec![self.qualified_category(category)]
        };
        self.text(&names.join(","))
    }

    /// The qualified name of the category the class name `category` names, such as
    /// `erfa.ErfaWarning`, or `""` for `Warning` itself. A class in an internal file of a
    /// standard module, as `ErfaWarning` is in `<std>/erfa_common.byn`, belongs to the module.
    fn qualified_category(&self, category: NodeId) -> String {
        let name = match self.tree.kind(category) {
            SyntaxKind::Attribute => self.tree.child(category, Role::Attribute),
            _ => Some(category),
        };
        match name.and_then(|name| self.definition(name)) {
            Some(&Definition::Item(file, class)) => {
                let path = file.source(self.db).name();
                let module = database::library_module(path).map_or_else(
                    || {
                        database::module_name(self.db, file)
                            .as_ref()
                            .map_or_else(|_| String::new(), ToString::to_string)
                    },
                    |module| match module.split_once('_') {
                        Some((public, _)) if !module.contains('.') => public.to_owned(),
                        _ => module.to_owned(),
                    },
                );
                let tree = self.db.parse(file).tree();
                format!("{module}.{}", tree.text(class, file.source(self.db).text()))
            }
            _ => String::new(),
        }
    }

    /// The line a filter matches, an `i64`, or 0 for every line when it is left out.
    fn line(&mut self, line: Option<NodeId>) -> Argument<'db> {
        let int = self.int_type();
        Argument::Owned(line.map_or_else(
            || {
                Operand::Constant(Constant {
                    ty: int,
                    value: ConstantValue::Integer(0),
                })
            },
            |line| self.operand_as(line, int),
        ))
    }

    /// Whether a filter goes last, a `bool`, or `False` when it is left out.
    fn append(&mut self, append: Option<NodeId>) -> Argument<'db> {
        Argument::Owned(append.map_or_else(
            || {
                Operand::Constant(Constant {
                    ty: Type::new(self.db, TypeKind::Primitive(Primitive::Bool)),
                    value: ConstantValue::Bool(false),
                })
            },
            |append| self.operand(append),
        ))
    }

    /// `passed`, the arguments of the call `node` of `item`, with the call's own place in the
    /// source after them when `item` warns at its caller's line (decision 0082, rule 2): the
    /// hidden argument that function takes last.
    pub(crate) fn with_call_site(
        &mut self,
        item: types::Item<'db>,
        mut passed: Vec<Argument<'db>>,
        node: NodeId,
    ) -> Vec<Argument<'db>> {
        if self.db.body(item).caller_location {
            let int = self.int_type();
            let site = self.temporary(int, node);
            let builtin = Builtin::Warnings(WarningsFunction::CallSite);
            self.call_builtin(builtin, Vec::new(), site.into(), node);
            passed.push(Argument::Owned(Operand::Copy(site.into())));
        }
        passed
    }
}
