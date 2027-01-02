//! Function bodies: the type of every expression, and the errors in how values are used.
//!
//! Inference is local to one function (language reference, "Types", "Type inference"): a
//! function's signature is all its callers see, and inside the body each variable takes the
//! type of the first value assigned to it, or its annotation, and keeps that type for its whole
//! scope. One walk over the body in source order types every statement.
//!
//! What it checks: number literals, number mixing, operators and comparisons, `bool`
//! conditions, calls to functions, constructors and methods against their signatures, field
//! access, assignments and returns (roadmap 1.7.3); arrays: creating them, indexing,
//! slicing, methods, whole-array arithmetic and `@` (1.7.4, the `arrays` module); and
//! generics: type arguments inferred at calls, bounds checked, and inside a generic body only
//! the operations a bound allows (1.7.5, the `generics` module); and `match`: patterns
//! against the subject, and cases that cover every value (1.7.6, the `patterns` and
//! `exhaustive` modules); and errors: each error a call or `raise` can fail with is caught by a
//! `try` or declared in the function's `Raises` (1.7.7, the `errors` module); and optional
//! values: a `T | None` is used as a `T` only after a `None` check narrows it (1.7.8, the
//! `flow` module); and definite assignment: a variable is read only where every path has
//! assigned it, and a function that returns a value cannot reach its end (1.7.9, the
//! `assignment` module); and moves: a value that is not a copy type is read only until it
//! moves, and only a variable the function owns can move (1.8.2, the `moves` module); and
//! exclusivity: no argument refers to a value its call changes or moves, and a read-only
//! parameter is never changed (1.8.3, the `exclusive` module); and loops over collections:
//! the body changes neither the collection nor the element it borrows (1.8.4, the `loops`
//! module); and parallel loops: a `prange` or `simd(range(...))` body writes shared arrays only
//! at the loop variable's index, or adds into one listed in `accumulate=`, writes shared scalars
//! only as reductions, and never ends early (the `parallel`, `shared` and `accumulate` modules).

