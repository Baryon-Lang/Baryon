//! Lowering: turns each type-checked function body into a mid-level IR body (roadmap 1.9.3,
//! decision 0018).
//!
//! Where it sits: after the type checker and before the passes. [`lower`] reads one function's
//! syntax tree, its names from the resolver, its signature from [`TypeDb::declaration`] and the
//! type of every expression from [`TypeDb::body`], and builds a [`Body`] in
//! [`Phase::Built`](mir::Phase): drops still conditional, whole-array expressions still whole,
//! type parameters still open. Drop elaboration, monomorphization and array expansion take it
//! from there.
//!
//! What it makes explicit:
//!
//! - **Locals.** Local 0 is the return value, then one local per parameter, then one per
//!   variable the function names, in source order, then the temporaries it needs.
//! - **Control flow.** `if`, `while`, `for` over `range`, over a rank-1 array and over a tuple,
//!   and over `enumerate`, `zip` and `reversed` of them (the `iterators` module),
//!   `and`, `or`, chained comparisons and conditional expressions become basic blocks joined by
//!   branches. A `range` step computed at run time is asserted non-zero, and its sign picks the
//!   loop test.
//! - **Moves and borrows.** A read of a copy type copies; a read of any other type in a place
//!   that takes the value moves it. Each call argument is passed in the mode its parameter
//!   declares (decision 0006). An argument left out takes its parameter's default, after the
//!   arguments passed: a literal or constant the call writes itself, or the value of a small
//!   function of its own, lowered from the default in the callee's module and named by the
//!   parameter, which the call calls each time (decision 0027, the `defaults` module).
//! - **Drops.** Every exit from the function drops each variable and `Owned` parameter that
//!   owns memory, and each statement drops the owning temporaries it made. In a built body a
//!   drop of a value that was moved out does nothing; drop elaboration makes that exact.
//! - **Checks.** Integer `//` and `%` assert a non-zero divisor; each array index asserts it is
//!   in bounds, except under `a.unchecked` and for a constant index lowering sees is inside a
//!   `Fixed` array's constant length; `assert` becomes an [`Assert`](mir::TerminatorKind::Assert).
//! - **Generic bodies.** A generic function lowers once, with its type parameters left open:
//!   `+`, `-` and `*` on a `T: Number` and its number literals become the instance's arithmetic
//!   and constants once monomorphization substitutes `T`. A form whose instructions depend on
//!   the type, such as `==` or `//` on a `T`, has no such body: [`lower`] refuses it, and the
//!   application calls [`lower_instance`] for each instance instead. A call of a trait's method
//!   on a `T` stays a call of the trait's method, with `T` as its type argument, until
//!   monomorphization sends it to the type's own method (decision 0031). A call of a generic
//!   function from any body passes each argument at its parameter's type with the call's type
//!   arguments in place, `int` for the `Owned[T]` of `first(3)` (the `generics` module).
//! - **Embedded structs.** A name the checker found through `Embed` fields (decision 0031)
//!   steps into each one: `ion.m` is the place `ion.particle.m`, and `ion.energy()` passes
//!   `ion.particle` as `self`.
//! - **Errors.** A call that can fail gets an error edge (decision 0018). The edge, and each
//!   `raise`, goes to the innermost `except` that names the error, or else drops what the
//!   function owns and [`Raise`](mir::TerminatorKind::Raise)s it to the caller. A bare `raise`
//!   raises the caught error again.
//! - **Context managers.** `with m as name:` calls `__enter__` and binds its result; `__exit__`
//!   is called at the end of the block and before every `return`, `break`, `continue` and error
//!   that leaves it, innermost block first, so nothing unwinds (decision 0053, the `managers`
//!   module). A `for` loop over a class with `__next__` calls it once a pass, and its
//!   `StopIteration` edge leaves the loop; over one with only `__iter__`, it calls that once
//!   first (the `user_iterators` module).
//! - **`match`.** Each case tests its pattern part by part, branching to the next case at the
//!   first part that does not match, then assigns its captures and tests its guard.
//! - **Arrays.** `a[i, j]` is a place with one index local per dimension, and a negative literal
//!   counts back from the length. A slice `a[i:j:k]` or `grid[:, k]` is a view: a place
//!   ending in a [`Slice`](mir::Projection::Slice) step after the checks of its ranges, written
//!   in place by `=` and `+=` and copied in and back when passed `InOut` (the `slices` module).
//!   Whole-array arithmetic stays one
//!   [`Elementwise`](mir::Rvalue::Elementwise) expression for array expansion to loop over.
//!   `Array.zeros` of numbers and `bool`s is a [`ZeroedArray`](mir::Rvalue::ZeroedArray), which
//!   needs no writing. Other `zeros`, `ones` and `fill` allocate with
//!   [`NewArray`](mir::Rvalue::NewArray) and fill the elements in a loop nest; a `Fixed` array is
//!   an [`Aggregate`](mir::Rvalue::Aggregate) of
//!   its elements in row-major order. `a.copy()` is a whole-array expression of `a` alone;
//!   `a.sum()` and `a.dot(b)` of floats call [`Builtin::Sum`](mir::Builtin::Sum) and
//!   [`Builtin::Dot`](mir::Builtin::Dot), and of integers add in a loop nest; `a.min()` and
//!   `a.max()` scan in a loop nest after a [`NotEmpty`](mir::Check::NotEmpty) check;
//!   `a.sum(axis=k)`, `a.min(axis=k)` and `a.max(axis=k)` build the result in loop nests, a float
//!   sum along the last axis with one `Builtin::Sum` per row, so the bits are `NumPy`'s;
//!   `a.round()` rounds each element and `a.fill(value)` writes each one. The matrix product
//!   `a @ b` is a loop nest over the result's entries with an inner loop that adds the products.
//!   `Array.fromfile` and `a.tofile` are calls of a
//!   [`Builtin::ArrayFile`](mir::Builtin::ArrayFile) with an error edge (the `array_files`
//!   module). `Array.frombuffer` and `a.tobytes()` are calls of
//!   [`Builtin::FromBuffer`](mir::Builtin::FromBuffer) and
//!   [`Builtin::ToBytes`](mir::Builtin::ToBytes) with none (the `array_bytes` module).
//! - **Lists.** A display `[a, b]` is an [`Aggregate`](mir::Rvalue::Aggregate) of a list type,
//!   `xs.append(value)` calls [`Builtin::Append`](mir::Builtin::Append) and `xs.pop()`
//!   [`Builtin::Pop`](mir::Builtin::Pop), `len(xs)` and `xs[i]` read it as a one-dimensional
//!   array, `value in xs` and `xs.copy()` loop over its elements, and `Array(xs)` copies it into a
//!   new array. `xs.insert(i, x)` appends and `xs.pop(i)` pops, each after moving the elements in
//!   between by one (the `list_edits` module). Elements may be of any type; the backend drops them
//!   with the list. A `for` loop over a list reads each element at a hidden counter, borrowing one
//!   that is not copied; one over a `str` borrows each character in turn through
//!   [`Builtin::CharacterStr`](mir::Builtin::CharacterStr); and a list comprehension is the loops
//!   it reads as, appending to a new list.
//! - **Text.** `str`'s methods, `text[i]` and `text[i:j:k]` call
//!   [`Builtin::Text`](mir::Builtin::Text); an index or range is checked against the text's
//!   length in characters as an array's is (the `text_methods` module).
//! - **Math.** The functions of `math` for real numbers, and `**` and `**=` on floats and complex numbers, call a
//!   [`MathFunction`](mir::MathFunction), as [`Builtin::Math`](mir::Builtin::Math) calls a
//!   backend writes; `floor`, `ceil`, `trunc` and the built-in `round(x)` round and then convert
//!   to an integer, `isnan`, `isinf` and `isfinite` compare, and `degrees`, `radians` and
//!   `log(x, base)` are arithmetic. `**` and `**=` on integers are repeated squaring, with a
//!   [`NonNegativeExponent`](mir::Check::NonNegativeExponent) check and each multiplication
//!   checked as [`NoPowerOverflow`](mir::Check::NoPowerOverflow).
//! - **Complex numbers.** `z.real` and `z.imag` are fields 0 and 1 of the number's place,
//!   `complex(re, im)` writes both, `z.conjugate()` negates a copy's imaginary part, and `abs(z)`
//!   calls [`MathFunction::Hypot`](mir::MathFunction::Hypot) of the parts (the `complex` module).
//! - **Random numbers.** `Philox(seed, stream)` and `generator.uniform()` call
//!   [`Builtin::Philox`](mir::Builtin::Philox) and [`Builtin::Uniform`](mir::Builtin::Uniform),
//!   the generator passed `InOut` (decision 0028). `pi`, `e`, `tau`, `inf` and `nan` from `math`
//!   are `f64` constants.
//! - **Unpacking.** `a, b = value` computes the value into a temporary, then moves or copies each
//!   part into its target, left to right, so `a, b = b, a` swaps two arrays without copying them.
//!   A target that is itself a tuple, `a, (b, c) = value`, unpacks its part in turn.
//! - **Parallel loops.** The body of a `prange` loop is outlined into a body of its own that runs
//!   a chunk of iterations, and the loop becomes a
//!   [`ParallelFor`](mir::TerminatorKind::ParallelFor) that passes it the shared variables, each
//!   borrowed or `InOut`, the scalars it reduces into with `+=`, `-=`, `*=`, `min` or `max` (the
//!   `parallel` module), and the arrays listed in `accumulate=`, which it adds into with
//!   `Accumulate` statements (the `accumulate` module).
//!   A `simd(range(...))` loop lowers as the `range` loop inside it, with its header block
//!   listed in [`vectorized`](mir::Body::vectorized). One that sums or multiplies into a
//!   shared float adds into 8 fixed lanes instead, combined in a pairwise tree, so it
//!   vectorizes and gives the same bits on every machine (the `lanes` module, roadmap 1.9.14).
//! - **Functions as arguments.** A module-level function read as a value is a constant of its
//!   own zero-sized type, a call passes that type as an extra type argument for each `Callable`
//!   parameter, and a call of a `Callable` value is a [`Callee::Value`](mir::Callee::Value),
//!   which monomorphization turns into a direct call (decision 0026). A `Callable` parameter
//!   passed on to another call passes its own `Callable` type, which monomorphization replaces
//!   by the function the instance received.
//! - **Methods of generic structs.** A call of a method of a generic class passes the
//!   receiver's type arguments first, `[f64]` for `p.total()` on a `Pair[f64]`, so the method is
//!   compiled once per type its class is used at (roadmap 1.9.18).
//! - **Conversions.** Where number mixing converts an operand (decision 0014), a
//!   [`Convert`](mir::Rvalue::Convert) does it, and `/` on integers converts both sides to `f64`.
//! - **Integer overflow.** Integer `+`, `-` and `*`, their in-place forms and `-x` on a signed
//!   integer lower to a [`CheckedBinary`](mir::Rvalue::CheckedBinary) and an `Assert` of
//!   [`NoOverflow`](mir::Check::NoOverflow) on its flag, in every build; a release build's
//!   backend leaves the asserts out (decision 0030). So do `abs` of an integer and each
//!   addition and product of integer `a.sum()` and `v.dot(w)`. On a type parameter they are a
//!   [`Binary`](mir::Rvalue::Binary) into a local of the parameter's type, since lowering does
//!   not know the type is an integer; monomorphization checks it in an integer instance.
//!
//! # What it does not lower yet
//!
//! Lowering grows in slices. A construct outside them gives an error that names it and roadmap
//! 1.9.3, and no body: indexing and slicing lists
//! and strings, `match` captures inside `|`, `raise ... from`, an `except` that names its error
//! through a module, calls that leave out an argument of a generic function other than a literal
//! or `Final` constant of a type every instance shares, the built-in functions and methods other
//! than `print`, `min` and `max` of numbers, `len` of an array, `round` with one argument, the
//! `math` functions above, the array constructors, `a.copy()`, `a.sum()`, and `dot` and `round` of
//! a `Fixed` array, `**` on integers, `@`, `in`, nested unpacking, `with` other than `with
//! unsafe:`, a loop variable that borrows an element and is also used outside a loop that binds
//! it, and `dict` and `set` comprehensions.
//!
//! # Example
//!
//! Lowering `def double(x: f64) -> f64: return x * 2.0`. A real program gets its tree, names,
//! declarations and types from the parser, resolver and checker that the driver wires in; this
//! example builds them by hand.
//!
//! ```
//! use database::{Db, Definition, File, Package, ParsedFile, Resolution};
//! use source::{FileId, SourceFile};
//! use syntax::{Operator, Role, SyntaxKind, TreeBuilder};
//! use types::{
//!     Checked, Declaration, Float, Item, Key, Mode, Parameter, Primitive, Signature, Type,
//!     TypeDb, TypeKind, TypedBody,
//! };
//!
//! #[salsa::db]
//! #[derive(Clone, Default)]
//! struct Database {
//!     storage: salsa::Storage<Self>,
//! }
//!
//! #[salsa::db]
//! impl salsa::Database for Database {}
//!
//! const TEXT: &str = "def double(x: f64) -> f64:\n    return x * 2.0\n";
//!
//! #[salsa::db]
//! impl Db for Database {
//!     fn parse(&self, file: File) -> &ParsedFile {
//!         parse(self, file)
//!     }
//!     fn resolve(&self, package: Package, file: File) -> &Resolution {
//!         resolve(self, package, file)
//!     }
//! }
//!
//! #[salsa::db]
//! impl TypeDb for Database {
//!     fn declaration<'db>(&'db self, item: Item<'db>) -> &'db Checked<'db> {
//!         declaration(self, item)
//!     }
//!     fn body<'db>(&'db self, item: Item<'db>) -> &'db TypedBody<'db> {
//!         body(self, item)
//!     }
//! }
//!
//! /// The tree of `TEXT`, node by node in preorder.
//! #[salsa::tracked(returns(ref), no_eq)]
//! fn parse(db: &dyn Db, file: File) -> ParsedFile {
//!     let mut builder = TreeBuilder::new(file.id(db));
//!     builder.open(SyntaxKind::Module, Role::Root, 0, 46);
//!     builder.open(SyntaxKind::FunctionDefinition, Role::Body, 0, 45); // 1
//!     builder.leaf(SyntaxKind::Name, Role::Name, 4, 10); // 2: double
//!     builder.open(SyntaxKind::Parameters, Role::Parameters, 10, 18); // 3
//!     builder.open(SyntaxKind::Parameter, Role::Item, 11, 17); // 4
//!     builder.leaf(SyntaxKind::Name, Role::Name, 11, 12); // 5: x
//!     builder.leaf(SyntaxKind::Name, Role::Annotation, 14, 17); // 6: f64
//!     builder.close();
//!     builder.close();
//!     builder.leaf(SyntaxKind::Name, Role::Returns, 22, 25); // 7: f64
//!     builder.open(SyntaxKind::Return, Role::Body, 31, 45); // 8
//!     builder.open(SyntaxKind::BinaryOperation, Role::Value, 38, 45); // 9
//!     builder.set_operator(Operator::Multiply);
//!     builder.leaf(SyntaxKind::Name, Role::Left, 38, 39); // 10: x
//!     builder.leaf(SyntaxKind::Float, Role::Right, 42, 45); // 11: 2.0
//!     builder.close();
//!     builder.close();
//!     builder.close();
//!     builder.close();
//!     ParsedFile::new(builder.finish(), Vec::new())
//! }
//!
//! /// The id of node `index` of `file`'s tree.
//! fn node(db: &dyn Db, file: File, index: usize) -> syntax::NodeId {
//!     let tree = db.parse(file).tree();
//!     let mut nodes = vec![tree.root()];
//!     while let Some(next) = nodes.pop() {
//!         if next.index() == index {
//!             return next;
//!         }
//!         nodes.extend(tree.children(next));
//!     }
//!     unreachable!("the tree has {index} nodes")
//! }
//!
//! /// Both uses of `x` refer to the parameter.
//! #[salsa::tracked(returns(ref))]
//! fn resolve(db: &dyn Db, _: Package, file: File) -> Resolution {
//!     let x = node(db, file, 5);
//!     let references = vec![(x, Definition::Local(x)), (node(db, file, 10), Definition::Local(x))];
//!     Resolution::new(references, Vec::new())
//! }
//!
//! fn f64_type(db: &dyn salsa::Database) -> Type<'_> {
//!     Type::new(db, TypeKind::Primitive(Primitive::Float(Float::F64)))
//! }
//!
//! #[salsa::tracked(returns(ref))]
//! fn declaration<'db>(db: &'db dyn TypeDb, _: Item<'db>) -> Checked<'db> {
//!     let x = Parameter { name: "x".into(), ty: f64_type(db), mode: Mode::Borrow, default: false };
//!     let signature = Signature {
//!         type_parameters: Vec::new(),
//!         parameters: vec![x],
//!         returns: f64_type(db),
//!         borrows: false,
//!     };
//!     Checked { declaration: Declaration::Function(signature), diagnostics: Vec::new() }
//! }
//!
//! /// Every expression is an `f64`.
//! #[salsa::tracked(returns(ref))]
//! fn body<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> TypedBody<'db> {
//!     let file = item.file(db);
//!     let mut typed = TypedBody::default();
//!     typed.locals.insert(Key(node(db, file, 5)), f64_type(db));
//!     for expression in [9, 10, 11] {
//!         typed.expressions.insert(Key(node(db, file, expression)), f64_type(db));
//!     }
//!     typed
//! }
//!
//! let database = Database::default();
//! let source = SourceFile::new("double.byn", TEXT)?;
//! let file = File::new(&database, FileId::from_index(0), source);
//! let package = Package::new(&database, vec![file]);
//! let double = Item::new(&database, package, file, node(&database, file, 2));
//!
//! let body = lowering::lower(&database, double).expect("`double` is in the first slice");
//! assert!(body.validate(&database).is_empty());
//! assert_eq!(
//!     body.display(&database).to_string(),
//!     "\
//! fn(_1: f64) -> f64 {
//!     let _0: f64; // return
//!     let _1: f64; // parameter x
//!
//!     bb0: {
//!         _0 = Multiply(copy _1, 2.0_f64);
//!         return;
//!     }
//! }
//! "
//! );
//!
//! // `double` has no type parameter, so its one instance is the same body.
//! let typed = database.body(double);
//! assert_eq!(lowering::lower_instance(&database, double, typed, &[]), Ok(body));
//! # Ok::<(), source::SourceError>(())
//! ```

