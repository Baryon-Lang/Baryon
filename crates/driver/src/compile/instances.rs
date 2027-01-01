//! The instances a program needs (roadmap 1.9.5, decision 0018): each function compiled at the
//! type arguments it is called at, collected by following calls from the roots, and each body
//! made ready for a backend.

use super::growing::Sizes;
use diagnostics::{Diagnostic, Severity};
use mir::{
    Argument, Body, Builtin, Callee, Operand, Phase, Piece, Place, Rvalue, StatementKind,
    TerminatorKind,
};
use source::Span;
use syntax::{NodeId, Role, SyntaxKind};
use types::{Declaration, Item, Nominal, TypeDb, TypeKind, TypedBody};

/// A function and the type arguments it is compiled at: none for a function that is not
/// generic (decision 0018).
#[derive(Clone, PartialEq, Eq, Hash)]
pub(crate) struct Instance<'db> {
    /// The function or method.
    pub(crate) item: Item<'db>,
    /// One concrete type per type parameter, in the order the signature lists them.
    pub(crate) arguments: Vec<types::Type<'db>>,
}

/// The instances a program needs, collected as they are found: the roots first, then each
/// instance that a collected body calls, once: an instance of a generic function, or the
/// function that computes a default (decision 0027), which is never a root.
pub(crate) struct Instances<'db> {
    /// Every instance found so far, in the order found.
    found: Vec<Instance<'db>>,
    /// The same instances, to find a repeat in constant time.
    seen: std::collections::HashSet<Instance<'db>>,
    /// How many of `found` [`wave`](Self::wave) has handed out.
    handed: usize,
    /// How large the type arguments are, to end a chain of calls that would grow for ever.
    sizes: Sizes<'db>,
    /// The functions already reported for such a chain, each reported once.
    reported: std::collections::HashSet<Item<'db>>,
}

impl<'db> Instances<'db> {
    /// Starts from `roots`, each compiled whether or not anything calls it.
    pub(crate) fn new(roots: Vec<Instance<'db>>) -> Self {
        Self {
            seen: roots.iter().cloned().collect(),
            found: roots,
            handed: 0,
            sizes: Sizes::default(),
            reported: std::collections::HashSet::new(),
        }
    }

    /// The instances found since the last call, to compile next, in the order found.
    pub(crate) fn wave(&mut self) -> Vec<Instance<'db>> {
        let wave = self.found[self.handed..].to_vec();
        self.handed = self.found.len();
        wave
    }

    /// Whether every instance found so far has been handed out.
    pub(crate) fn is_done(&self) -> bool {
        self.handed == self.found.len()
    }

    /// Adds each instance that `body` or one of its `prange` bodies calls and is not yet found.
    /// Only the blocks that `runs` says can run count (the `members` module).
    /// The body is an instance's, so its type arguments are concrete. A call of a function
    /// that is not generic finds its root, already found, unless the function is one the roots
    /// leave out, such as a default's.
    ///
    /// A call at a type larger than any program needs, or at one nested type too many, is
    /// reported in `errors` and not followed: its function calls itself for ever larger types,
    /// and collecting would never end (roadmap 1.9.2068 and 1.9.2073, issues #2011 and #2032).
    pub(crate) fn follow(
        &mut self,
        db: &'db dyn TypeDb,
        body: &Body<'db>,
        runs: &[bool],
        errors: &mut Vec<Diagnostic>,
    ) {
        for outlined in &body.outlined {
            self.follow(db, outlined, &vec![true; outlined.blocks.len()], errors);
        }
        for (block, _) in body.blocks.iter().zip(runs).filter(|(_, runs)| **runs) {
            if let TerminatorKind::Call {
                callee:
                    Callee::Function {
                        item,
                        type_arguments,
                    },
                ..
            } = &block.terminator.kind
            {
                let instance = Instance {
                    item: *item,
                    arguments: type_arguments.clone(),
                };
                if !self.seen.insert(instance.clone()) {
                    continue;
                }
                if self.sizes.is_endless(db, *item, type_arguments) {
                    // Many instances may make the same call; the first report says it all.
                    if self.reported.insert(*item) {
                        errors.push(endless(db, *item, block.terminator.span));
                    }
                } else {
                    self.found.push(instance);
                }
            }
        }
    }
}

