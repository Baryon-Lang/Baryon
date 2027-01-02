//! What a generic function's body asks of the types it is called with (roadmap 1.7.32).
//!
//! The bound of a type parameter says what the body may do with its values, and the `body`
//! module checks that once, with `T` left open. A few forms are allowed on every `T`, or on
//! every `T: Number`, although some type lacks them: `==`, `!=` and `in` on values of a `T`, and
//! `<`, `min`, `sorted`, `//`, `round` and the like under `Number`, which complex numbers do not
//! have. Such a form is judged where the program fixes `T`, and an error is reported at that
//! call, as one for `.copy()` is (decision 0066, point 3):
//!
//! ```text
//! error: `largest` cannot take `complex` as its `T`: `<` cannot order `complex` values
//! ```
//!
//! [`check`] reads each call in a file whose type arguments are all known, and follows the calls
//! that generic functions make of each other from there, so an error is always at a call the
//! reader can change. It judges a function by checking its body again with the types in place
//! ([`body_at`]), which is what lowering compiles such an instance from, so what passes here is
//! what is built. Only a function that holds one of these forms is checked again.

use crate::body::{self, relations};
use crate::growing::{self, Sizes};
use crate::outline::{Entry, Kind, outline, type_parameters};
use crate::reached;
use crate::traits::{self, Trait};
use database::{File, Package};
use diagnostics::{Diagnostic, Severity};
use source::Span;
use std::collections::HashMap;
use syntax::{NodeId, Operator, Role, SyntaxKind, SyntaxTree};
use types::{Call, Callee, Item, Primitive, Type, TypeDb, TypeKind, TypedBody};

/// How many generic calls deep a call is followed: past the levels
/// that [`Sizes`] lets a type nest, so a chain that makes its
/// types larger at every step is found.
const DEEPEST: usize = 80;

/// How many instances the calls of one file are followed through; a program with more than this
/// many is judged by the build alone past them.
const MOST: usize = 4_000;

/// The `Name` node of each type parameter in scope in the body of `entry`, a function or method
/// in `file`: its class's first, then its own.
fn in_scope(db: &dyn TypeDb, file: File, entry: &Entry) -> Vec<NodeId> {
    let class = entry.class.and_then(|class| outline(db, file).get(class));
    let mut parameters = match class.map(|class| &class.kind) {
        Some(Kind::Class(class)) => class.type_parameters.clone(),
        _ => Vec::new(),
    };
    let tree = db.parse(file).tree();
    parameters.extend(type_parameters(tree, entry.statement));
    parameters
}

/// The body of `item` checked with its type parameters fixed, as [`crate::body_at`] says.
pub(crate) fn body_at<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
    arguments: &[Type<'db>],
) -> TypedBody<'db> {
    let file = item.file(db);
    let Some(entry) = outline(db, file).get(item.name(db)) else {
        return TypedBody::default();
    };
    let parameters = in_scope(db, file, entry);
    let Some(arguments) = arguments.get(..parameters.len()) else {
        return TypedBody::default();
    };
    body::check(db, item.package(db), file, entry, (&parameters, arguments))
}

/// The errors of the calls in `file`, a file of `package`, that fix a type parameter to a type
/// the called function cannot work with.
///
/// Cost: one look at each call, and one check of the called body for each new choice of types
/// of a function that holds a form this module judges.
pub(crate) fn check(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    let mut judge = Judge {
        db,
        known: HashMap::new(),
        sizes: Sizes::default(),
    };
    let tree = db.parse(file).tree();
    let mut found = Vec::new();
    for entry in outline(db, file).entries() {
        if entry.kind != Kind::Function {
            continue;
        }
        let item = Item::new(db, package, file, entry.name);
        let typed = db.body(item);
        let open = reached::is_open(db, item);
        for (node, call) in &typed.calls {
            let Some((callee, arguments)) = instance(db, (tree, typed), node.0, call) else {
                continue;
            };
            if arguments.iter().any(|&ty| relations::is_open(db, ty)) {
                continue;
            }
            if let Some(fault) = judge.fault(callee, &arguments, 0)
                && !(open && fault.unbuilt)
            {
                let error = if fault.endless {
                    fault.error
                } else {
                    fault.at(db, tree.span(node.0), callee, &arguments)
                };
                if !found.contains(&error) {
                    found.push(error);
                }
            }
        }
    }
    found
}