mod accumulate;
mod array_bytes;
mod array_contains;
mod array_conversions;
mod array_files;
mod array_joining;
mod array_math;
mod array_sums;
mod arrays;
mod assertions;
mod axes;
mod axis_extremes;
mod axis_large;
mod axis_lines;
mod axis_squares;
mod boolean_chains;
mod borrowed_items;
mod builder;
mod built_copies;
mod callable_defaults;
mod calls;
mod cell_rows;
mod changed_arguments;
mod chosen_extremes;
mod chosen_rows;
mod chosen_stores;
mod class_items;
mod class_loops;
mod collections;
mod column_maps;
mod column_transform;
mod column_walks;
mod column_weights;
mod compensated;
mod complex;
mod complex_sums;
mod comprehensions;
mod conditionals;
mod constant_integers;
mod constants;
mod creation;
mod crossed_choices;
mod csv_ahead;
mod csv_marks;
mod dates;
mod default_dicts;
mod defaults;
mod device;
mod dicts;
mod enum_values;
mod enums;
mod errors;
mod escapes;
mod evaluation_order;
mod everyday_builtins;
mod expressions;
mod extreme_positions;
mod extremes;
mod facts;
mod field_defaults;
mod files;
mod filled_specs;
mod finally;
mod fits;
mod fits_make;
mod fits_pair;
mod fits_section;
mod fits_table;
mod fits_update;
mod float_powers;
mod formatted;
mod frame_beside;
mod frame_bins;
mod frame_choice;
mod frame_counts;
mod frame_csv;
mod frame_csv_write;
mod frame_describe;
mod frame_distinct;
mod frame_dropna;
mod frame_everyday;
mod frame_group_counts;
mod frame_group_gaps;
mod frame_group_loops;
mod frame_group_methods;
mod frame_groups;
mod frame_info;
mod frame_joins;
mod frame_list_stack;
mod frame_lists;
mod frame_members;
mod frame_missing;
mod frame_numbers;
mod frame_outer;
mod frame_parquet;
mod frame_reshape;
mod frame_rows;
mod frame_schema;
mod frame_sort;
mod frame_stack;
mod frame_text;
mod frame_whole;
mod frames;
mod generators;
mod generics;
mod group_functions;
mod h5by;
mod h5by_deflate;
mod h5by_writing;
mod held_joins;
mod held_lists;
mod in_place;
mod initializers;
mod integer_checks;
mod item_comparisons;
mod items_of_tuples;
mod iterable_lists;
mod iterators;
mod joining;
mod json_values;
mod kept_axes;
mod lambdas;
mod lanes;
mod light_curves;
mod list_contains;
mod list_edits;
mod list_methods;
mod list_patterns;
mod list_search;
mod list_slices;
mod lists;
mod loops;
mod managers;
mod masked;
mod math;
mod matrix;
mod methods;
mod named_constants;
mod nested_arrays;
mod netcdf;
mod next_value;
mod npz;
mod number_builtins;
mod numbered_loops;
mod numpy_methods;
mod object_columns;
mod operators;
mod optional_arithmetic;
mod optional_arrays;
mod optional_containment;
mod optional_equality;
mod optional_masks;
mod optional_selection;
mod optional_text;
mod parallel;
mod parallel_private;
mod parallel_writes;
mod partial_index;
mod paths;
mod patterns;
mod process;
mod promoted_receivers;
mod random;
mod range_walks;
mod reductions;
mod selection;
mod sequence_comparisons;
mod short_sums;
mod shown_holders;
mod slice_values;
mod slices;
mod sort_in_order;
mod sort_keys;
mod spread;
mod star_targets;
mod statements;
mod states;
mod statistics;
mod streams;
mod struct_operators;
mod subprocess;
mod table_files;
mod table_fits;
#[cfg(test)]
mod tests;
mod text;
mod text_arrays;
mod text_choices;
mod text_columns;
mod text_methods;
mod text_searches;
mod text_stores;
mod tuple_joining;
mod tuple_reductions;
mod unions;
mod unit_equivalencies;
mod unit_names;
mod unit_questions;
mod unit_text;
mod units;
mod unpacking;
mod user_iterators;
mod value_calls;
mod views;
mod warnings;

