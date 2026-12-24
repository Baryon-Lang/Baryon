//! The functions a package compiles: every function and method of its files and of the
//! standard library's, each with its symbol, whether it is `main` or a test, and the functions
//! that compute its defaults (decision 0027), and which of them are generic, so compiled once
//! per call's type arguments rather than as roots (decision 0018).

use crate::Session;
use database::{File, Package};
use std::collections::BTreeMap;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, Type, TypeDb, TypeKind};

/// One function to compile: the item, its symbol and the span of its name.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub(super) struct Function<'db> {
    /// The function or method.
    pub(super) item: Item<'db>,
    /// Its symbol in the module.
    pub(super) symbol: String,
    /// Whether it is a top-level function named `main`.
    pub(super) main: bool,
    /// Whether its module is the package's `main`, from `main.byn` at the root: the only module
    /// whose `main` function a program starts at.
    pub(super) in_main_module: bool,
    /// Whether it is decorated `@test`, and where.
    pub(super) test: Test,
    /// The function that computes each default of a parameter, named by the parameter's
    /// `Name` node, with its symbol: the function's own with the
    /// parameter's name after a colon, `main.drift:buffer`, which no name can spell (decision
    /// 0027).
    pub(super) defaults: Vec<(Item<'db>, String)>,
    /// Whether it is the standard library's (decision 0038). A library function is compiled
    /// only into a program that calls it, never as a root, so an unused one costs nothing.
    pub(super) library: bool,
}

/// Whether a function is decorated `@test`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Test {
    /// It is not a test.
    No,
    /// A top-level function decorated `@test`: a test.
    Function,
    /// A method decorated `@test`, which is an error, since nothing gives the runner a value to
    /// call it on.
    Method,
}

/// Whether the definition `statement` of `tree`, whose file's text is `text`, is decorated
/// `@test`. The editor's Run Test lenses ask the same question, so a lens shows exactly where
/// `baryon test` finds a test.
pub(crate) fn is_test(tree: &SyntaxTree, text: &str, statement: NodeId) -> bool {
    tree.children_with(statement, Role::Decorator)
        .any(|decorator| {
            tree.child(decorator, Role::Value).is_some_and(|value| {
                tree.kind(value) == SyntaxKind::Name && tree.text(value, text) == "test"
            })
        })
}

impl Session {
    /// Every function and method of the files added to the session, with its symbol, in file and
    /// source order. The standard library's are left out: a call finds the one it names, and
    /// listing them would parse all 300 of its files for every build (roadmap 2.12).
    pub(super) fn functions(&self) -> Vec<Function<'_>> {
        let database: &dyn TypeDb = &self.database;
        self.files
            .iter()
            .flat_map(|&file| file_functions(database, self.package, file).iter().cloned())
            .collect()
    }
}

/// Every function and method of `file`, a file of `package`, with its symbol, in source order.
/// A query, so a build that keeps the database reads a file's functions again only after the
/// file changes, and a function's symbol, which other functions' text names, is the same
/// value until it changes (roadmap 2.2.2).
#[salsa::tracked(returns(ref))]
pub(super) fn file_functions(
    database: &dyn TypeDb,
    package: Package,
    file: File,
) -> Vec<Function<'_>> {
    let mut functions = Vec::new();
    let Some(module) = module(database, file) else {
        return functions;
    };
    let tree = database.parse(file).tree();
    let text = file.source(database).text();
    let name = |statement: NodeId| {
        tree.child(statement, Role::Name)
            .filter(|&name| tree.kind(name) == SyntaxKind::Name)
    };
    let in_main_module = module == "main";
    let is_test = |statement: NodeId| is_test(tree, text, statement);
    let mut push = |statement: NodeId, node: NodeId, symbol: String, main: bool, method: bool| {
        let decorated = match (is_test(statement), method) {
            (false, _) => Test::No,
            (true, false) => Test::Function,
            (true, true) => Test::Method,
        };
        let defaults = defaulted(tree, statement)
            .map(|name| {
                let item = Item::new(database, package, file, name);
                (item, format!("{symbol}:{}", tree.text(name, text)))
            })
            .collect();
        functions.push(Function {
            item: Item::new(database, package, file, node),
            symbol,
            main,
            in_main_module,
            test: decorated,
            defaults,
            library: module.starts_with("<std>."),
        });
    };
    // How many functions each name has defined so far.
    let mut defined: BTreeMap<&str, usize> = BTreeMap::new();
    for statement in tree.children_with(tree.root(), Role::Body) {
        let Some(node) = name(statement) else {
            continue;
        };
        let own = tree.text(node, text);
        match tree.kind(statement) {
            SyntaxKind::FunctionDefinition => {
                // A library name defined again is an overload (decision 0067); the second and
                // later ones count themselves into their symbols, which stay apart.
                let earlier = defined.entry(own).or_insert(0);
                *earlier += 1;
                let symbol = match *earlier {
                    // The runtime's function, whose C name holds no dots (decision 0072).
                    1 if checker::is_builtin(database, file, node) => {
                        let module = module.trim_start_matches("<std>.").replace('.', "_");
                        format!("baryon_rt_{module}_{}", own.trim_start_matches('_'))
                    }
                    1 => format!("{module}.{own}"),
                    count => format!("{module}.{own}#{count}"),
                };
                push(statement, node, symbol, own == "main", false);
            }
            SyntaxKind::ClassDefinition => {
                // A trait's methods have no bodies: each instance of a generic function
                // calls the implementing type's method instead (decision 0031).
                let class = Item::new(database, package, file, node);
                if matches!(
                    database.declaration(class).declaration,
                    Declaration::Trait { .. }
                ) {
                    continue;
                }
                // An operator method defined again for another type of operand (record
                // 0081) counts itself into its symbol, as a library overload does.
                let mut methods: BTreeMap<&str, usize> = BTreeMap::new();
                for method in tree.children_with(statement, Role::Body) {
                    if tree.kind(method) != SyntaxKind::FunctionDefinition {
                        continue;
                    }
                    if let Some(method_name) = name(method) {
                        let written = tree.text(method_name, text);
                        let earlier = methods.entry(written).or_insert(0);
                        *earlier += 1;
                        let symbol = match *earlier {
                            1 => format!("{module}.{own}.{written}"),
                            count => format!("{module}.{own}.{written}#{count}"),
                        };
                        push(method, method_name, symbol, false, true);
                    }
                }
                // Each field default is a function of its own (decision 0097), named as a
                // parameter's is, with the field's name after a colon: `main.Options:radius`.
                for field in tree.children_with(statement, Role::Body) {
                    let target = tree
                        .child(field, Role::Target)
                        .filter(|&target| tree.kind(target) == SyntaxKind::Name);
                    if tree.kind(field) != SyntaxKind::AnnotatedAssign
                        || tree.child(field, Role::Value).is_none()
                    {
                        continue;
                    }
                    if let Some(target) = target {
                        let symbol = format!("{module}.{own}:{}", tree.text(target, text));
                        push(field, target, symbol, false, true);
                    }
                }
            }
            _ => {}
        }
    }
    functions
}

