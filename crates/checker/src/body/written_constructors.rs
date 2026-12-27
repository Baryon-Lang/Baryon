//! A generic struct built with its type arguments written, `Box[f64]([])` (decision 0066,
//! roadmap 1.9.61).
//!
//! Written there, the type arguments are the class's, as they are on a class function,
//! `Bag[f64].empty()`: each field's type has them substituted, and the arguments are checked
//! against those types, so `[]` is an empty `list[f64]` and `Pair[f64](1, 2)` makes its
//! literals `f64`. The call is recorded as the struct's constructor, and its type is the struct
//! with those arguments, which lowering builds as it builds `Box(xs)`. A written type argument
//! is checked against its parameter's bound as it is lowered (the `written_bounds` module).
//!
//! ```text
//! error: `Pair` needs `T` to be a `Number`, found `str`
//! ```
//!
//! `counts: Counter[str] = Counter()` is built the same way: a call with no arguments of a generic
//! struct takes the type arguments of the type its context needs.
//!
//! A built-in constructor takes no written type arguments: `Array[i64 | None, 1]([10, None])`
//! and `DataFrame[Trade]({...})` are errors that say to name the type on the variable
//! (roadmap 1.9.66). Taking them is idea I.70. The arguments are still checked against the
//! written type, as against an annotation, so the one error is the only one.
//!
//! ```text
//! error: `Array` takes no type arguments at a call
//! ```

