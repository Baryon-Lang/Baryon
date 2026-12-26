//! `hdu.data` of an HDU that `fits.open` gives (roadmap 4.2.19.2): `fits.getdata` of the HDU's
//! file and place, typed by the context as that call is. Each use reads the file, so one that
//! gives the same HDU on every pass of a loop is a warning:
//!
//! ```text
//! warning: `hdul[1].data` reads the file on every pass of the loop
//!  --> image.byn:7:18
//!   |
//! 7 |         total += hdul[1].data[0, k]
//!   |                  ^^^^^^^^^^^^ read again here
//!   = note: name it before the loop, `data = hdul[1].data`, and use `data` in the loop
//! ```

use super::Body;
use database::Definition;
use diagnostics::Diagnostic;
use std::collections::BTreeSet;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether `ty` is the library's `fits.HDU`.
    pub(super) fn is_hdu(&self, ty: Type<'db>) -> bool {
        self.library_class_in("fits_open", "HDU") == Some(ty)
    }

    /// The type of `value.name`, the attribute `node`, when it is one the context types: a
    /// `Card`'s `value` or an `HDU`'s `data`. `value` comes with its type, `base`.
    pub(super) fn fits_attribute(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        name: &str,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        if name == "data"
            && let Some(ty) = self.groups_data(node, (value, base), expected)
        {
            return Some(ty);
        }
        match name {
            "value" if self.is_card(base) => Some(self.card_value(node, value, base, expected)),
            "data" if self.is_hdu(base) => Some(self.hdu_data(node, value, expected)),
            _ => None,
        }
    }

    /// `hdu.data`, the attribute `node` of the `HDU` `value`: `fits.getdata` of its file and
    /// place, typed by the context `expected` as that call is. The HDU is both the path and the
    /// HDU number of the call recorded, which tells lowering to take them from its fields.
    /// The `data` of random groups goes the same way (the `fits_groups` module).
    pub(super) fn hdu_data(
        &mut self,
        node: NodeId,
        value: NodeId,
        expected: Option<Type<'db>>,
    ) -> Type<'db> {
        if !self.hdu_reads.contains(&node) {
            self.hdu_reads.push(node);
        }
        let given = [Some(value), Some(value), None];
        let ty = self.fits_data(node, &given, expected);
        self.data_read(node, ty)
    }

    /// What reading an HDU's `data` at `node` gives when it does not fail, `ty` being the type with
    /// its errors, which are recorded.
    pub(super) fn data_read(&mut self, node: NodeId, ty: Type<'db>) -> Type<'db> {
        self.fallible_at(node, ty, "reading an HDU's `data` can fail with");
        match ty.kind(self.db) {
            TypeKind::Fallible { value, .. } => *value,
            _ => ty,
        }
    }

    /// Warns of each `hdu.data` in the loop `statement` that reads the same HDU on every pass:
    /// those of `hdu_reads` past the first `before`, whose HDU names no variable the loop sets.
    /// One in a `return` runs once.
    pub(super) fn hdu_reads_repeated(&mut self, statement: NodeId, before: usize) {
        if self.hdu_reads.len() <= before {
            return;
        }
        let mut set = BTreeSet::new();
        self.variables_set(statement, &mut set);
        let mut once = BTreeSet::new();
        self.returned(statement, &mut once);
        for read in self.hdu_reads.split_off(before) {
            if once.contains(&read) || self.names_any(read, &set) {
                self.hdu_reads.push(read);
                continue;
            }
            let written = self.tree.text(read, self.text);
            let warning = Diagnostic::warning(format!(
                "`{written}` reads the file on every pass of the loop"
            ))
            .with_primary(self.tree.span(read), "read again here")
            .with_note(format!(
                "name it before the loop, `data = {written}`, and use `data` in the loop"
            ));
            self.lowerer.diagnostics.push(warning);
        }
    }

    /// Adds to `set` the variables that `node` or anything in it gives a value: the names of a
    /// target. One whose element or field is set, `x` of `x[0] = 1`, counts too.
    fn variables_set(&self, node: NodeId, set: &mut BTreeSet<NodeId>) {
        for child in self.tree.children(node) {
            if self.tree.node(child).role() == Role::Target {
                self.variables_named(child, set);
            }
            self.variables_set(child, set);
        }
    }

    /// Adds to `set` the variables named in `node`.
    fn variables_named(&self, node: NodeId, set: &mut BTreeSet<NodeId>) {
        if let Some(&Definition::Local(binding)) = self.lowerer.definition(node) {
            set.insert(binding);
        }
        for child in self.tree.children(node) {
            self.variables_named(child, set);
        }
    }

    /// Whether `node` names a variable of `set`.
    fn names_any(&self, node: NodeId, set: &BTreeSet<NodeId>) -> bool {
        let mut named = BTreeSet::new();
        self.variables_named(node, &mut named);
        !named.is_disjoint(set)
    }

    /// Adds to `once` the reads of `hdu_reads` in a `return` in `node`, which run at most once.
    fn returned(&self, node: NodeId, once: &mut BTreeSet<NodeId>) {
        for child in self.tree.children(node) {
            if self.tree.kind(child) == SyntaxKind::Return {
                let span = self.tree.span(child);
                once.extend(self.hdu_reads.iter().copied().filter(|&read| {
                    let inside = self.tree.span(read);
                    span.start() <= inside.start() && inside.end() <= span.end()
                }));
            } else {
                self.returned(child, once);
            }
        }
    }
}
