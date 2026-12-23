//! Python's everyday built-in functions that need no rule beyond a signature (roadmap 1.7.71):
//! `chr(i)`, the character of a code point, and `ord(c)`, the code point of a character. Each is
//! checked as a call of a function with that signature, and recorded as the built-in of its
//! name. `divmod` and `pow` are the `number_builtins` module's.

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Callee, Integer, Mode, Parameter, Primitive, Signature, Type, TypeKind};

impl<'db> Body<'db> {
    /// The type of the call `node` of the built-in `name` with `arguments`, or `None` when
    /// `name` is not one of this module's.
    pub(super) fn everyday_builtin(
        &mut self,
        node: NodeId,
        name: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let int = Type::new(
            self.db,
            TypeKind::Primitive(Primitive::Integer(Integer::I64)),
        );
        let text = Type::new(self.db, TypeKind::Str);
        let (parameter, ty, mode, returns) = match name {
            "chr" => ("i", int, Mode::Owned, text),
            "ord" => ("c", text, Mode::Borrow, int),
            _ => return self.number_builtin(node, name, arguments),
        };
        let signature = Signature {
            type_parameters: Vec::new(),
            parameters: vec![Parameter {
                name: parameter.to_owned(),
                ty,
                mode,
                default: false,
            }],
            returns,
            borrows: false,
        };
        let builtin = Callee::Builtin(name.to_owned());
        Some(self.check_call(node, name, &signature, None, builtin, arguments))
    }
}