/// The `Name` node of each parameter of the function `function` declares that has a default,
/// which names the function that computes it.
fn defaulted(tree: &SyntaxTree, function: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    tree.child(function, Role::Parameters)
        .into_iter()
        .flat_map(|parameters| tree.children(parameters))
        .filter(|&parameter| tree.kind(parameter) == SyntaxKind::Parameter)
        .filter(|&parameter| tree.child(parameter, Role::Default).is_some())
        .filter_map(|parameter| tree.child(parameter, Role::Name))
}

/// Whether a program or a test can start at a function with `signature`: it takes nothing and gives
/// `None`, or `None` or an error.
pub(super) fn can_start<'db>(database: &'db dyn TypeDb, signature: &types::Signature<'db>) -> bool {
    let returns_none = match signature.returns.kind(database) {
        TypeKind::None => true,
        TypeKind::Fallible { value, .. } => matches!(value.kind(database), TypeKind::None),
        _ => false,
    };
    signature.parameters.is_empty() && returns_none
}

/// Whether the function `item`, whose signature is `signature`, is compiled once per call's
/// arguments, from the calls that reach it, rather than once on its own: it has type
/// parameters, it is a method of a class that has them (roadmap 1.9.18), or it has a
/// `Callable` parameter, which is an implicit one (decision 0026).
pub(super) fn is_generic<'db>(
    database: &'db dyn TypeDb,
    item: Item<'db>,
    signature: &types::Signature<'db>,
) -> bool {
    !signature.type_parameters.is_empty()
        || !super::instances::class_parameters(database, item).is_empty()
        || signature
            .parameters
            .iter()
            .any(|parameter| matches!(parameter.ty.kind(database), TypeKind::Callable { .. }))
}

/// The function or method whose statements hold the lambda `item`, or `None` when `item` is no
/// lambda.
pub(super) fn around_lambda<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> Option<Item<'db>> {
    let file = item.file(db);
    let tree = db.parse(file).tree();
    if tree.kind(item.name(db)) != SyntaxKind::Lambda {
        return None;
    }
    let (function, _) = lowering::enclosing_function(tree, item.name(db))?;
    let name = tree.child(function, Role::Name)?;
    Some(Item::new(db, item.package(db), file, name))
}

/// The types of the `Callable` parameters that the lambda `item` of `function` reads, in order: the
/// implicit type parameters of the lambda, after those of the function (decision 0026).
pub(super) fn callables_read<'db>(
    db: &'db dyn TypeDb,
    function: Item<'db>,
    item: Item<'db>,
) -> Vec<Type<'db>> {
    let lambda = db.body(function).expression(item.name(db));
    match lambda.map(|ty| ty.kind(db)) {
        Some(TypeKind::Function { captures, .. }) => captures
            .iter()
            .copied()
            .filter(|ty| matches!(ty.kind(db), TypeKind::Callable { .. }))
            .collect(),
        _ => Vec::new(),
    }
}

/// The position of the lambda `item` among those of the function around it, from 1, which its
/// symbol ends in: `main.report:lambda2`, which no name can spell (the decision 0026 amendment of
/// 2026-12-23).
pub(super) fn lambda_number(db: &dyn TypeDb, item: Item<'_>) -> usize {
    let tree = db.parse(item.file(db)).tree();
    let Some((function, _)) = lowering::enclosing_function(tree, item.name(db)) else {
        return 0;
    };
    let start = tree.span(item.name(db)).start();
    let mut pending = vec![function];
    let mut count = 0;
    while let Some(node) = pending.pop() {
        let lambda = tree.kind(node) == SyntaxKind::Lambda;
        count += usize::from(lambda && tree.span(node).start() <= start);
        pending.extend(tree.children(node));
    }
    count
}

/// The module `file` is, as symbols name it: `fluids.heat_2d`, or `<std>.linalg` for a library
/// file, which no program's module can spell, so its symbols never clash with the program's
/// own. `None` for a file whose name is not a module's.
pub(super) fn module(database: &dyn TypeDb, file: File) -> Option<String> {
    match database::library_module(file.source(database).name()) {
        Some(name) => Some(format!("<std>.{name}")),
        None => database::module_name(database, file)
            .as_ref()
            .ok()
            .map(ToString::to_string),
    }
}
