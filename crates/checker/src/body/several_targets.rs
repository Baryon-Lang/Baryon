//! Assignment to several targets, `rows = columns = 100` (roadmap 1.7.98). The value is computed
//! once and goes to each target from left to right, as in Python. It must be a value that is
//! copied by its bits, such as a number: in Python the targets share one object, so a list
//! assigned this way changes under both names when one of them changes it, and a value that owns
//! memory has one owner here. A silent copy would behave differently, so it is an error.

use super::Body;
use super::relations;
use syntax::{NodeId, SyntaxKind};
use types::{Key, Type};

impl<'db> Body<'db> {
    /// `first = second = value` for the assignment targets `targets`, two or more: checks the
    /// value once, then each target as an assignment of its own.
    pub(super) fn several_targets(&mut self, targets: &[NodeId], value: NodeId) {
        let expected = self.shared_context(targets);
        let ty = self.expression(value, expected);
        if self.moves(ty) {
            self.shared_owner(targets, value, ty);
        }
        self.checked_early.insert(value, ty);
        let unit = self.typed.units.get(&Key(value)).copied();
        for &target in targets {
            self.one_of_several(target, value, ty);
            // A conversion is recorded on the value, so the next target would convert it again.
            if self.typed.units.get(&Key(value)).copied() != unit {
                self.converted_target(target, value);
                break;
            }
        }
        self.checked_early.remove(&value);
    }

    /// The type a literal on the right takes: the one all of `targets` hold, so `x = y = 0` sets
    /// two `f64` variables. `None` where one of them is new or they differ.
    fn shared_context(&self, targets: &[NodeId]) -> Option<Type<'db>> {
        let mut types = targets.iter().map(|&target| {
            if self.on_receiver(target) {
                self.initialized_field(target).map(|(_, _, ty)| ty)
            } else {
                self.declared(target)
            }
        });
        let first = types.next()??;
        types.all(|ty| ty == Some(first)).then_some(first)
    }

    /// Assigns the value `value`, already checked and of type `ty`, to `target`.
    fn one_of_several(&mut self, target: NodeId, value: NodeId, ty: Type<'db>) {
        match self.tree.kind(target) {
            SyntaxKind::Attribute | SyntaxKind::Subscript if self.moves(ty) => {
                self.expression(target, None);
            }
            SyntaxKind::Attribute | SyntaxKind::Subscript => {
                self.place_assignment(target, value);
                self.raise_again(target);
            }
            SyntaxKind::Tuple | SyntaxKind::List => {
                self.lowerer.error(
                    target,
                    "names in a tuple cannot be one of several targets",
                    "unpacks the value",
                    Some("unpack on a line of its own: `pair = value`, then `x, y = pair`"),
                );
                let unknown = self.lowerer.unknown();
                self.bind(target, unknown, None);
            }
            _ => match self.declared(target) {
                Some(held)
                    if !relations::is_unknown(self.db, ty)
                        && !relations::compatible(self.db, held, ty) =>
                {
                    self.other_type(target, value, (held, ty));
                }
                _ => self.bind(target, ty, Some(value)),
            },
        }
    }

    /// Reports the variable `target` of type `held`, which cannot take `value` of type `found`
    /// beside the other targets. A literal alone, `x = 1`, takes the type of a variable, but one
    /// for several targets has one type.
    fn other_type(&mut self, target: NodeId, value: NodeId, (held, found): (Type<'db>, Type<'db>)) {
        let name = self.tree.text(target, self.text);
        let message = format!(
            "`{name}` holds `{}`, and the value for every target is `{}`",
            self.show(held),
            self.show(found)
        );
        let note = format!(
            "assign it on a line of its own: `{name} = {}`",
            self.tree.text(value, self.text)
        );
        self.lowerer
            .error(target, &message, "another type", Some(&note));
    }

    /// Reports `value`, of the type `ty` that owns memory, assigned to several `targets`, with
    /// the lines to write instead.
    fn shared_owner(&mut self, targets: &[NodeId], value: NodeId, ty: Type<'db>) {
        if relations::is_unknown(self.db, ty) {
            return;
        }
        let message = format!(
            "one `{}` cannot be assigned to several targets",
            self.show(ty)
        );
        let text = |node| self.tree.text(node, self.text);
        let first = targets.first().map_or("", |&target| text(target));
        let copies: Vec<String> = targets
            .iter()
            .skip(1)
            .map(|&target| format!("`{} = {first}.copy()`", text(target)))
            .collect();
        let whole = text(value);
        let shown = if whole.contains('\n') { "..." } else { whole };
        let note = format!(
            "Python would share it between them; write `{first} = {shown}`, then {}",
            copies.join(" and ")
        );
        self.lowerer.error(
            value,
            &message,
            "owns memory, so it has one owner",
            Some(&note),
        );
    }

    /// Reports `target`, whose unit is not that of `value`, among several targets.
    fn converted_target(&mut self, target: NodeId, value: NodeId) {
        let text = |node| self.tree.text(node, self.text);
        let note = format!(
            "assign it on a line of its own: `{} = {}`",
            text(target),
            text(value)
        );
        self.lowerer.error(
            target,
            "one of several targets cannot convert the value's unit",
            "holds another unit",
            Some(&note),
        );
    }
}
