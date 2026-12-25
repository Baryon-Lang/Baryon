//! `collections.defaultdict` (roadmap 1.7.112): the `dict` that makes the value of a missing key
//! when it is asked for, `groups[name].append(row)`.
//!
//! Most of it is a class of the library. Three things a class cannot say are here:
//!
//! - `defaultdict(list)` names a built-in type as what makes a value, so `list` there stands for
//!   the empty value of the values' type: `[]`, `{}`, `set()`, `0`, `0.0`, `""` or
//!   `False`.
//! - Its type arguments come from the context, `groups: defaultdict[str, list[int]] =
//!   defaultdict(list)`, since nothing in the call says what the keys are, unless the call
//!   writes them, `defaultdict[str, list[int]](list)`.
//! - `d[key]` adds the missing key, so it changes `d` though it is written as a read: a
//!   read-only parameter cannot be indexed, and a loop over `d` cannot index it either. The value
//!   stays where it is, so a statement may still name several, `d["a"] + d["b"]`: each is found
//!   by its position, which adding another entry does not move.
//!
//! ```text
//! error: `defaultdict(list)` makes a `list`, but the values here are `i64`
//! ```

use super::Body;
use super::calls::Arguments;
use super::operator_methods::Method;
use crate::copies::no_copy;
use database::{Definition, File, library_module};
use syntax::{NodeId, SyntaxKind};
use types::{Mode, Nominal, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether the class `name` of `file` is the class `class` of the library's `collections`.
    fn is_collection(&self, (file, name): (File, NodeId), class: &str) -> bool {
        let source = file.source(self.db);
        library_module(source.name()) == Some("collections")
            && self.db.parse(file).tree().text(name, source.text()) == class
    }

    /// Whether the class `name` of `file` is `defaultdict`.
    pub(super) fn is_default_dict(&self, class: (File, NodeId)) -> bool {
        self.is_collection(class, "defaultdict")
    }

    /// The `dict` inside a value of type `ty`, which its loops and views read as it is: a
    /// `defaultdict`'s, a `Counter`'s, or `ty` itself for a `dict`. `None` for any other type.
    pub(super) fn dict_within(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Dict { .. } => Some(ty),
            TypeKind::Struct(nominal) => {
                let class = (nominal.file, nominal.name);
                match nominal.arguments[..] {
                    [key, value] if self.is_collection(class, "defaultdict") => {
                        Some(Type::new(self.db, TypeKind::Dict { key, value }))
                    }
                    [key] if self.is_collection(class, "Counter") => {
                        let value = self.int_type();
                        Some(Type::new(self.db, TypeKind::Dict { key, value }))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// Gives the first of `arguments`, those of a call that builds the `defaultdict` `built`, the
    /// type of the empty value it stands for when it names a built-in type.
    pub(super) fn default_factory(&mut self, built: &Nominal<'db>, arguments: &Arguments) {
        let (Some(&factory), &[_, value]) = (arguments.positional.first(), &built.arguments[..])
        else {
            return;
        };
        // Each missing key starts with a copy of the first value (issue #2936).
        if let Some(why) = no_copy(self.db, self.lowerer.package, value) {
            let message = format!(
                "a `defaultdict` copies the value a new key starts with, and `{}` has no copy",
                self.show(value)
            );
            let hint = format!(
                "{}; or use a `dict`, and `if key not in d:` before `d[key] = ...`",
                why.note(self.db)
            );
            self.lowerer
                .error(factory, &message, "a value with no copy", Some(&hint));
        }
        let Some(&Definition::Builtin(name)) = self.lowerer.definition(factory) else {
            return;
        };
        if self.tree.kind(factory) != SyntaxKind::Name {
            return;
        }
        let makes = match value.kind(self.db) {
            TypeKind::List(_) => name == "list",
            TypeKind::Dict { .. } if value.set_item(self.db).is_some() => name == "set",
            TypeKind::Dict { .. } => name == "dict",
            TypeKind::Str => name == "str",
            TypeKind::Primitive(Primitive::Integer(_)) => name == "int",
            TypeKind::Primitive(Primitive::Float(_)) => name == "float",
            TypeKind::Primitive(Primitive::Bool) => name == "bool",
            _ => false,
        };
        let ty = if makes {
            value
        } else {
            let message = format!(
                "`defaultdict({name})` makes a `{name}`, but the values here are `{}`",
                self.show(value)
            );
            let hint = "name what makes one, such as `defaultdict(lambda: [0, 0])`";
            self.lowerer
                .error(factory, &message, "makes another type", Some(hint))
        };
        self.typed.expressions.insert(types::Key(factory), ty);
        self.checked_early.insert(factory, ty);
    }

    /// Reports the call `node` that builds a `defaultdict` where nothing says what its keys and
    /// values are, with the annotation to write.
    pub(super) fn untyped_default_dict(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
    ) -> Type<'db> {
        let written = arguments.positional.first();
        let written = written.map_or("", |&factory| self.tree.text(factory, self.text));
        let value = match written {
            "list" => "list[int]",
            "dict" => "dict[str, int]",
            "set" => "set[str]",
            "str" | "float" | "bool" => written,
            _ => "int",
        };
        let hint = format!(
            "write them on the variable, for example \
             `d: defaultdict[str, {value}] = defaultdict({written})`"
        );
        self.lowerer.error(
            node,
            "`defaultdict` does not say what its keys and values are",
            "types not known here",
            Some(&hint),
        )
    }

    /// The `__getitem__` `method` of `base`, called by `value[index]`, as a call that reads both:
    /// that of a `defaultdict` changes `value`, which is checked here.
    pub(super) fn default_item(
        &mut self,
        (value, base): (NodeId, Type<'db>),
        mut method: Method<'db>,
    ) -> Method<'db> {
        let TypeKind::Struct(nominal) = base.kind(self.db) else {
            return method;
        };
        if self.is_default_dict((nominal.file, nominal.name)) {
            self.change(value);
            if let Some(receiver) = method.1.parameters.first_mut() {
                receiver.mode = Mode::Borrow;
            }
        }
        method
    }
}
