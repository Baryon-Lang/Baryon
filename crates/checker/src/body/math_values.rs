//! A function of `math` read as a value, `math.cos` passed where a `Callable[[f64], f64]` is
//! taken (roadmap 1.7.82).
//!
//! A function value names a function of Baryon source (decision 0026), and the compiler builds
//! the calls of `math` in place, so there is none to name. The library's `math_functions.byn`
//! holds one for each, `def cos[F: Float](x: F) -> F`, and the value is its instance for the
//! float type the `Callable` takes, as `cos[f64]` would be in a library file (decision 0092).
//! Calls stay direct: monomorphization puts the instance's body where the `Callable` is called.

use super::Body;
use super::relations::substitute_signature;
use types::{Declaration, Float, Item, Primitive, Type, TypeKind};

/// The library file whose functions stand for those of `math`.
const FUNCTIONS: &str = "math_functions";

impl<'db> Body<'db> {
    /// The type of `member` of `math` read as a value where `expected` is wanted: a function's
    /// own type, for `f32` when `expected` is a `Callable` that takes one, and for `f64`
    /// otherwise. `None` when `math` has no such function.
    pub(super) fn math_value(
        &self,
        member: &str,
        expected: Option<Type<'db>>,
    ) -> Option<Type<'db>> {
        let (file, name) = self.library_function(FUNCTIONS, member)?;
        let item = Item::new(self.db, self.lowerer.package, file, name);
        let Declaration::Function(signature) = &self.db.declaration(item).declaration else {
            return None;
        };
        let names: Vec<_> = signature
            .type_parameters
            .iter()
            .filter_map(|ty| match ty.kind(self.db) {
                TypeKind::Parameter { name, .. } => Some(*name),
                _ => None,
            })
            .collect();
        let single = Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F32)));
        let takes_single = expected.is_some_and(|expected| {
            matches!(expected.kind(self.db), TypeKind::Callable { parameters, .. }
                if parameters.first() == Some(&single))
        });
        let float = if takes_single {
            single
        } else {
            Type::new(self.db, TypeKind::Primitive(Primitive::Float(Float::F64)))
        };
        let arguments = vec![float; names.len()];
        let instance = substitute_signature(self.db, signature, file, &names, &arguments);
        let callable = Type::new(
            self.db,
            TypeKind::Callable {
                parameters: instance.parameters.iter().map(|p| p.ty).collect(),
                modes: instance.parameters.iter().map(|p| p.mode).collect(),
                returns: instance.returns,
            },
        );
        Some(Type::new(
            self.db,
            TypeKind::Function {
                item,
                type_arguments: arguments,
                callable,
                captures: Vec::new(),
            },
        ))
    }
}
