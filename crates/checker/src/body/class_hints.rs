//! What to define for a class to be indexed, searched, measured or looped over (decision 0101):
//! the notes under the errors for a class that defines none of the methods, and those that name
//! the fields of a class taken for a tuple or a dict, as `SciPy`'s results are both (roadmap 1.7.184).

use super::Body;
use database::LIBRARY_ROOT;
use syntax::{NodeId, Role};
use types::{Declaration, Item, Type, TypeKind};

/// How many of a class's fields a note names.
const NAMED: usize = 4;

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

    /// The names of the fields a program reads of a value of type `ty`, in the order written:
    /// those of a class, without the ones whose name starts with `_`. Empty for another type.
    fn public_fields(&self, ty: Type<'db>) -> Vec<&'db str> {
        let TypeKind::Struct(nominal) = ty.kind(self.db) else {
            return Vec::new();
        };
        let item = Item::new(self.db, self.lowerer.package, nominal.file, nominal.name);
        let Declaration::Struct { fields, .. } = &self.db.declaration(item).declaration else {
            return Vec::new();
        };
        let names = fields.iter().map(|field| field.name.as_str());
        names.filter(|name| !name.starts_with('_')).collect()
    }

    /// The note for unpacking a value of type `ty` whose parts are fields, as in
    /// `t, p = stats.ttest_ind(a, b)`: a name for the whole, then its fields. `None` for a type
    /// with no fields to read.
    pub(super) fn fields_to_read(&self, ty: Type<'db>) -> Option<String> {
        let fields = self.public_fields(ty);
        let reads: Vec<String> = fields
            .iter()
            .take(NAMED)
            .map(|field| format!("`result.{field}`"))
            .collect();
        let (last, others) = reads.split_last()?;
        let more = if fields.len() > NAMED {
            " and others"
        } else {
            ""
        };
        let listed = match others {
            [] => last.clone(),
            _ if more.is_empty() => format!("{} and {last}", others.join(", ")),
            _ => format!("{}, {last}", others.join(", ")),
        };
        Some(format!(
            "its parts are fields: give the whole one name, `result = ...`, then read \
             {listed}{more}"
        ))
    }

    /// Reports the subscript `node` of a value of the class `base` by a text, `found["height"]`,
    /// which reads a field in Python's `dict`s and in `SciPy`'s results, and returns the error
    /// type. `None` for any other subscript, and for a class with no fields to read.
    pub(super) fn field_by_text(&mut self, node: NodeId, base: Type<'db>) -> Option<Type<'db>> {
        let index = self.tree.child(node, Role::Index)?;
        let sought = self.literal_text(index)?.to_owned();
        let fields = self.public_fields(base);
        let first = fields.first()?;
        let value = self.tree.child(node, Role::Value)?;
        let value = self.tree.text(value, self.text);
        let hint = if fields.contains(&sought.as_str()) {
            format!("it is a field: `{value}.{sought}`")
        } else {
            let shown: Vec<String> = fields
                .iter()
                .take(NAMED)
                .map(|field| format!("`{field}`"))
                .collect();
            format!(
                "a class has fields, read as `{value}.{first}`: {}",
                shown.join(", ")
            )
        };
        let message = format!("a value of type `{}` cannot be indexed", self.show(base));
        Some(
            self.lowerer
                .error(node, &message, "not a sequence", Some(&hint)),
        )
    }
}
