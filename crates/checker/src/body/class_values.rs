//! Names that stand for no value, used as one. A generic class given type arguments but not
//! called, `mk = Box[f64]`: a class is not yet a value a program can hold (roadmap 1.9.897, Neon's
//! issue #1355). A built-in type or function, a module or an alias, `half(i64)` (roadmap
//! 1.9.2146). An attribute read off a class or a function, `Gate.n` (roadmap 1.9.1438). The checker
//! gave each no type and said nothing, so lowering stopped on it with an error of its own.
//!
//! The one place a class is a value is where a `type[...]` is expected (decision 0096): a
//! struct named for `kind: type[S]`, as in `argparse.parse_args(Options)`, is a value of type
//! `type[Options]`, which holds nothing and only tells a generic function what `S` is. Inside
//! that function, `S.fields()` calls a class function of the trait that bounds `S`. A number
//! type, `u16`, is a value there too, of type `type[u16]`, so that a library function with an
//! overload for each type it can give picks its result by the type named (the record's
//! amendment of 2026-12-23).

use super::calls::Arguments;
use super::{Body, numpy_names, relations};
use crate::outline::{Base, Kind, outline};
use crate::traits::{self, UserTrait};
use database::{Definition, library_module};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Call, Callee, Declaration, Item, Key, Nominal, Primitive, Type, TypeKind};

/// The fixed values of the `datetime` module's classes, such as `timezone.utc`.
const CLASS_CONSTANTS: [&str; 3] = ["utc", "min", "max"];