mod accumulate;
mod advice;
mod array_bytes;
mod array_files;
mod arrays;
mod assignment;
mod axes;
mod binding;
mod borrowed_items;
mod builtin_keywords;
mod builtin_kinds;
mod builtins;
mod bytest;
mod calls;
mod captures;
mod cell_rows;
mod choice_advice;
mod class_conversions;
mod class_functions;
mod class_hints;
mod class_items;
mod class_loops;
mod class_overloads;
mod class_patterns;
mod class_values;
mod clock;
mod collections;
mod column_maps;
mod column_spread;
mod column_walks;
mod column_weights;
mod comparable;
mod complex;
mod conditionals;
mod csv_marks;
mod date_parts;
mod dates;
mod default_calls;
mod default_dicts;
mod deletes;
mod device;
mod device_loops;
mod dicts;
mod display_overloads;
mod early_moves;
mod elementwise;
mod enum_members;
mod error_modules;
mod errors;
mod everyday_builtins;
mod exact_sums;
mod exclusive;
mod exhaustive;
mod expressions;
mod extremes;
pub(crate) mod field_defaults;
mod file_targets;
mod files;
mod finally;
mod fits;
mod fits_groups;
mod fits_header;
mod fits_header_methods;
mod fits_make;
mod fits_open;
mod fits_pair;
mod fits_section;
mod fits_stream;
mod fits_table;
mod fits_update;
mod float_bits;
mod flow;
mod formatted;
mod frame_agg_forms;
mod frame_bins;
mod frame_building;
mod frame_csv;
mod frame_describe;
mod frame_distinct;
mod frame_distinct_options;
mod frame_dropna;
mod frame_everyday;
mod frame_forms;
mod frame_group_loops;
mod frame_group_methods;
mod frame_groups;
mod frame_info;
mod frame_join_keys;
mod frame_joins;
mod frame_members;
mod frame_missing;
mod frame_parquet;
mod frame_reshape;
mod frame_rows;
mod frame_schema;
mod frame_sort;
mod frame_stack;
mod frame_whole;
mod frames;
mod function_instances;
mod function_notes;
mod generators;
mod generics;
mod group_column_agg;
mod group_functions;
mod h5by;
mod h5by_membership;
mod h5by_storage;
mod h5by_writing;
mod held_frames;
mod held_values;
mod in_out_parts;
mod indices;
mod initializer_calls;
mod initializers;
mod integrate;
mod item_equality;
mod items_of_tuples;
mod iterable_lists;
mod joining;
mod json_values;
mod kept_copies;
mod keys;
mod keyword_overloads;
mod lambda_overloads;
mod lambdas;
mod lent;
mod library;
mod library_forms;
mod library_notes;
mod list_copies;
mod list_methods;
mod list_patterns;
mod literal_overloads;
mod loop_characters;
mod loop_exits;
mod loop_moves;
mod loops;
mod managers;
mod math;
mod math_values;
mod members;
mod methods;
mod module_calls;
mod moved_fields;
mod moves;
mod named_set_methods;
mod nearness;
mod netcdf;
mod netcdf_writing;
mod next_value;
mod npy;
mod npz;
mod number_builtins;
mod number_conversions;
mod numbered_loops;
mod numbers;
mod numpy_names;
mod one_way_arguments;
mod open_values;
mod operator_methods;
mod operators;
mod option_dicts;
mod optional_arithmetic;
mod optional_arrays;
mod overload_headers;
mod overload_notes;
mod overloaded_methods;
mod overloads;
mod pandas_names;
mod parallel;
mod parallel_places;
mod parameter_conversions;
mod parameter_copies;
mod paths;
mod patterns;
mod places;
mod private_warnings;
mod process;
mod properties;
mod python_classes;
mod python_notes;
mod quantities;
mod raised_classes;
mod random;
mod reductions;
pub(crate) mod relations;
mod selection;
mod sequences;
mod sets;
mod several_targets;
mod shared;
mod shown_parameters;
mod slice_values;
mod sort_keys;
mod source_order;
mod spread_calls;
mod star_targets;
mod start;
mod statement_exclusive;
mod statements;
mod states;
mod statistics;
mod stored_functions;
mod streams;
mod struct_operators;
mod subprocess;
mod swaps;
mod table_files;
mod text;
mod text_arrays;
mod text_columns;
mod text_library;
mod text_tables;
mod tuple_joining;
mod unbuilt_builtins;
mod unbuilt_forms;
mod unchanging;
mod unhandled;
mod union_methods;
mod unit_lists;
mod unit_names;
mod units;
mod unpacked_copies;
mod unrelated;
pub(crate) mod untyped_calls;
mod user_iterators;
mod value_calls;
mod value_receivers;
mod warnings;
mod written_constructors;

use crate::lower::Lowerer;
use crate::outline::Entry;
use database::{Definition, File, Package};
pub(crate) use files::literal as string_literal;
pub(crate) use keys::{Holder, key_error};
pub(crate) use number_conversions::number_written;
use std::collections::{BTreeMap, BTreeSet};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Declaration, Item, Signature, Type, TypeDb, TypeKind, TypedBody};

