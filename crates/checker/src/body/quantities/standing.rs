//! `sep.to(u.arcsec)` on one of the library's classes that hold a quantity, such as `Angle` and
//! `TimeDelta`: `AstroPy`'s way to read an angle or an interval in any unit.
//!
//! A method cannot take a unit, whose value is known only to the compiler, so such a class has a
//! property `quantity` in one unit, and `x.to(unit)` and `x.to_value(unit)` on it are
//! `x.quantity.to(unit)` and `x.quantity.to_value(unit)`. The property's call is recorded at the
//! node of `x.to`, which has no meaning of its own, and the conversion reads it there, so lowering
//! builds what it builds for the longer spelling.
//!
//! `sin(sep)`, `cos` and `tan` of such an angle, which `NumPy` computes from its radians, call the
//! class's own `_sin`, `_cos` and `_tan`, recorded as the call of the `math` function.
//!
//! The first rule is for the standard library's classes that have the property and no method of the
//! name; a program's own class is not touched, by either.

use super::super::Body;
use super::super::operator_methods::Operand;
use crate::embed::{self, Lookup, Own};
use crate::properties::is_property;
use database::LIBRARY_ROOT;
use syntax::NodeId;
use types::{Key, Nominal, Type, TypeKind};

/// The property that gives the quantity a class stands for.
const PROPERTY: &str = "quantity";

/// The functions of `math` an angle's class has a method for, and the method.
const SINES: [(&str, &str); 3] = [("sin", "_sin"), ("cos", "_cos"), ("tan", "_tan")];

impl<'db> Body<'db> {
    /// The type of the call `node` of `math.<member>` when it is `sin(value)`, `cos(value)` or
    /// `tan(value)` of a library class with the method for it, such as an `Angle` or a
    /// `Longitude`, after recording the call of the method; `None` for any other call.
    pub(in super::super) fn sine_of_angle(
        &mut self,
        (node, member): (NodeId, &str),
        value: Operand<'db>,
    ) -> Option<Type<'db>> {
        let (_, name) = SINES
            .into_iter()
            .find(|&(function, _)| function == member)?;
        let TypeKind::Struct(nominal) = value.1.kind(self.db) else {
            return None;
        };
        if !self.is_library_class(nominal) {
            return None;
        }
        let method = self.operator_methods(value.1, name).into_iter().next()?;
        Some(self.operator_call(node, name, method, &[value]))
    }

    /// Whether `nominal` is a class of the standard library, not of the program.
    fn is_library_class(&self, nominal: &Nominal<'db>) -> bool {
        nominal
            .file
            .source(self.db)
            .name()
            .starts_with(LIBRARY_ROOT)
    }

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
        let package = self.lowerer.package;
        if !self.is_library_class(nominal)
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
