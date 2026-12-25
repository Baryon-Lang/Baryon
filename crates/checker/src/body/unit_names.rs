//! A unit given by itself to a library function, as `AstroPy`'s programs give one:
//! `Angle(1.0, u.deg)`, `Distance(8.2, u.kpc)` and
//! `SkyCoord("00 42 44 +41 16 09", unit=(u.hourangle, u.deg))` (roadmap 4.2.18.28).
//!
//! The library's parameter is `unit: str`, the unit's name, since the class keeps a unit it
//! learns while the program runs. A unit is known when the program is compiled, so the compiler
//! gives such a parameter the unit's name, `"deg"`, and a tuple of units their names with commas
//! between, `"hourangle,deg"`: the texts those parameters take already. No other parameter takes
//! a unit, and neither does a program's own function (decision 0078, point 8).

use super::Body;
use database::{File, LIBRARY_ROOT};
use types::{Callee, Parameter, Type, TypeKind};

impl<'db> Body<'db> {
    /// Whether `parameter`, of a function or method in `file`, takes `found`, a unit or a tuple
    /// of units, as the text of its name.
    pub(super) fn takes_unit_name(
        &self,
        file: File,
        parameter: &Parameter<'db>,
        found: Type<'db>,
    ) -> bool {
        let is_unit =
            |ty: Type<'db>| matches!(ty.kind(self.db), TypeKind::Unit(unit) if !unit.is_open());
        let named = match found.kind(self.db) {
            TypeKind::Tuple(items) => !items.is_empty() && items.iter().all(|&item| is_unit(item)),
            _ => is_unit(found),
        };
        let text = match parameter.ty.kind(self.db) {
            TypeKind::Optional(inner) => matches!(inner.kind(self.db), TypeKind::Str),
            kind => matches!(kind, TypeKind::Str),
        };
        named
            && text
            && parameter.name == "unit"
            && file.source(self.db).name().starts_with(LIBRARY_ROOT)
    }

    /// The file of the function or method a call runs, `None` for a call of a value and of what
    /// the language provides.
    pub(super) fn callee_file(&self, callee: &Callee<'db>) -> Option<File> {
        match callee {
            Callee::Function(item) | Callee::Method(item) => Some(item.file(self.db)),
            Callee::Constructor(_) | Callee::Conversion(_) | Callee::Builtin(_) | Callee::Value => {
                None
            }
        }
    }
}
