//! The driver: the application that wires the compiler's stages together.
//!
//! It owns the concrete database, which implements each stage query of [`database::Db`] by
//! calling the implementation crate for it, inside a `#[salsa::tracked]` function so the result
//! is cached. Today the stages are the `parser`, the `syntax_check`, the `resolver` and the
//! `checker`, which also answers [`types::TypeDb`]'s queries. The `documentation` generator
//! reads the parser's trees for [`Session::document`], and `lowering` turns a checked function
//! into the mid-level IR for [`Session::mir`]. An editor's questions about a place in the code,
//! [`Session::hover`], [`Session::definition`] and [`Session::complete`], read the same cached
//! results. Swapping an implementation means changing the one function here that calls it. A
//! [`Session`] holds that database with one package loaded into it.
//!
//! The `baryon` executable (`src/main.rs`) is a thin command line over this library:
//! `baryon check <directory>` loads every source file under the directory, checks the package, and
//! prints its diagnostics; `baryon doc <directory> <output>` writes its documentation pages.
//!
//! # Example
//!
//! ```
//! use driver::Session;
//!
//! let mut session = Session::new();
//! let file = session.add_file("main.byn", "STEPS: Final = 100\n")?;
//! assert!(session.check().is_empty());
//!
//! // An edit: only this file is parsed again.
//! session.set_text(file, "STEPS: Final = \n")?;
//! let problems = session.check();
//! assert_eq!(problems.len(), 1);
//! assert!(diagnostics::render(&problems[0], &session).to_string().contains("main.byn:1:16"));
//! # Ok::<(), source::SourceError>(())
//! ```

mod compile;
mod editor;
mod fields;
mod library;
mod lowered;
mod records;

pub use editor::{Completion, CompletionKind, Hover, InlayHint, TestLens};

use database::{Db, File, Package, ParsedFile, Resolution};
use diagnostics::Diagnostic;
use documentation::ModuleDocumentation;
use salsa::Setter;
use source::{FileId, SourceError, SourceFile, Sources};
use std::fmt;
use types::{Checked, Item, TypeDb, TypedBody};

/// The compiler's incremental database: every input and every cached query result.
#[salsa::db]
#[derive(Clone, Default)]
pub(crate) struct Database {
    /// Salsa's inputs and caches.
    storage: salsa::Storage<Self>,
}

/// One package open in the compiler: its source files and every cached query result.
///
/// Changing an input, with [`add_file`](Self::add_file) or [`set_text`](Self::set_text), keeps
/// every cached result that did not read it. A session implements [`Sources`], so diagnostics
/// render straight from it.
pub struct Session {
    /// The database that holds the inputs and caches.
    database: Database,
    /// Every file added, indexed by its [`FileId`].
    files: Vec<File>,
    /// The standard library's files, from [`library::files`]. They take the highest file ids,
    /// counting down from `u32::MAX`, so the files a program adds keep ids from 0.
    library: Vec<File>,
    /// The files the compiler writes for the program's structs that name `Fields` (decision
    /// 0096), from [`fields::generated`]: those of each of `files`, by its position, rewritten
    /// after every change to it. They take the ids below the library's, counting down.
    generated: Vec<Vec<File>>,
    /// The id the next file written for a struct takes.
    next_generated: u32,
    /// The package all the files belong to.
    package: Package,
}

impl Session {
    /// An empty session: one package with no files.
    #[must_use]
    pub fn new() -> Self {
        Self::over(Database::default())
    }

    /// An empty session over the given session.
    fn over(database: Database) -> Self {
        let library: Vec<File> = library::files()
            .zip((0..=u32::MAX).rev())
            .filter_map(|(&(name, text), index)| {
                let source = SourceFile::new(name, text).ok()?;
                Some(File::new(&database, FileId::from_index(index), source))
            })
            .collect();
        let package = Package::new(&database, library.clone());
        let next_generated = u32::MAX - u32::try_from(library.len()).unwrap_or(u32::MAX);
        Self {
            database,
            files: Vec::new(),
            library,
            generated: Vec::new(),
            next_generated,
            package,
        }
    }

    /// Adds a source file to the package and returns it.
    ///
    /// `name` is the file's path relative to the package root, with `/` between directories,
    /// such as `physics/nbody.byn`; it decides the module name.
    ///
    /// # Errors
    ///
    /// Fails if the text is 4 GiB or larger, or if the session already holds `u32::MAX` files.
    pub fn add_file(
        &mut self,
        name: impl Into<String>,
        text: impl Into<String>,
    ) -> Result<File, SourceError> {
        let index = u32::try_from(self.files.len()).map_err(|_| SourceError::TooManyFiles)?;
        let source = SourceFile::new(name, text)?;
        let file = File::new(&self.database, FileId::from_index(index), source);
        self.files.push(file);
        self.generated.push(Vec::new());
        self.regenerate(self.files.len() - 1);
        self.set_files();
        Ok(file)
    }