impl<'db> Body<'db> {
    /// `S.function(arguments)` where `S` is a type parameter bounded by the user trait `bound`,
    /// and the trait lists `function` as a class function, one with no receiver, such as
    /// `S.fields()` for `S: Fields` (decision 0096). As for a method through a bound, the call
    /// is recorded as calling the trait's function with `base` as its one type argument, and
    /// each instance of the generic function calls the function of the struct `base` stands
    /// for. A method that takes a receiver is an error here: it needs a value of `S`.
    pub(super) fn trait_class_function(
        &mut self,
        node: NodeId,
        attribute: NodeId,
        base: Type<'db>,
        bound: UserTrait,
        arguments: &Arguments,
    ) -> Type<'db> {
        let callee = self.tree.text(attribute, self.text).to_owned();
        let package = self.lowerer.package;
        let available = traits::closure(self.db, package, [bound]);
        let found = traits::find_method(self.db, package, &available, &callee);
        let signature = found.and_then(|(owner, item)| {
            let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
                return None;
            };
            let signature = relations::substitute_signature(
                self.db,
                signature,
                owner.file,
                &[owner.name],
                &[base],
            );
            let receives = signature
                .parameters
                .first()
                .is_some_and(|first| first.ty == base);
            (!receives).then_some((item, signature))
        });
        let Some((item, signature)) = signature else {
            self.untyped(arguments);
            let message = format!("`{}` has no class function `{callee}`", self.show(base));
            let hint = format!(
                "through a type parameter, a class can be asked only for the class functions \
                 its bound `{}` lists; a method needs a value: `value.{callee}()`",
                bound.name(self.db)
            );
            return self.lowerer.error(
                attribute,
                &message,
                "not a class function of the bound",
                Some(&hint),
            );
        };
        let returns = self.check_call(
            node,
            &callee,
            &signature,
            None,
            Callee::Method(item),
            arguments,
        );
        if let Some(call) = self.typed.calls.get_mut(&Key(node)) {
            call.type_arguments = vec![base];
        }
        returns
    }

    /// Reports the subscript `node` when what it indexes is a class or a built-in type, `Box[f64]`
    /// or `list[i64]` outside a call or an annotation, and returns the error type; `None` for any
    /// other subscript.
    pub(super) fn class_subscripted(&mut self, node: NodeId) -> Option<Type<'db>> {
        let value = self.tree.child(node, Role::Value)?;
        let (file, name) = match self.lowerer.definition(value)? {
            &Definition::Item(file, name) => (file, name),
            Definition::Builtin(_) => return Some(self.built_in_subscripted(node)),
            _ => return None,
        };
        let Some(Kind::Class(_)) = outline(self.db, file).get(name).map(|entry| &entry.kind) else {
            return None;
        };
        let shown = self.tree.text(node, self.text).to_owned();
        let message = format!("the class `{shown}` cannot be used as a value yet");
        let hint = format!(
            "call it where the value is made, `{shown}(...)`, or name the type at module level, \
             `Alias = {shown}`, and call that"
        );
        Some(
            self.lowerer
                .error(node, &message, "a class, not called", Some(&hint)),
        )
    }

    /// Reports the built-in type with its arguments at `node`, such as `list[i64]`, read as a value
    /// (roadmap 1.9.2146).
    fn built_in_subscripted(&mut self, node: NodeId) -> Type<'db> {
        let shown = self.tree.text(node, self.text).to_owned();
        let message = format!("the type `{shown}` cannot be used as a value yet");
        let hint = format!("write it where a type goes, as in `x: {shown}`");
        self.lowerer
            .error(node, &message, "a type, not a value", Some(&hint))
    }

    /// Whether `node` is the name of a class or of something built in, such as `f64` or `str`.
    pub(super) fn names_type(&mut self, node: NodeId) -> bool {
        self.names_class(node)
            || matches!(self.lowerer.definition(node), Some(Definition::Builtin(_)))
    }

    /// Reports each of `arguments` that is the name of a built-in function, such as `range`, as an
    /// argument of a function without overloads is reported. [`untyped`](Self::untyped) passes over
    /// it, since the error it follows is another one; a call that chooses no overload because of
    /// such an argument has reported nothing.
    pub(super) fn report_built_in_functions(&mut self, arguments: &Arguments) {
        let keywords = arguments.keywords.iter().map(|&(_, value)| value);
        for node in arguments.positional.iter().copied().chain(keywords) {
            let Some(definition @ Definition::Builtin(name)) = self.lowerer.definition(node) else {
                continue;
            };
            let is_type = name.starts_with(|first: char| first.is_ascii_uppercase())
                || matches!(*name, "str" | "list" | "dict" | "set" | "tuple")
                || Primitive::from_name(name).is_some();
            if !is_type {
                let definition = definition.clone();
                self.name_without_value(node, &definition);
            }
        }
    }

    /// Whether `node` is the name of a class of a program or of the standard library.
    pub(super) fn names_class(&mut self, node: NodeId) -> bool {
        let Some(&Definition::Item(file, name)) = self.lowerer.definition(node) else {
            return false;
        };
        let entry = outline(self.db, file).get(name);
        entry.is_some_and(|entry| matches!(entry.kind, Kind::Class(_)))
    }

    /// Reports the class whose name is `node`, with the base `base`, read as a value, `gate = Gate`
    /// for `gate = Gate()`, and returns the error type. The check once took it for a value of any
    /// type, and the build then stopped (roadmap 1.9.2133).
    pub(super) fn class_not_called(&mut self, node: NodeId, base: Base) -> Type<'db> {
        let shown = self.tree.text(node, self.text).to_owned();
        let message = format!("the class `{shown}` cannot be used as a value yet");
        let hint = match base {
            Base::Struct | Base::Error => format!("call it to build a value: `{shown}(...)`"),
            Base::Enum => format!("name one of its members: `{shown}.NAME`"),
            Base::Protocol => format!("`{shown}` is a trait: name a type that implements it"),
        };
        self.lowerer
            .error(node, &message, "a class, not called", Some(&hint))
    }

    /// Reports the alias of a type whose name is `node`, read as a value, as
    /// [`class_not_called`](Self::class_not_called) does a class (roadmap 1.9.2146).
    pub(super) fn alias_not_called(&mut self, node: NodeId) -> Type<'db> {
        let shown = self.tree.text(node, self.text).to_owned();
        let message = format!("the type `{shown}` cannot be used as a value yet");
        let hint = format!("an alias of a struct is called to build a value: `{shown}(...)`");
        self.lowerer
            .error(node, &message, "an alias of a type", Some(&hint))
    }

    /// Reports the name `node` of a module, or of a type or function the language provides, read
    /// as a value, such as `half(math)` or `half(i64)`. The check once took each for a value of
    /// any type, and the build then stopped (roadmap 1.9.2146).
    pub(super) fn name_without_value(
        &mut self,
        node: NodeId,
        definition: &Definition,
    ) -> Type<'db> {
        let shown = self.tree.text(node, self.text).to_owned();
        let (message, label, hint) = match definition {
            Definition::Builtin(name) if Primitive::from_name(name).is_some() => (
                format!("the type `{shown}` cannot be used as a value yet"),
                "a type, not called",
                format!("call it to convert a value: `{shown}(x)`"),
            ),
            Definition::Builtin(_) => (
                format!("the built-in name `{shown}` cannot be used as a value yet"),
                "built in, not called",
                format!("call it, `{shown}(...)`, or pass a function of your own that does"),
            ),
            _ => (
                format!("the module `{shown}` cannot be used as a value"),
                "a module",
                format!("name something in it: `{shown}.NAME`"),
            ),
        };
        self.lowerer.error(node, &message, label, Some(&hint))
    }

    /// The type of the attribute `node` when it is read before its value is typed: a field inside
    /// `__init__`, or a name of `Array`, which is no value.
    pub(super) fn read_early(&mut self, node: NodeId) -> Option<Type<'db>> {
        self.initializer_read(node)
            .or_else(|| self.array_name(node))
    }

    /// Reports `Array.name` read and not called, such as `NumPy`'s `mgrid` in
    /// `Array.mgrid[0:3, 0:4]`, with what to write instead (roadmap 1.14.46). `None` when `node`
    /// is an attribute of anything else.
    fn array_name(&mut self, node: NodeId) -> Option<Type<'db>> {
        let value = self.tree.child(node, Role::Value)?;
        let Some(Definition::Builtin("Array")) = self.lowerer.definition(value) else {
            return None;
        };
        let name = self
            .tree
            .text(self.tree.child(node, Role::Attribute)?, self.text);
        let message = format!("`Array` has no `{name}` to read");
        let hint = numpy_names::member_note(name)
            .unwrap_or_else(|| format!("call it if it is a function: `Array.{name}(...)`"));
        Some(
            self.lowerer
                .error(node, &message, "not a value", Some(&hint)),
        )
    }

    /// Whether `item` is a function that a call with no arguments runs, so that `name().member` is
    /// what a member taken from its name most likely means.
    pub(super) fn makes_a_value(&self, item: Item<'db>) -> bool {
        matches!(
            &self.db.declaration(item).declaration,
            Declaration::Function(signature)
                if signature.parameters.iter().all(|parameter| parameter.default)
        )
    }

    /// Reports the member `attribute` taken from `function`, the name of a function that was not
    /// called: `Planck18.age(0.5)`, where `AstroPy`'s `Planck18` is a value and `AstroBaryon`'s a
    /// function that makes it.
    pub(super) fn member_of_function(&mut self, function: NodeId, attribute: NodeId) -> Type<'db> {
        let shown = self.tree.text(function, self.text);
        let wanted = self.tree.text(attribute, self.text);
        let message = format!("`{shown}` is a function, which has no `{wanted}`");
        let hint = format!("call it for the value it makes, as in `{shown}().{wanted}`");
        self.lowerer
            .error(function, &message, "a function, not called", Some(&hint))
    }

    /// `Class.name` on a class that is not an enum: an error when `name` is one of the class's
    /// methods or functions, which version 0 cannot pass as a value (decision 0026), one of its
    /// fields, which only a value of the class has, or not defined there at all. So is any name
    /// after a function, an alias or a constant.
    pub(super) fn class_function_value(
        &mut self,
        node: NodeId,
        class: Item<'db>,
        attribute: NodeId,
    ) -> Type<'db> {
        let wanted = self.tree.text(attribute, self.text);
        let Declaration::Struct {
            fields, methods, ..
        } = &self.db.declaration(class).declaration
        else {
            let kind = outline(self.db, class.file(self.db)).get(class.name(self.db));
            if kind.is_none_or(|entry| matches!(entry.kind, Kind::Class(_) | Kind::Unsupported)) {
                return self.lowerer.unknown();
            }
            let shown = self.tree.child(node, Role::Value).unwrap_or(node);
            if self.makes_a_value(class) {
                return self.member_of_function(shown, attribute);
            }
            let shown = self.tree.text(shown, self.text);
            let message = format!("`{shown}` has no attribute `{wanted}`");
            return self
                .lowerer
                .error(node, &message, "not a value with attributes", None);
        };
        let is_method = methods.iter().any(|method| {
            let file = method.file(self.db);
            let tree = self.db.parse(file).tree();
            tree.text(method.name(self.db), file.source(self.db).text()) == wanted
        });
        if is_method && let Some(value) = self.class_constant(node, class, wanted) {
            return value;
        }
        if is_method {
            return self.method_value(node, wanted);
        }
        let file = class.file(self.db);
        let class_name = self
            .db
            .parse(file)
            .tree()
            .text(class.name(self.db), file.source(self.db).text());
        if fields.iter().any(|field| field.name == wanted) {
            let message = format!("the field `{wanted}` is read off a value of `{class_name}`");
            let hint = format!("each value has its own: build one, `{class_name}(...)`, first");
            return self
                .lowerer
                .error(node, &message, "read off the class", Some(&hint));
        }
        let message = format!("`{class_name}` has no field or method `{wanted}`");
        let advice = self.library_member_note(file, class_name, wanted);
        self.lowerer
            .error(node, &message, "not defined on this class", advice)
    }

    /// `Class.name` where the class is the `datetime` module's and the name one of its fixed
    /// values, [`CLASS_CONSTANTS`]: a call of the function of that name, which takes nothing.
    /// `None` for any other class or name. A class of Baryon has no values of its own, so the
    /// library writes these as functions and a program reads them as Python's attributes.
    fn class_constant(
        &mut self,
        node: NodeId,
        class: Item<'db>,
        wanted: &str,
    ) -> Option<Type<'db>> {
        let module = library_module(class.file(self.db).source(self.db).name())?;
        if !matches!(module, "datetime" | "datetime_days") || !CLASS_CONSTANTS.contains(&wanted) {
            return None;
        }
        let Declaration::Struct { methods, .. } = &self.db.declaration(class).declaration else {
            return None;
        };
        let item = *methods.iter().find(|method| {
            let file = method.file(self.db);
            let tree = self.db.parse(file).tree();
            tree.text(method.name(self.db), file.source(self.db).text()) == wanted
        })?;
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        self.typed.calls.insert(
            Key(node),
            Call {
                callee: Callee::Method(item),
                type_arguments: Vec::new(),
                arguments: Vec::new(),
            },
        );
        Some(signature.returns)
    }

    /// `type[C]` for the class `C`, declared at `name` in `file`, named where a `type[...]` is
    /// expected (decision 0096): the class passed as a value, `argparse.parse_args(Options)`.
    /// `None` for anything else: a class that is not a struct or takes type parameters, or a
    /// place that expects no `type[...]`.
    pub(super) fn class_value(
        &self,
        file: database::File,
        name: NodeId,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let expected = expected?;
        let TypeKind::Struct(wanted) = expected.kind(self.db) else {
            return None;
        };
        let Some(Kind::Class(class)) = outline(self.db, file).get(name).map(|entry| &entry.kind)
        else {
            return None;
        };
        if !crate::fields::is_class_type(self.db, expected)
            || class.base != Base::Struct
            || !class.type_parameters.is_empty()
        {
            return None;
        }
        let passed = Nominal {
            file,
            name,
            arguments: Vec::new(),
        };
        let passed = Type::new(self.db, TypeKind::Struct(passed));
        Some(Type::new(
            self.db,
            TypeKind::Struct(Nominal {
                arguments: vec![passed],
                ..wanted.clone()
            }),
        ))
    }

    /// `type[T]` for the built-in number type `name`, such as `u16`, named where a `type[...]`
    /// is expected (decision 0096, amendment of 2026-12-23). `bool` and `str` get one as well,
    /// so that passing one is the error for a type no parameter takes; `None` for any other
    /// name or place.
    pub(super) fn number_class_value(
        &self,
        name: &str,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let expected = expected?;
        let TypeKind::Struct(wanted) = expected.kind(self.db) else {
            return None;
        };
        if !crate::fields::is_class_type(self.db, expected) {
            return None;
        }
        let named = match name {
            "str" => TypeKind::Str,
            _ => TypeKind::Primitive(Primitive::from_name(name)?),
        };
        Some(Type::new(
            self.db,
            TypeKind::Struct(Nominal {
                arguments: vec![Type::new(self.db, named)],
                ..wanted.clone()
            }),
        ))
    }

    /// `type[list[Star]]` or `type[dict[str, Star]]` for `node`, such a type named where a
    /// `type[...]` is expected (decision 0110): `json.loads(text, list[Star])`. `None` for
    /// anything else.
    pub(super) fn holder_class_value(
        &mut self,
        node: NodeId,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let expected = expected?;
        let TypeKind::Struct(wanted) = expected.kind(self.db) else {
            return None;
        };
        let holder = self.tree.child(node, Role::Value)?;
        if !crate::fields::is_class_type(self.db, expected)
            || self.tree.kind(holder) != SyntaxKind::Name
            || !matches!(
                self.lowerer.definition(holder),
                Some(Definition::Builtin("list" | "dict"))
            )
        {
            return None;
        }
        let wanted = wanted.clone();
        let named = self.lowerer.lower(node);
        Some(Type::new(
            self.db,
            TypeKind::Struct(Nominal {
                arguments: vec![named],
                ..wanted
            }),
        ))
    }

    /// `type[T]` for an argument `node` that is only the name of a number type or of a struct,
    /// so that a call of an overloaded function can be matched to `type[...]` parameters before
    /// one is chosen; `None` for any other argument.
    pub(super) fn named_class(&mut self, node: NodeId) -> Option<Type<'db>> {
        let expected = self.library_class("type");
        if self.tree.kind(node) == SyntaxKind::Subscript {
            return self.holder_class_value(node, expected);
        }
        match self.lowerer.definition(node) {
            Some(Definition::Builtin(name)) => self.number_class_value(name, expected),
            Some(&Definition::Item(file, name)) => self.class_value(file, name, expected),
            _ => None,
        }
    }
}