/// The function that `call`, at `node` of a checked body, calls and the types it gives the type
/// parameters in scope there. `None` for a call that fixes none, or whose class's types the
/// receiver does not show.
fn instance<'db>(
    db: &'db dyn TypeDb,
    (tree, typed): (&SyntaxTree, &TypedBody<'db>),
    node: NodeId,
    call: &Call<'db>,
) -> Option<(Item<'db>, Vec<Type<'db>>)> {
    let (Callee::Function(item) | Callee::Method(item)) = call.callee else {
        return None;
    };
    let file = item.file(db);
    let entry = outline(db, file).get(item.name(db))?;
    let wanted = in_scope(db, file, entry).len();
    if wanted == 0 {
        return None;
    }
    let mut arguments = Vec::new();
    if let Some(class) = entry.class
        && wanted > call.type_arguments.len()
    {
        let before_dot = tree
            .child(node, Role::Function)
            .and_then(|function| tree.child(function, Role::Value));
        let receiver = call.arguments.first().copied().flatten().map(|key| key.0);
        arguments = [before_dot, receiver, Some(node)]
            .into_iter()
            .flatten()
            .find_map(|value| match typed.expression(value)?.kind(db) {
                TypeKind::Struct(nominal) if nominal.file == file && nominal.name == class => {
                    Some(nominal.arguments.clone())
                }
                _ => None,
            })?;
    }
    arguments.extend(&call.type_arguments);
    (arguments.len() == wanted).then_some((item, arguments))
}

/// Judges instances, each once.
struct Judge<'db> {
    /// The database.
    db: &'db dyn TypeDb,
    /// What was found for each instance; `None` too for one still being judged, whose own calls
    /// of itself add nothing.
    known: HashMap<(Item<'db>, Vec<Type<'db>>), Option<Fault>>,
    /// How large the types of the calls have grown.
    sizes: Sizes<'db>,
}

/// Why a function cannot be compiled for the types a call gives it.
#[derive(Clone)]
struct Fault {
    /// The error found in the body, whose types are the call's.
    error: Diagnostic,
    /// Whether the error is that types grow for ever, which is a mistake in the body whatever the
    /// first call's types are.
    endless: bool,
    /// Whether the error is a form that no stage builds, which is judged where the program calls
    /// the function that holds it ([`reached`]).
    unbuilt: bool,
}

impl Fault {
    /// The error at `span`, a call of `callee` with `arguments`, with this one's place in the
    /// body beside it.
    fn at<'db>(
        self,
        db: &'db dyn TypeDb,
        span: Span,
        callee: Item<'db>,
        arguments: &[Type<'db>],
    ) -> Diagnostic {
        let file = callee.file(db);
        let (tree, text) = (db.parse(file).tree(), file.source(db).text());
        let given = outline(db, file)
            .get(callee.name(db))
            .map(|entry| in_scope(db, file, entry))
            .unwrap_or_default()
            .into_iter()
            .zip(arguments)
            .map(|(name, ty)| format!("`{}` as its `{}`", ty.display(db), tree.text(name, text)))
            .collect::<Vec<_>>()
            .join(" and ");
        let message = format!(
            "`{}` cannot take {given}: {}",
            tree.text(callee.name(db), text),
            self.error.message()
        );
        let mut error = Diagnostic::error(message).with_primary(span, "called here");
        if let Some(label) = self.error.primary() {
            error = error.with_secondary(label.span(), label.message());
        }
        for note in self.error.notes() {
            error = error.with_note(note);
        }
        error
    }
}