/// Checks the body of the function or method `entry` in `file`, returning what the stages
/// after the checker read and the errors found.
pub(crate) fn check<'db>(
    db: &'db dyn TypeDb,
    package: Package,
    file: File,
    entry: &Entry,
    (parameters, arguments): (&[NodeId], &[Type<'db>]),
) -> TypedBody<'db> {
    let item = Item::new(db, package, file, entry.name);
    let Declaration::Function(signature) = &db.declaration(item).declaration else {
        return TypedBody::default();
    };
    let at_types;
    let signature = if parameters.is_empty() {
        signature
    } else {
        at_types = Signature {
            type_parameters: Vec::new(),
            ..relations::substitute_signature(db, signature, file, parameters, arguments)
        };
        &at_types
    };
    let mut body = Body::start(db, (package, file), entry.class, entry.statement, signature);
    body.lowerer.fix(parameters, arguments);
    let mut bound = BTreeSet::new();
    body.statement_bindings(entry.statement, &mut bound);
    body.bound = bound;
    let initializer = crate::initializers::is_initializer(db, file, entry);
    body.parameters(entry.statement, initializer);
    if let (true, Some(class)) = (initializer, entry.class) {
        body.start_initializer(entry.statement, class);
    }
    if body.block(entry.statement, Role::Body) {
        if initializer {
            body.initializer_end(entry.name);
        } else if !crate::is_builtin(db, file, entry.name) {
            body.missing_return(entry.name);
        }
    }
    body.lent_conditionals();
    body.stored_functions();
    body.captures_outside_cases();
    body.advise_unhandled();
    if entry.class.is_none() && parameters.is_empty() {
        body.overlapping_overloads(entry.name);
    }
    let mut typed = body.typed;
    typed.locals = body
        .locals
        .into_iter()
        .map(|(binding, ty)| (types::Key(binding), ty))
        .collect();
    typed.diagnostics = body.lowerer.diagnostics;
    typed
}

/// What a bare `raise` in an `except` block raises again: the error types the block caught,
/// the name after `as`, if any, and the clause.
type Caught<'db> = (Vec<Type<'db>>, Option<NodeId>, NodeId);

