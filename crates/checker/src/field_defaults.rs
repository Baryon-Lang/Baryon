//! Struct field defaults (decision 0097, roadmap 1.7.40): `radius: f64 = 3.0` in a struct.
//!
//! The struct's declaration marks each field that has a default (the `declare` module), so its
//! constructor may leave it out. The default itself is an item of its own, named by the
//! field's `Name` node, as a parameter's computed default is (decision 0027): it declares a
//! function with no parameters that returns the field's type, and its body is the default's
//! expression, checked by [`crate::body::field_defaults`]. Lowering builds that function and
//! calls it wherever a constructor leaves the field out, unless the default is a literal or a
//! `Final` constant, which the call writes itself.
//!
//! Field defaults are not in the file's outline, so nothing that walks a class's methods sees
//! them; [`find`] reads them from the syntax when [`crate::declaration`] or [`crate::body()`]
//! is asked for one.

use crate::lower::Lowerer;
use crate::outline::outline;
use database::{File, Package};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Checked, Declaration, Item, Signature, TypeDb, TypedBody};

/// The field default whose `Name` node is `name`: the `Name` node of its class and the
/// `AnnotatedAssign` that declares the field. `None` when `name` names no field that has a
/// default.
///
/// Cost: one pass over the file's top-level statements and the bodies of its classes.
pub(crate) fn find(tree: &SyntaxTree, name: NodeId) -> Option<(NodeId, NodeId)> {
    tree.children_with(tree.root(), Role::Body)
        .filter(|&statement| tree.kind(statement) == SyntaxKind::ClassDefinition)
        .find_map(|class| {
            let statement = defaulted(tree, class)
                .into_iter()
                .find(|&statement| tree.child(statement, Role::Target) == Some(name))?;
            Some((tree.child(class, Role::Name)?, statement))
        })
}

/// The `AnnotatedAssign` statements of the class `class` that declare a field with a default.
fn defaulted(tree: &SyntaxTree, class: NodeId) -> Vec<NodeId> {
    tree.children_with(class, Role::Body)
        .filter(|&statement| tree.kind(statement) == SyntaxKind::AnnotatedAssign)
        .filter(|&statement| tree.child(statement, Role::Value).is_some())
        .filter(|&statement| {
            tree.child(statement, Role::Target)
                .is_some_and(|target| tree.kind(target) == SyntaxKind::Name)
        })
        .collect()
}

/// The signature of the default `name` declares, a function with no parameters that returns
/// its field's type, as the struct's declaration gives it. `None` when `name` is not a field
/// default of a struct, or its struct declares no such field, as when the default is refused.
fn signature(
    db: &dyn TypeDb,
    (package, file): (Package, File),
    name: NodeId,
) -> Option<(NodeId, NodeId, Signature<'_>)> {
    let tree = db.parse(file).tree();
    let (class, statement) = find(tree, name)?;
    let Declaration::Struct { fields, .. } = &db
        .declaration(Item::new(db, package, file, class))
        .declaration
    else {
        return None;
    };
    let wanted = tree.text(name, file.source(db).text());
    let field = fields
        .iter()
        .find(|field| field.name == wanted && field.default)?;
    let signature = Signature {
        type_parameters: Vec::new(),
        parameters: Vec::new(),
        returns: field.ty,
        borrows: false,
    };
    Some((class, statement, signature))
}

/// What the field default `name` declares: a function with no parameters that returns the
/// field's type. `None` when `name` is not one.
pub(crate) fn declaration(
    db: &dyn TypeDb,
    (package, file): (Package, File),
    name: NodeId,
) -> Option<Checked<'_>> {
    let (_, _, signature) = signature(db, (package, file), name)?;
    Some(Checked {
        declaration: Declaration::Function(signature),
        diagnostics: Vec::new(),
    })
}

/// The checked body of the field default `name`: its expression, typed against the field's
/// type. `None` when `name` is not one.
pub(crate) fn body(
    db: &dyn TypeDb,
    (package, file): (Package, File),
    name: NodeId,
) -> Option<TypedBody<'_>> {
    let (class, statement, signature) = signature(db, (package, file), name)?;
    Some(crate::body::field_defaults::check(
        db,
        (package, file),
        class,
        statement,
        &signature,
    ))
}

/// The `Name` node of every field default in `file`, for the file's diagnostics.
pub(crate) fn names(db: &dyn TypeDb, file: File) -> Vec<NodeId> {
    let tree = db.parse(file).tree();
    outline(db, file)
        .entries()
        .iter()
        .filter(|entry| matches!(entry.kind, crate::outline::Kind::Class(_)))
        .flat_map(|entry| defaulted(tree, entry.statement))
        .filter_map(|statement| tree.child(statement, Role::Target))
        .collect()
}

impl Lowerer<'_> {
    /// Whether the field `name`, declared by the `AnnotatedAssign` `statement`, has a default
    /// value that its struct's constructor may use (decision 0097). Reports a default in a
    /// struct that defines `__init__`, which is not built yet, and a field with no default
    /// after `defaulted`, the first field that has one, since a constructor that leaves
    /// arguments out leaves out the last ones, as a call does. The default's type is checked
    /// with the default's own body, in [`crate::body::field_defaults`].
    pub(crate) fn field_default(
        &mut self,
        statement: NodeId,
        name: &str,
        (initializer, defaulted): (bool, &Option<String>),
    ) -> bool {
        match self.tree.child(statement, Role::Value) {
            Some(value) if initializer => {
                self.error(
                    value,
                    "a field default beside `__init__` is not built yet",
                    "default in a struct with `__init__`",
                    Some(
                        "give the default as a default of `__init__`'s parameter, and set the \
                         field there",
                    ),
                );
                false
            }
            Some(_) => true,
            None => {
                if let Some(first) = defaulted {
                    let message = format!(
                        "field `{name}` has no default, but follows `{first}`, which has one"
                    );
                    let hint = format!(
                        "give `{name}` a default, or move it before `{first}`: a struct built \
                         without some fields leaves out the last ones"
                    );
                    let target = self
                        .tree
                        .child(statement, Role::Target)
                        .unwrap_or(statement);
                    self.error(target, &message, "no default", Some(&hint));
                }
                false
            }
        }
    }
}
