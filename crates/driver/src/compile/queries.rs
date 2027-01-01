//! Each function's body, made ready for a backend, and its LLVM text, as queries the database
//! keeps (roadmap 2.2.2, decision 0050). `baryon watch` keeps one database between rebuilds,
//! and `salsa` (decision 0016) runs a query again only when something it read changed, so an
//! edit rewrites only the functions it reaches; `baryon build` starts from an empty database
//! and runs each query once. The queries of a program's functions run on every core at once,
//! each thread with its own handle to the database, which shares their results.
//!
//! Everything a query uses is read through the database, which is what makes keeping its
//! result safe: the declarations of the types a function uses, the symbols of the functions it
//! calls, and the source lines its instructions point back to. The lines come from
//! [`source_before`], the text of the function's file up to the end of its last line, so a
//! function whose own text, and the text above it, did not change keeps its text, whatever
//! changed below it.

use super::functions::{self, Function, file_functions};
use crate::compile::{gpu_math, helpers, instances, kernels, members};
use database::{Db, File, Package};
use diagnostics::Diagnostic;
use mir::Body;
use source::{FileId, SourceFile, Sources};
use std::cell::RefCell;
use std::collections::HashMap;
use types::{Declaration, Item, Mode, Nominal, TypeDb, TypeKind, TypedBody};

/// A function and the type arguments it is compiled at, interned so a query can take it.
#[salsa::interned(debug)]
pub(super) struct Wanted<'db> {
    /// The function or method.
    pub(super) item: Item<'db>,
    /// One concrete type per type parameter; none for a function that is not generic.
    #[returns(ref)]
    pub(super) arguments: Vec<types::Type<'db>>,
}

/// The structs that a function's body has an arm for and the program never makes, and the marks of
/// the writers it never asks for, interned so a query can take them (the `members` module).
#[salsa::interned(debug)]
pub(super) struct Unmade<'db> {
    /// The structs, in the order the body tests for them; none for most functions.
    #[returns(ref)]
    pub(super) structs: Vec<types::Type<'db>>,
    /// The marks, in the order met; none but in the few functions that pick a writer.
    #[returns(ref)]
    pub(super) marks: Vec<String>,
}

/// What a build is for, which every function's text depends on.
#[salsa::interned(debug)]
pub(super) struct Settings<'db> {
    /// The package being built.
    pub(super) package: Package,
    /// The package's absolute directory when the text carries line tables, `None` without.
    #[returns(ref)]
    pub(super) root: Option<String>,
    /// Whether integer overflow wraps, as in a release build.
    pub(super) wraps: bool,
}

/// A function's body ready for a backend, or the errors of what lowering cannot handle yet.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub(super) enum Ready<'db> {
    /// The body.
    Body(Body<'db>),
    /// The errors.
    Errors(Vec<Diagnostic>),
}

/// The body of `wanted`, an instance of a generic function, checked with its types in place
/// ([`checker::body_at`]), kept so that lowering can read it.
#[salsa::tracked(returns(ref))]
fn checked_at<'db>(db: &'db dyn TypeDb, wanted: Wanted<'db>) -> TypedBody<'db> {
    checker::body_at(db, *wanted.item(db), wanted.arguments(db))
}

/// The body of `wanted` ready for a backend ([`instances::ready`]), or the errors of what
/// lowering cannot handle yet.
#[salsa::tracked(returns(ref))]
pub(super) fn ready_body<'db>(
    db: &'db dyn TypeDb,
    settings: Settings<'db>,
    wanted: Wanted<'db>,
) -> Ready<'db> {
    match prepared(db, settings, wanted, instances::Until::Ready) {
        Ok(body) if gpu_math::holds(db, *wanted.item(db)) => Ready::Body(gpu_math::wrapping(body)),
        Ok(body) => Ready::Body(body),
        Err(errors) => Ready::Errors(errors),
    }
}

