//! Constants: literals and the defaults a call writes, each the value it writes at the type the
//! checker gave it.

use crate::builder::Builder;
use mir::{Constant, ConstantValue, Operand, Place, Rvalue};
use syntax::{NodeId, Operator, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, Primitive, Type, TypeKind};

/// What a call writes for an argument it leaves out.
pub(crate) enum DefaultArgument<'db> {
    /// The default is a literal or a `Final` constant: this value.
    Constant(Constant<'db>),
    /// Any other default: the function that computes it, named by the parameter's `Name`
    /// node (decision 0027).
    Computed(Item<'db>),
}

impl<'db> Builder<'db> {
    /// The default of parameter `position` of `item`, for the call `node` that leaves that argument
    /// out. A literal or `Final` constant has the same value whenever it is evaluated, so the call
    /// writes it itself, at the type the checker gave it in `item`'s body, which is the parameter's
    /// type, unless the checker gave it a unit step. Any other default is computed by a function of
    /// its own, called at each such call (decision 0027, the `defaults` module). A generic
    /// function's default is built only when it is a literal or `Final` constant of a type that
    /// names none of the function's type parameters, such as `epsabs: f64 = 1.49e-8`: its value is
    /// the same in every instance. A default whose type is a type parameter is built when it is a
    /// number literal or that parameter's conversion of one, as `k: T = 1` or `k: T = T(1)`: the
    /// call writes the number at `ty`, the parameter's type with the call's type arguments in place
    /// (roadmap 1.7.18). `None` after reporting any other default of a generic function.
    pub(crate) fn default_value(
        &mut self,
        item: Item<'db>,
        (position, ty): (usize, Type<'db>),
        node: NodeId,
    ) -> Option<DefaultArgument<'db>> {
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        let generic = !signature.type_parameters.is_empty();
        let declared = signature.parameters.get(position)?.ty;
        let tree = self.db.parse(item.file(self.db)).tree();
        let (function, class) = crate::definition(tree, item.name(self.db))?;
        let text = item.file(self.db).source(self.db).text();
        // `__init__`'s signature leaves out `self`, which its parameter list still has.
        let skipped = usize::from(crate::initializers::is_initializer(
            self.db,
            tree,
            text,
            (function, class),
            signature,
        ));
        let parameter = crate::defaults::parameters(tree, function).nth(position + skipped)?;
        let default = tree.child(parameter, Role::Default)?;
        let mut callee = Builder::new(
            self.db,
            item,
            signature,
            self.db.body(item),
            function,
            class,
        );
        // A class's type parameters are not `__init__`'s own, so the declared type is asked
        // directly whether it names one.
        // A `Final` quantity in another unit, `x: Quantity[u.pc] = D` with `D` in `u.kpc`, is
        // converted on its way in, so it is computed like any other default (roadmap 1.9.462).
        let constant = if callee.unit_step(default).is_some() {
            None
        } else if self.is_generic(declared) {
            callee.generic_constant(default, declared, ty)
        } else if callee.is_literal(default) {
            Some(callee.literal(default))
        } else {
            callee.named_constant(default)
        };
        if let (Some(constant), Ok(_)) = (constant, callee.finish()) {
            return Some(DefaultArgument::Constant(constant));
        }
        // A default of a generic class's method that names the class's type parameter,
        // `x: i64 = Holder[V]().count()`, is generic though its type is not: it would be built
        // once, with `V` unknown (roadmap 1.9.894, Neon's issue #1352).
        if generic || self.is_generic(declared) || names_class_parameter(tree, text, class, default)
        {
            return self.generic_default(node);
        }
        let file = item.file(self.db);
        let name = tree.child(parameter, Role::Name)?;
        Some(DefaultArgument::Computed(Item::new(
            self.db,
            item.package(self.db),
            file,
            name,
        )))
    }

    /// Reports the call `node`, which leaves out a default of a generic function that is not a
    /// constant of a type every instance shares, and returns `None`.
    fn generic_default(&mut self, node: NodeId) -> Option<DefaultArgument<'db>> {
        self.unsupported(
            node,
            "leaving out a defaulted argument of a generic function",
        );
        None
    }

    /// The default `default` of a parameter of the type-parameter type `declared`, as the
    /// constant a call writes at `ty`, the type that call gives the parameter: a number
    /// literal, or `declared`'s conversion of one, `T(1)`. A literal at a type parameter of
    /// the caller's own keeps its value as written, for monomorphization to write at each
    /// instance's number type. The default `None` of a `T | None` is the constant `None` at any
    /// `ty` (issue #2209). `None`, no constant, for any other default, or a type `ty` that is not
    /// a number or a type parameter.
    pub(crate) fn generic_constant(
        &mut self,
        default: NodeId,
        declared: Type<'db>,
        ty: Type<'db>,
    ) -> Option<Constant<'db>> {
        if self.tree.kind(default) == SyntaxKind::None {
            return Some(self.literal(default));
        }
        let converts = |callee: &types::Callee<'db>| {
            let types::Callee::Conversion(to) = callee else {
                return false;
            };
            *to == declared
        };
        let literal = match self.typed.call(default) {
            Some(call) if converts(&call.callee) => match call.arguments.as_slice() {
                [Some(argument)] => argument.0,
                _ => return None,
            },
            _ => default,
        };
        let number = self.is_literal(literal)
            && !matches!(
                self.tree.kind(literal),
                SyntaxKind::True | SyntaxKind::False | SyntaxKind::None | SyntaxKind::StringLiteral
            );
        let fits = matches!(
            ty.kind(self.db),
            TypeKind::Parameter { .. }
                | TypeKind::Primitive(
                    Primitive::Integer(_) | Primitive::Float(_) | Primitive::Complex(_)
                )
        );
        if !(number && fits) {
            return None;
        }
        // An integer is written as an `int`, which the call converts to `ty` with a check, as
        // it converts `T(300)` (roadmap 1.9.475, issue #1629): at `u8`, `300` panics.
        let value = self.number(literal, ty);
        let ty = match value {
            ConstantValue::Integer(_) => self.int_type(),
            _ => ty,
        };
        Some(Constant { ty, value })
    }

    /// Whether `node` is a literal: a number, possibly signed, `True`, `False`, `None` or a
    /// plain string.
    pub(crate) fn is_literal(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Integer
            | SyntaxKind::Float
            | SyntaxKind::Imaginary
            | SyntaxKind::True
            | SyntaxKind::False
            | SyntaxKind::None
            | SyntaxKind::StringLiteral => true,
            SyntaxKind::UnaryOperation => {
                matches!(
                    self.tree.node(node).operator(),
                    Operator::Negate | Operator::Plus
                ) && self.tree.child(node, Role::Value).is_some_and(|value| {
                    // Signs may repeat, `--1.5`, as the checker allows (roadmap 1.9.155).
                    matches!(
                        self.tree.kind(value),
                        SyntaxKind::Integer
                            | SyntaxKind::Float
                            | SyntaxKind::Imaginary
                            | SyntaxKind::UnaryOperation
                    ) && self.is_literal(value)
                })
            }
            _ => false,
        }
    }

    /// The literal `node` as an operand: its constant, or, for an integer literal of a type
    /// parameter's type, `300` in `value + 300` for `T: Number`, the conversion `T(300)` of
    /// the `int`, which each instance checks: at `u8` it panics, "the value does not fit in
    /// `u8`" (roadmap 1.9.475, issue #1629). Before, the literal was written at the instance's
    /// type unchecked, and `u8` kept its low bits, `45`.
    pub(crate) fn literal_operand(&mut self, node: NodeId) -> Operand<'db> {
        let constant = self.literal(node);
        let ConstantValue::Integer(_) = constant.value else {
            return Operand::Constant(constant);
        };
        if !matches!(constant.ty.kind(self.db), TypeKind::Parameter { .. }) {
            return Operand::Constant(constant);
        }
        let ty = constant.ty;
        let integer = Constant {
            ty: self.int_type(),
            value: constant.value,
        };
        let converted = self.temporary(ty, node);
        let rvalue = Rvalue::Convert(Operand::Constant(integer), ty);
        self.assign(Place::from(converted), rvalue, node);
        Operand::Copy(Place::from(converted))
    }

    /// The constant a literal writes, at the type the checker gave it: `2` is a float constant
    /// where the context made it a float.
    pub(crate) fn literal(&mut self, node: NodeId) -> Constant<'db> {
        let ty = self.ty(node);
        let value = match self.tree.kind(node) {
            SyntaxKind::True => ConstantValue::Bool(true),
            SyntaxKind::False => ConstantValue::Bool(false),
            SyntaxKind::None => ConstantValue::None,
            SyntaxKind::StringLiteral => {
                if let Some(text) = crate::escapes::string(self.text_of(node)) {
                    ConstantValue::Str(text)
                } else {
                    self.unsupported(
                        node,
                        "strings with `\\N{…}` escapes, a `b` prefix or several parts",
                    );
                    ConstantValue::None
                }
            }
            _ => self.number(node, ty),
        };
        Constant { ty, value }
    }

    /// The value of the number literal `node`, possibly signed, as a constant of type `ty`.
    /// Each `-` in a run of signs, `--1.5`, flips the sign (roadmap 1.9.155).
    fn number(&mut self, node: NodeId, ty: Type<'db>) -> ConstantValue {
        let (mut negative, mut digits) = (false, node);
        while self.tree.kind(digits) == SyntaxKind::UnaryOperation {
            negative ^= self.tree.node(digits).operator() == Operator::Negate;
            match self.tree.child(digits, Role::Value) {
                Some(value) => digits = value,
                None => break,
            }
        }
        let written = self.text_of(digits).replace('_', "").to_ascii_lowercase();
        let sign = if negative { -1.0 } else { 1.0 };
        let primitive = match *ty.kind(self.db) {
            TypeKind::Primitive(primitive) => primitive,
            // A literal of a type parameter's type, `2` in `x * 2` for `T: Number`, keeps the
            // value as written: an integer, or a float. Monomorphization writes it at the
            // instance's number type.
            TypeKind::Parameter { .. } if self.tree.kind(digits) == SyntaxKind::Integer => {
                return integer(&written).map_or(ConstantValue::None, |value| {
                    ConstantValue::Integer(if negative { -value } else { value })
                });
            }
            TypeKind::Parameter { .. } if self.tree.kind(digits) == SyntaxKind::Float => {
                return ConstantValue::Float(
                    (sign * written.parse::<f64>().unwrap_or(0.0)).to_bits(),
                );
            }
            _ => {
                self.unsupported(node, "this number literal");
                return ConstantValue::None;
            }
        };
        if self.tree.kind(digits) == SyntaxKind::Imaginary {
            let imaginary = written.trim_end_matches('j').parse::<f64>().unwrap_or(0.0);
            // `-2j` negates `0+2j`, so its real part is `-0.0`, as Python's `(-0-2j)` shows.
            return ConstantValue::Complex {
                real: (sign * 0.0_f64).to_bits(),
                imaginary: (sign * imaginary).to_bits(),
            };
        }
        let value = match self.tree.kind(digits) {
            SyntaxKind::Integer => {
                integer(&written).map(|value| if negative { -value } else { value })
            }
            _ => None,
        };
        match (primitive, value) {
            (Primitive::Integer(_), Some(value)) => ConstantValue::Integer(value),
            // An integer literal in any base, `0x10`, is the integer's value (roadmap 1.9.474,
            // issue #1628); before, its text was read as a decimal float, and `0x10` was `0`.
            #[expect(clippy::cast_precision_loss, reason = "an integer literal as a float")]
            (Primitive::Complex(_), Some(value)) => ConstantValue::Complex {
                real: (value as f64).to_bits(),
                imaginary: 0.0_f64.to_bits(),
            },
            (Primitive::Complex(_), None) => ConstantValue::Complex {
                real: (sign * written.parse::<f64>().unwrap_or(0.0)).to_bits(),
                imaginary: 0.0_f64.to_bits(),
            },
            #[expect(clippy::cast_precision_loss, reason = "an integer literal as a float")]
            (_, Some(value)) => ConstantValue::Float((value as f64).to_bits()),
            (_, None) => {
                ConstantValue::Float((sign * written.parse::<f64>().unwrap_or(0.0)).to_bits())
            }
        }
    }

    /// The number `value` as a constant of the number type `ty`: an integer, a float, a complex
    /// number with no imaginary part, or for `bool`, whether it is not zero.
    pub(crate) fn number_constant(&self, ty: Type<'db>, value: i64) -> Constant<'db> {
        #[expect(clippy::cast_precision_loss, reason = "0 and 1 are exact")]
        let float = value as f64;
        let value = match ty.kind(self.db) {
            TypeKind::Primitive(Primitive::Bool) => ConstantValue::Bool(value != 0),
            TypeKind::Primitive(Primitive::Float(_)) => ConstantValue::Float(float.to_bits()),
            TypeKind::Primitive(Primitive::Complex(_)) => ConstantValue::Complex {
                real: float.to_bits(),
                imaginary: 0.0_f64.to_bits(),
            },
            _ => ConstantValue::Integer(i128::from(value)),
        };
        Constant { ty, value }
    }
}

