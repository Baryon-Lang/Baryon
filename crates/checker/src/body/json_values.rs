//! What `json.dumps` and `json.dump` write (decision 0110, roadmap 3.29.4).
//!
//! Python writes any value built of texts, numbers, lists and dicts. The library's functions take
//! a `json.Value`, so an argument of another type is made into one: lowering does it from the
//! argument's type. A list, a tuple or a dict written in the call may mix types,
//! `json.dumps({"name": name, "mag": 1.5})`, which no `dict` of the language can, so it is a
//! `Value` itself: [`TypedBody::json_displays`](types::TypedBody::json_displays) lists it, and
//! those written inside it. A dict display with a `**` part is an ordinary dict. Every item is only
//! read.

use super::Body;
use super::calls::Arguments;
use super::operator_methods::{Method, Operand};
use super::overloads::Given;
use super::relations::is_unknown;
use database::{File, library_module};
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Key, Parameter, Primitive, Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports the class among the arguments `given` of `callee`, a function of `json` in `file`,
    /// that no overload reads: one that is no `json.Record`. `None` when no class is passed.
    pub(super) fn not_a_record(
        &mut self,
        callee: &str,
        file: File,
        given: &[(Option<String>, Given<'db>)],
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        if library_module(file.source(self.db).name()) != Some("json") {
            return None;
        }
        let nodes = arguments.positional.iter().copied();
        let nodes = nodes.chain(arguments.keywords.iter().map(|&(_, value)| value));
        let (node, class) = nodes
            .zip(given)
            .find_map(|(node, (_, given))| Some((node, self.class_passed(given.ty)?)))?;
        let shown = self.show(class);
        let hint = match class.kind(self.db) {
            TypeKind::Struct(_) => {
                format!("name it where the class is declared: `class {shown}(Struct, json.Record)`")
            }
            _ => format!(
                "a list or a dict of records is read into, `list[Star]`; read anything else as a \
                 value, `{callee}(...)` with nothing after the text or the file"
            ),
        };
        let message = format!("`{callee}` cannot read a `{shown}`");
        Some(
            self.lowerer
                .error(node, &message, "not a record", Some(&hint)),
        )
    }

    /// Whether `parameter`, of a function in `file`, is what one of the functions of `json`
    /// writes.
    pub(super) fn takes_json(&self, parameter: &Parameter<'db>, file: Option<File>) -> bool {
        file.is_some_and(|file| {
            matches!(
                library_module(file.source(self.db).name()),
                Some("json" | "json_value")
            )
        }) && self.is_json_value(parameter.ty)
    }

    /// Whether `ty` is `json.Value`. It looks at the type alone, so a program that has none never
    /// reads the library's file.
    fn is_json_value(&self, ty: Type<'db>) -> bool {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return false;
        };
        let source = nominal.file.source(self.db);
        library_module(source.name()) == Some("json_value")
            && self
                .db
                .parse(nominal.file)
                .tree()
                .text(nominal.name, source.text())
                == "Value"
    }

    /// The one of `candidates`, overloads of a method of `json.Value` whose first `skip`
    /// parameters are not arguments, that takes something JSON holds and as many arguments as the
    /// call gives, such as `data.get("name", "")`. It is told by their number, since a `Value` is
    /// made of the argument, whose own type fits no parameter.
    pub(super) fn json_method(
        &self,
        candidates: &[Method<'db>],
        skip: usize,
        arguments: &Arguments,
    ) -> Option<Method<'db>> {
        let given = arguments.positional.len() + arguments.keywords.len();
        let mut fitting = candidates
            .iter()
            .filter(|(_, signature)| signature.parameters.len() == skip + given);
        let only = fitting.next().filter(|_| fitting.next().is_none())?;
        let file = Some(only.0.file(self.db));
        only.1.parameters[skip..]
            .iter()
            .any(|parameter| self.takes_json(parameter, file))
            .then(|| only.clone())
    }

    /// Checks the argument `argument` of a function of `json` that writes `parameter`, and
    /// returns its type.
    pub(super) fn json_argument(
        &mut self,
        argument: NodeId,
        parameter: &Parameter<'db>,
    ) -> Type<'db> {
        self.json_part(argument, parameter.ty);
        self.typed
            .expressions
            .get(&Key(argument))
            .copied()
            .unwrap_or(parameter.ty)
    }

    /// Checks `node`, which goes into JSON whose type is `value`: a display, whose parts are
    /// checked the same way, or a value of a type JSON holds.
    fn json_part(&mut self, node: NodeId, value: Type<'db>) {
        let display = match self.tree.kind(node) {
            SyntaxKind::List | SyntaxKind::Tuple => true,
            // `{**settings, "n": 1}` joins two dicts of one type, as it does elsewhere (roadmap
            // 1.9.2258).
            SyntaxKind::Dictionary => self
                .tree
                .children_with(node, Role::Item)
                .all(|item| self.tree.child(item, Role::Key).is_some()),
            _ => false,
        };
        if display {
            self.typed.json_displays.insert(Key(node));
        }
        let found = self.expression(node, None);
        if is_unknown(self.db, found) || found == value || self.json_holds(found, value) {
            return;
        }
        let message = format!(
            "JSON has no form for a value of type `{}`",
            self.show(found)
        );
        let hint = match found.kind(self.db) {
            TypeKind::Array { .. } | TypeKind::Fixed { .. } => {
                "write its numbers as a list, `[x for x in values]`"
            }
            TypeKind::Struct(_) => {
                "a class that names `json.Record` can be written: `class Star(Struct, \
                 json.Record)`"
            }
            TypeKind::Dict { .. } if found.set_item(self.db).is_some() => {
                "JSON has no sets, as in Python; write the elements as a list, `sorted(names)`"
            }
            _ => {
                "JSON holds text, numbers, `bool`, `None`, lists, tuples, dicts whose keys are \
                 text or whole numbers, and classes that name `json.Record`"
            }
        };
        self.lowerer
            .error(node, &message, "cannot be written", Some(hint));
    }

    /// The type of the list, tuple or dict display `node` in JSON, after checking its parts.
    pub(super) fn json_display(&mut self, node: NodeId) -> Type<'db> {
        let Some(value) = self.library_class_in("json_value", "Value") else {
            return self.lowerer.unknown();
        };
        let items: Vec<NodeId> = self.tree.children_with(node, Role::Item).collect();
        for item in items {
            if self.tree.kind(node) != SyntaxKind::Dictionary {
                self.json_part(item, value);
                continue;
            }
            let key = self.tree.child(item, Role::Key);
            let (Some(key), Some(part)) = (key, self.tree.child(item, Role::Value)) else {
                continue;
            };
            let found = self.expression(key, None);
            if !is_unknown(self.db, found) && !self.names_in_json(found) {
                let message = format!("a name in JSON is text, found `{}`", self.show(found));
                self.lowerer.error(key, &message, "not text", None);
            }
            self.json_part(part, value);
        }
        value
    }

    /// How a program reads what it expects from a `json.Value`, `value` as the program writes it,
    /// when `ty` is that class and it stands where a value of type `wanted` does.
    pub(super) fn json_note(
        &self,
        ty: Type<'db>,
        value: &str,
        wanted: Option<Type<'db>>,
    ) -> Option<String> {
        if !self.is_json_value(ty) {
            return None;
        }
        let reads = match wanted.map(|wanted| wanted.kind(self.db)) {
            Some(TypeKind::Str) => "str",
            Some(TypeKind::Primitive(Primitive::Bool)) => "bool",
            Some(TypeKind::Primitive(Primitive::Integer(_))) => "int",
            None | Some(TypeKind::Primitive(Primitive::Float(_))) => "float",
            Some(TypeKind::List(_) | TypeKind::Dict { .. } | TypeKind::Struct(_)) => {
                let wanted = wanted.map(|wanted| self.show(wanted)).unwrap_or_default();
                return Some(format!(
                    "a `json.Value` holds whatever the text held; `json.loads(text, {wanted})` and \
                     `json.load(file, {wanted})` read that type, where a class of yours names \
                     `json.Record`"
                ));
            }
            _ => return None,
        };
        Some(format!(
            "a `json.Value` holds whatever the text held; say what you expect: `{reads}({value})`"
        ))
    }

    /// The [`json_note`](Self::json_note) for the operand of an operator that is a `json.Value`,
    /// when one is.
    pub(super) fn json_operand(&self, left: Operand<'db>, right: Operand<'db>) -> Option<String> {
        let note = |value: Operand<'db>, other: Operand<'db>| {
            let number = matches!(
                other.1.kind(self.db),
                TypeKind::Str | TypeKind::Primitive(_)
            );
            self.json_note(value.1, &self.quoted(value.0), number.then_some(other.1))
        };
        note(left, right).or_else(|| note(right, left))
    }

    /// Reports `value is None`, the comparison link `node`, of a `json.Value`, which is never `None`.
    /// Nothing for any other comparison, `value operator other`.
    pub(super) fn json_is_none(
        &mut self,
        node: NodeId,
        operator: Operator,
        value: Operand<'db>,
        other: Type<'db>,
    ) {
        if !matches!(operator, Operator::Is | Operator::IsNot)
            || !matches!(other.kind(self.db), TypeKind::None)
            || !self.is_json_value(value.1)
        {
            return;
        }
        let hint = format!(
            "ask for JSON's `null`: `{}.is_null()`",
            self.quoted_value(value.0)
        );
        self.lowerer.error(
            node,
            "a `json.Value` is never `None` itself",
            "always the same answer",
            Some(&hint),
        );
    }

    /// Whether a key of type `ty` can be a name in JSON: text, or a whole number, which Python
    /// writes as text.
    fn names_in_json(&self, ty: Type<'db>) -> bool {
        matches!(
            ty.kind(self.db),
            TypeKind::Str | TypeKind::Primitive(Primitive::Integer(_))
        )
    }

    /// Whether lowering makes a `json.Value`, the type `value`, from a value of type `ty`.
    fn json_holds(&self, ty: Type<'db>, value: Type<'db>) -> bool {
        match ty.kind(self.db) {
            // A `set` is stored as a dict with no values, and JSON has no form for one.
            TypeKind::Dict { .. } if ty.set_item(self.db).is_some() => false,
            TypeKind::Str | TypeKind::None => true,
            TypeKind::Primitive(primitive) => !matches!(primitive, Primitive::Complex(_)),
            TypeKind::Optional(inner) | TypeKind::List(inner) => self.json_holds(*inner, value),
            TypeKind::Tuple(items) => items.iter().all(|&item| self.json_holds(item, value)),
            &TypeKind::Dict { key, value: held } => {
                self.names_in_json(key) && self.json_holds(held, value)
            }
            TypeKind::Struct(_) => {
                ty == value || crate::records::is_record(self.db, self.lowerer.package, ty)
            }
            _ => false,
        }
    }
}