/// The body of `wanted` taken as far as `until` ([`instances::ready`]), worked out anew at each
/// call.
///
/// # Errors
///
/// Fails with one error for each thing lowering cannot handle yet.
pub(super) fn prepared<'db>(
    db: &'db dyn TypeDb,
    settings: Settings<'db>,
    wanted: Wanted<'db>,
    until: instances::Until,
) -> Result<Body<'db>, Vec<Diagnostic>> {
    let package = *settings.package(db);
    let declared = declared(db, package);
    let implementation = move |method: Item<'db>, implementor: types::Type<'db>| {
        checker::implementation(db, package, method, implementor)
    };
    let instance = instances::Instance {
        item: *wanted.item(db),
        arguments: wanted.arguments(db).clone(),
    };
    let copy_method = move |ty: types::Type<'db>| checker::copy_method(db, package, ty);
    let destructor = |nominal: &Nominal<'db>| checker::destructor(db, package, nominal).is_some();
    instances::ready(
        db,
        (&instance, *settings.wraps(db), until),
        &declared,
        &destructor,
        &implementation,
        &copy_method,
        &|| checked_at(db, wanted),
    )
}

/// The LLVM text of `wanted`, written by a module of its own and taken out of it, or the
/// error the backend gives for what it cannot write yet, at the function's name. `None` when
/// the body itself has errors, which [`ready_body`] reports. What `unmade` holds is left out.
#[salsa::tracked(returns(ref))]
pub(super) fn written<'db>(
    db: &'db dyn TypeDb,
    settings: Settings<'db>,
    wanted: Wanted<'db>,
    unmade: Unmade<'db>,
) -> Option<Result<llvm_backend::Written, Diagnostic>> {
    let Ready::Body(body) = ready_body(db, settings, wanted) else {
        return None;
    };
    let package = *settings.package(db);
    let shorter;
    let (structs, marks) = (unmade.structs(db), unmade.marks(db));
    let body = if structs.is_empty() && marks.is_empty() {
        body
    } else {
        shorter = members::cut(db, &declared(db, package), body, structs, marks);
        &shorter
    };
    let item = *wanted.item(db);
    let raises = raises(db, package, item);
    let declared = declared(db, package);
    let names = names(db, package);
    let symbol =
        |item: &Item<'db>, arguments: &[types::Type<'db>]| symbol(db, package, *item, arguments);
    let file = item.file(db);
    let sources = Before {
        db,
        package,
        own: file,
        // A loop on a GPU reports the failed checks of the functions it calls, wherever they are.
        prefix: if kernels::has_device_loop(body) {
            None
        } else {
            source_before(db, file, body.span.end()).0.as_ref()
        },
    };
    let destructor = destructors(db, package);
    let copier = copiers(db, package);
    let mut module = llvm_backend::Module::new(db, &sources, &declared, &names, &symbol);
    module.destructors(&destructor);
    module.copiers(&copier);
    let shown_by = shown_by(db, package);
    module.shown_by(&shown_by);
    let compile = |outlined: &Body<'db>, reductions: &[mir::ReductionOperator]| {
        kernels::compile(db, settings, &declared, outlined, reductions)
    };
    module.kernels(&compile);
    let helper = |item: Item<'db>, arguments: &[types::Type<'db>]| {
        helpers::takes_mathematics(db, settings, item, arguments)
    };
    module.helpers(&helper);
    if let Some(root) = settings.root(db) {
        module.debug_info(root);
        if !*settings.wraps(db) {
            module.trace_errors();
        }
    }
    if *settings.wraps(db) {
        module.wrap_on_overflow();
    }
    let name = symbol(&item, wanted.arguments(db));
    Some(
        module
            .define(&name, body, raises)
            .map(|()| module.take())
            .map_err(|unsupported| match unsupported.span() {
                Some(span) => Diagnostic::error(unsupported.to_string())
                    .with_primary(span, "in a loop that runs on a GPU"),
                None => at(db, item, unsupported.to_string()),
            }),
    )
}

