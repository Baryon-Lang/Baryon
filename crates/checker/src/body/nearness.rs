//! `math.isclose(a, b, rel_tol=1e-09, abs_tol=0.0)`, whether two numbers are nearly equal
//! (roadmap 1.7.73).
//!
//! `isclose` is written in Baryon, in the standard library's `<std>/math.byn` (decision 0038), as
//! the private function `_isclose` of `f64`s. Python's takes any real numbers and compares them as
//! floats, so a call is checked here and not against that signature: each argument may be any
//! integer or float, and lowering converts it to the parameter's `f64`, as it converts the
//! argument of `sqrt`. The tolerances go by keyword only, as in Python.

use super::Body;
use super::calls::Arguments;
use super::exclusive::Passed;
use syntax::NodeId;
use types::{Call, Callee, Float, Item, Key, Mode, Primitive, Type, TypeKind};

/// The parameters of `isclose` in order: the two numbers, then the tolerances.
const PARAMETERS: [&str; 4] = ["a", "b", "rel_tol", "abs_tol"];

/// What a call that is written wrongly is shown.
const HINT: &str = "write `isclose(a, b)`, or `isclose(a, b, rel_tol=1e-6, abs_tol=1e-12)`";

impl<'db> Body<'db> {
    /// A call of `math.isclose`, or of `isclose` imported from `math`, with `arguments`.
    pub(super) fn isclose(&mut self, node: NodeId, arguments: &Arguments) -> Type<'db> {
        let Some(slots) = self.isclose_slots(node, arguments) else {
            self.untyped(arguments);
            return self.lowerer.unknown();
        };
        let float = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)));
        let mut passed = Vec::new();
        let mut valid = true;
        for &argument in slots.iter().flatten() {
            let expected = self.is_number_literal(argument).then_some(float);
            let ty = self.expression(argument, expected);
            valid &= !self.maybe_none(argument, ty) && self.is_real(argument, ty);
            passed.push(Passed {
                node: argument,
                mode: Mode::Owned,
                ty,
            });
        }
        self.pass(&passed);
        if !valid {
            return self.lowerer.unknown();
        }
        let Some((file, name)) = self.library_function("math", "_isclose") else {
            return self.lowerer.error(
                node,
                "`isclose` is missing from the standard library",
                "cannot be typed",
                Some("the compiler adds the library's files to every package (decision 0038)"),
            );
        };
        let function = Item::new(self.db, self.lowerer.package, file, name);
        self.typed.calls.insert(
            Key(node),
            Call {
                callee: Callee::Function(function),
                type_arguments: Vec::new(),
                arguments: slots.iter().map(|slot| slot.map(Key)).collect(),
            },
        );
        Type::new(self.db, TypeKind::Primitive(Primitive::Bool))
    }

    /// The argument given for each of [`PARAMETERS`], or `None` once the call `node` is reported:
    /// it needs two numbers, by position or as `a=` and `b=`, and the tolerances by keyword.
    fn isclose_slots(
        &mut self,
        node: NodeId,
        arguments: &Arguments,
    ) -> Option<[Option<NodeId>; 4]> {
        let mut slots = [None; 4];
        if arguments.positional.len() > 2 {
            self.lowerer.error(
                arguments.positional[2],
                "`isclose` takes its tolerances by keyword, as Python's does",
                "a third argument by position",
                Some(HINT),
            );
            return None;
        }
        for (slot, &argument) in slots.iter_mut().zip(&arguments.positional) {
            *slot = Some(argument);
        }
        for &(name, value) in &arguments.keywords {
            let written = self.tree.text(name, self.text);
            let position = PARAMETERS
                .iter()
                .position(|&parameter| parameter == written);
            let (message, label) = match position {
                Some(position) if slots[position].is_none() => {
                    slots[position] = Some(value);
                    continue;
                }
                Some(_) => (format!("`{written}` is given twice"), "already given"),
                None => (
                    format!("`isclose` has no parameter `{written}`"),
                    "unknown parameter",
                ),
            };
            self.lowerer.error(name, &message, label, Some(HINT));
            return None;
        }
        if slots[..2].contains(&None) {
            self.lowerer.error(
                node,
                "`isclose` compares two numbers",
                "missing arguments",
                Some(HINT),
            );
            return None;
        }
        Some(slots)
    }

    /// Whether `ty`, the type of `argument`, is a real number `isclose` can convert to `f64`,
    /// reporting one that is not. A type that is already an error is not reported again.
    fn is_real(&mut self, argument: NodeId, ty: Type<'db>) -> bool {
        match ty.kind(self.db) {
            TypeKind::Unknown => return false,
            TypeKind::Primitive(Primitive::Integer(_) | Primitive::Float(_)) => return true,
            _ => {}
        }
        let message = format!("`isclose` takes a real number, not `{}`", self.show(ty));
        let hint = match ty.kind(self.db) {
            TypeKind::Array { .. } | TypeKind::Fixed { .. } => {
                Some("compare one element at a time, such as `isclose(a[i], b[i])` in a loop")
            }
            _ => None,
        };
        self.lowerer
            .error(argument, &message, "not an integer or a float", hint);
        false
    }
}