/// The state of checking one function body.
struct Body<'db> {
    /// The database.
    db: &'db dyn TypeDb,
    /// The file's tree.
    tree: &'db SyntaxTree,
    /// The file's text.
    text: &'db str,
    /// Lowers local annotations and computes literals; holds the errors found.
    lowerer: Lowerer<'db>,
    /// The function's signature.
    signature: Signature<'db>,
    /// The first `return`'s value in a `__getitem__` that returns `Borrow[T]`, and the steps from
    /// `self` to the part it names (the `borrowed_items` module).
    borrowed: Option<(NodeId, Vec<String>)>,
    /// The function's definition statement.
    function: NodeId,
    /// The type of each local variable, by the `Name` node of its first binding, which the
    /// resolver gives every use of the variable.
    locals: BTreeMap<NodeId, Type<'db>>,
    /// What is known here about variables: which are assigned, and which `T | None` ones hold
    /// a `T` (the `flow` module).
    state: flow::State<'db>,
    /// The error types each enclosing `try` handles, innermost last.
    handled: Vec<Vec<Type<'db>>>,
    /// For each enclosing `try`, beside `handled`, the variables moved on some path that
    /// reaches a call or `raise` failing with an error it handles, with where each moved: its
    /// handlers start with those moved (the `errors` module, roadmap 1.9.110).
    raised: Vec<BTreeMap<NodeId, NodeId>>,
    /// For each enclosing `try`, beside `raised`, how many enclosing loops and `with` blocks
    /// were open when it began: those past that many run inside its body (the `errors`
    /// module).
    try_loops: Vec<(usize, usize)>,
    /// The enclosing `try` statements with `finally` whose body or clauses are being checked,
    /// innermost last (the `finally` module).
    finallies: Vec<finally::Finally<'db>>,
    /// What is moved at the `continue`s and `break`s of each enclosing loop, innermost last
    /// (the `loop_moves` module).
    jumps: Vec<loop_moves::Jumps<'db>>,
    /// The error types each enclosing `except` block caught, innermost last, which a bare
    /// `raise` raises again, with the name after `as` that holds the error and the clause it
    /// belongs to, if any.
    caught: Vec<Caught<'db>>,
    /// The variables, by the `Name` node of their first binding, that an `except` naming more
    /// than one error type binds with `as`. Reading one is not built yet (the `errors` module).
    mixed_errors: BTreeSet<NodeId>,
    /// The variables statements bind, which are checked for definite assignment (the
    /// `assignment` module).
    bound: BTreeSet<NodeId>,
    /// How each parameter, by its `Name` node, receives its argument (the `moves` module).
    modes: BTreeMap<NodeId, types::Mode>,
    /// The subject of the `match` whose patterns are being checked, which a capture of a part
    /// that is not a copy type borrows (the `captures` module).
    subject: Option<NodeId>,
    /// The captures that borrow part of their `match` subject, each `Name` binding with the
    /// subject it borrows from (the `captures` module).
    captures: BTreeMap<NodeId, NodeId>,
    /// The `case` whose pattern is being checked, where a borrowing capture belongs.
    case: Option<NodeId>,
    /// Each borrowing capture's `Name` binding with a `case` it is bound in; the name is used
    /// only inside those cases (the `captures` module).
    capture_cases: Vec<(NodeId, NodeId)>,
    /// Each capture that stores its value in the variable, a copy type or a part of a subject
    /// that is not borrowed, by its `Name` binding with its `case`: inside that case the
    /// variable holds the value even when another `match` binds the name as a borrowing
    /// capture (the `captures` module).
    stored_capture_cases: Vec<(NodeId, NodeId)>,
    /// The borrowing captures whose name already holds a value of another type, an error
    /// reported where it is bound; their uses are not reported again (the `captures` module).
    mistyped_captures: BTreeSet<NodeId>,
    /// The tuple displays read as lists: those `Array(...)` is given (the `arrays` module).
    listed_tuples: BTreeSet<NodeId>,
    /// Each `x.dt` that a name follows, until its type is found (the `date_parts` module).
    accessors: BTreeSet<NodeId>,
    /// The slices of tuples and the items at positions known only when the program runs, checked
    /// so far. Each is a new value, though it is written as a place (the `items_of_tuples` module).
    copied_items: BTreeSet<NodeId>,
    /// The generator expressions whose value the program keeps: those `next` is given (the
    /// `generators` module). `sum`, `any` and `all` only read theirs.
    taken_generators: BTreeSet<NodeId>,
    /// The enclosing `for` loops over collections, innermost last (the `loops` module).
    loops: Vec<loops::Loop>,
    /// The loop targets that ended a borrow: a loop variable that borrows an element is
    /// recorded as moved at its target when the loop ends, and a read of it before it is
    /// assigned again is reported as a read after the loop (the `loops` module).
    loop_ends: BTreeSet<NodeId>,
    /// The `hdu.data` reads not yet found to repeat in a loop, in the order they were checked (the
    /// `fits_open` module).
    hdu_reads: Vec<NodeId>,
    /// The variables enclosing `with` blocks hold for `__exit__`, innermost last (the
    /// `managers` module).
    held: Vec<managers::Held>,
    /// The enclosing `with` blocks whose end can fail, innermost last: where `__exit__` or
    /// the close runs and can raise (the `managers` module).
    block_ends: Vec<managers::BlockEnd<'db>>,
    /// How many `with unsafe:` blocks enclose the code being checked: `a.unchecked[i]` is
    /// allowed only when it is above 0 (decision 0010; roadmap 1.9.1002, Neon's issue #1372).
    unsafe_blocks: usize,
    /// The names after `as` of `with` blocks whose `__exit__` takes `self` as `Owned`: the
    /// variable is recorded as moved there when the block ends, and a later read is reported
    /// as a read after the block (the `managers` module).
    with_ends: BTreeSet<NodeId>,
    /// The `for` statement or comprehension clause whose iterator is being checked, while it is,
    /// so a loop over a class can record its calls and errors there (the `user_iterators` and
    /// `class_loops` modules). `None` everywhere else.
    iterating: Option<NodeId>,
    /// The `for` statements and comprehension clauses over a class that gives a new value on
    /// each pass, which the loop variable owns (the `user_iterators` and `class_loops` modules).
    user_loops: BTreeSet<NodeId>,
    /// The arguments of library functions checked so far, where a call that only a loop reads,
    /// `range(3)`, stands for a new list of what it gives (the `iterable_lists` module).
    listed: BTreeSet<NodeId>,
    /// The arguments checked so far of the library functions that take any iterable where they
    /// name a list, whose type is that of the list made of them (the `iterable_lists` module).
    iterables: BTreeSet<NodeId>,
    /// The errors fetching the next value can fail with, by loop or comprehension clause: a
    /// class's `__next__` or a file's next line. The fetch runs before every pass, so its
    /// error edge leaves from the loop's start, the end of its body and each `continue`
    /// (the `loop_moves` module).
    fetch_errors: BTreeMap<NodeId, Vec<Type<'db>>>,
    /// While a `while` loop's condition is checked, the errors it can fail with: the
    /// condition runs again after each pass (the `flow` module).
    raising: Option<Vec<Type<'db>>>,
    /// The errors reported as neither handled nor declared, whose notes are written at the end
    /// of the body (the `unhandled` module).
    unhandled: Vec<unhandled::Unhandled<'db>>,
    /// What the first `return` of a function with no return type gives, which the note of an
    /// unhandled error writes in the `Raises` it asks for.
    undeclared_return: Option<Type<'db>>,
    /// The enclosing `prange` and `simd` loops, innermost last: at most one of each, the
    /// `simd` loop inside the `prange` one (the `parallel` module).
    parallel: Vec<parallel::Parallel>,
    /// The valid entries of the `accumulate=` argument of the `prange` call just checked,
    /// waiting for its loop to start (the `accumulate` module).
    accumulate: Vec<NodeId>,
    /// The places changed (`true`) or moved since the current statement began, which the
    /// `statement_exclusive` module checks against the rest of the statement when it ends
    /// (decision 0075).
    claimed: Vec<(NodeId, bool)>,
    /// The places moved since the current statement began into a temporary that a call reads,
    /// a display passed read-only, `len_of([xs])`: the temporary holds the value to the end of
    /// the statement, so the `statement_exclusive` module refuses any change to it there
    /// (roadmap 1.9.417).
    read_held: Vec<NodeId>,
    /// The arguments and receivers the one-call check (`pass`) saw since the current statement
    /// began. A change of any other place, by a built-in method such as `append` that skips
    /// that check, gets it from the `statement_exclusive` module instead (roadmap 1.9.418).
    passed_arguments: Vec<NodeId>,
    /// While the value of a swap, `xs[i], xs[j] = xs[j], xs[i]`, is checked, its two places:
    /// they trade values, so reading them there moves nothing out (the `swaps` module).
    swapped: Option<[NodeId; 2]>,
    /// The conditional expressions of a type that moves, which the `conditionals` module
    /// checks once the body is done.
    conditionals: BTreeSet<NodeId>,
    /// The conditional expressions whose value is kept, by an assignment, a return or an
    /// `Owned` argument (the `moves` module), or changed (the `exclusive` module), rather
    /// than only lent.
    kept: BTreeSet<NodeId>,
    /// The conditional expressions that are changed where they stand, `(a if c else b).append(1)`,
    /// which is not built (the `unbuilt_forms` module).
    changed_conditionals: BTreeSet<NodeId>,
    /// The conditional expressions that are changed or moved out of through a borrow, as
    /// `print(file=...)` does, so they cannot lend in place (the `conditionals` module).
    not_lendable: BTreeSet<NodeId>,
    /// What the stages after the checker read about this body, filled as it is checked.
    typed: TypedBody<'db>,
    /// Inside `__init__`, the struct it builds and its `self` (the `initializers` module).
    initializer: Option<initializers::Initializer<'db>>,
    /// Arguments checked ahead of the call that takes them, in source order, with their types
    /// (the `source_order` module).
    checked_early: BTreeMap<NodeId, Type<'db>>,
    /// While a lambda's expression is checked rather than a function's body, what it reads and
    /// raises (the `lambdas` module).
    lambda: Option<lambdas::Lambda<'db>>,
}