/// The errors the function `item` raises, in order: those its signature lists, those of the
/// function a default belongs to, or those a lambda's expression can fail with.
fn raises<'db>(db: &'db dyn TypeDb, package: Package, item: Item<'db>) -> &'db [types::Type<'db>] {
    let returns = if let Some(function) = functions::around_lambda(db, item) {
        let lambda = db.body(function).expression(item.name(db));
        lambda.and_then(|lambda| match lambda.kind(db) {
            TypeKind::Function { callable, .. } => match callable.kind(db) {
                TypeKind::Callable { returns, .. } => Some(*returns),
                _ => None,
            },
            _ => None,
        })
    } else {
        match &db.declaration(owner(db, package, item)).declaration {
            Declaration::Function(signature) => Some(signature.returns),
            _ => None,
        }
    };
    match returns.map(|returns| returns.kind(db)) {
        Some(TypeKind::Fallible { errors, .. }) => errors,
        _ => &[],
    }
}

/// The text of `file` up to the end of the line holding the byte at `end`: the part of the
/// file a function ending there points its line tables into. A query, so it is the same value,
/// and the function's text is kept, until the text above that point changes.
#[salsa::tracked(returns(ref))]
fn source_before(db: &dyn Db, file: File, end: u32) -> Prefix {
    let source = file.source(db);
    let text = source.text();
    let end = (end as usize).min(text.len());
    let line_end = text[end..]
        .find('\n')
        .map_or(text.len(), |offset| end + offset + 1);
    Prefix(SourceFile::new(source.name(), &text[..line_end]).ok())
}

/// The start of a file, as [`source_before`] keeps it: `None` only if it could not be made,
/// which a prefix of a file that already exists never is.
struct Prefix(Option<SourceFile>);

impl PartialEq for Prefix {
    /// Equal when the file's name and the text kept are.
    fn eq(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(one), Some(other)) => one.name() == other.name() && one.text() == other.text(),
            (None, None) => true,
            _ => false,
        }
    }
}

impl Eq for Prefix {}

/// The sources a function's text is written from: its own file as far as [`source_before`]
/// keeps it, and every other file whole.
struct Before<'db> {
    /// The database the other files are read from.
    db: &'db dyn TypeDb,
    /// The package whose files they are.
    package: Package,
    /// The function's file.
    own: File,
    /// The function's file up to its last line, or `None` to read it whole.
    prefix: Option<&'db SourceFile>,
}

impl std::fmt::Debug for Before<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Before")
            .field("own", &self.own.id(self.db))
            .field("prefix", &self.prefix.map(SourceFile::name))
            .finish_non_exhaustive()
    }
}

impl Sources for Before<'_> {
    /// The function's file as [`source_before`] keeps it, or another file of the package
    /// whole, and the function's file whole for an id that names no file, which no span the
    /// database made carries.
    fn file(&self, id: FileId) -> &SourceFile {
        let own = self.own.id(self.db) == id;
        if let Some(prefix) = self.prefix.filter(|_| own) {
            return prefix;
        }
        let file = self
            .package
            .files(self.db)
            .iter()
            .find(|file| file.id(self.db) == id)
            .unwrap_or(&self.own);
        file.source(self.db)
    }
}

/// The symbol of `item` at the type `arguments`: its module's name and its own, joined by
/// dots, with a method's class between them, then the arguments in brackets for an instance
/// of a generic function: `main.square[f64]`, `main.wrap[geometry.Point]`. A class in an
/// argument is named with its module, so two classes of one name from two modules make two
/// instances (roadmap 1.9.173). A default's function is the function's symbol with the
/// parameter's name after a colon (decision 0027).
pub(super) fn symbol<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    item: Item<'db>,
    arguments: &[types::Type<'db>],
) -> String {
    let base = base_symbol(db, package, item);
    if arguments.is_empty() {
        return base;
    }
    let shown: Vec<String> = arguments
        .iter()
        .map(|&argument| shown(db, package, argument))
        .collect();
    format!("{base}[{}]", shown.join(", "))
}

