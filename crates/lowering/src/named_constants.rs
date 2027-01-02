//! Named constants: a `Final` constant, an enum member, a constant of `math` or a function read as
//! a value, each the value it stands for at the type the checker gave it.

use crate::builder::Builder;
use database::Definition;
use mir::{Constant, ConstantValue};
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Type, TypeKind, Value};

impl<'db> Builder<'db> {
    /// Whether `node`, whose value is a function, only names it: a name, a module's attribute,
    /// or either with type arguments, `residuals[Gaussian]` (decision 0092). Computing such a
    /// node does nothing.
    fn names_function(&self, node: NodeId) -> bool {
        match self.tree.kind(node) {
            SyntaxKind::Name | SyntaxKind::Attribute => true,
            SyntaxKind::Subscript => self.tree.child(node, Role::Value).is_some_and(|value| {
                self.typed.expression(value).is_none_or(|ty| {
                    !matches!(
                        ty.kind(self.db),
                        TypeKind::Tuple(_) | TypeKind::List(_) | TypeKind::Dict { .. }
                    )
                }) && self.names_function(value)
            }),
            _ => false,
        }
    }

    /// The constant `node` names: a `Final` constant, by its name or through its module as in
    /// `units.G`, an enum member such as `Side.LEFT`, or a
    /// module-level function read as a value, such as `lorenz` passed to a `Callable`
    /// parameter. A function's value takes no bytes, since its type names the function
    /// (decision 0026), so it is written as `None` at that type. Any other expression whose
    /// value is a function, such as `(square, xs.pop())[0]`, is computed like any value, for
    /// what its parts do (roadmap 1.9.495).
    pub(crate) fn named_constant(&mut self, node: NodeId) -> Option<Constant<'db>> {
        let ty = self.ty(node);
        if let &TypeKind::Function { item, .. } = ty.kind(self.db)
            && self.db.body(item).caller_location
        {
            self.unsupported(
                node,
                "a function that warns at its caller's line as a value",
            );
        }
        if matches!(ty.kind(self.db), TypeKind::Function { .. }) {
            if !self.names_function(node) && !self.is_lambda_alone(node) {
                return None;
            }
            return Some(Constant {
                ty,
                value: ConstantValue::None,
            });
        }
        if let Some(value) = self.math_constant(node) {
            return Some(Constant::float(ty, value));
        }
        match self.tree.kind(node) {
            SyntaxKind::Name => self.final_constant(node, node, ty),
            SyntaxKind::Attribute
                if self.tree.child(node, Role::Attribute).is_some_and(|name| {
                    matches!(self.definition(name), Some(Definition::Item(..)))
                }) =>
            {
                // `units.G` or `physics.units.G`: a constant of another module, named
                // through the module.
                let name = self.tree.child(node, Role::Attribute)?;
                self.final_constant(name, node, ty)
            }
            SyntaxKind::Attribute => {
                if !matches!(ty.kind(self.db), TypeKind::Enum(_)) {
                    return None;
                }
                let value = self.tree.child(node, Role::Value)?;
                // `Side.LEFT`, or `units.Side.LEFT` through the enum's module.
                let class = match self.tree.kind(value) {
                    SyntaxKind::Name => value,
                    SyntaxKind::Attribute => self.tree.child(value, Role::Attribute)?,
                    _ => return None,
                };
                if !matches!(self.definition(class), Some(Definition::Item(..))) {
                    return None;
                }
                let name = self.tree.child(node, Role::Attribute)?;
                Some(Constant {
                    ty,
                    value: self.enum_position(ty, self.text_of(name))?,
                })
            }
            _ => None,
        }
    }

    /// The value of the member `name` of the enum `ty`: its position among the members.
    fn enum_position(&self, ty: Type<'db>, name: &str) -> Option<ConstantValue> {
        let TypeKind::Enum(nominal) = ty.kind(self.db) else {
            return None;
        };
        let item = Item::new(self.db, self.package, nominal.file, nominal.name);
        let Declaration::Enum { variants, .. } = &self.db.declaration(item).declaration else {
            return None;
        };
        let position = variants.iter().position(|variant| variant == name)?;
        Some(ConstantValue::Integer(i128::try_from(position).ok()?))
    }

    /// The `Final` constant the name `name` resolves to, as a constant of type `ty`, or `None`
    /// when it names anything else. A string or a truth value is read from the constant's own
    /// line, since its declaration holds numbers alone. One the compiler could not compute is
    /// reported at `node`, the whole expression.
    fn final_constant(
        &mut self,
        name: NodeId,
        node: NodeId,
        ty: Type<'db>,
    ) -> Option<Constant<'db>> {
        let &Definition::Item(file, name) = self.definition(name)? else {
            return None;
        };
        let item = Item::new(self.db, self.package, file, name);
        let Declaration::Constant { value, .. } = &self.db.declaration(item).declaration else {
            return None;
        };
        let value = match value {
            Some(Value::Integer(value)) if self.is_integer(ty) => {
                ConstantValue::Integer(i128::from(*value))
            }
            #[expect(clippy::cast_precision_loss, reason = "a constant as a float")]
            Some(Value::Integer(value)) => ConstantValue::Float((*value as f64).to_bits()),
            Some(Value::Float(bits)) => ConstantValue::Float(*bits),
            None => {
                if let Some(value) = self.written_constant(item, ty) {
                    value
                } else {
                    self.unsupported(node, "constants whose value is not a number");
                    ConstantValue::None
                }
            }
        };
        Some(Constant { ty, value })
    }

    /// The value of the `Final` constant `item`, of type `ty`, when a string, a truth value or
    /// an enum's member is written for it, as in `MEAN: Final = "mean"` or
    /// `START: Final = Side.LEFT`.
    fn written_constant(&self, item: Item<'db>, ty: Type<'db>) -> Option<ConstantValue> {
        let tree = self.db.parse(item.file(self.db)).tree();
        let text = item.file(self.db).source(self.db).text();
        let statement = tree
            .children_with(tree.root(), Role::Body)
            .find(|&statement| tree.child(statement, Role::Target) == Some(item.name(self.db)))?;
        let value = tree.child(statement, Role::Value)?;
        match tree.kind(value) {
            SyntaxKind::True => Some(ConstantValue::Bool(true)),
            SyntaxKind::False => Some(ConstantValue::Bool(false)),
            SyntaxKind::StringLiteral => {
                crate::escapes::string(tree.text(value, text)).map(ConstantValue::Str)
            }
            // Another constant's name, whose value is written there, or an enum's member.
            SyntaxKind::Name | SyntaxKind::Attribute => {
                let name = tree.child(value, Role::Attribute).unwrap_or(value);
                let resolved = self.db.resolve(self.package, item.file(self.db));
                match resolved.definition(name) {
                    Some(&Definition::Item(file, name)) => {
                        self.written_constant(Item::new(self.db, self.package, file, name), ty)
                    }
                    _ => self.enum_position(ty, tree.text(name, text)),
                }
            }
            _ => None,
        }
    }

    /// The value of `pi`, `e`, `tau`, `inf` or `nan` from `math`, when `node` names one, as
    /// `pi` or `math.pi`: Python's values, the `f64`s nearest the mathematical constants.
    fn math_constant(&self, node: NodeId) -> Option<f64> {
        let name = match self.tree.kind(node) {
            SyntaxKind::Name => node,
            SyntaxKind::Attribute => self.tree.child(node, Role::Attribute)?,
            _ => return None,
        };
        let Some(Definition::Standard {
            module: "math",
            member: Some(member),
        }) = self.definition(name)
        else {
            return None;
        };
        match member.as_str() {
            "pi" => Some(std::f64::consts::PI),
            "e" => Some(std::f64::consts::E),
            "tau" => Some(std::f64::consts::TAU),
            "inf" => Some(f64::INFINITY),
            "nan" => Some(f64::NAN),
            _ => None,
        }
    }
}
