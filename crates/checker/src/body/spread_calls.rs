//! `*args` in a call (the decision 0026 amendment): a tuple's elements passed one by one to a
//! `Callable`, so a callback takes `SciPy`'s `args=` as parameters of its own.
//!
//! `fun(t, y, *args)` is allowed when `fun` is a value of a `Callable` type, `*args` is the
//! last argument and no keyword follows, and `args` is a tuple. In a generic body `args` is a
//! `tuple[*Ts]` and `fun` a `Callable[[f64, S, *Ts], S]`: the same pack ends both, so the call
//! fits whatever `Ts` an instance binds. Outside one, `args` has a known tuple type and its
//! elements are checked against the parameters left. Every other `*` in a call is an error:
//! a star on a list, `f(*xs)`, and on a named function's call, are not in the language.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use database::Definition;
use syntax::{NodeId, Operator, Role, SyntaxKind};
use types::{Callee, Key, Mode, Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// The position of the first `*value` among `arguments`, if any.
    pub(super) fn starred(&self, arguments: &Arguments) -> Option<usize> {
        arguments
            .positional
            .iter()
            .position(|&argument| self.tree.kind(argument) == SyntaxKind::Starred)
    }

    /// The error for a `*value` among `arguments` of a call whose callee, `function` resolved
    /// to `resolved`, is not a value: a named function, a class or a method. Only a call of a
    /// local or of an expression's value takes `*args`.
    pub(super) fn star_outside_value(
        &mut self,
        function: NodeId,
        resolved: Option<&Definition>,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let value = matches!(resolved, Some(Definition::Local(_)) | None)
            && self.tree.kind(function) != SyntaxKind::Attribute;
        let star = self.starred(arguments).filter(|_| !value)?;
        if let Some(Definition::Builtin(name)) = resolved
            && let Some(ty) = self.starred_built_in(name, arguments)
        {
            return Some(ty);
        }
        let argument = arguments.positional[star];
        let Some((note, parts)) = self.repeated_product(function, argument) else {
            return Some(self.misplaced_star(argument, arguments));
        };
        // The product of a list and a number is not looked at: an error in it, about a copy of the
        // list, would lead away from `repeat=`.
        for part in parts {
            self.expression(part, None);
        }
        let message = "`*` unpacking in a call is not supported here";
        Some(self.lowerer.error(argument, message, "", Some(&note)))
    }

    /// The note for `product(*[signs] * n)`, a call of `function` with the starred `argument`:
    /// `product` takes the number of times itself, as Python's does (roadmap 1.14.81). `None` for
    /// any other call. With it, the two parts the call keeps, `signs` and `n`.
    fn repeated_product(
        &self,
        function: NodeId,
        argument: NodeId,
    ) -> Option<(String, [NodeId; 2])> {
        let name = self.quoted(function);
        let repeated = self.tree.children(argument).next()?;
        if name.rsplit('.').next() != Some("product")
            || self.tree.kind(repeated) != SyntaxKind::BinaryOperation
            || self.tree.node(repeated).operator() != Operator::Multiply
        {
            return None;
        }
        let sides: Vec<NodeId> = self.tree.children(repeated).collect();
        let [list, times] = sides[..] else {
            return None;
        };
        let items: Vec<NodeId> = self.tree.children(list).collect();
        let ([item], SyntaxKind::List) = (&items[..], self.tree.kind(list)) else {
            return None;
        };
        let note = format!(
            "say how many times: `{name}({}, repeat={})`",
            self.quoted(*item),
            self.quoted(times)
        );
        Some((note, [*item, times]))
    }

    /// The error for a `*value` among `arguments` of a call of the built-in `name`, whose note
    /// says how to do the same; `None` when there is none, or no such note.
    pub(super) fn starred_built_in(
        &mut self,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let star = self.starred(arguments)?;
        let note = super::python_notes::starred_built_in(name)?;
        self.untyped(arguments);
        let message = format!("`{name}` cannot take the items of a value as its arguments");
        Some(self.lowerer.error(
            arguments.positional[star],
            &message,
            "`*` is not supported here",
            Some(note),
        ))
    }

    /// The error for a `*value` argument where a call cannot take one: any call but a
    /// `Callable` value's, or one whose star is not last.
    pub(super) fn misplaced_star(&mut self, argument: NodeId, arguments: &Arguments) -> Type<'db> {
        self.untyped(arguments);
        let only = "only a tuple, as the last argument of a call to a `Callable` value, is \
                    unpacked: `fun(t, y, *args)`; pass each other argument by position or by name";
        let value = self.tree.children(argument).next();
        let named = value.filter(|&value| self.tree.kind(value) == SyntaxKind::Name);
        let note = named.map_or_else(
            || only.to_owned(),
            |value| {
                let name = self.quoted(value);
                format!("{only}, such as `{name}[0], {name}[1]`")
            },
        );
        self.lowerer.error(
            argument,
            "`*` unpacking in a call is not supported here",
            "",
            Some(&note),
        )
    }

    /// `fun(arguments, *args)`, where `fun` is a `Callable` with the parameters of `signature`
    /// (see [`value_signature`](super::value_calls::value_signature)), and the star is at
    /// `star` among the positional arguments. The tuple's elements are borrowed, so a parameter
    /// they fill that is `InOut` or `Owned` is reported as not built yet.
    pub(super) fn spread_call(
        &mut self,
        node: NodeId,
        callee: &str,
        signature: &Signature<'db>,
        arguments: &Arguments,
        star: usize,
    ) -> Type<'db> {
        let parameters: Vec<Type<'db>> = signature.parameters.iter().map(|p| p.ty).collect();
        let parameters = parameters.as_slice();
        let starred = arguments.positional[star];
        if star + 1 != arguments.positional.len() || !arguments.keywords.is_empty() {
            return self.misplaced_star(starred, arguments);
        }
        let Some(value) = self.tree.child(starred, Role::Value) else {
            return self.misplaced_star(starred, arguments);
        };
        // The arguments before the star are checked first, as the call computes them, so a
        // move among them is seen by an error the spread raises (roadmap 1.9.1085): `cb([xs],
        // *(fail(),))` moves `xs` before `fail` runs. A spread of a variable or its field
        // raises nothing, and is checked first so that `cb(t, *t)` is the one overlap error
        // below. When the arguments outnumber the parameters, the call cannot fit and is
        // checked after the spread, as an arity error.
        let plain = self.is_plain_path(value);
        let early = (!plain && star <= parameters.len())
            .then(|| self.typed_before(node, callee, signature, star, arguments));
        let typed_before = early.is_some();
        let tuple = self.expression(value, None);
        let spread: Vec<Type<'db>> = match tuple.kind(self.db) {
            TypeKind::Tuple(items) => items.clone(),
            TypeKind::Unknown => return self.untyped_unless(typed_before, arguments, star),
            _ => {
                self.untyped_unless(typed_before, arguments, star);
                let message = format!(
                    "`*` unpacks a tuple, and `{}` is a `{}`",
                    self.tree.text(value, self.text),
                    self.show(tuple)
                );
                return self.lowerer.error(
                    value,
                    &message,
                    "not a tuple",
                    Some("pass a tuple, `args=(10.0, 28.0)`, or each argument by position"),
                );
            }
        };
        // What the elements fill: the parameters after the arguments written before the star.
        let fixed = parameters.get(..star).unwrap_or(parameters);
        let rest = parameters.get(star..).unwrap_or_default();
        if rest != spread.as_slice() {
            self.untyped_unless(typed_before, arguments, star);
            let message = format!(
                "`{callee}` takes {} after the arguments before `*`, and `*{}` gives {}",
                self.listed(rest),
                self.tree.text(value, self.text),
                self.listed(&spread)
            );
            return self.lowerer.error(starred, &message, "does not fit", None);
        }
        let filled = signature.parameters.get(star..).unwrap_or_default();
        if let Some(moded) = filled.iter().find(|p| p.mode != Mode::Borrow) {
            self.untyped_unless(typed_before, arguments, star);
            let wrapper = if moded.mode == Mode::InOut {
                "InOut"
            } else {
                "Owned"
            };
            let message = format!(
                "`*{}` fills {}, which is `{wrapper}`, and a tuple's element passed that way is \
                 not built yet",
                self.tree.text(value, self.text),
                moded.name
            );
            return self.lowerer.error(
                starred,
                &message,
                "not built yet",
                Some("pass that argument by position, before the `*`"),
            );
        }
        let before = before(arguments, star);
        let (ty, signature) = early
            .unwrap_or_else(|| self.typed_before(node, callee, signature, fixed.len(), arguments));
        // The tuple spread is read by the call too, so an argument before the star that the
        // call changes or moves cannot overlap it (roadmap 1.9.934): `cb(t, *t)` with `t`
        // passed `Owned` freed the tuple the spread elements still pointed into. Each pair
        // with the spread is checked; `check_call` checked the pairs before it.
        let tuple = self.typed.expression(value).unwrap_or(ty);
        for (&argument, parameter) in before.positional.iter().zip(&signature.parameters) {
            let Some(found) = self.typed.expression(argument) else {
                continue;
            };
            let passed = Passed {
                node: argument,
                mode: parameter.mode,
                ty: found,
            };
            let spread = Passed {
                node: value,
                mode: Mode::Borrow,
                ty: tuple,
            };
            self.overlapping(&[passed, spread]);
        }
        // Lowering passes the arguments the call records, so the star goes last among them.
        if let Some(call) = self.typed.calls.get_mut(&Key(node)) {
            call.arguments.push(Some(Key(starred)));
        }
        ty
    }

    /// Checks the call's arguments before the star against the first `count` parameters of
    /// `signature`, and gives the call's type with the signature they were checked against.
    fn typed_before(
        &mut self,
        node: NodeId,
        callee: &str,
        signature: &Signature<'db>,
        count: usize,
        arguments: &Arguments,
    ) -> (Type<'db>, Signature<'db>) {
        let signature = Signature {
            type_parameters: Vec::new(),
            parameters: signature
                .parameters
                .get(..count)
                .unwrap_or_default()
                .to_vec(),
            returns: signature.returns,
            borrows: false,
        };
        let star = arguments.positional.len() - 1;
        let before = before(arguments, star);
        let ty = self.check_call(node, callee, &signature, None, Callee::Value, &before);
        (ty, signature)
    }

    /// Whether `node` is a variable or a field of one, `t` or `p.args`, which computing
    /// cannot raise.
    fn is_plain_path(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Name => true,
            SyntaxKind::Attribute => self
                .tree
                .child(node, Role::Value)
                .is_some_and(|value| self.is_plain_path(value)),
            _ => false,
        }
    }

    /// Types the positional arguments before the star with no expectation, unless `typed`
    /// says the call's check typed them already, and gives the call an unknown type.
    fn untyped_unless(&mut self, typed: bool, arguments: &Arguments, star: usize) -> Type<'db> {
        if typed {
            return self.lowerer.unknown();
        }
        self.untyped_before(arguments, star)
    }

    /// Types the positional arguments before the star with no expectation, and gives the call
    /// an unknown type.
    fn untyped_before(&mut self, arguments: &Arguments, star: usize) -> Type<'db> {
        let before = Arguments {
            positional: arguments.positional[..star].to_vec(),
            keywords: arguments.keywords.clone(),
        };
        self.untyped(&before)
    }

    /// `types` as a diagnostic names them: `(f64, f64)`, or `nothing`.
    fn listed(&self, types: &[Type<'db>]) -> String {
        if types.is_empty() {
            return "nothing".to_owned();
        }
        let shown: Vec<String> = types.iter().map(|&ty| self.show(ty)).collect();
        format!("({})", shown.join(", "))
    }

    /// Checks `default`, the default of a parameter of type `ty`, when `ty` is `tuple[*Ts]`,
    /// and says whether it was: the one generic parameter that may have a default, and only
    /// `()`, which leaves `Ts` empty.
    pub(super) fn variadic_default(&mut self, default: NodeId, ty: Type<'db>) -> bool {
        let TypeKind::Tuple(items) = ty.kind(self.db) else {
            return false;
        };
        let pack = |item: &Type<'db>| matches!(item.kind(self.db), TypeKind::Unpacked(_));
        if !matches!(items.as_slice(), [only] if pack(only)) {
            return false;
        }
        let empty = self.tree.kind(default) == SyntaxKind::Tuple
            && self.tree.children(default).next().is_none();
        if !empty {
            self.lowerer.error(
                default,
                "a `tuple[*Ts]` parameter defaults only to `()`",
                "not `()`",
                Some("leaving the argument out passes no extra arguments: `args: tuple[*Ts] = ()`"),
            );
        }
        true
    }
}

/// The positional arguments of `arguments` before the star at `star`, which a spread call
/// checks against the parameters they fill.
fn before(arguments: &Arguments, star: usize) -> Arguments {
    Arguments {
        positional: arguments.positional[..star].to_vec(),
        keywords: Vec::new(),
    }
}