/// `ty` as an instance's symbol writes it: as a program spells it, but with each class named
/// with its module, `geometry.Point`, and a function's own type as the function's symbol, since
/// its signature, which is what `display` shows, can be another function's too.
fn shown<'db>(db: &'db dyn TypeDb, package: Package, ty: types::Type<'db>) -> String {
    let show = |ty: types::Type<'db>| shown(db, package, ty);
    let joined = |types: &[types::Type<'db>], separator: &str| {
        types
            .iter()
            .map(|&ty| show(ty))
            .collect::<Vec<_>>()
            .join(separator)
    };
    let list = |types: &[types::Type<'db>]| joined(types, ", ");
    match ty.kind(db) {
        TypeKind::Struct(nominal) | TypeKind::Enum(nominal) => {
            let tree = db.parse(nominal.file).tree();
            let name = tree.text(nominal.name, nominal.file.source(db).text());
            let module = functions::module(db, nominal.file).unwrap_or_default();
            let arguments = if nominal.arguments.is_empty() {
                String::new()
            } else {
                format!("[{}]", list(&nominal.arguments))
            };
            format!("{module}.{name}{arguments}")
        }
        // A generic function's instance is named as the instance's own symbol is, so
        // `fit[main.residuals[main.Gaussian]]` differs per instance passed (decision 0092).
        TypeKind::Function {
            item,
            type_arguments,
            ..
        } => symbol(db, package, *item, type_arguments),
        TypeKind::Tuple(items) => format!("tuple[{}]", list(items)),
        TypeKind::List(item) => format!("list[{}]", show(*item)),
        TypeKind::Dict { key, value } => format!("dict[{}, {}]", show(*key), show(*value)),
        // A `T | None` with `T` fixed to a union is another type than the union with `None`,
        // with another layout, so it gets another name, as `types` shows it (roadmap
        // 1.9.1148, Neon's issue #1566): both once named one LLVM function.
        TypeKind::Optional(value) if matches!(value.kind(db), TypeKind::Union(_)) => {
            format!("({}) | None", show(*value))
        }
        TypeKind::Optional(value) => format!("{} | None", show(*value)),
        TypeKind::Union(members) => joined(members, " | "),
        TypeKind::Array { element, rank } => format!("Array[{}, {rank}]", show(*element)),
        TypeKind::OptionalArray(element) => format!("Array[{} | None, 1]", show(*element)),
        TypeKind::Fixed { element, shape } => format!("Fixed[{}, {shape}]", show(*element)),
        TypeKind::DataFrame { row: Some(row), .. } => format!("DataFrame[{}]", show(*row)),
        TypeKind::Callable {
            parameters,
            modes,
            returns,
        } => {
            // Modes are part of the type (card 99), so two instances that differ only in a
            // mode need two symbols.
            let parameters: Vec<String> = parameters
                .iter()
                .zip(modes)
                .map(|(&parameter, mode)| match mode {
                    Mode::Borrow => show(parameter),
                    Mode::InOut => format!("InOut[{}]", show(parameter)),
                    Mode::Owned => format!("Owned[{}]", show(parameter)),
                })
                .collect();
            format!("Callable[[{}], {}]", parameters.join(", "), show(*returns))
        }
        TypeKind::Fallible { value, errors } => {
            format!("Raises[{}, {}]", show(*value), joined(errors, " | "))
        }
        _ => ty.display(db).to_string(),
    }
}

/// The symbol of `item` without type arguments, from its file's functions; empty for an item
/// that is no function. A lambda's is that of the function around it, then its number there
/// (the decision 0026 amendment of 2026-12-23).
fn base_symbol<'db>(db: &'db dyn TypeDb, package: Package, item: Item<'db>) -> String {
    if let Some(function) = functions::around_lambda(db, item) {
        let function = base_symbol(db, package, function);
        return format!("{function}:lambda{}", functions::lambda_number(db, item));
    }
    file_functions(db, package, item.file(db))
        .iter()
        .find_map(|function| {
            if function.item == item {
                return Some(function.symbol.clone());
            }
            function
                .defaults
                .iter()
                .find(|(default, _)| *default == item)
                .map(|(_, symbol)| symbol.clone())
        })
        .unwrap_or_default()
}

/// The function `item` belongs to when it computes a default, otherwise `item` itself.
fn owner<'db>(db: &'db dyn TypeDb, package: Package, item: Item<'db>) -> Item<'db> {
    file_functions(db, package, item.file(db))
        .iter()
        .find(|function: &&Function<'db>| {
            function
                .defaults
                .iter()
                .any(|(default, _)| *default == item)
        })
        .map_or(item, |function| function.item)
}

