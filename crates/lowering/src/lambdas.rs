//! `lambda` written as a call's argument (the decision 0026 amendment of 2026-12-23).
//!
//! The value of a lambda holds the variables it reads, as a tuple of them does. Each number is
//! copied in. A value that owns memory goes in as a second handle on it, a copy of its header and
//! never of its elements: the call only reads it, the closure is never dropped, and nothing
//! moves or changes the variable while the call runs (the checker's `lambdas` module). A lambda
//! that reads no variable is a constant that takes no bytes, as the name of a function is.
//!
//! The lambda's expression is lowered as a function of its own, named by the lambda's node. It
//! takes the lambda's parameters, then that tuple, borrowed. Monomorphization adds the tuple to
//! each call of the value (`monomorphize::direct_calls`), so such a call is the direct call a
//! named function's is, and the backend can write it in place.

use crate::builder::Builder;
use diagnostics::Diagnostic;
use mir::{Body, LocalKind, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Item, Mode, Parameter, Signature, Type, TypeDb, TypeKind};

/// The body of the function the lambda `item` compiles to: it gives what the lambda's
/// expression does.
///
/// # Errors
///
/// What lowering cannot handle yet in the expression, and no errors when the checker already
/// reported one in the function around the lambda.
pub(crate) fn lower<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
) -> Result<Body<'db>, Vec<Diagnostic>> {
    let (file, lambda) = (item.file(db), item.name(db));
    let tree = db.parse(file).tree();
    let (function, class) = enclosing_function(tree, lambda).ok_or_else(Vec::new)?;
    let name = tree.child(function, Role::Name).ok_or_else(Vec::new)?;
    let typed = db.body(Item::new(db, item.package(db), file, name));
    if crate::has_errors(&typed.diagnostics) {
        return Err(Vec::new());
    }
    let (Some(TypeKind::Function { callable, .. }), Some(expression)) = (
        typed.expression(lambda).map(|ty| ty.kind(db)),
        tree.child(lambda, Role::Body),
    ) else {
        return Err(Vec::new());
    };
    let TypeKind::Callable {
        parameters,
        modes,
        returns,
    } = callable.kind(db)
    else {
        return Err(Vec::new());
    };
    let text = file.source(db).text();
    let names = tree
        .child(lambda, Role::Parameters)
        .into_iter()
        .flat_map(|parameters| tree.children(parameters))
        .filter_map(|parameter| tree.child(parameter, Role::Name));
    let signature = Signature {
        type_parameters: Vec::new(),
        parameters: names
            .zip(parameters.iter().zip(modes))
            .map(|(name, (&ty, &mode))| Parameter {
                name: tree.text(name, text).to_owned(),
                ty,
                mode,
                default: false,
            })
            .collect(),
        returns: *returns,
        borrows: false,
    };
    let mut builder = Builder::new(db, item, &signature, typed, lambda, class);
    builder.lambda_variables(signature.parameters.len(), lambda);
    builder.default_body(expression);
    let body = builder.finish()?;
    debug_assert_eq!(body.validate(db), [], "lowering built an invalid lambda");
    Ok(body)
}

/// The function or method whose statements hold `node`, a node of `tree`: its
/// `FunctionDefinition`, with the class of a method. `None` outside every function.
///
/// Cost: a look at each top-level statement, and at each member of the class around `node`.
#[must_use]
pub fn enclosing_function(tree: &SyntaxTree, node: NodeId) -> Option<(NodeId, Option<NodeId>)> {
    let inside = tree.span(node);
    let holds = |around: &NodeId| {
        let span = tree.span(*around);
        span.start() <= inside.start() && inside.end() <= span.end()
    };
    let statement = tree
        .children_with(tree.root(), Role::Body)
        .find(|statement| holds(statement))?;
    match tree.kind(statement) {
        SyntaxKind::FunctionDefinition => Some((statement, None)),
        SyntaxKind::ClassDefinition => tree
            .children_with(statement, Role::Body)
            .find(|member| holds(member))
            .filter(|&member| tree.kind(member) == SyntaxKind::FunctionDefinition)
            .map(|method| (method, Some(statement))),
        _ => None,
    }
}

impl<'db> Builder<'db> {
    /// The variables around the lambda `lambda` that it reads, each by its first binding with
    /// its type as stored, in the order its value holds them. A type parameter, which has no
    /// value, is left out, as the checker does.
    fn lambda_reads(&self, lambda: NodeId) -> Vec<(NodeId, Type<'db>)> {
        self.db
            .resolve(self.package, self.file)
            .captured(self.tree, lambda)
            .into_iter()
            .filter_map(|(binding, _)| {
                let ty = self.typed.local(binding)?;
                Some((binding, crate::frames::erase(self.db, ty)))
            })
            .collect()
    }

    /// Whether `node` is a lambda that reads no variable around it, so its value takes no
    /// bytes, as a function's name does.
    pub(crate) fn is_lambda_alone(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Lambda && self.lambda_reads(node).is_empty()
    }

    /// Writes the value of the lambda `node` into `place`: the variables it reads.
    ///
    /// Cost: a copy of each number, `Fixed` array and struct it reads, and of the header of
    /// each list, array, dictionary and text, never of its elements.
    pub(crate) fn lambda(&mut self, place: Place, node: NodeId) {
        let mut held = Vec::new();
        for (binding, ty) in self.lambda_reads(node) {
            let read = match (self.aliases.get(&binding), self.variables.get(&binding)) {
                (Some((element, _)), _) => element.clone(),
                (None, Some(&local)) => Place::from(local),
                (None, None) => return self.unsupported(node, "this `lambda`"),
            };
            let read = if read.is_view() {
                // A row of an array has no header to copy, so it becomes an array the
                // statement drops, as a part lent by a conditional expression does.
                let copy = self.copy_view(read, ty, node);
                self.drop_later(copy);
                Place::from(copy)
            } else {
                read
            };
            if !self.is_copy(ty) {
                self.body.lent.insert(place.local);
            }
            held.push(Operand::Copy(read));
        }
        let ty = self.ty(node);
        self.assign(place, Rvalue::Aggregate(ty, held), node);
    }

    /// Keeps only the lambda's own `count` parameters of the variables this builder started
    /// with, those of the whole function around the lambda `lambda`, and adds the hidden last
    /// parameter that holds the variables it reads. Each is read in place there, as a loop
    /// variable that borrows its element is.
    fn lambda_variables(&mut self, count: usize, lambda: NodeId) {
        self.body.locals.truncate(1 + count);
        self.body.parameter_count = u32::try_from(count).unwrap_or(u32::MAX);
        self.caller = None;
        self.variables.retain(|_, local| local.index() <= count);
        let reads = self.lambda_reads(lambda);
        if reads.is_empty() {
            return;
        }
        let held = TypeKind::Tuple(reads.iter().map(|&(_, ty)| ty).collect());
        let kind = LocalKind::Parameter {
            // Not a name a program can write, so nothing in the body can read it.
            name: "captured variables".to_owned(),
            mode: Mode::Borrow,
        };
        let held = Type::new(self.db, held);
        let local = self.body.push_local(held, kind, self.tree.span(lambda));
        for (position, (binding, ty)) in (0..).zip(reads) {
            let place = Place::from(local).project(Projection::Field(position));
            self.aliases.insert(binding, (place, ty));
        }
    }
}