use builder::Builder;
use diagnostics::Diagnostic;
use mir::Body;
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, Parameter, Signature, Type, TypeDb, TypedBody};

pub use lambdas::enclosing_function;

/// The IR body of the function or method `item`, in [`Phase::Built`](mir::Phase).
///
/// Call it only on a function the checker accepted: lowering trusts the types and names it
/// reads, and does not check them again.
///
/// Cost: one walk over the function's syntax, plus the cached queries it reads.
///
/// # Errors
///
/// Fails with one error per construct the first slice does not lower yet (see the crate
/// documentation), in source order. Fails with no errors when `item` is not a function, or its
/// declaration or body has errors, which the checker already reports.
pub fn lower<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> Result<Body<'db>, Vec<Diagnostic>> {
    let tree = db.parse(item.file(db)).tree();
    if tree.kind(item.name(db)) == SyntaxKind::Lambda {
        return lambdas::lower(db, item);
    }
    if definition(tree, item.name(db)).is_none() {
        if let Some(body) = field_defaults::lower(db, item) {
            return body;
        }
        return defaults::lower(db, item);
    }
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return Err(Vec::new());
    };
    lower_checked(db, item, signature, db.body(item))
}

/// The IR body of one instance of the generic function `item`, whose body the checker checked
/// with the instance's types in place of its type parameters: `typed`, as the checker's
/// `body_at` gives it. `arguments` are those types, the class's first for a method.
///
/// [`lower`] compiles a generic body once for all its instances. A form whose instructions
/// depend on the type, such as `==` on two values of a `T`, has no such body, and is lowered
/// here for each instance instead, where a `T` is a `str` or a `list[f64]` like any other
/// (roadmap 1.7.32). Its `Callable` parameters stay open, as [`lower`] leaves them.
///
/// Cost: that of [`lower`], for each instance. See the crate example.
///
/// # Errors
///
/// As [`lower`].
pub fn lower_instance<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
    typed: &'db TypedBody<'db>,
    arguments: &[Type<'db>],
) -> Result<Body<'db>, Vec<Diagnostic>> {
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return Err(Vec::new());
    };
    let parameters = generics::parameters_in_scope(db, item, signature);
    let map = |ty| generics::replaced(db, ty, &parameters, arguments);
    let signature = Signature {
        type_parameters: Vec::new(),
        parameters: signature
            .parameters
            .iter()
            .map(|parameter| Parameter {
                ty: map(parameter.ty),
                ..parameter.clone()
            })
            .collect(),
        returns: map(signature.returns),
        borrows: signature.borrows,
    };
    lower_checked(db, item, &signature, typed)
}

