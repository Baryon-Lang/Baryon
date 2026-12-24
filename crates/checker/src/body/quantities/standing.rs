//! `sep.to(u.arcsec)` on one of the library's classes that hold a quantity, such as `Angle` and
//! `TimeDelta`: `AstroPy`'s way to read an angle or an interval in any unit.
//!
//! A method cannot take a unit, whose value is known only to the compiler, so such a class has a
//! property `quantity` in one unit, and `x.to(unit)` and `x.to_value(unit)` on it are
//! `x.quantity.to(unit)` and `x.quantity.to_value(unit)`. The property's call is recorded at the
//! node of `x.to`, which has no meaning of its own, and the conversion reads it there, so lowering
//! builds what it builds for the longer spelling.
//!
//! The rule is for the standard library's classes that have the property and no method of the
//! name; a program's own class is not touched.

use super::super::Body;
use super::super::operator_methods::Operand;
use crate::embed::{self, Lookup, Own};
use crate::properties::is_property;
use database::LIBRARY_ROOT;
use syntax::NodeId;
use types::{Key, TypeKind};

/// The property that gives the quantity a class stands for.
const PROPERTY: &str = "quantity";

impl<'db> Body<'db> {
    /// The operand of the conversion `name` called through `function`, the node of `value.name`:
    /// the quantity `value` stands for, read there, when it is a library class with the
    /// property; `value` itself otherwise.
    pub(in super::super) fn standing_quantity(
        &mut self,
        function: NodeId,
        value: Operand<'db>,
        name: &str,
    ) -> Operand<'db> {
        if !matches!(name, "to" | "to_value") {
            return value;
        }
        let TypeKind::Struct(nominal) = value.1.kind(self.db) else {
            return value;
        };
        let in_library = nominal
            .file
            .source(self.db)
            .name()
            .starts_with(LIBRARY_ROOT);
        let package = self.lowerer.package;
        if !in_library
            || !matches!(
                embed::lookup(self.db, package, nominal, name),
                Lookup::Missing
            )
        {
            return value;
        }
        let Lookup::Found {
            path,
            member:
                Own::Method {
                    item,
                    parameters,
                    arguments,
                },
            ..
        } = embed::lookup(self.db, package, nominal, PROPERTY)
        else {
            return value;
        };
        if !path.is_empty() || !is_property(self.db, item) {
            return value;
        }
        let ty = self.property_read(
            function,
            value,
            item,
            (nominal.file, &parameters, &arguments),
        );
        self.typed.expressions.insert(Key(function), ty);
        (function, ty)
    }
}
