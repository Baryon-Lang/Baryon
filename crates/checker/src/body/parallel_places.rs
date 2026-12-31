//! The places a parallel loop's body writes, for the checks in the `parallel` module: the
//! variable and steps a place reaches, whether it is used whole, which targets may be
//! reductions, and the rule that the loop variable is never assigned in the body.

use super::Body;
use super::parallel::{Access, Kind, Path, Reduction, Usage};
use database::Definition;
use diagnostics::Diagnostic;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Primitive, TypeKind};

impl Body<'_> {
    /// Reports `node`, a name being bound or changed, when it is the variable of an enclosing
    /// `prange` or `simd` loop, other than at the loop's own target: `i = 0`, an inner
    /// `for i in ...`, unpacking, a `match` capture or `as` would let one iteration write at
    /// another's index, which the rule for elements trusts the loop variable never to do
    /// (roadmap 1.9.104). Returns whether it did.
    pub(super) fn loop_variable_changed(&mut self, node: NodeId) -> bool {
        if self.tree.kind(node) != SyntaxKind::Name {
            return false;
        }
        let Some(&Definition::Local(binding)) = self.lowerer.definition(node) else {
            return false;
        };
        let Some(parallel) = self
            .parallel
            .iter()
            .find(|parallel| parallel.variable == Some(binding) && parallel.target != Some(node))
        else {
            return false;
        };
        let name = self.tree.text(node, self.text);
        let noun = parallel.kind.noun();
        let diagnostic = Diagnostic::error(format!(
            "`{name}` is this {noun}'s variable and cannot be assigned in its body"
        ))
        .with_primary(self.tree.span(node), "assigned here")
        .with_secondary(self.tree.span(parallel.call), parallel.kind.together())
        .with_note(format!(
            "each iteration writes only at its own `{name}`; use another name for this value"
        ));
        self.lowerer.diagnostics.push(diagnostic);
        true
    }

    /// Reports `z *= e` of a shared complex number in `prange`, the reduction `access`: a chunk of
    /// the loop starts from a number that changes nothing, and `1 * z` is not always `z`, as
    /// `(1 + 0j) * inf` has a NaN part (roadmap 1.7.167).
    pub(super) fn refuse_complex_product(&mut self, access: &Access, kind: Kind) {
        let Some(&ty) = self.locals.get(&access.binding) else {
            return;
        };
        let number = match ty.kind(self.db) {
            TypeKind::Quantity { value, .. } => *value,
            _ => ty,
        };
        if kind == Kind::Parallel
            && access.usage == Usage::Reduce(Reduction::Product)
            && self.complex(number).is_some()
        {
            let message = "`*=` of a complex number shared by a parallel loop is not built yet";
            let hint = "multiply in a plain `for` loop, or store each factor in an array and \
                        multiply them after this loop";
            self.lowerer
                .error(access.node, message, "shared by the iterations", Some(hint));
        }
    }

    /// Whether `target` may be the target of a reduction: a variable of a number type, with a
    /// unit or without, or of a type parameter (which a number bound makes a number in every
    /// instance), which lowering gives each thread a private copy of, or an element, `f[i]`,
    /// which the rules for elements and `accumulate=` check. Anything else, a `str`, a whole
    /// array or a field, would be written by every thread at once (roadmap 1.9.102).
    pub(super) fn reducible(&self, target: NodeId) -> bool {
        match self.tree.kind(target) {
            SyntaxKind::Name => match self.lowerer.definition(target) {
                Some(Definition::Local(binding)) => self.locals.get(binding).is_some_and(|ty| {
                    // A number with a unit is its number once compiled (roadmap 4.5.9).
                    let number = match ty.kind(self.db) {
                        TypeKind::Quantity { value, .. } => *value,
                        _ => *ty,
                    };
                    matches!(
                        number.kind(self.db),
                        TypeKind::Primitive(
                            Primitive::Integer(_) | Primitive::Float(_) | Primitive::Complex(_)
                        ) | TypeKind::Parameter { .. }
                    )
                }),
                _ => false,
            },
            SyntaxKind::Subscript => true,
            _ => false,
        }
    }

    /// The variable the place `node` starts at, and its steps.
    pub(super) fn path(&self, node: NodeId) -> Option<(NodeId, Path)> {
        self.place_path(node)
            .map(|(binding, path, _)| (binding, path))
    }

    /// The variable the place `node` starts at, its steps, and whether the place is used
    /// whole because it goes through a step the loop-variable rule cannot see through: a
    /// view, `a.T` or `a.reshape(...)`, which reorders the array's elements, or `[...]` on
    /// anything but an array or a list, such as a `dict`, where `d[k] = v` may insert and
    /// change the whole table. Such a step ends the path at the value it applies to, so the
    /// access counts as one to that value whole (roadmap 1.9.100 and 1.9.101).
    pub(super) fn place_path(&self, node: NodeId) -> Option<(NodeId, Path, bool)> {
        let mut path = Vec::new();
        let mut whole = false;
        let mut current = node;
        loop {
            if self.is_array_view(current) {
                path.clear();
                whole = true;
                let attribute = match self.tree.kind(current) {
                    SyntaxKind::Call => self.tree.child(current, Role::Function)?,
                    _ => current,
                };
                current = self.tree.child(attribute, Role::Value)?;
                continue;
            }
            match self.tree.kind(current) {
                SyntaxKind::Name => break,
                // `a.unchecked[i]` is the element `a[i]` (roadmap 1.9.143).
                SyntaxKind::Attribute if self.is_unchecked(current) => {}
                // A property, `box.scan`, runs a getter that reads all of its receiver, so it
                // counts as a use of the receiver whole (roadmap 1.9.1099, Neon's issue #1514).
                SyntaxKind::Attribute if self.is_property_read(current) => {
                    path.clear();
                    whole = true;
                }
                SyntaxKind::Attribute => {
                    let field = self.tree.child(current, Role::Attribute)?;
                    path.push(Some(self.tree.text(field, self.text).to_owned()));
                    // `s.f` with `g: Embed[Grid]` is `s.g.f` (roadmap 1.9.148); the path is
                    // built backwards, so the embedded fields go in innermost first.
                    let value = self.tree.child(current, Role::Value)?;
                    let embedded = self.promoted(current, value);
                    path.extend(embedded.into_iter().rev().map(|name| Some(name.to_owned())));
                }
                SyntaxKind::Subscript if self.indexes_elements(current) => path.push(None),
                SyntaxKind::Subscript => {
                    path.clear();
                    whole = true;
                }
                _ => return None,
            }
            current = self.tree.child(current, Role::Value)?;
        }
        path.reverse();
        match self.lowerer.definition(current) {
            Some(&Definition::Local(binding)) => Some((binding, path, whole)),
            _ => None,
        }
    }

    /// Whether the subscript `node` names elements of an array or a list, whose places the
    /// loop-variable rule can tell apart, rather than a key of a `dict` or anything else.
    fn indexes_elements(&self, node: NodeId) -> bool {
        self.tree
            .child(node, Role::Value)
            .and_then(|value| self.typed.expression(value))
            .is_some_and(|ty| {
                // An array with a unit is the array of its numbers (roadmap 3.35.5).
                let kind = match ty.kind(self.db) {
                    TypeKind::Quantity { value, .. } => value.kind(self.db),
                    kind => kind,
                };
                matches!(
                    kind,
                    TypeKind::Array { .. }
                        | TypeKind::DeviceArray { .. }
                        | TypeKind::Fixed { .. }
                        | TypeKind::List(_)
                )
            })
    }
}