impl<'db> Judge<'db> {
    /// What stops `item` from being compiled for `arguments`: an error in its own body, or in
    /// that of a function it calls with types that depend on them.
    fn fault(&mut self, item: Item<'db>, arguments: &[Type<'db>], depth: usize) -> Option<Fault> {
        let key = (item, arguments.to_vec());
        if let Some(known) = self.known.get(&key) {
            return known.clone();
        }
        if depth > DEEPEST || self.known.len() >= MOST {
            return None;
        }
        self.known.insert(key.clone(), None);
        let found = self
            .element_fault(item, arguments)
            .or_else(|| self.own_fault(item, arguments))
            .or_else(|| self.called_fault(item, arguments, depth));
        self.known.insert(key, found.clone());
        found
    }

    /// The error of an array of `T` in the body of `item` whose `T` the types make a tuple or an
    /// optional. An array of tuples is not built, and one of `f64 | None` written out is an array
    /// with missing values, which is stored in another way (issue #975).
    fn element_fault(&self, item: Item<'db>, arguments: &[Type<'db>]) -> Option<Fault> {
        let db = self.db;
        let file = item.file(db);
        let parameters = in_scope(db, file, outline(db, file).get(item.name(db))?);
        let held =
            |ty: Type<'db>| matches!(ty.kind(db), TypeKind::Tuple(_) | TypeKind::Optional(_));
        if !arguments.iter().any(|&ty| held(ty)) {
            return None;
        }
        db.body(item).expressions.iter().find_map(|(node, ty)| {
            let TypeKind::Array { element, .. } = ty.kind(db) else {
                return None;
            };
            if !matches!(element.kind(db), TypeKind::Parameter { .. }) {
                return None;
            }
            let element = relations::substitute(db, *element, file, &parameters, arguments);
            let message = format!(
                "an array in generic code cannot hold `{}` yet",
                element.display(db)
            );
            held(element).then(|| Fault {
                error: Diagnostic::error(message)
                    .with_primary(db.parse(file).tree().span(node.0), "an array of them"),
                endless: false,
                unbuilt: true,
            })
        })
    }

    /// The first error in the body of `item` at a form that depends on the types.
    fn own_fault(&self, item: Item<'db>, arguments: &[Type<'db>]) -> Option<Fault> {
        let db = self.db;
        let file = item.file(db);
        let entry = outline(db, file).get(item.name(db))?;
        let (tree, open) = (db.parse(file).tree(), db.body(item));
        // An error in the body itself is reported once, there.
        let failed = |error: &Diagnostic| error.severity() == Severity::Error;
        if open.diagnostics.iter().any(failed) {
            return None;
        }
        let judged = judged(db, item.package(db), (tree, entry.statement), open);
        if judged.is_empty() {
            return None;
        }
        // A whole number too large for the type stops the program where it is compared, as
        // `T(300)` does (decision 0066).
        let text = file.source(db).text();
        let literal = |span: Span| {
            text.get(span.start() as usize..)
                .is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_digit()))
        };
        let within = |span: Span| {
            judged.iter().any(|&node| {
                let judged = tree.span(node);
                judged.start() <= span.start()
                    && span.end() <= judged.end()
                    && !(tree.kind(node) == SyntaxKind::Compare && literal(span))
            })
        };
        let typed = body_at(db, item, arguments);
        if let Some(error) = complex_modulus(db, (tree, open), &typed) {
            return Some(Fault {
                error,
                endless: false,
                unbuilt: false,
            });
        }
        // A form that no stage builds for any type is the `reached` module's to report.
        let noted = |span: Span| {
            let mut places = open.diagnostics.iter().filter_map(Diagnostic::primary);
            places.any(|label| label.span() == span)
        };
        typed
            .diagnostics
            .into_iter()
            .find(|error| {
                error.severity() != Severity::Warning
                    && error
                        .primary()
                        .is_some_and(|label| within(label.span()) && !noted(label.span()))
            })
            .map(|error| Fault {
                unbuilt: error.severity() == Severity::Note,
                error: reached::as_error(&error),
                endless: false,
            })
    }

    /// The fault of a function that `item` calls with types that depend on its own type
    /// parameters.
    fn called_fault(
        &mut self,
        item: Item<'db>,
        arguments: &[Type<'db>],
        depth: usize,
    ) -> Option<Fault> {
        let db = self.db;
        let file = item.file(db);
        let parameters = in_scope(db, file, outline(db, file).get(item.name(db))?);
        let (tree, typed) = (db.parse(file).tree(), db.body(item));
        typed.calls.iter().find_map(|(node, call)| {
            let (callee, given) = instance(db, (tree, typed), node.0, call)?;
            // A call with other types is judged where the file that holds it is checked, unless
            // what it asks for is not built.
            if !given.iter().any(|&ty| relations::is_open(db, ty)) {
                return self
                    .fault(callee, &given, depth + 1)
                    .filter(|fault| fault.unbuilt);
            }
            let given: Vec<Type<'db>> = given
                .into_iter()
                .map(|ty| relations::substitute(db, ty, file, &parameters, arguments))
                .collect();
            let known = self.known.contains_key(&(callee, given.clone()));
            if !known && self.sizes.is_endless(db, callee, &given) {
                let error = growing::endless(db, callee, tree.span(node.0));
                return Some(Fault {
                    error,
                    endless: true,
                    unbuilt: false,
                });
            }
            if given.iter().any(|&ty| relations::is_open(db, ty)) {
                return None;
            }
            self.fault(callee, &given, depth + 1)
        })
    }
}

