//! A struct's methods that share a name (record 0081, roadmap 3.34).
//!
//! An operator method that takes another operand, such as `__add__`, `__radd__`, `__iadd__`
//! or `__lt__`, may be defined more than once, each for a different type of that operand, as
//! the standard library's functions may share a name (decision 0067): `f64x2` has an
//! `__add__` for an `f64x2` and one for an `f64`, and `a + b` picks by `b`'s type. Two such
//! methods that take the same type could never be told apart, so that is an error here, at
//! the class. Any other method defined twice is an error too: before, the second was
//! silently never called.

use crate::classes::Classes;
use crate::outline::Entry;
use diagnostics::Diagnostic;
use std::collections::BTreeMap;
use types::{Declaration, Item};

/// The operator methods a struct may define more than once: those of the binary operators,
/// their reflected and in-place forms, and the comparisons. A unary operator's method takes no
/// operand, so it has nothing to choose by.
const OVERLOADABLE: [&str; 45] = [
    "__add__",
    "__sub__",
    "__mul__",
    "__matmul__",
    "__truediv__",
    "__floordiv__",
    "__mod__",
    "__pow__",
    "__lshift__",
    "__rshift__",
    "__or__",
    "__xor__",
    "__and__",
    "__radd__",
    "__rsub__",
    "__rmul__",
    "__rmatmul__",
    "__rtruediv__",
    "__rfloordiv__",
    "__rmod__",
    "__rpow__",
    "__rlshift__",
    "__rrshift__",
    "__ror__",
    "__rxor__",
    "__rand__",
    "__iadd__",
    "__isub__",
    "__imul__",
    "__imatmul__",
    "__itruediv__",
    "__ifloordiv__",
    "__imod__",
    "__ipow__",
    "__ilshift__",
    "__irshift__",
    "__ior__",
    "__ixor__",
    "__iand__",
    "__eq__",
    "__ne__",
    "__lt__",
    "__le__",
    "__gt__",
    "__ge__",
];

impl Classes<'_> {
    /// Reports a method of the struct `entry` defined twice, except operator methods that take
    /// operands of different types.
    pub(crate) fn method_overloads(&self, entry: &Entry, diagnostics: &mut Vec<Diagnostic>) {
        let class = Item::new(self.db, self.package, self.file, entry.name);
        let Declaration::Struct { methods, .. } = &self.db.declaration(class).declaration else {
            return;
        };
        let mut by_name: BTreeMap<&str, Vec<Item<'_>>> = BTreeMap::new();
        for &method in methods {
            by_name
                .entry(self.text(method.name(self.db)))
                .or_default()
                .push(method);
        }
        let class_name = self.text(entry.name);
        for (name, defined) in by_name {
            let Some((&first, rest)) = defined.split_first() else {
                continue;
            };
            if !OVERLOADABLE.contains(&name) {
                for later in rest {
                    diagnostics.push(
                        Diagnostic::error(format!("`{name}` is defined twice in `{class_name}`"))
                            .with_primary(self.tree.span(later.name(self.db)), "defined again")
                            .with_secondary(self.tree.span(first.name(self.db)), "first here")
                            .with_note(
                                "only an operator method such as `__add__` may be defined more \
                                 than once, once for each type of its other operand (record 0081)",
                            ),
                    );
                }
                continue;
            }
            let mut seen = Vec::new();
            for &method in &defined {
                let operand = match &self.db.declaration(method).declaration {
                    Declaration::Function(signature) => {
                        signature.parameters.get(1).map(|parameter| parameter.ty)
                    }
                    _ => None,
                };
                if let Some(&(earlier, _)) = seen.iter().find(|(_, ty)| *ty == operand) {
                    let shown = operand.map_or_else(
                        || "no".to_owned(),
                        |ty| format!("a `{}`", ty.display(self.db)),
                    );
                    diagnostics.push(
                        Diagnostic::error(format!(
                            "`{class_name}` defines `{name}` twice for {shown} operand"
                        ))
                        .with_primary(self.tree.span(method.name(self.db)), "defined again")
                        .with_secondary(self.tree.span(Item::name(earlier, self.db)), "first here")
                        .with_note(
                            "each definition of an operator method takes a different type of \
                             operand, so the compiler can pick one by it (record 0081)",
                        ),
                    );
                } else {
                    seen.push((method, operand));
                }
            }
        }
    }
}