    /// Rewrites the files written for the structs of the program's file at `index` that name
    /// `Fields`, keeping each file whose name is unchanged and changing its text only when it
    /// differs. Gives whether the list of files changed, so that the package's must be set.
    /// Only the file at `index` is read, so adding a package's files costs one look at each.
    fn regenerate(&mut self, index: usize) -> bool {
        let mut written = fields::generated(&self.database, self.files[index]);
        written.extend(records::generated(&self.database, self.files[index]));
        let mut kept = Vec::with_capacity(written.len());
        for (name, text) in written {
            let found = self.generated[index]
                .iter()
                .copied()
                .find(|file| file.source(&self.database).name() == name);
            let Ok(source) = SourceFile::new(name, text) else {
                continue;
            };
            if let Some(file) = found {
                if file.source(&self.database).text() != source.text() {
                    file.set_source(&mut self.database).to(source);
                }
                kept.push(file);
            } else {
                let id = FileId::from_index(self.next_generated);
                self.next_generated = self.next_generated.saturating_sub(1);
                kept.push(File::new(&self.database, id, source));
            }
        }
        let changed = self.generated[index] != kept;
        self.generated[index] = kept;
        changed
    }

    /// Sets the package's files: the library's, the program's and those written for its
    /// structs. Every module name is looked up again after it, so an edit that adds and removes
    /// no file does without.
    fn set_files(&mut self) {
        let files = self
            .library
            .iter()
            .chain(&self.files)
            .chain(self.generated.iter().flatten())
            .copied()
            .collect();
        self.package.set_files(&mut self.database).to(files);
    }

    /// Builds `@` of two `f32` or `f64` matrices through the system BLAS when `blas` is set,
    /// as `baryon build --blas` asks (decision 0040), or with compiled loops when not, the
    /// default. Only the compiled bodies change; checking does not. A program built with it
    /// must be linked with a BLAS library, which `cblas_dgemm` and `cblas_sgemm` come from.
    ///
    /// ```
    /// use driver::{Profile, Session};
    ///
    /// let mut session = Session::new();
    /// session.add_file(
    ///     "main.byn",
    ///     "def main():\n    a = Array.zeros((2, 2))\n    print(a @ a)\n",
    /// )?;
    /// assert!(!session.compile(None, Profile::Release).unwrap().contains("cblas_dgemm"));
    /// session.set_blas(true);
    /// assert!(session.blas());
    /// assert!(session.compile(None, Profile::Release).unwrap().contains("@cblas_dgemm"));
    /// # Ok::<(), source::SourceError>(())
    /// ```
    pub fn set_blas(&mut self, blas: bool) {
        self.package.set_blas(&mut self.database).to(blas);
    }

    /// Whether `@` of matrices is built through BLAS ([`set_blas`](Self::set_blas)).
    #[must_use]
    pub fn blas(&self) -> bool {
        *self.package.blas(&self.database)
    }

    /// Replaces the text of `file`, as an editor does on every keystroke. The file keeps its
    /// name and id.
    ///
    /// # Errors
    ///
    /// Fails if the text is 4 GiB or larger. The file is unchanged when it fails.
    pub fn set_text(&mut self, file: File, text: impl Into<String>) -> Result<(), SourceError> {
        let source = SourceFile::new(file.source(&self.database).name(), text)?;
        file.set_source(&mut self.database).to(source);
        let index = self.files.iter().position(|&added| added == file);
        if index.is_some_and(|index| self.regenerate(index)) {
            self.set_files();
        }
        Ok(())
    }

    /// The id of `file`, which the spans of its diagnostics carry. Files get ids in the order
    /// they are added, starting at 0.
    ///
    /// ```
    /// use driver::Session;
    /// use source::Sources;
    ///
    /// let mut session = Session::new();
    /// let file = session.add_file("heat.byn", "ALPHA: Final = 0.1\n")?;
    /// assert_eq!(session.file(session.file_id(file)).name(), "heat.byn");
    /// # Ok::<(), source::SourceError>(())
    /// ```
    #[must_use]
    pub fn file_id(&self, file: File) -> FileId {
        file.id(&self.database)
    }