/// An error at the name of `item`.
pub(super) fn at(db: &dyn TypeDb, item: Item<'_>, message: impl Into<String>) -> Diagnostic {
    let message = message.into();
    let tree = db.parse(item.file(db)).tree();
    Diagnostic::error(message.clone()).with_primary(tree.span(item.name(db)), message)
}

/// What each struct or enum of `package` declares, as layouts, the passes and the backend read it.
pub(super) fn declared<'db>(
    db: &'db dyn TypeDb,
    package: Package,
) -> impl Fn(&Nominal<'db>) -> types::Declared<'db> {
    remembered(move |nominal: &Nominal<'db>| checker::declared(db, package, nominal))
}

/// `answer`, asked once for each struct or enum: the passes and the backend ask about the same few
/// types at every statement that touches one, and working an answer out reads the whole class.
fn remembered<'db, T: Clone>(answer: impl Fn(&Nominal<'db>) -> T) -> impl Fn(&Nominal<'db>) -> T {
    let known: RefCell<HashMap<Nominal<'db>, T>> = RefCell::default();
    move |nominal| {
        let found = known.borrow().get(nominal).cloned();
        found.unwrap_or_else(|| {
            let answer = answer(nominal);
            known.borrow_mut().insert(nominal.clone(), answer.clone());
            answer
        })
    }
}

/// The `__del__` a drop of each struct of `package` calls first, when its class has one
/// (decision 0063): the method's symbol, the class's name for the panic when it raises, and
/// the errors it can raise.
pub(super) fn destructors<'db>(
    db: &'db dyn TypeDb,
    package: Package,
) -> impl Fn(&Nominal<'db>) -> Option<llvm_backend::Destructor<'db>> {
    remembered(move |nominal: &Nominal<'db>| {
        let (item, fallible) = checker::destructor(db, package, nominal)?;
        let errors = match &db.declaration(item).declaration {
            Declaration::Function(signature) if fallible => match signature.returns.kind(db) {
                TypeKind::Fallible { errors, .. } => errors.clone(),
                _ => Vec::new(),
            },
            _ => Vec::new(),
        };
        Some(llvm_backend::Destructor {
            symbol: symbol(db, package, item, &[]),
            class: names(db, package)(nominal).class,
            errors,
        })
    })
}

/// The symbol of the `copy` method of each struct of `package` whose class defines one, which a
/// copy of a value that holds the struct calls (roadmap 1.9.428).
fn copiers<'db>(db: &'db dyn TypeDb, package: Package) -> impl Fn(&Nominal<'db>) -> Option<String> {
    move |nominal| {
        let (item, arguments) = checker::copier(db, package, nominal)?;
        Some(symbol(db, package, item, &arguments))
    }
}

/// The symbol of the `__str__` or `__repr__` that writes each struct of `package` as text, when
/// its class has one (decision 0108): the one for a value inside another when the flag is set.
pub(super) fn shown_by<'db>(
    db: &'db dyn TypeDb,
    package: Package,
) -> impl Fn(&Nominal<'db>, bool) -> Option<String> {
    move |nominal, inside| {
        checker::shown_by(db, package, nominal, inside)
            .map(|item| symbol(db, package, item, &nominal.arguments))
    }
}

/// The names `print` writes for each struct or enum of `package`: the class's name, then its
/// fields' or members' names in declaration order, and which field is an error's text.
pub(super) fn names<'db>(
    db: &'db dyn TypeDb,
    package: Package,
) -> impl Fn(&Nominal<'db>) -> llvm_backend::ClassNames<'db> {
    move |nominal| {
        let bare = Nominal {
            arguments: Vec::new(),
            ..nominal.clone()
        };
        let item = Item::new(db, package, nominal.file, nominal.name);
        let members = match &db.declaration(item).declaration {
            Declaration::Struct { fields, .. } => {
                fields.iter().map(|field| field.name.clone()).collect()
            }
            Declaration::Enum { variants, .. } => variants.clone(),
            _ => Vec::new(),
        };
        llvm_backend::ClassNames {
            class: types::Type::new(db, TypeKind::Struct(bare))
                .display(db)
                .to_string(),
            members,
            message: checker::message_of(db, package, nominal),
            written: checker::written_fields(db, package, nominal),
        }
    }
}
