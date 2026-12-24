//! A standard module's member written as a type (roadmap 1.9.56). There are two the compiler
//! builds in: `random.Philox`, the generator (decision 0028), written as a parameter's type,
//! `g: InOut[Philox]`, is the same type `Philox(seed)` gives; and `gpu.DeviceArray[f64, 1]` is an
//! array in a GPU's memory (decision 0093). Any other member, or the module itself, is an error where it is written, rather than an unknown type that the backend
//! stops on later:
//!
//! ```text
//! error: `zlib.error` is not a type in Baryon
//! ```

use crate::body::untyped_calls::python_member_note;
use crate::lower::Lowerer;
use syntax::NodeId;
use types::{StandardType, Type, TypeKind};

impl<'db> Lowerer<'db> {
    /// The type `member` of the standard module `module` means, written at `node`, with the
    /// type arguments of `subscript` if any; `member` is `None` for the module itself.
    pub(crate) fn standard_type(
        &mut self,
        node: NodeId,
        module: &str,
        member: Option<&str>,
        subscript: Option<NodeId>,
    ) -> Type<'db> {
        let Some(member) = member else {
            let message = format!("`{module}` is a module, not a type");
            return self.error(node, &message, "expected a type", None);
        };
        if (module, member) == ("gpu", "DeviceArray") {
            let arguments = subscript.map_or_else(Vec::new, |subscript| self.arguments(subscript));
            return match arguments[..] {
                [element, rank] => self.device_array(element, rank),
                _ => self.error(
                    node,
                    "`DeviceArray` needs an element type and a number of dimensions",
                    "not both given",
                    Some("for example `DeviceArray[f64, 1]`"),
                ),
            };
        }
        if (module, member) != ("random", "Philox") {
            let message = format!("`{module}.{member}` is not a type in Baryon");
            let hint = python_member_note(module, member).unwrap_or_else(|| {
                format!("the language reference lists the types `{module}` has")
            });
            return self.error(node, &message, "not a type", Some(&hint));
        }
        if subscript.is_some() {
            return self.error(
                node,
                "`Philox` takes no type arguments",
                "remove the brackets",
                None,
            );
        }
        Type::new(self.db, TypeKind::Standard(StandardType::Philox))
    }
}

/// The standard type a built-in name other than a primitive's stands for: `File`, and
/// `_Writer`, which only the standard library's files can name (the resolver's rule).
pub(crate) fn named_standard(name: &str) -> Option<StandardType> {
    match name {
        "File" => Some(StandardType::File),
        "_Writer" => Some(StandardType::Hdf5Writer),
        _ => None,
    }
}