impl<'db> Body<'db> {
    /// Binds each parameter to its declared type, and checks each default value against it. A
    /// default is checked with the type parameters open alone: an empty `args: tuple[*Ts] = ()`
    /// fits only the calls that leave `args` out.
    /// An `initializer`'s signature leaves out `self`, which `start_initializer` binds.
    fn parameters(&mut self, function: NodeId, initializer: bool) {
        let nodes: Vec<NodeId> = self
            .tree
            .child(function, Role::Parameters)
            .into_iter()
            .flat_map(|parameters| self.tree.children(parameters))
            .filter(|&parameter| self.tree.kind(parameter) == SyntaxKind::Parameter)
            .filter(|&parameter| self.tree.child(parameter, Role::Name).is_some())
            .skip(usize::from(initializer))
            .collect();
        let parameters: Vec<(Type<'db>, types::Mode)> = self
            .signature
            .parameters
            .iter()
            .map(|parameter| (parameter.ty, parameter.mode))
            .collect();
        for (node, (ty, mode)) in nodes.into_iter().zip(parameters) {
            if let Some(name) = self.tree.child(node, Role::Name) {
                self.locals.insert(name, ty);
                self.modes.insert(name, mode);
                self.state.assigned.insert(name);
            }
            if let Some(default) = self.tree.child(node, Role::Default)
                && !self.lowerer.is_instance()
            {
                if self.variadic_default(default, ty) {
                    continue;
                }
                let found = self.expression(default, Some(ty));
                self.expect(default, ty, found, "the parameter's type is");
            }
        }
    }

    /// The type a target already holds, which gives a literal assigned to it its type: in
    /// `x: f32 = 0` then `x = 1`, the `1` is an `f32`.
    fn declared(&self, target: NodeId) -> Option<Type<'db>> {
        match self.lowerer.definition(target) {
            Some(Definition::Local(binding)) if self.tree.kind(target) == SyntaxKind::Name => {
                self.locals.get(binding).copied()
            }
            _ => None,
        }
    }