impl<'db> Instances<'db> {
    /// Adds the `__del__` of each struct a drop in `body` may reach and is not yet found
    /// (decision 0063): the struct of a local, or one a local holds in a field, an element or a
    /// member, however deep. The backend calls the method from inside a drop, which no call in
    /// the body names, so a library class's method, never a root, is found here.
    pub(crate) fn follow_drops(
        &mut self,
        db: &'db dyn TypeDb,
        body: &Body<'db>,
        declared: &dyn Fn(&Nominal<'db>) -> types::Declared<'db>,
        destructor: &dyn Fn(&Nominal<'db>) -> Option<Item<'db>>,
    ) {
        let mut pending: Vec<types::Type<'db>> = body.locals.iter().map(|local| local.ty).collect();
        pending.extend(
            body.outlined
                .iter()
                .flat_map(|outlined| outlined.locals.iter().map(|local| local.ty)),
        );
        each_struct(db, pending, declared, &mut |nominal| {
            if let Some(item) = destructor(nominal) {
                self.add(Instance {
                    item,
                    arguments: Vec::new(),
                });
            }
            true
        });
    }

    /// Adds the `copy` method of each struct that a copy in `body` or one of its `prange` bodies
    /// calls for a part of the value and is not yet found (roadmap 1.9.428). The backend calls
    /// the method from inside [`Builtin::Copy`], which names only the whole value. What such a
    /// struct holds is that method's to copy, so it is not looked through.
    pub(crate) fn follow_copies(
        &mut self,
        db: &'db dyn TypeDb,
        body: &Body<'db>,
        declared: &dyn Fn(&Nominal<'db>) -> types::Declared<'db>,
        copier: &dyn Fn(&Nominal<'db>) -> Option<Instance<'db>>,
    ) {
        for outlined in &body.outlined {
            self.follow_copies(db, outlined, declared, copier);
        }
        let whole = body
            .blocks
            .iter()
            .filter_map(|block| match &block.terminator.kind {
                TerminatorKind::Call {
                    callee: Callee::Builtin(Builtin::Copy),
                    destination,
                    ..
                } => Some(body.locals[destination.local.index()].ty),
                _ => None,
            })
            .collect();
        each_struct(db, whole, declared, &mut |nominal| {
            let Some(method) = copier(nominal) else {
                return true;
            };
            self.add(method);
            false
        });
    }

    /// Adds `instance`, unless it is found already.
    fn add(&mut self, instance: Instance<'db>) {
        if self.seen.insert(instance.clone()) {
            self.found.push(instance);
        }
    }
}

/// Calls `visit` once with each struct among the types `pending` and the types they hold in a
/// field, an element or a member, however deep. A struct for which `visit` returns `false` is
/// not looked through.
fn each_struct<'db>(
    db: &'db dyn TypeDb,
    mut pending: Vec<types::Type<'db>>,
    declared: &dyn Fn(&Nominal<'db>) -> types::Declared<'db>,
    visit: &mut dyn FnMut(&Nominal<'db>) -> bool,
) {
    let mut visited = std::collections::HashSet::new();
    while let Some(ty) = pending.pop() {
        if !visited.insert(ty) {
            continue;
        }
        match ty.kind(db) {
            TypeKind::Tuple(members) | TypeKind::Union(members) => pending.extend(members),
            TypeKind::List(element) | TypeKind::Optional(element) => pending.push(*element),
            TypeKind::Dict { key, value } => pending.extend([*key, *value]),
            TypeKind::Struct(nominal) => {
                if visit(nominal)
                    && let types::Declared::Struct(fields) = declared(nominal)
                {
                    pending.extend(fields);
                }
            }
            _ => {}
        }
    }
}

impl<'db> Instances<'db> {
    /// Adds the `__str__` and `__repr__` of each struct that writing a value of one of the types
    /// `pending` as text may reach and is not yet found (decision 0108): the struct itself, or one
    /// it holds, however deep. The backend calls the method where it writes the value, which no
    /// call in a body names, as with a drop's `__del__`.
    pub(crate) fn follow_shown(
        &mut self,
        db: &'db dyn TypeDb,
        mut pending: Vec<types::Type<'db>>,
        declared: &dyn Fn(&Nominal<'db>) -> types::Declared<'db>,
        shown_by: &dyn Fn(&Nominal<'db>, bool) -> Option<Item<'db>>,
    ) {
        let mut visited = std::collections::HashSet::new();
        while let Some(ty) = pending.pop() {
            if !visited.insert(ty) {
                continue;
            }
            match ty.kind(db) {
                TypeKind::Tuple(members) | TypeKind::Union(members) => pending.extend(members),
                TypeKind::List(element)
                | TypeKind::Optional(element)
                | TypeKind::Array { element, .. }
                | TypeKind::Fixed { element, .. } => pending.push(*element),
                TypeKind::Dict { key, value } => pending.extend([*key, *value]),
                TypeKind::Struct(nominal) => {
                    for item in [false, true]
                        .into_iter()
                        .filter_map(|inside| shown_by(nominal, inside))
                    {
                        let instance = Instance {
                            item,
                            arguments: nominal.arguments.clone(),
                        };
                        if self.seen.insert(instance.clone()) {
                            self.found.push(instance);
                        }
                    }
                    if let types::Declared::Struct(fields) = declared(nominal) {
                        pending.extend(fields);
                    }
                }
                _ => {}
            }
        }
    }
}

/// The types of the variables whose value, or a part of it, `body` or one of its `prange` bodies
/// writes as text: with `print`, to a stream or a file, or in an f-string.
pub(crate) fn shown_types<'db>(body: &Body<'db>) -> Vec<types::Type<'db>> {
    let mut types: Vec<types::Type<'db>> = body.outlined.iter().flat_map(shown_types).collect();
    let shown = |place: &Place| body.locals[place.local.index()].ty;
    for block in &body.blocks {
        for statement in &block.statements {
            if let StatementKind::Assign(_, Rvalue::Format(pieces)) = &statement.kind {
                types.extend(pieces.iter().filter_map(|piece| match piece {
                    Piece::Value(place, _) | Piece::Formatted(place, _) | Piece::Repr(place) => {
                        Some(shown(place))
                    }
                    Piece::Text(_) => None,
                }));
            }
        }
        if let TerminatorKind::Call {
            callee: Callee::Builtin(Builtin::Print | Builtin::PrintError | Builtin::File(_)),
            arguments,
            ..
        } = &block.terminator.kind
        {
            types.extend(arguments.iter().filter_map(|argument| match argument {
                Argument::Borrow(place) | Argument::InOut(place) | Argument::Spread(place) => {
                    Some(shown(place))
                }
                Argument::Owned(Operand::Copy(place) | Operand::Move(place)) => Some(shown(place)),
                Argument::Owned(Operand::Constant(_)) => None,
            }));
        }
    }
    types
}

/// The error for the call at `span` of the generic function `item`, at the end of a chain of
/// calls whose types only grow.
fn endless(db: &dyn TypeDb, item: Item<'_>, span: Span) -> Diagnostic {
    let file = item.file(db);
    let name = db
        .parse(file)
        .tree()
        .text(item.name(db), file.source(db).text());
    Diagnostic::error(format!(
        "`{name}` is called with ever larger types, so compiling it would never end"
    ))
    .with_primary(span, "a larger type at every step")
    .with_note(
        "each type a generic function is called with is compiled on its own, before the program \
         runs; pass a value of the same type at every step, such as a `list`",
    )
}

/// Whether `instance` is a function of the library's `DataFrame`: of the module `frames` or one of
/// those behind it, `frame_csv` and so on. Every program that prints a table compiles many of them,
/// and few of their loops do arithmetic, so in a debug build they are worth less copied than those
/// of `fft` or `linalg`, which run up to a fifth longer without the copies for strides of 1.
fn is_of_tables(db: &dyn TypeDb, instance: &Instance<'_>) -> bool {
    let file = instance.item.file(db).source(db);
    database::library_module(file.name()).is_some_and(|module| module.starts_with("frame"))
}

/// How far [`ready`] takes a body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Until {
    /// Until its whole-array statements are fused, each still one statement.
    Fused,
    /// Until a backend can read it.
    Ready,
}

/// The body of `instance`, ready for a backend: lowered, its type parameters replaced by the
/// instance's arguments, each call of a trait's method sent to the method that implements it
/// (`implementation`, decision 0031), each copy of a struct with its own `copy` sent to that
/// method (`copy_method`, roadmap 1.9.60), its drops elaborated and its whole-array expressions
/// expanded. Errors for what lowering cannot handle yet.
///
/// A method of a generic class, such as `Pair[T]`'s `total`, is generic in its class's type
/// parameters: they come first, before the method's own and its `Callable` ones, as lowering
/// passes them at each call (roadmap 1.9.18).
///
/// `optimized` says that the program is a release build. In a debug build a function of the
/// library's tables has no copies of its loops for strides of 1, so that it compiles faster
/// (roadmap 2.52). `until` stops before the drops are elaborated, for what reads the whole-array
/// statements themselves (roadmap 3.7).
pub(crate) fn ready<'db>(
    db: &'db dyn TypeDb,
    (instance, optimized, until): (&Instance<'db>, bool, Until),
    declared: &dyn Fn(&Nominal<'db>) -> types::Declared<'db>,
    destructor: &dyn Fn(&Nominal<'db>) -> bool,
    implementation: &monomorphize::Implementation<'_, 'db>,
    copy_method: &monomorphize::CopyMethod<'_, 'db>,
    checked_at: &dyn Fn() -> &'db TypedBody<'db>,
) -> Result<Body<'db>, Vec<Diagnostic>> {
    let mut body = lowered(db, instance, checked_at)?;
    if !instance.arguments.is_empty() {
        // A lambda is generic in what the function around it writes (the decision 0026 amendment of
        // 2026-12-23).
        let around = super::functions::around_lambda(db, instance.item);
        let function = around.unwrap_or(instance.item);
        let Declaration::Function(signature) = &db.declaration(function).declaration else {
            return Err(Vec::new());
        };
        // Each `Callable` parameter is an implicit type parameter after the written ones
        // (decision 0026).
        let parameters: Vec<types::Type<'db>> =
            class_parameters(db, function)
                .into_iter()
                .chain(signature.type_parameters.iter().copied())
                .chain(
                    signature
                        .parameters
                        .iter()
                        .map(|parameter| parameter.ty)
                        .filter(|ty| {
                            around.is_none() && matches!(ty.kind(db), TypeKind::Callable { .. })
                        }),
                )
                .chain(around.into_iter().flat_map(|function| {
                    super::functions::callables_read(db, function, instance.item)
                }))
                .collect();
        if parameters.len() != instance.arguments.len() {
            return Err(vec![
                Diagnostic::error("this call's type arguments do not match the function's")
                    .with_primary(body.span, "compiled at the wrong number of types")
                    .with_note("this is a compiler bug; please report it"),
            ]);
        }
        let given = (parameters.as_slice(), instance.arguments.as_slice());
        monomorphize::flatten_optionals(db, &mut body, given, declared);
        body = monomorphize::instantiate(db, &body, &parameters, &instance.arguments);
        monomorphize::read_states(db, &mut body, declared);
        monomorphize::forward_callables(db, &mut body, &|item| callable_positions(db, item));
        let errors = super::left_out::check(db, &body, implementation);
        if !errors.is_empty() {
            return Err(errors);
        }
        monomorphize::trait_calls(db, &mut body, implementation);
        monomorphize::own_copies(&mut body, copy_method);
        super::sorts::choose(db, &mut body);
    }
    monomorphize::origins(db, &mut body, &|file| {
        database::library_module(file.source(db).name()).is_some()
    });
    // A local that holds a module-level function, `f = sq`, is called directly in every body,
    // not only in a generic instance, where `instantiate` already did it (roadmap 1.9.43).
    monomorphize::direct_calls(db, &mut body);
    // A function passed where a shorter `Callable` is expected gets the defaults the call
    // through the `Callable` leaves out (the decision 0026 amendment of 2026-12-20).
    monomorphize::extra_defaults(&mut body, &|item| defaulted_parameters(db, item));
    array_fusion::fuse(db, &mut body);
    if until == Until::Fused {
        return Ok(body);
    }
    drop_elaboration::elaborate(db, &mut body, declared, destructor);
    array_expansion::expand(db, &mut body, declared);
    if optimized || !is_of_tables(db, instance) {
        bounds_hoisting::hoist(db, &mut body, declared);
    } else {
        bounds_hoisting::hoist_checks(db, &mut body);
    }
    drop_elaboration::share_exits(db, &mut body, declared, destructor);
    body.phase = Phase::Ready;
    Ok(body)
}

/// The body of `instance` as lowering builds it: once for all the instances of a generic
/// function, or, where its body holds a form that has no such body, such as `==` on two values
/// of a `T`, from `checked_at`, its body checked with the instance's types in place (roadmap
/// 1.7.32).
fn lowered<'db>(
    db: &'db dyn TypeDb,
    instance: &Instance<'db>,
    checked_at: &dyn Fn() -> &'db TypedBody<'db>,
) -> Result<Body<'db>, Vec<Diagnostic>> {
    let errors = match lowering::lower(db, instance.item) {
        Ok(body) => return Ok(body),
        Err(errors) if instance.arguments.is_empty() || errors.is_empty() => return Err(errors),
        Err(errors) => errors,
    };
    let typed = checked_at();
    if typed
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity() == Severity::Error)
    {
        return Err(errors);
    }
    lowering::lower_instance(db, instance.item, typed, &instance.arguments)
}

/// The type parameters of the class that declares the method `item`, as types, in order: `T`
/// for a method of `class Pair[T: Number](Struct)`. The function a field's default is computed
/// by (decision 0097) counts as the class's too, so a generic struct's is never compiled on its
/// own, with its type parameters unknown. Empty for a top-level function and for a
/// method of a class that has none, such as a trait (decision 0031), whose `Self` is not a
/// written type parameter.
pub(crate) fn class_parameters<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> Vec<types::Type<'db>> {
    let file = item.file(db);
    let tree = db.parse(file).tree();
    let name = item.name(db);
    let Some(class) = tree
        .children_with(tree.root(), Role::Body)
        .filter(|&statement| tree.kind(statement) == SyntaxKind::ClassDefinition)
        .find(|&class| {
            tree.children_with(class, Role::Body).any(|member| {
                tree.child(member, Role::Name) == Some(name)
                    || tree.child(member, Role::Target) == Some(name)
            })
        })
    else {
        return Vec::new();
    };
    tree.child(class, Role::TypeParameters)
        .into_iter()
        .flat_map(|parameters| tree.children_with(parameters, Role::Item))
        .filter_map(|parameter| tree.child(parameter, Role::Name))
        .map(|name| types::Type::new(db, TypeKind::Parameter { file, name }))
        .collect()
}

/// The positions of the `Callable` parameters of the function `item` among its parameters, the
/// receiver first for a method: the parameters whose type arguments are the functions passed
/// (decision 0026).
fn callable_positions<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> Vec<usize> {
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return Vec::new();
    };
    signature
        .parameters
        .iter()
        .enumerate()
        .filter(|(_, parameter)| matches!(parameter.ty.kind(db), TypeKind::Callable { .. }))
        .map(|(position, _)| position)
        .collect()
}

