//! What to define for a class to be indexed, searched, measured or looped over (decision 0101):
//! the notes under the errors for a class that defines none of the methods.

use super::Body;
use database::LIBRARY_ROOT;
use types::{Type, TypeKind};

impl<'db> Body<'db> {
    /// The note for a use of a value of type `ty` that needs the method `name`: what to define,
    /// when `ty` is a class of the program's own. `None` for any other type, which the program
    /// cannot add a method to.
    pub(super) fn class_hint(&self, ty: Type<'db>, name: &str) -> Option<&'static str> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return None;
        };
        let file = nominal.file.source(self.db);
        if file.name().starts_with(LIBRARY_ROOT) {
            return None;
        }
        Some(match name {
            "__getitem__" => {
                "a class answers `x[i]` once it defines \
                 `def __getitem__(self, index: ...) -> ...` (decision 0101)"
            }
            "__delitem__" => {
                "a class answers `del x[i]` once it defines \
                 `def __delitem__(self: InOut[Self], index: ...)` (decision 0101)"
            }
            "__contains__" => {
                "a class answers `v in x` once it defines \
                 `def __contains__(self, value: ...) -> bool` (decision 0101)"
            }
            "__len__" => {
                "a class has a length once it defines `def __len__(self) -> int` (decision 0101)"
            }
            _ => {
                "a class is looped over once it defines `__iter__` or `__next__` (decision 0053), \
                 or `__len__` and a `__getitem__` that takes an `int` (decision 0101)"
            }
        })
    }
}