/// The value of an integer literal written in lowercase without underscores: `42`, `0xff`,
/// `0o17`, `0b101`. `None` if it does not fit, which the checker already reports.
pub(crate) fn integer(written: &str) -> Option<i128> {
    let (radix, digits) = [("0x", 16), ("0o", 8), ("0b", 2)]
        .into_iter()
        .find_map(|(prefix, radix)| written.strip_prefix(prefix).map(|rest| (radix, rest)))
        .unwrap_or((10, written));
    i128::from_str_radix(digits, radix).ok()
}

/// Whether the expression `node` names a type parameter of `class`, the class a method is
/// declared in: a `Name` anywhere in it with that parameter's name. `false` outside a class or
/// for a class without type parameters.
pub(crate) fn names_class_parameter(
    tree: &SyntaxTree,
    text: &str,
    class: Option<NodeId>,
    node: NodeId,
) -> bool {
    let names: Vec<&str> = class
        .and_then(|class| tree.child(class, Role::TypeParameters))
        .into_iter()
        .flat_map(|parameters| tree.children_with(parameters, Role::Item))
        .filter_map(|parameter| tree.child(parameter, Role::Name))
        .map(|name| tree.text(name, text))
        .collect();
    let mut pending = vec![node];
    while let Some(next) = pending.pop() {
        if tree.kind(next) == SyntaxKind::Name && names.contains(&tree.text(next, text)) {
            return true;
        }
        pending.extend(tree.children(next));
    }
    false
}