use super::Body;
use super::calls::Arguments;
use super::relations;
use crate::outline::{Base, Kind, outline};
use database::File;
use syntax::{NodeId, Role};
use types::{Callee, Declaration, Item, Mode, Nominal, Parameter, Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of a call at `node` to an alias of a generic struct with its type arguments,
    /// `B = Box[f64]` then `B(2.5)`, whose alias type is `nominal`: built as `Box[f64](2.5)` is
    /// (roadmap 1.9.356). An alias of a plain class is the class already, from the resolver.
    pub(super) fn aliased_constructor(
        &mut self,
        node: NodeId,
        nominal: &Nominal<'db>,
        arguments: &Arguments,
    ) -> Type<'db> {
        let class = (nominal.file, nominal.name);
        self.tree
            .child(node, Role::Function)
            .and_then(|function| self.written_constructor(node, function, class, arguments))
            .unwrap_or_else(|| self.untyped(arguments))
    }

    /// The type of `function(arguments)` at `node`, where `function` is a subscript that names
    /// the struct `name` of `file` with its type arguments written: the struct with those
    /// arguments, after the arguments are checked against its fields. `None` when the class is
    /// not a generic struct, which the caller reports.
    pub(super) fn written_constructor(
        &mut self,
        node: NodeId,
        function: NodeId,
        (file, name): (File, NodeId),
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let Some(Kind::Class(class)) = outline(self.db, file).get(name).map(|entry| &entry.kind)
        else {
            return None;
        };
        if class.base != Base::Struct || class.type_parameters.is_empty() {
            return None;
        }
        let built = self.lowerer.lower(function);
        let TypeKind::Struct(nominal) = built.kind(self.db) else {
            // The lowerer has reported type arguments that do not fit the class.
            return Some(self.untyped(arguments));
        };
        let callee = self.tree.text(function, self.text).to_owned();
        Some(self.typed_constructor((node, &callee), (built, nominal), arguments))
    }

    /// The type of `Counter()` at `node`, a call with no positional arguments of the generic
    /// struct `name` of `file` where a `Counter[str]`, the type `expected`, is needed: nothing in
    /// the call says what its type arguments are, so they are the ones needed, as `[]` is the
    /// list needed (roadmap 1.7.94). `None` for any other call.
    pub(super) fn expected_constructor(
        &mut self,
        node: NodeId,
        (file, name): (File, NodeId),
        arguments: &Arguments,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let factory = self.is_default_dict((file, name));
        if !factory && !arguments.positional.is_empty() {
            return None;
        }
        let needed = expected.and_then(|built| match built.kind(self.db) {
            TypeKind::Struct(nominal)
                if (nominal.file, nominal.name) == (file, name)
                    && !nominal.arguments.is_empty() =>
            {
                Some((built, nominal))
            }
            _ => None,
        });
        let Some((built, nominal)) = needed else {
            return factory.then(|| self.untyped_default_dict(node, arguments));
        };
        let callee = self.show(built);
        Some(self.typed_constructor((node, &callee), (built, nominal), arguments))
    }

    /// The type of the call `node`, written `callee`, that builds `built`, the struct `nominal`
    /// with its type arguments known: `built`, after `arguments` are checked against its
    /// `__init__` or its fields.
    fn typed_constructor(
        &mut self,
        (node, callee): (NodeId, &str),
        (built, nominal): (Type<'db>, &Nominal<'db>),
        arguments: &Arguments,
    ) -> Type<'db> {
        let (file, name) = (nominal.file, nominal.name);
        if self.is_default_dict((file, name)) {
            self.default_factory(nominal, arguments);
        }
        if let Some(first) =
            crate::initializers::initializer(self.db, self.lowerer.package, nominal)
        {
            let chosen = self.chosen_initializer(
                node,
                (callee, Some(built)),
                (file, name),
                first,
                arguments,
            );
            let initializer = match chosen {
                Ok(initializer) => initializer,
                Err(error) => return error,
            };
            let class = (callee, built);
            return self.written_initialized(node, class, (file, name), initializer, arguments);
        }
        let package = self.lowerer.package;
        if let Some(note) = crate::receivers::missing_note(self.db, package, nominal, "__init__") {
            // Every `__init__` is written for another type (decision 0087).
            self.untyped(arguments);
            let message = format!("no `__init__` builds a `{}`", self.show(built));
            return self
                .lowerer
                .error(node, &message, "no `__init__` for this type", Some(&note));
        }
        let item = Item::new(self.db, package, file, name);
        let Declaration::Struct { fields, .. } = self.db.declaration(item).declaration.clone()
        else {
            return self.untyped(arguments);
        };
        let parameters = self.class_type_parameters(file, name);
        let constructor = Signature {
            type_parameters: Vec::new(),
            parameters: fields
                .into_iter()
                .filter(|field| !field.kept)
                .map(|field| Parameter {
                    name: field.name,
                    ty: relations::substitute(
                        self.db,
                        field.ty,
                        file,
                        &parameters,
                        &nominal.arguments,
                    ),
                    mode: Mode::Owned,
                    default: field.default,
                })
                .collect(),
            returns: built,
            borrows: false,
        };
        let target = Callee::Constructor(item);
        self.check_call(node, callee, &constructor, None, target, arguments)
    }

    /// The type of `function(arguments)` at `node`, where `function` is a subscript that names
    /// the built-in `builtin` with type arguments written, which is an error. An `Array` or
    /// `DataFrame` still checks its arguments against the written type, as it does against
    /// an annotation; any other built-in types them alone.
    pub(super) fn written_builtin(
        &mut self,
        node: NodeId,
        function: NodeId,
        builtin: &str,
        arguments: &Arguments,
    ) -> Type<'db> {
        let written = self.tree.text(function, self.text).to_owned();
        let message = format!("`{builtin}` takes no type arguments at a call");
        let hint = if builtin == "Fixed" {
            format!("name the type first: `Vector = {written}`, then `Vector(...)`")
        } else {
            format!("name the type on the variable: `x: {written} = {builtin}(...)`")
        };
        let error = self
            .lowerer
            .error(function, &message, "type arguments written", Some(&hint));
        match builtin {
            "Array" | "DataFrame" => {
                let expected = self.lowerer.lower(function);
                if builtin == "Array" {
                    self.array_from_list(node, arguments, Some(expected));
                } else {
                    self.frame_new(node, arguments, Some(expected));
                }
            }
            _ => {
                self.untyped(arguments);
            }
        }
        error
    }
}