    /// The type a number literal on the other side of an operator should take: the other
    /// side's type when it is a number, its element type when it is an array, so `2.0 * a`
    /// with `a: Array[f32, 1]` multiplies by an `f32`, and what a type parameter's bound
    /// gives a literal (the `generics` module).
    fn number_context(&self, ty: Type<'db>) -> Option<Type<'db>> {
        match ty.kind(self.db) {
            TypeKind::Primitive(primitive) if numbers::is_number(*primitive) => Some(ty),
            TypeKind::Array { element, .. }
            | TypeKind::Fixed { element, .. }
            | TypeKind::OptionalArray(element) => self.number_context(*element),
            // `3 in counts` looks up a key, so the literal takes the key type.
            TypeKind::Dict { key, .. } => self.number_context(*key),
            // A literal beside a quantity or a unit is a float, as in `5 * u.km` (0078).
            TypeKind::Quantity { value, .. } => self.number_context(*value),
            TypeKind::Unit(_) => Some(Type::new(
                self.db,
                TypeKind::Primitive(types::Primitive::Float(types::Float::F64)),
            )),
            _ => self.generic_literal(ty),
        }
    }

    /// Reports a `T | None` given where a `T` is expected, and returns whether it was one.
    fn unchecked(&mut self, node: NodeId, expected: Type<'db>, found: Type<'db>) -> bool {
        match found.kind(self.db) {
            // An expected type that holds `None` itself is a mismatch, not a missing check.
            TypeKind::Optional(value)
                if relations::compatible(self.db, expected, *value)
                    && !relations::compatible(
                        self.db,
                        expected,
                        Type::new(self.db, TypeKind::None),
                    ) =>
            {
                self.maybe_none(node, found)
            }
            _ => false,
        }
    }

    /// A type as a program writes it.
    fn show(&self, ty: Type<'db>) -> String {
        ty.display(self.db).to_string()
    }
}
