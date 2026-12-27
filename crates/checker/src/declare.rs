//! Declarations: what each kind of definition declares, from its annotations.

use crate::callables::Place;
use crate::constant::{fits, round_to_f32, to_float};
use crate::lower::Lowerer;
use crate::outline::{Base, Entry, Kind};
use crate::traits::{Trait, user_trait};
use crate::untyped_returns::returns_a_value;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{
    Checked, Declaration, Field, Float, Integer, Item, Mode, Parameter, Primitive, Signature, Type,
    TypeKind, Value,
};

impl<'db> Lowerer<'db> {
    /// What the definition `entry` declares, with the errors found.
    pub(crate) fn declare(mut self, entry: &Entry) -> Checked<'db> {
        let declaration = self.declaration(entry);
        Checked {
            declaration,
            diagnostics: self.diagnostics,
        }
    }

    /// What `entry` declares, with the errors found added to the lowerer's. [`Self::declare`]
    /// keeps both; the `written_bounds` module reads the definition's annotations again
    /// through it, for the written type arguments.
    pub(crate) fn declaration(&mut self, entry: &Entry) -> Declaration<'db> {
        if matches!(entry.kind, Kind::Function | Kind::Class(_)) {
            self.bounds(entry.statement);
            self.variadic(entry.statement, entry.kind == Kind::Function);
        }
        if let Kind::Class(class) = &entry.kind {
            self.check_default_types(entry, class);
        }
        match &entry.kind {
            Kind::Function => Declaration::Function(self.signature(entry)),
            Kind::Class(class) if class.base == Base::Enum => self.enumeration(entry.statement),
            Kind::Class(class) if class.base == Base::Protocol => {
                self.trait_declaration(entry.statement)
            }
            Kind::Class(class) => self.structure(entry.statement, class.copy, class.base),
            Kind::Alias => {
                let ty = match self.tree.child(entry.statement, Role::Value) {
                    Some(value) => self.lower(value),
                    None => self.unknown(),
                };
                Declaration::Alias(ty)
            }
            Kind::Constant => self.constant_declaration(entry.statement),
            Kind::Unsupported => Declaration::Alias(self.unknown()),
        }
    }

    /// Reports each bound in a definition's type parameters that names something other than
    /// a standard trait, such as a class.
    fn bounds(&mut self, definition: NodeId) {
        let Some(parameters) = self.tree.child(definition, Role::TypeParameters) else {
            return;
        };
        let variables: Vec<NodeId> = self.tree.children_with(parameters, Role::Item).collect();
        for variable in variables {
            let Some(bound) = self.tree.child(variable, Role::Bound) else {
                continue;
            };
            let written = self.tree.text(bound, self.text);
            if self.tree.kind(bound) == SyntaxKind::Tuple {
                self.error(
                    bound,
                    "a type parameter has one bound",
                    "more than one trait",
                    Some(
                        "declare a trait that requires them all, `class ChargedBody(Body, \
                         Charged, Protocol): pass`, and bound by it; in Python `[T: (A, B)]` \
                         means `T` is exactly `A` or exactly `B` (decision 0031)",
                    ),
                );
                continue;
            }
            let is_trait = (self.tree.kind(bound) == SyntaxKind::Name
                && Trait::from_name(written).is_some())
                || user_trait(self.db, self.package, self.file, bound).is_some();
            if is_trait || self.definition(bound).is_none() {
                // An undefined name is already reported by name resolution.
                continue;
            }
            let message = format!("`{written}` is not a trait");
            self.error(
                bound,
                &message,
                "expected a trait",
                Some(
                    "a type parameter is bounded by `Number`, `Float`, `VectorSpace`, `Copy`, \
                     `Hashable`, or a trait declared as `class Body(Protocol)`",
                ),
            );
        }
    }

    /// Reports a `*Ts` a definition may not declare (the decision 0026 amendment): one on a
    /// class, or a second one on a function, whose types could not be told apart at a call.
    fn variadic(&mut self, definition: NodeId, function: bool) {
        let packs = crate::packs::packs(self.db, self.file, definition);
        let extra = if function {
            packs.get(1..)
        } else {
            Some(packs.as_slice())
        };
        for &pack in extra.unwrap_or_default() {
            let (message, label, hint) = if function {
                (
                    "a function has at most one variadic type parameter",
                    "a second `*Ts`",
                    "one `*Ts` takes every type left; pass the rest in one tuple",
                )
            } else {
                (
                    "a class cannot have a variadic type parameter",
                    "`*Ts` on a class",
                    "only a function takes `*Ts`, for a callback's extra arguments",
                )
            };
            self.error(pack, message, label, Some(hint));
        }
    }

    /// A function's signature. A method's first parameter may leave out its type: `self` is a
    /// read-only borrow of the class.
    fn signature(&mut self, entry: &Entry) -> Signature<'db> {
        let statement = entry.statement;
        let type_parameters = self.parameter_types(statement);
        let nodes: Vec<NodeId> = self
            .tree
            .child(statement, Role::Parameters)
            .into_iter()
            .flat_map(|parameters| self.tree.children(parameters))
            .filter(|&parameter| self.tree.kind(parameter) == SyntaxKind::Parameter)
            .collect();
        // A special method, `__add__`, or a property is only ever called through a value, so
        // its first parameter is the receiver whatever it is named (roadmap 1.9.1036).
        // `__init__` has a rule of its own, that it takes `self` first (`initializers`).
        let function_name = self.tree.text(entry.name, self.text);
        let special = function_name.starts_with("__")
            && function_name.ends_with("__")
            && function_name != "__init__";
        let always_receives = entry.class.is_some()
            && (special || crate::properties::is_marked_property(self.tree, self.text, statement));
        let mut parameters = Vec::new();
        for (position, node) in nodes.into_iter().enumerate() {
            let Some(name) = self.tree.child(node, Role::Name) else {
                continue;
            };
            let name = self.tree.text(name, self.text).to_owned();
            let (ty, mode) = match self.tree.child(node, Role::Annotation) {
                Some(annotation) => {
                    let (ty, mode) = self.parameter(annotation);
                    self.class_parameter(annotation, ty);
                    let receives = name == "self" || always_receives;
                    let ty =
                        self.written_receiver(annotation, ty, (position == 0, receives, &name));
                    (self.kept_callable(annotation, ty, Place::Parameter), mode)
                }
                None if position == 0 && entry.class.is_some() => (self.self_type(), Mode::Borrow),
                None => {
                    let message = format!("parameter `{name}` needs a type");
                    let default = self.tree.child(node, Role::Default);
                    let example = example_type(self.tree, default, &name);
                    let note = format!("every parameter's type is written: `{name}: {example}`");
                    let ty = self.error(node, &message, "no type annotation", Some(&note));
                    (ty, Mode::Borrow)
                }
            };
            let default = self.tree.child(node, Role::Default).is_some();
            parameters.push(Parameter {
                name,
                ty,
                mode,
                default,
            });
        }
        let (returns, borrows) = match self.tree.child(statement, Role::Returns) {
            Some(returns) => {
                let (ty, borrows) = self.returned(returns, entry);
                (self.kept_callable(returns, ty, Place::Return), borrows)
            }
            None if !crate::initializers::is_initializer(self.db, self.file, entry)
                && returns_a_value(self.tree, self.text, statement) =>
            {
                // Its body reports the missing type, so no caller does (`untyped_returns`).
                (self.unknown(), false)
            }
            None => (Type::new(self.db, TypeKind::None), false),
        };
        let signature = Signature {
            type_parameters,
            parameters,
            returns,
            borrows,
        };
        if crate::initializers::is_initializer(self.db, self.file, entry) {
            return self.initializer_signature(statement, signature);
        }
        signature
    }

    /// A struct or error type: its fields, in order, its methods, and the traits it names.
    fn structure(&mut self, class: NodeId, copy: bool, base: Base) -> Declaration<'db> {
        let traits: Vec<Item<'db>> = self
            .named_traits(class)
            .into_iter()
            .map(|(_, found)| found.item(self.db, self.package))
            .collect();
        let mut fields = Vec::new();
        let mut slots = Vec::new();
        let mut methods = self.fields_methods(class, &traits);
        methods.extend(self.record_methods(class, &traits));
        let statements: Vec<NodeId> = self.tree.children_with(class, Role::Body).collect();
        let initializer = self.initializer(class).is_some();
        // The first field with a default, once there is one: every later field needs one too.
        let mut defaulted: Option<String> = None;
        for statement in statements {
            match self.tree.kind(statement) {
                SyntaxKind::AnnotatedAssign => {
                    let Some(target) = self.tree.child(statement, Role::Target) else {
                        continue;
                    };
                    let name = self.tree.text(target, self.text).to_owned();
                    let (ty, embedded) = match self.tree.child(statement, Role::Annotation) {
                        Some(annotation) => self.field_type(annotation),
                        None => (self.unknown(), false),
                    };
                    let ty = match self.tree.child(statement, Role::Annotation) {
                        Some(annotation) => {
                            let ty = self.without_frame(annotation, ty);
                            self.kept_callable(annotation, ty, Place::Field)
                        }
                        None => ty,
                    };
                    let default = self.field_default(statement, &name, (initializer, &defaulted));
                    if default && defaulted.is_none() {
                        defaulted = Some(name.clone());
                    }
                    if copy && let Some(annotation) = self.tree.child(statement, Role::Annotation) {
                        self.copy_field(class, &name, ty, annotation);
                    }
                    fields.push(Field {
                        name,
                        ty,
                        embedded,
                        default,
                        kept: false,
                    });
                }
                SyntaxKind::Assign => {
                    self.error(
                        statement,
                        "a struct field needs a type, and no value",
                        "not a field",
                        Some(
                            "declare a field with its type, `mass: f64`; a value every instance \
                             shares is a constant above the class, `KIND: Final = \"star\"`",
                        ),
                    );
                }
                SyntaxKind::FunctionDefinition => {
                    if let Some(name) = self.tree.child(statement, Role::Name) {
                        slots.extend(self.slot(statement, name));
                        methods.push(Item::new(self.db, self.package, self.file, name));
                    }
                }
                _ => {}
            }
        }
        fields.extend(slots);
        Declaration::Struct {
            fields,
            copy,
            error: base == Base::Error,
            methods,
            traits,
        }
    }

    /// The slot that keeps the value of the method `method`, named by the node `name`, when it is
    /// marked `@cached_property`: a list of one list, empty until the property is first read.
    fn slot(&mut self, method: NodeId, name: NodeId) -> Option<Field<'db>> {
        if !crate::properties::is_marked_kept(self.tree, self.text, method) {
            return None;
        }
        let returns = self.tree.child(method, Role::Returns)?;
        // The method's own declaration reports an annotation that does not fit.
        let before = self.diagnostics.len();
        let value = match self.lower(returns) {
            // An error is not kept: the next read tries again.
            ty if let &TypeKind::Fallible { value, .. } = ty.kind(self.db) => value,
            ty => ty,
        };
        self.diagnostics.truncate(before);
        let list = |ty| Type::new(self.db, TypeKind::List(ty));
        Some(Field {
            name: format!("{}()", self.tree.text(name, self.text)),
            ty: list(list(value)),
            embedded: false,
            default: false,
            kept: true,
        })
    }

    /// Reports the field `name` of type `ty`, written at `annotation`, of the class `class`
    /// declared `Copy`, when `ty` is not a copy type (card 100): a `Copy` struct is copied by
    /// its bits, so a `str`, a list or an array in it would have two owners and be freed
    /// twice. A tuple or a `T | None` of copy types is one too. A field of a generic struct
    /// passes when some type arguments make it a copy type, as `value: V` does: the struct then
    /// copies for those arguments only (decision 0090).
    fn copy_field(&mut self, class: NodeId, name: &str, ty: Type<'db>, annotation: NodeId) {
        let parameters = crate::outline::type_parameters(self.tree, class);
        if crate::copy_types::copies_for_some(self.db, ty, self.file, &parameters) {
            return;
        }
        let class_name = self
            .tree
            .child(class, Role::Name)
            .map_or("", |class_name| self.tree.text(class_name, self.text));
        let shown = ty.display(self.db).to_string();
        let message = format!(
            "`{class_name}` is declared `Copy`, but its field `{name}` has type `{shown}`, which is not a copy type"
        );
        let hint = "remove `Copy`; the struct then moves, and `.copy()` is written where a second \
                    one is wanted";
        self.error(annotation, &message, "not a copy type", Some(hint));
    }

    /// An enum: its variants' names and values, in order. An enum has no methods in version 0, so
    /// it cannot implement a trait yet. No two members may have one value (the `enum_values`
    /// module).
    fn enumeration(&mut self, class: NodeId) -> Declaration<'db> {
        for (base, _) in self.named_traits(class) {
            self.error(
                base,
                "an enum cannot implement a trait in version 0",
                "a trait",
                Some("enums have no methods yet, so they cannot define a trait's methods"),
            );
        }
        let statements: Vec<NodeId> = self.tree.children_with(class, Role::Body).collect();
        for statement in statements {
            if self.tree.kind(statement) == SyntaxKind::AnnotatedAssign {
                self.error(
                    statement,
                    "an enum member has a value, not a type",
                    "not an enum member",
                    Some("write a member as `PERIODIC = 1`"),
                );
            }
        }
        let (variants, values) = self.members(class).into_iter().unzip();
        Declaration::Enum { variants, values }
    }

    /// A constant, `N: Final = 64` or `DT: Final[f32] = 0.005`: its type and value.
    fn constant_declaration(&mut self, statement: NodeId) -> Declaration<'db> {
        let declared = self
            .tree
            .child(statement, Role::Annotation)
            .and_then(|annotation| self.final_type(annotation));
        let Some(value) = self.tree.child(statement, Role::Value) else {
            self.error(
                statement,
                "a constant needs a value",
                "no value",
                Some("for example `N: Final = 64`"),
            );
            return Declaration::Constant {
                ty: declared.unwrap_or_else(|| self.unknown()),
                value: None,
            };
        };
        let literal = match self.tree.kind(value) {
            SyntaxKind::StringLiteral => Some(TypeKind::Str),
            SyntaxKind::True | SyntaxKind::False => Some(TypeKind::Primitive(Primitive::Bool)),
            _ => None,
        };
        if let Some(kind) = literal {
            let ty = Type::new(self.db, kind);
            if let Some(declared) = declared
                && declared != ty
                && declared.kind(self.db) != &TypeKind::Unknown
            {
                return self.mismatch(value, declared);
            }
            return Declaration::Constant { ty, value: None };
        }
        if let Some(quantity) = self.quantity_declaration(value, declared) {
            return quantity;
        }
        if let Some(unit) = self.unit_declaration(value) {
            return unit;
        }
        let computed = self.evaluate(value);
        let (ty, value) = match (declared, computed) {
            (_, None) => (declared.unwrap_or_else(|| self.unknown()), None),
            (None, Some(computed)) => {
                let primitive = match computed {
                    Value::Integer(_) => Primitive::Integer(Integer::I64),
                    Value::Float(_) => Primitive::Float(Float::F64),
                };
                let ty = Type::new(self.db, TypeKind::Primitive(primitive));
                (ty, Some(computed))
            }
            (Some(declared), Some(computed)) => match self.conform(declared, computed, value) {
                Some(converted) => (declared, Some(converted)),
                None => (declared, None),
            },
        };
        Declaration::Constant { ty, value }
    }

    /// The `T` in `Final[T]`, or `None` for a bare `Final`.
    fn final_type(&mut self, annotation: NodeId) -> Option<Type<'db>> {
        if self.tree.kind(annotation) != SyntaxKind::Subscript {
            return None;
        }
        let index = self.tree.child(annotation, Role::Index)?;
        Some(self.lower(index))
    }

    /// `value`, computed for a constant declared as `declared`, converted to that type: an
    /// integer becomes a float for a float type, and a float rounds to `f32` for an `f32`. Reports
    /// a value that does not fit and returns `None`.
    fn conform(&mut self, declared: Type<'db>, value: Value, node: NodeId) -> Option<Value> {
        match (declared.kind(self.db), value) {
            (TypeKind::Unknown, _) => None,
            (TypeKind::Primitive(Primitive::Integer(integer)), Value::Integer(number)) => {
                if fits(*integer, number) {
                    return Some(value);
                }
                let message = format!("`{number}` does not fit in `{}`", integer.name());
                self.error(node, &message, "out of range", None);
                None
            }
            (TypeKind::Primitive(Primitive::Float(float)), _) => {
                let number = match value {
                    Value::Integer(number) => to_float(number),
                    Value::Float(bits) => f64::from_bits(bits),
                };
                let number = match float {
                    Float::F32 => round_to_f32(number),
                    Float::F64 => number,
                };
                Some(Value::Float(number.to_bits()))
            }
            _ => {
                self.mismatch(node, declared);
                None
            }
        }
    }

    /// Reports a constant's value that is not of its declared type.
    fn mismatch(&mut self, node: NodeId, declared: Type<'db>) -> Declaration<'db> {
        let message = format!("this value is not of type `{}`", declared.display(self.db));
        self.error(node, &message, "wrong type for the constant", None);
        Declaration::Constant {
            ty: declared,
            value: None,
        }
    }
}

