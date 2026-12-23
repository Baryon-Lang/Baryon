//! Function values where version 0 cannot keep them (decision 0026): given to a plain type
//! parameter, held in a list, chosen between when the program runs, or read back out of a
//! struct.
//!
//! A function is a value of its own type, and what calls it is compiled once per function, so
//! which one a name holds is known when compiling. A `Callable` parameter, a local and a tuple keep
//! that; the places here would need a function value at run time. Each once passed the checker and
//! stopped in a later stage, as "this is a compiler bug" or a type the backend does not compile
//! (roadmap 1.9.1347, 1.9.1348, 1.9.1380, 1.9.1381 and 1.9.2050). A dict's functions are reported by
//! the `dicts` module, and a `Callable` inside an annotation by [`callables`](crate::callables).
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
use std::collections::BTreeSet;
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
        if found.is_empty() {
            // Where a function is kept whole, the report of that is the cause.
            return self.read_functions();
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

    /// Reports each `Callable` parameter read straight out of a struct that holds it in a tuple, as
    /// in `b = Box((f, 1))` and then `b.v[0](x)`, and each list of tuples that hold different
    /// ones. The type of the field says that it is some function of the signature, not which one,
    /// where a tuple in a local or a list is followed to `f` (roadmap 1.9.1380). A module-level
    /// function has a type of its own, which a struct keeps. A parameter unpacked from such a
    /// struct is reported too, by [`unpacked_functions`](Self::unpacked_functions).
    fn read_functions(&mut self) {
        let received = |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Callable { .. });
        let mut found: Vec<(NodeId, String)> = Vec::new();
        for (&Key(node), &ty) in &self.typed.expressions {
            if received(ty) && self.kept_in(node) {
                let text = self.tree.text(node, self.text);
                found.push((node, format!("`{text}` may be any function in version 0")));
            } else if self.tree.kind(node) == SyntaxKind::List {
                let mut items = self.tree.children_with(node, Role::Item);
                let first = items.next();
                let differing =
                    first.and_then(|first| items.find_map(|item| self.differing(first, item)));
                if let Some((first, other)) = differing {
                    let named = |node| self.tree.text(node, self.text);
                    let (first, other) = (named(first), named(other));
                    found.push((
                        node,
                        format!("list items must hold one function, found `{first}` and `{other}`"),
                    ));
                }
            }
        }
        let advice = "use the parameter itself, or put the tuple in a variable first";
        let mut found: Vec<(NodeId, String, String)> = found
            .into_iter()
            .map(|(node, message)| (node, message, advice.to_owned()))
            .collect();
        found.extend(self.unpacked_functions());
        found.sort_by_key(|&(node, ..)| self.tree.span(node).start());
        for (node, message, advice) in found {
            let note = format!(
                "which function a value holds must be known when compiling (decisions 0026 and \
                 0095); {advice}"
            );
            self.lowerer
                .error(node, &message, "not known when compiling", Some(&note));
        }
    }

    /// Each `Callable` parameter that a loop, a comprehension or a `match` unpacks straight from
    /// a struct and the body then uses, as `g` in `for g, n in jobs.items: g(n)`, with its message
    /// and what to write instead (roadmap 1.9.2077, issue #2047). One name may be unpacked from
    /// two structs that hold different functions, so its type cannot say which one it is; a name
    /// that is never used needs no function, and builds.
    fn unpacked_functions(&self) -> Vec<(NodeId, String, String)> {
        let mut unpacked: Vec<(NodeId, NodeId)> = Vec::new();
        let mut used = BTreeSet::new();
        let mut open = vec![self.function];
        while let Some(node) = open.pop() {
            open.extend(self.tree.children(node));
            let (value, targets) = match self.tree.kind(node) {
                SyntaxKind::For | SyntaxKind::Comprehension => (Role::Iterator, Role::Target),
                SyntaxKind::Match => (Role::Value, Role::Case),
                SyntaxKind::Name if self.typed.expressions.contains_key(&Key(node)) => {
                    used.extend(self.received_local(node));
                    continue;
                }
                _ => continue,
            };
            let Some(place) = self
                .tree
                .child(node, value)
                .map(|value| self.forward(value))
            else {
                continue;
            };
            if self.kept_in(place) {
                for target in self.tree.children_with(node, targets) {
                    let pattern = self.tree.child(target, Role::Pattern).unwrap_or(target);
                    self.unpacked_names(pattern, place, &mut unpacked);
                }
            }
        }
        unpacked
            .into_iter()
            .filter(|&(name, _)| {
                self.received_local(name)
                    .is_some_and(|binding| used.contains(&binding))
            })
            .map(|(name, place)| {
                let text = |node| self.tree.text(node, self.text);
                (
                    name,
                    format!("`{}` may be any function in version 0", text(name)),
                    format!(
                        "put `{0}` in a variable first, as in `items = {0}`, and unpack that",
                        text(place)
                    ),
                )
            })
            .collect()
    }

    /// Adds each name that the loop target or pattern `target` binds, at any depth, with the
    /// `place` it is unpacked from.
    fn unpacked_names(&self, target: NodeId, place: NodeId, names: &mut Vec<(NodeId, NodeId)>) {
        let mut open = vec![target];
        while let Some(node) = open.pop() {
            match self.tree.kind(node) {
                SyntaxKind::Name => names.push((node, place)),
                _ => open.extend(self.tree.children(node)),
            }
        }
    }

    /// The local that `name` names, if it holds a `Callable` parameter.
    fn received_local(&self, name: NodeId) -> Option<NodeId> {
        let Some(&Definition::Local(binding)) = self.lowerer.definition(name) else {
            return None;
        };
        let ty = self.locals.get(&binding)?;
        matches!(ty.kind(self.db), TypeKind::Callable { .. }).then_some(binding)
    }

    /// The argument of `reversed(...)`, which reads the same place; any other expression is
    /// itself.
    fn forward(&self, node: NodeId) -> NodeId {
        let reversed = self.tree.kind(node) == SyntaxKind::Call
            && self
                .tree
                .child(node, Role::Function)
                .is_some_and(|callee| self.tree.text(callee, self.text) == "reversed");
        match self.tree.child(node, Role::Arguments) {
            Some(arguments) if reversed => self.tree.children(arguments).next().unwrap_or(node),
            _ => node,
        }
    }

    /// Whether `node` reads a value that a struct holds, `b.v`, or an item of one, `b.v[0]` or
    /// `b.v[0][1]`, but not `t[0]` of a tuple or `xs[0][1]` of a list, nor `b.v[:2]`, a new list.
    fn kept_in(&self, node: NodeId) -> bool {
        let index = self.tree.child(node, Role::Index);
        if index.is_some_and(|index| self.tree.kind(index) == SyntaxKind::Slice) {
            return false;
        }
        match self.tree.child(node, Role::Value) {
            Some(value) if self.tree.kind(node) == SyntaxKind::Subscript => self.kept_in(value),
            _ => self.tree.kind(node) == SyntaxKind::Attribute,
        }
    }

    /// The first two `Callable` values at one place of the tuples `value` and `other` that are
    /// not one parameter or local, as `f` and `g` in `(f, 1)` and `(g, 1)`. `None` where they
    /// agree, or where either is not written as a tuple, which the backend then compares.
    fn differing(&self, value: NodeId, other: NodeId) -> Option<(NodeId, NodeId)> {
        let (value, other) = (self.branch_tuple(value), self.branch_tuple(other));
        if [value, other].map(|node| self.tree.kind(node)) == [SyntaxKind::Tuple; 2] {
            return self
                .tree
                .children_with(value, Role::Item)
                .zip(self.tree.children_with(other, Role::Item))
                .find_map(|(value, other)| self.differing(value, other));
        }
        let (first, second) = (self.branch_local(value)?, self.branch_local(other)?);
        let ty = self.typed.expressions.get(&Key(value))?;
        (matches!(ty.kind(self.db), TypeKind::Callable { .. }) && first != second)
            .then_some((value, other))
    }

    /// The first branch of `node`, through nested conditional expressions, whose branches were
    /// compared when they were checked; any other expression is itself.
    fn branch_tuple(&self, node: NodeId) -> NodeId {
        match self.tree.child(node, Role::Value) {
            Some(value) if self.tree.kind(node) == SyntaxKind::Conditional => {
                self.branch_tuple(value)
            }
            _ => node,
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
    /// are compared by name, also inside tuples written as the branches (roadmap 1.9.1381). The
    /// same function in both branches is no choice. Tuples that hold module-level functions are
    /// left to the check that both branches have one type.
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
            return match self.differing(value, other) {
                Some(functions) => self.chosen_between(node, functions),
                None => false,
            };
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
        self.chosen_between(node, (value, other))
    }

    /// Reports that the conditional expression `node` chooses between the functions `value` and
    /// `other`. Always true.
    fn chosen_between(&mut self, node: NodeId, (value, other): (NodeId, NodeId)) -> bool {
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