    /// Every problem in the package: module naming errors first, then each file's problems, in
    /// the order the files were added. A file's problems are its syntax errors or, when it has
    /// none, the constructs the language does not support, the names that refer to nothing and
    /// the type errors in its declarations. Cached: after an edit, only the edited file is
    /// parsed again.
    ///
    /// The standard library's files are not checked here, so a build reads only those the
    /// package reaches: [`check_library`](Self::check_library) checks them, in this crate's
    /// tests (decision 0038, roadmap 2.12).
    #[must_use]
    pub fn check(&self) -> Vec<Diagnostic> {
        let modules = database::modules(&self.database, self.package);
        let mut found = modules.diagnostics().to_vec();
        found.extend(self.problems_in(&self.files));
        // Those written for the program's structs hold its own types and defaults, so an error in
        // the program would show there again, in a file its author never sees.
        let has_errors = found
            .iter()
            .any(|problem| problem.severity() == diagnostics::Severity::Error);
        for files in self.generated.iter().filter(|_| !has_errors) {
            found.extend(self.problems_in(files));
        }
        found
    }

    /// The warnings of [`check`](Self::check) that `baryon build` and `baryon run` show too: each
    /// special method of the package's classes that Python calls by itself and nothing here does
    /// ([`checker::never_called`]).
    ///
    /// ```
    /// use driver::Session;
    ///
    /// let mut session = Session::new();
    /// let text = "class Cell(Struct):\n    size: int\n\n    def __post_init__(self):\n        pass\n";
    /// session.add_file("main.byn", text)?;
    /// let warnings = session.methods_never_called();
    /// assert_eq!(warnings[0].message(), "`__post_init__` is never called");
    /// # Ok::<(), source::SourceError>(())
    /// ```
    ///
    /// Cost: a comparison for each method, in files a build has parsed already.
    #[must_use]
    pub fn methods_never_called(&self) -> Vec<Diagnostic> {
        self.files
            .iter()
            .flat_map(|&file| checker::never_called::check(&self.database, self.package, file))
            .collect()
    }

    /// Every problem in the standard library's own files, the ones [`new`](Self::new) puts in
    /// each session. A release has none: a test of this crate calls this, so no build has to
    /// (decision 0038).
    ///
    /// ```no_run
    /// assert!(driver::Session::new().check_library().is_empty());
    /// ```
    ///
    /// Cost: a check of the whole library, about 160,000 lines: half a second in a release
    /// build of the compiler and 8 seconds in a debug one.
    #[must_use]
    pub fn check_library(&self) -> Vec<Diagnostic> {
        self.problems_in(&self.library)
    }

    /// The problems in each of `files`, in their order.
    fn problems_in(&self, files: &[File]) -> Vec<Diagnostic> {
        files
            .iter()
            .flat_map(|&file| problems(&self.database, self.package, file).iter().cloned())
            .collect()
    }

    /// The documentation of every module in the package, in the order the files were added,
    /// read by the `documentation` crate; or, when the package has module naming errors or
    /// syntax errors, those problems instead, since a module without a name or a tree has no
    /// page. Type errors do not stop documentation.
    ///
    /// ```
    /// use driver::Session;
    ///
    /// let mut session = Session::new();
    /// session.add_file("ode/rk4.byn", "\"Runge-Kutta integrators.\"\n")?;
    /// let modules = session.document().unwrap();
    /// assert_eq!(modules[0].name(), "ode.rk4");
    /// assert_eq!(modules[0].summary(), Some("Runge-Kutta integrators."));
    ///
    /// session.add_file("broken.byn", "def f(:\n")?;
    /// assert!(session.document().is_err());
    /// # Ok::<(), source::SourceError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the module naming errors and syntax errors, in the order [`check`](Self::check)
    /// reports them, when there are any.
    pub fn document(&self) -> Result<Vec<ModuleDocumentation>, Vec<Diagnostic>> {
        let db = &self.database;
        let mut problems = database::modules(db, self.package).diagnostics().to_vec();
        let mut modules = Vec::new();
        for &file in &self.files {
            problems.extend_from_slice(db.parse(file).diagnostics());
            if let Ok(name) = database::module_name(db, file) {
                let text = file.source(db).text();
                let tree = db.parse(file).tree();
                modules.push(documentation::document(tree, text, &name.to_string()));
            }
        }
        if problems.is_empty() {
            Ok(modules)
        } else {
            Err(problems)
        }
    }
}

impl Default for Session {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for Session {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Session")
            .field("files", &self.files.len())
            .finish_non_exhaustive()
    }
}

impl Sources for Session {
    /// # Panics
    ///
    /// Panics if `id` was issued by a different session.
    fn file(&self, id: FileId) -> &SourceFile {
        let index = id.index() as usize;
        let file = self.files.get(index).copied().unwrap_or_else(|| {
            let from_top = (u32::MAX - id.index()) as usize;
            self.library.get(from_top).copied().unwrap_or_else(|| {
                self.generated
                    .iter()
                    .flatten()
                    .copied()
                    .find(|file| file.id(&self.database) == id)
                    .unwrap_or_else(|| self.library[from_top])
            })
        });
        file.source(&self.database)
    }
}

#[salsa::db]
impl salsa::Database for Database {}

#[salsa::db]
impl Db for Database {
    fn parse(&self, file: File) -> &ParsedFile {
        parse(self, file)
    }

