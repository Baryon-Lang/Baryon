//! What the host cannot do with a whole `DeviceArray` (decisions 0093 and 0099), and the errors
//! that say what to write instead: read it, assign or lend a slice of it to be changed, or give
//! it other numbers or another unit, which would make a new array on the GPU with nothing in the
//! source to say that it can fail (roadmap 4.5.10).

use super::Body;
use super::relations;
use syntax::NodeId;
use types::{Type, TypeKind};

/// What to do instead of using a whole `DeviceArray` on the host.
const WHOLE: &str = "write the work as a `prange` loop, which runs on the GPU, or copy the array \
                     back with `to_host()`";

impl<'db> Body<'db> {
    /// Whether `target`, an assignment's target of type `held`, is a slice of a `DeviceArray`,
    /// after reporting it: only a call that can fail copies to a device.
    pub(super) fn device_slice_assigned(&mut self, target: NodeId, held: Type<'db>) -> bool {
        let refused = self.is_device_array(held) && self.is_view(target);
        if refused {
            let place = self.tree.text(target, self.text);
            self.lowerer.error(
                target,
                "a slice of a `DeviceArray` cannot be assigned to",
                "a copy to the GPU, which can fail",
                Some(&format!(
                    "write the copy as a call, `gpu.copy_into({place}, a)`"
                )),
            );
        }
        refused
    }

    /// Whether `argument`, of type `ty` and passed as `InOut`, is a slice of a `DeviceArray`,
    /// after reporting it. A function may give an `InOut` parameter a new array, which a slice,
    /// owning nothing, cannot take. An array of the host is passed as a copy that is written
    /// back; on a device each of those copies could fail, with nothing in the source to say so.
    pub(super) fn device_slice_changed(&mut self, argument: NodeId, ty: Type<'db>) -> bool {
        let refused = self.is_device_array(ty) && self.is_view(argument);
        if refused {
            self.lowerer.error(
                argument,
                "a slice of a `DeviceArray` cannot be passed as `InOut`",
                "a view of memory on the GPU",
                Some(
                    "pass the whole array and the range to change, `fill(d, 1, n)`, or change a \
                     copy and put it back with `gpu.copy_into`",
                ),
            );
        }
        refused
    }

    /// Whether `ty` is a `DeviceArray`, with a unit or without.
    pub(super) fn is_device_array(&self, ty: Type<'db>) -> bool {
        matches!(
            self.unit_view(ty).0.kind(self.db),
            TypeKind::DeviceArray { .. }
        )
    }

    /// Reports `node`, the `value` of a whole `DeviceArray` with a unit. An array of the host
    /// gives a new array there; on a device that could fail, with nothing in the source to say
    /// so.
    pub(super) fn device_numbers(&mut self, node: NodeId) -> Type<'db> {
        self.lowerer.error(
            node,
            "the numbers of a `DeviceArray` with a unit cannot be read as a whole",
            "a new array on the GPU, which can fail",
            Some(
                "read the number of each element in the `prange` loop, `d[i].value`, or those of \
                 a copy, `d.to_host().value`",
            ),
        )
    }

    /// Reports, at `node`, a whole `DeviceArray` whose numbers would have to be computed anew
    /// for another unit. A conversion of an array of the host makes a new one; on a device that
    /// could fail, with nothing in the source to say so.
    pub(super) fn other_device_unit(&mut self, node: NodeId) -> Type<'db> {
        self.lowerer.error(
            node,
            "a `DeviceArray` cannot be converted to another unit as a whole",
            "a new array on the GPU, which can fail",
            Some(
                "convert each element in the `prange` loop that reads it, `d[i].to(u.m)`, or \
                 convert the array before it is copied, `gpu.to_device(a.to(u.m))`",
            ),
        )
    }

    /// Reports `what` at `node`, work on a whole `DeviceArray` that only an array of the host
    /// can do.
    pub(super) fn not_on_host(&mut self, node: NodeId, what: &str) -> Type<'db> {
        let message = format!("a `DeviceArray` is on a GPU, so {what} cannot read it here");
        self.lowerer
            .error(node, &message, "needs an array of the host", Some(WHOLE))
    }

    /// Reports the first of `arguments`, of `types`, that is a whole `DeviceArray` given to the
    /// built-in `name`, which would read every element: any but `len`, and `print` and `str`,
    /// which have [an error of their own](Self::shows_no_device_array).
    pub(super) fn device_builtin(
        &mut self,
        name: &str,
        arguments: &[NodeId],
        types: &[Type<'db>],
    ) -> Option<Type<'db>> {
        if matches!(name, "len" | "print" | "str" | "repr") {
            return None;
        }
        let position = types.iter().position(|&ty| self.is_device_array(ty))?;
        Some(self.not_on_host(arguments[position], &format!("`{name}`")))
    }

    /// Reports `node`, a value of type `ty` that `print`, `str` or an f-string shows, when it is
    /// or holds a `DeviceArray`, whose elements the host cannot reach.
    pub(super) fn shows_no_device_array(&mut self, node: NodeId, ty: Type<'db>) {
        if relations::holds_device_array(self.db, ty) {
            self.lowerer.error(
                node,
                "a `DeviceArray` is on a GPU, so it cannot be shown from here",
                "needs an array of the host",
                Some("copy it back first: `print(d.to_host())`"),
            );
        }
    }
}
