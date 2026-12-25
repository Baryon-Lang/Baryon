//! `x._bits()` and `n._float()`, which read the bits of an `f64` as a `u64` and back: the two
//! built-ins that only the library's own maths may use: the functions for loops on a GPU (decision
//! 0103), and those of `math` that take a float apart (roadmap 1.7.151).

use super::Body;
use super::calls::Arguments;
use syntax::NodeId;
use types::{Call, Callee, Float, Integer, Key, Primitive, Type, TypeKind};

/// What the paths of the files that may use them start with, under
/// [`LIBRARY_ROOT`](database::LIBRARY_ROOT): `gpu_math.byn` and the internal files it is split
/// into, and `math_parts.byn`.
const FILES: [&str; 2] = ["gpu_math", "math_parts"];

impl<'db> Body<'db> {
    /// The call `node` of `method` on `value`, of type `base`, when it is `x._bits()` of an `f64`
    /// or `n._float()` of a `u64`, with no arguments, in one of the files [`FILES`] names. `None`
    /// anywhere else, where a number has no such method.
    pub(super) fn float_bits_method(
        &mut self,
        node: NodeId,
        (value, base): (NodeId, Type<'db>),
        method: &str,
        arguments: &Arguments,
    ) -> Option<Type<'db>> {
        let float = Primitive::Float(Float::F64);
        let bits = Primitive::Integer(Integer::U64);
        let (from, to) = match method {
            "_bits" => (float, bits),
            "_float" => (bits, float),
            _ => return None,
        };
        let source = self.lowerer.file.source(self.db);
        let within = source.name().strip_prefix(database::LIBRARY_ROOT)?;
        if !FILES.iter().any(|file| within.starts_with(file))
            || *base.kind(self.db) != TypeKind::Primitive(from)
            || !arguments.positional.is_empty()
            || !arguments.keywords.is_empty()
        {
            return None;
        }
        let call = Call {
            callee: Callee::Builtin(format!("float.{method}")),
            type_arguments: Vec::new(),
            arguments: vec![Some(Key(value))],
        };
        self.typed.calls.insert(Key(node), call);
        Some(Type::new(self.db, TypeKind::Primitive(to)))
    }
}