/// The error of an `abs(x)` that the body `open` reads as the type parameter of `x`, and that is
/// a float instead since `x` is complex in `fixed`, the body for the types of one call.
fn complex_modulus<'db>(
    db: &'db dyn TypeDb,
    (tree, open): (&SyntaxTree, &TypedBody<'db>),
    fixed: &TypedBody<'db>,
) -> Option<Diagnostic> {
    open.calls.iter().find_map(|(node, call)| {
        if !matches!(&call.callee, Callee::Builtin(name) if name == "abs") {
            return None;
        }
        let value = call.arguments.first().copied().flatten()?;
        if !matches!(
            open.expression(value.0)?.kind(db),
            TypeKind::Parameter { .. }
        ) {
            return None;
        }
        let ty = fixed.expression(value.0)?;
        if !matches!(ty.kind(db), TypeKind::Primitive(Primitive::Complex(_))) {
            return None;
        }
        let modulus = fixed.expression(node.0)?;
        let message = format!(
            "`abs` of a `{}` value is an `{}`",
            ty.display(db),
            modulus.display(db)
        );
        let note = format!(
            "a value of `{}` is wanted here, and the modulus of a complex number is a float",
            ty.display(db)
        );
        Some(
            Diagnostic::error(message)
                .with_primary(tree.span(node.0), "a float")
                .with_note(note),
        )
    })
}

/// The places in the function `statement`, whose checked body is `typed`, that hold a form
/// judged for each instance: a comparison, `//`, `%`, `*=`, a built-in that compares or adds, a
/// conversion, a format specification or the text of an array, on a value whose type a type
/// parameter is part of. Showing any other value and copying one have checks of their own, and a `VectorSpace` state has what its bound
/// lists whatever its type.
fn judged<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    (tree, statement): (&SyntaxTree, NodeId),
    typed: &TypedBody<'db>,
) -> Vec<NodeId> {
    let open = |node: NodeId| {
        typed.expression(node).is_some_and(|ty| {
            relations::is_open(db, ty)
                && !relations::is_unknown(db, ty)
                && !matches!(ty.kind(db), TypeKind::Parameter { file, name }
                    if traits::bound(db, package, *file, *name) == Some(Trait::VectorSpace))
        })
    };
    // The text of an array of structs or enum members is not built.
    let shows_array = |node: NodeId| {
        open(node)
            && typed.expression(node).is_some_and(|ty| {
                relations::contains(db, ty, &|ty| matches!(ty.kind(db), TypeKind::Array { .. }))
            })
    };
    let mut found = Vec::new();
    let mut stack = vec![statement];
    while let Some(node) = stack.pop() {
        let judged = match tree.kind(node) {
            // `is None` asks nothing of the type.
            SyntaxKind::Compare => {
                let left = tree.child(node, Role::Left).is_some_and(open);
                tree.children(node)
                    .filter(|&link| tree.kind(link) == SyntaxKind::Comparator)
                    .filter(|&link| {
                        !matches!(tree.node(link).operator(), Operator::Is | Operator::IsNot)
                    })
                    .any(|link| left || tree.children(link).any(open))
            }
            SyntaxKind::BinaryOperation | SyntaxKind::AugmentedAssign => {
                // A complex number has no `//` and `%`, and no `*=` in a parallel loop.
                let asks = match tree.node(node).operator() {
                    Operator::FloorDivide | Operator::Modulo => true,
                    Operator::Multiply => tree.kind(node) == SyntaxKind::AugmentedAssign,
                    _ => false,
                };
                asks && tree.children(node).any(open)
            }
            SyntaxKind::Interpolation => tree.child(node, Role::Value).is_some_and(|value| {
                open(value) && (tree.child(node, Role::Format).is_some() || shows_array(value))
            }),
            SyntaxKind::Call => typed.call(node).is_some_and(|call| {
                let arguments = || call.arguments.iter().flatten().map(|key| key.0);
                let judged = match &call.callee {
                    Callee::Builtin(name) => matches!(
                        name.rsplit('.').next(),
                        Some(
                            "abs"
                                | "count"
                                | "divmod"
                                | "index"
                                | "max"
                                | "min"
                                | "prod"
                                | "remove"
                                | "sort"
                                | "sorted"
                                | "sum"
                        )
                    ),
                    Callee::Conversion(_) => true,
                    _ => false,
                };
                let shown = matches!(&call.callee, Callee::Builtin(name)
                    if matches!(name.as_str(), "print" | "repr" | "str"));
                judged && arguments().any(open) || shown && arguments().any(shows_array)
            }),
            _ => false,
        };
        if judged {
            found.push(node);
        }
        stack.extend(tree.children(node));
    }
    found
}