/// The parameters of the function `item`, in order, each with the function that computes its
/// default (decision 0027), for `monomorphize::extra_defaults`: a module-level function may be
/// passed as a shorter `Callable` (decision 0026), and a method called through a trait without
/// them. Empty for a function without defaults and for anything else, such as an `__init__`, whose
/// calls lowering completes.
fn defaulted_parameters<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
) -> Vec<monomorphize::Defaulted<'db>> {
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return Vec::new();
    };
    if !signature
        .parameters
        .iter()
        .any(|parameter| parameter.default)
    {
        return Vec::new();
    }
    let file = item.file(db);
    let tree = db.parse(file).tree();
    let named = |statement: NodeId| {
        tree.kind(statement) == SyntaxKind::FunctionDefinition
            && tree.child(statement, Role::Name) == Some(item.name(db))
    };
    let Some(function) = tree
        .children_with(tree.root(), Role::Body)
        .find_map(|statement| {
            if named(statement) {
                return Some(statement);
            }
            (tree.kind(statement) == SyntaxKind::ClassDefinition).then(|| {
                tree.children_with(statement, Role::Body)
                    .find(|&method| named(method))
            })?
        })
        .filter(|_| tree.text(item.name(db), file.source(db).text()) != "__init__")
    else {
        return Vec::new();
    };
    let nodes = tree
        .child(function, Role::Parameters)
        .into_iter()
        .flat_map(|parameters| tree.children(parameters))
        .filter(|&parameter| tree.kind(parameter) == SyntaxKind::Parameter)
        .filter_map(|parameter| Some((tree.child(parameter, Role::Name)?, parameter)));
    let typed = db.body(item);
    signature
        .parameters
        .iter()
        .zip(nodes)
        .map(|(parameter, (name, node))| monomorphize::Defaulted {
            default: parameter
                .default
                .then(|| Item::new(db, item.package(db), file, name)),
            ty: parameter.ty,
            mode: parameter.mode,
            // A `Callable` parameter that defaults to a module-level function is passed that
            // function itself (roadmap 1.9.1209).
            function: tree
                .child(node, Role::Default)
                .filter(|_| matches!(parameter.ty.kind(db), TypeKind::Callable { .. }))
                .and_then(|default| typed.expression(default))
                .filter(|ty| matches!(ty.kind(db), TypeKind::Function { .. })),
        })
        .collect()
}