    fn resolve(&self, package: Package, file: File) -> &Resolution {
        resolve(self, package, file)
    }
}

#[salsa::db]
impl TypeDb for Database {
    fn declaration<'db>(&'db self, item: Item<'db>) -> &'db Checked<'db> {
        declaration(self, item)
    }

    fn body<'db>(&'db self, item: Item<'db>) -> &'db TypedBody<'db> {
        body(self, item)
    }
}

/// The parse query: runs the `parser` crate on one file. Cached until the file's source
/// changes. `no_eq` because a syntax tree has no cheap equality; queries that read the tree
/// compare their own, smaller results instead.
#[salsa::tracked(returns(ref), no_eq)]
fn parse(db: &dyn Db, file: File) -> ParsedFile {
    let source = file.source(db);
    let (tree, diagnostics) = parser::parse(file.id(db), source.text()).into_parts();
    ParsedFile::new(tree, diagnostics)
}

/// The resolve query: runs the `resolver` crate on one file. Cached until the file's tree, the
/// module map, or the top-level names of a module the file imports from change.
#[salsa::tracked(returns(ref))]
fn resolve(db: &dyn Db, package: Package, file: File) -> Resolution {
    resolver::resolve(db, package, file)
}

/// The syntax check query: runs the `syntax_check` crate on one file, reporting the Python
/// constructs the language does not support. Cached until the file's source changes.
#[salsa::tracked(returns(ref))]
fn unsupported(db: &dyn Db, file: File) -> Vec<Diagnostic> {
    syntax_check::check(db.parse(file).tree(), file.source(db).text())
}

/// The declaration query: runs the `checker` on one definition. Cached until the definition's
/// file, its names, or a declaration it reads changes. An alias or constant defined in terms of
/// itself ends the cycle with [`declaration_cycle`].
#[salsa::tracked(returns(ref), cycle_result = declaration_cycle)]
fn declaration<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> Checked<'db> {
    checker::declaration(db, item)
}

/// The declaration of an item whose declaration needs itself: the `checker`'s cycle error.
fn declaration_cycle<'db>(db: &'db dyn TypeDb, _: salsa::Id, item: Item<'db>) -> Checked<'db> {
    checker::cycle(db, item)
}

/// The body query: runs the `checker` on one function or method body. Cached until the
/// function's file, its names, or a declaration it reads changes. `check` and lowering both
/// read it, so each body is checked once per revision.
#[salsa::tracked(returns(ref))]
fn body<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> TypedBody<'db> {
    checker::body(db, item)
}

/// The type check query: the type errors of one file's declarations. Cached until the file or
/// a declaration it reads changes.
#[salsa::tracked(returns(ref))]
fn type_errors(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    checker::check_file(db, package, file)
}

/// The problems query behind [`Session::check`], for one file: its syntax errors, or when it has
/// none, its unsupported constructs, its unresolved names and its type errors. A file with
/// syntax errors has `Missing` nodes and half-built statements, so later stages would report
/// noise. Its result compares equal after an edit that changes no diagnostic, so anything that
/// reads it later stays cached.
#[salsa::tracked(returns(ref))]
fn problems(db: &dyn TypeDb, package: Package, file: File) -> Vec<Diagnostic> {
    let syntax = db.parse(file).diagnostics();
    if !syntax.is_empty() {
        return syntax.to_vec();
    }
    let mut problems = unsupported(db, file).clone();
    problems.extend_from_slice(db.resolve(package, file).diagnostics());
    problems.extend_from_slice(type_errors(db, package, file));
    problems
}

/// Which kind of build to compile: what happens when integer arithmetic overflows (decision
/// 0030). Both are optimized and carry line tables; only the overflow check differs.
///
/// ```
/// use driver::{Profile, Session};
///
/// let mut session = Session::new();
/// session.add_file("main.byn", "def main():\n    n = 7\n    print(n * 6)\n")?;
/// let debug = session.compile(None, Profile::Debug).unwrap();
/// assert!(debug.contains("integer overflow in `*`"), "{debug}");
/// let release = session.compile(None, Profile::Release).unwrap();
/// assert!(!release.contains("integer overflow"), "{release}");
/// # Ok::<(), source::SourceError>(())
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Profile {
    /// The default, as `baryon build` with no flag: integer `+`, `-`, `*` and negation that
    /// overflow panic with the operator and the source location, so a wrong answer stops the
    /// program instead of flowing into the results.
    #[default]
    Debug,
    /// `baryon build --release`: overflowing integer arithmetic wraps around in two's
    /// complement, as C and Fortran compilers in practice and Rust's release builds do, and the
    /// checks cost nothing. Every other check, such as array bounds, stays.
    Release,
}

#[cfg(test)]
mod tests;
