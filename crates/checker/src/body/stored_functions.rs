//! Function values where version 0 cannot keep them (decision 0026): given to a plain type
//! parameter, held in a list, or chosen between when the program runs.
//!
//! A function is a value of its own type, and what calls it is compiled once per function, so
//! which one a name holds is known when compiling. A `Callable` parameter, a local and a tuple keep
//! that; the places here would need a function value at run time. Each once passed the checker and
//! stopped in a later stage, as "this is a compiler bug" or a type the backend does not compile
//! (roadmap 1.9.1347, 1.9.1348 and 1.9.2050). A dict's functions are reported by the `dicts`
//! module, and a `Callable` inside an annotation by [`callables`](crate::callables).
//!
//! ```text
//! error: `apply` cannot take a function for `x` in version 0
//!  --> main.byn:9:17
//!   |
//! 9 |     print(apply(inc))
//!   |                 ^^^ a function
//!   = note: `x` has a type parameter as its type; declare it as a `Callable`, ...
//! ```

use super::{Body, relations};
use database::Definition;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Callee, Declaration, Key, Type, TypeKind};

impl<'db> Body<'db> {
    /// Reports each list of functions, and each function given where a call's callee declares a
    /// type parameter of its own, in the order written. Runs once the body is checked, when every
    /// call is resolved, and only on a body without errors, since a mismatch between functions
    /// already names its cause.
    ///
    /// Cost: one look at each call and each expression of the body.
    pub(super) fn stored_functions(&mut self) {
        if !self.lowerer.diagnostics.is_empty() {
            return;
        }
        let lists = self.typed.expressions.iter().filter(|&(&Key(node), ty)| {
            matches!(ty.kind(self.db), TypeKind::List(_))
                && matches!(
                    self.tree.kind(node),
                    SyntaxKind::List | SyntaxKind::ListComprehension
                )
                && self.items_are_functions(*ty)
        });
        let mut found: Vec<(NodeId, Option<String>)> =
            lists.map(|(&Key(node), _)| (node, None)).collect();
        for (&Key(node), call) in &self.typed.calls {
            let (item, class) = match call.callee {
                Callee::Function(item) | Callee::Method(item) => (item, false),
                Callee::Constructor(item) => (item, true),
                Callee::Conversion(_) | Callee::Builtin(_) | Callee::Value => continue,
            };
            let declared: Vec<(&str, Type<'db>)> = match &self.db.declaration(item).declaration {
                Declaration::Function(signature) => signature
                    .parameters
                    .iter()
                    .map(|parameter| (parameter.name.as_str(), parameter.ty))
                    .collect(),
                Declaration::Struct { fields, .. } => fields
                    .iter()
                    .map(|field| (field.name.as_str(), field.ty))
                    .collect(),
                _ => continue,
            };
            for ((name, ty), argument) in declared.into_iter().zip(&call.arguments) {
                let Some(Key(argument)) = *argument else {
                    continue;
                };
                let given = self.typed.expressions.get(&Key(argument));
                if !matches!(ty.kind(self.db), TypeKind::Callable { .. })
                    && relations::is_open(self.db, ty)
                    && given.is_some_and(|given| {
                        matches!(
                            given.kind(self.db),
                            TypeKind::Function { .. } | TypeKind::Callable { .. }
                        )
                    })
                {
                    let file = item.file(self.db);
                    let text = file.source(self.db).text();
                    let tree = self.db.parse(file).tree();
                    let callee = match tree.text(item.name(self.db), text) {
                        // The class, as the call names it.
                        "__init__" => self
                            .tree
                            .child(node, Role::Function)
                            .map_or("__init__", |function| self.tree.text(function, self.text)),
                        name => name,
                    };
                    let verb = if class { "hold" } else { "take" };
                    found.push((
                        argument,
                        Some(format!(
                            "`{callee}` cannot {verb} a function for `{name}` in version 0"
                        )),
                    ));
                }
            }
        }
        found.sort_by_key(|&(node, _)| self.tree.span(node).start());
        for (node, message) in found {
            match message {
                Some(message) => self.lowerer.error(
                    node,
                    &message,
                    "a function",
                    Some(
                        "a type parameter stands for a value kept when the program runs, which a \
                         function is not (decision 0026); a parameter written as a `Callable` \
                         takes one",
                    ),
                ),
                None => self.lowerer.error(
                    node,
                    "a list cannot hold a function in version 0",
                    "its items are functions",
                    Some(
                        "choose the function with `if` or `match` where it is called \
                         (decision 0026)",
                    ),
                ),
            };
        }
    }

    /// Whether `ty` is a list whose items, or its items' items, are functions. A tuple keeps the
    /// type of the function it holds, so a list of tuples that all hold one function builds
    /// (decision 0095).
    fn items_are_functions(&self, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::List(item) => match item.kind(self.db) {
                TypeKind::Function { .. } | TypeKind::Callable { .. } => true,
                _ => self.items_are_functions(*item),
            },
            _ => false,
        }
    }

    /// Whether the conditional expression whose branches `value` and `other` have the types
    /// `value_type` and `other_type` chooses between functions, after reporting it. Two different
    /// functions have different types; two `Callable` parameters of one signature do not, so those
    /// are compared by name. The same function in both branches is no choice. Tuples that hold
    /// functions are left to the check that both branches have one type.
    pub(super) fn chooses_function(
        &mut self,
        node: NodeId,
        (value, value_type): (NodeId, Type<'db>),
        (other, other_type): (NodeId, Type<'db>),
    ) -> bool {
        let received = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Callable { .. });
        let function =
            |ty: Type<'db>| received(ty) || matches!(ty.kind(self.db), TypeKind::Function { .. });
        if !function(value_type) || !function(other_type) {
            return false;
        }
        if value_type == other_type {
            if !received(value_type) {
                return false;
            }
            let first = self.branch_local(value);
            if first.is_some() && first == self.branch_local(other) {
                return false;
            }
        }
        if let (TypeKind::Function { .. }, TypeKind::Function { .. }) =
            (value_type.kind(self.db), other_type.kind(self.db))
        {
            let message = format!(
                "both branches must have one type, found {}",
                self.found_pair(value_type, other_type)
            );
            let reason = self.function_note(value_type, other_type);
            self.lowerer
                .error(node, &message, "branches differ", reason.as_deref());
            return true;
        }
        let named = |branch| self.tree.text(branch, self.text);
        let message = format!(
            "both branches must be one function, found `{}` and `{}`",
            named(value),
            named(other)
        );
        self.lowerer.error(
            node,
            &message,
            "branches differ",
            Some(
                "which function a value holds must be known when compiling (decision 0026); call \
                 each function in its own branch, `f(x) if condition else g(x)`",
            ),
        );
        true
    }

    /// The one local variable that `branch` names, through any conditional expressions nested in
    /// it whose branches all name it.
    fn branch_local(&self, branch: NodeId) -> Option<NodeId> {
        if self.tree.kind(branch) == SyntaxKind::Conditional {
            let value = self.branch_local(self.tree.child(branch, Role::Value)?)?;
            let other = self.branch_local(self.tree.child(branch, Role::Else)?)?;
            return (value == other).then_some(value);
        }
        match self.lowerer.definition(branch) {
            Some(&Definition::Local(binding)) => Some(binding),
            _ => None,
        }
    }
}