/// The declaration given to an alias or constant defined in terms of itself, such as
/// `A: Final = B + 1` with `B: Final = A`, so the cycle ends with one error and unknown types.
pub(crate) fn cyclic<'db>(lowerer: &mut Lowerer<'db>, entry: &Entry) -> Declaration<'db> {
    let name = lowerer.tree.text(entry.name, lowerer.text).to_owned();
    let message = format!("`{name}` is defined in terms of itself");
    let unknown = lowerer.error(
        entry.name,
        &message,
        "refers back to itself",
        Some("an alias or constant cannot depend on its own value"),
    );
    match entry.kind {
        Kind::Constant => Declaration::Constant {
            ty: unknown,
            value: None,
        },
        _ => Declaration::Alias(unknown),
    }
}

/// The errors of a lowerer, for a declaration built outside [`Lowerer::declare`].
pub(crate) fn finish<'db>(lowerer: Lowerer<'db>, declaration: Declaration<'db>) -> Checked<'db> {
    let diagnostics: Vec<Diagnostic> = lowerer.diagnostics;
    Checked {
        declaration,
        diagnostics,
    }
}

/// The type that something called `name` most likely has, for the note that asks for it: that of
/// the number, text, `bool`, list or `None` that `value` writes, else the one the name suggests.
pub(crate) fn example_type(tree: &SyntaxTree, value: Option<NodeId>, name: &str) -> &'static str {
    match value.map(|value| tree.kind(value)) {
        Some(SyntaxKind::Integer) => "int",
        Some(SyntaxKind::StringLiteral | SyntaxKind::FormattedString) => "str",
        Some(SyntaxKind::True | SyntaxKind::False) => "bool",
        Some(SyntaxKind::List) => "list[f64]",
        Some(SyntaxKind::None) => "f64 | None",
        _ => named_type(name),
    }
}

/// The type a value called `name` most often has, for a note's example: a `str` for words that
/// name a text or a file, an `int` for a count or a place, and `f64` otherwise.
fn named_type(name: &str) -> &'static str {
    match name.rsplit('_').next().unwrap_or(name) {
        "path" | "file" | "filename" | "folder" | "directory" | "name" | "text" | "line"
        | "word" | "message" | "title" | "label" | "url" | "pattern" | "prefix" | "suffix"
        | "command" | "prompt" | "key" | "owner" => "str",
        "n" | "i" | "j" | "k" | "count" | "index" | "size" | "limit" => "int",
        "names" | "words" | "lines" | "paths" | "files" => "list[str]",
        "values" | "numbers" | "data" | "items" => "list[f64]",
        _ => "f64",
    }
}