/// The IR body of `item`, a function or method whose signature is `signature` and whose checked
/// body is `typed`, as [`lower`] says.
fn lower_checked<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
    signature: &Signature<'db>,
    typed: &'db TypedBody<'db>,
) -> Result<Body<'db>, Vec<Diagnostic>> {
    if has_errors(&db.declaration(item).diagnostics) || has_errors(&typed.diagnostics) {
        return Err(Vec::new());
    }
    let tree = db.parse(item.file(db)).tree();
    let Some((function, class)) = definition(tree, item.name(db)) else {
        return Err(Vec::new());
    };
    let mut builder = Builder::new(db, item, signature, typed, function, class);
    builder.function();
    let body = builder.finish()?;
    debug_assert_eq!(body.validate(db), [], "lowering built an invalid body");
    Ok(body)
}

/// The `FunctionDefinition` whose `Name` node is `name`, among the top-level statements of
/// `tree` and the bodies of its classes, with the class for a method.
pub(crate) fn definition(tree: &SyntaxTree, name: NodeId) -> Option<(NodeId, Option<NodeId>)> {
    let named = |statement: NodeId| {
        tree.kind(statement) == SyntaxKind::FunctionDefinition
            && tree.child(statement, Role::Name) == Some(name)
    };
    tree.children_with(tree.root(), Role::Body)
        .find_map(|statement| {
            if named(statement) {
                return Some((statement, None));
            }
            (tree.kind(statement) == SyntaxKind::ClassDefinition).then(|| {
                tree.children_with(statement, Role::Body)
                    .find(|&method| named(method))
                    .map(|method| (method, Some(statement)))
            })?
        })
}

/// Whether `diagnostics` hold an error. A warning, such as a call of a `@deprecated` function
/// (decision 0082), leaves the body to be lowered: only an error means the checker could not
/// type it.
fn has_errors(diagnostics: &[Diagnostic]) -> bool {
    diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity() == diagnostics::Severity::Error)
}
