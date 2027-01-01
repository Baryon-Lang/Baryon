//! What the type checker learned about one function body, for the stages after it: the type
//! of every expression, what each call calls, and what each fallible call or `raise` can fail
//! with. Lowering to the mid-level IR (roadmap 1.9.3, decision 0018) reads it through
//! [`TypeDb::body`](crate::TypeDb::body) instead of checking the body again.
//!
//! Every map is keyed by syntax node, in the file the function is defined in, wrapped in a
//! [`Key`] so the result can be cached in the database; the getters take a plain [`NodeId`].
//! Names are not repeated here: what a name refers to is the resolver's answer, through
//! [`database::Db::resolve`].

use crate::{Conversion, Item, Type};
use diagnostics::Diagnostic;
use std::collections::{BTreeMap, BTreeSet};
use syntax::NodeId;

/// One function body, checked.
///
/// The type checker fills one per function; a later stage reads it by node:
///
/// ```
/// use source::SourceMap;
/// use syntax::{Role, SyntaxKind, TreeBuilder};
/// use types::{Key, TypedBody};
///
/// let mut sources = SourceMap::new();
/// let file = sources.add("main.byn", "pass")?;
/// let mut builder = TreeBuilder::new(file);
/// builder.leaf(SyntaxKind::Module, Role::Root, 0, 4);
/// let node = builder.finish().root();
///
/// let mut body = TypedBody::default();
/// body.patterns.insert(Key(node), 1);
/// assert_eq!(body.pattern(node), Some(1));
/// assert!(body.promotion(node).is_empty());
/// assert!(!body.borrows_in_place(node));
/// assert_eq!(body.expression(node), None);
/// assert!(body.errors(node).is_empty());
/// assert!(body.item_store(node).is_none());
/// # Ok::<(), source::SourceError>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, salsa::SalsaValue)]
pub struct TypedBody<'db> {
    /// The type of every expression node, after inference:
    ///
    /// - a number literal has the type its context gave it, so in `x * 2` with `x: f32` the
    ///   `2` is an `f32`;
    /// - each operand of an operator has its own type, so where mixing converts one, the two
    ///   operands' types differ from each other and from the operator node's;
    /// - a read of a `T | None` variable after a `None` check has the narrowed `T`, while
    ///   [`locals`](Self::locals) keeps `T | None`;
    /// - a call to a function that returns `Raises[T, E]` has the type `T`.
    ///
    /// An expression whose type could not be found, after an error, is
    /// [`TypeKind::Unknown`](crate::TypeKind::Unknown) or missing.
    pub expressions: BTreeMap<Key, Type<'db>>,
    /// The declared type of every local variable and parameter, keyed by the `Name` node of
    /// its first binding, the node the resolver gives every use.
    pub locals: BTreeMap<Key, Type<'db>>,
    /// What each `Call` node calls.
    pub calls: BTreeMap<Key, Call<'db>>,
    /// For each fallible call and each `raise`, the error types it can fail with, in the order
    /// the callee's `Raises` writes them. That position is the error's index in the
    /// mid-level IR. A bare `raise` lists the errors its `except` caught.
    pub errors: BTreeMap<Key, Vec<Type<'db>>>,
    /// For each statement `x[i] += v` on an item of a class, and the other in-place operators,
    /// the write of the new item, `x.__setitem__(i, item)` (decision 0101, point 1). The
    /// statement's entries in [`calls`](Self::calls) and [`errors`](Self::errors) are the
    /// operator's, where it is a method of a struct, so one statement holds two calls.
    pub item_stores: BTreeMap<Key, ItemStore<'db>>,
    /// For each `case` pattern that names an enum member, the member's position in its enum,
    /// counting from zero in declaration order.
    pub patterns: BTreeMap<Key, u32>,
    /// For each `Attribute` node `value.name` whose name is found through embedded fields
    /// (decision 0031), the position of each embedded field passed through, outermost first.
    /// `ion.m`, with `particle: Embed[Particle]` the first field of `Ion`, records `[0]`: it
    /// reads `ion.particle.m`. For a method call, the `Attribute` node is the call's function,
    /// and the method receives the innermost embedded struct as `self`. A name found on the
    /// struct itself has no entry.
    pub promotions: BTreeMap<Key, Vec<u32>>,
    /// For each expression where a unit of measure changes what is computed (decision 0078),
    /// the [`UnitStep`] lowering applies. Everything else about units is erased.
    pub units: BTreeMap<Key, UnitStep>,
    /// Each `match` capture, by the `Name` node that binds it, that borrows a part of its
    /// subject in place rather than holding a value of its own (decision 0032): a part that is
    /// not a copy type, of a subject that is itself borrowed, such as a read-only parameter, a
    /// loop variable that borrows its element, or another such capture. The checker decides it
    /// and refuses moving or changing the capture; lowering reads the decision and names the
    /// subject's part in place, so the two stages cannot disagree about it.
    pub borrowing_captures: BTreeSet<Key>,
    /// Each conditional expression, `a if test else b`, that is only lent and has a branch
    /// somebody else owns: a variable, a part of one, or a part of a new value that still owns it.
    /// The conditionals on its branches are listed too. Any other conditional holds a value of its
    /// own, made on one of its branches or moved there. The checker decides it, since the branch
    /// is moved or left alone by what the whole expression is used for; lowering lends the branch
    /// that runs in place, so its owner frees it, once (roadmap 1.7.53).
    pub lent_conditionals: BTreeSet<Key>,
    /// Each list, tuple or dict display that is a row of cells for one of the library's `csv`
    /// writers, `writer.writerow([name, 1.5])`. Its type is `list[str]` or `dict[str, str]`
    /// while its items keep their own types: each is only read, and lowering puts its text in the
    /// row, with `None` as an empty cell (roadmap 1.7.110).
    pub cell_rows: BTreeSet<Key>,
    /// Each list, tuple or dict display written in what `json.dumps` or `json.dump` writes,
    /// `json.dumps({"name": name, "mag": 1.5})`. Its type is `json.Value` while its items keep
    /// their own types: each is only read, and lowering makes the value from them (decision
    /// 0110).
    pub json_displays: BTreeSet<Key>,
    /// The errors and warnings found in the body, in source order.
    pub diagnostics: Vec<Diagnostic>,
    /// Whether the function takes its caller's place in the source as a hidden argument after
    /// its written ones, because it calls `warnings.warn` with `stacklevel=2` (decision 0082,
    /// rule 2). Lowering adds the parameter to the function and the argument to each call.
    pub caller_location: bool,
}

impl<'db> TypedBody<'db> {
    /// The type of the expression `node`, if it was found.
    #[must_use]
    pub fn expression(&self, node: NodeId) -> Option<Type<'db>> {
        self.expressions.get(&Key(node)).copied()
    }

    /// The declared type of the local variable or parameter whose first binding is `binding`.
    #[must_use]
    pub fn local(&self, binding: NodeId) -> Option<Type<'db>> {
        self.locals.get(&Key(binding)).copied()
    }

    /// The unit step at the expression `node`, if it has one.
    #[must_use]
    pub fn unit_step(&self, node: NodeId) -> Option<UnitStep> {
        self.units.get(&Key(node)).copied()
    }

    /// What the `Call` node `node` calls, if the checker could tell.
    #[must_use]
    pub fn call(&self, node: NodeId) -> Option<&Call<'db>> {
        self.calls.get(&Key(node))
    }

    /// The error types the call or `raise` at `node` can fail with, in `Raises` order; empty
    /// when it cannot fail.
    #[must_use]
    pub fn errors(&self, node: NodeId) -> &[Type<'db>] {
        self.errors.get(&Key(node)).map_or(&[], Vec::as_slice)
    }

    /// The write that ends the in-place operator `node` on an item of a class; `None` for any
    /// other node.
    #[must_use]
    pub fn item_store(&self, node: NodeId) -> Option<&ItemStore<'db>> {
        self.item_stores.get(&Key(node))
    }

    /// The position in its enum of the member the `case` pattern `node` names.
    #[must_use]
    pub fn pattern(&self, node: NodeId) -> Option<u32> {
        self.patterns.get(&Key(node)).copied()
    }

    /// The embedded fields the `Attribute` node `node` passes through, outermost first; empty
    /// when its name is the struct's own.
    #[must_use]
    pub fn promotion(&self, node: NodeId) -> &[u32] {
        self.promotions.get(&Key(node)).map_or(&[], Vec::as_slice)
    }

    /// Whether the capture the `Name` node `node` binds borrows its part of the subject in
    /// place (see [`borrowing_captures`](Self::borrowing_captures)).
    #[must_use]
    pub fn borrows_in_place(&self, node: NodeId) -> bool {
        self.borrowing_captures.contains(&Key(node))
    }

    /// Whether the conditional expression `node` lends the branch that runs in place (see
    /// [`lent_conditionals`](Self::lent_conditionals)).
    #[must_use]
    pub fn lends_in_place(&self, node: NodeId) -> bool {
        self.lent_conditionals.contains(&Key(node))
    }

    /// Whether the display `node` is a row of cells (see [`cell_rows`](Self::cell_rows)).
    #[must_use]
    pub fn is_cell_row(&self, node: NodeId) -> bool {
        self.cell_rows.contains(&Key(node))
    }

    /// Whether `node` is a display that is a `json.Value` (see
    /// [`json_displays`](Self::json_displays)).
    #[must_use]
    pub fn is_json_display(&self, node: NodeId) -> bool {
        self.json_displays.contains(&Key(node))
    }
}

/// A syntax node as a map key in a [`TypedBody`]. It wraps [`NodeId`] because the database
/// caches only values whose parts it can check carry no borrowed data, and `NodeId` belongs to
/// the `syntax` crate, which does not depend on the database.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, salsa::SalsaValue)]
pub struct Key(pub NodeId);

/// One call, resolved.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub struct Call<'db> {
    /// What is called.
    pub callee: Callee<'db>,
    /// The type arguments of a generic callee, in the order of its type parameters; empty
    /// for anything else. A trait's method (decision 0031) is generic in the type that
    /// implements it: its one type argument is the receiver's type, which monomorphization
    /// uses to find the implementing method.
    pub type_arguments: Vec<Type<'db>>,
    /// The argument expression for each parameter, in parameter order: keyword arguments in
    /// their parameter's place, and `None` where the parameter's default is used. A method's
    /// receiver comes first, for `self`. Modes come from the callee's signature. A
    /// [`Callee::Builtin`] or [`Callee::Conversion`] has no signature: its arguments are as
    /// written, the receiver first, then the positional arguments, then the keyword ones.
    pub arguments: Vec<Option<Key>>,
}

/// The write that ends an in-place operator on an item of a class, `x[i] += v`: the call
/// `x.__setitem__(i, item)`, made once the operator has given the new item.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub struct ItemStore<'db> {
    /// The call. Its arguments are `x`, `i` and the target `x[i]`, which stands for the new
    /// item.
    pub call: Call<'db>,
    /// The error types the call can fail with, in the order `__setitem__` declares them; empty
    /// when it cannot fail.
    pub errors: Vec<Type<'db>>,
}

/// What a call calls.
#[derive(Clone, Debug, PartialEq, Eq, salsa::SalsaValue)]
pub enum Callee<'db> {
    /// A module-level function.
    Function(Item<'db>),
    /// A method of a struct; the receiver is the first argument. Inside a generic function,
    /// a method of a trait (decision 0031) when the receiver's type is a type parameter
    /// bounded by it: each instance calls the method of the type the parameter stands for.
    Method(Item<'db>),
    /// A struct's constructor, which takes its fields in declaration order.
    Constructor(Item<'db>),
    /// A conversion to a number type, `f64(x)`, or the construction of a `Fixed` vector from
    /// its elements, `Vec3(1.0, 0.0, 0.0)`: the type built.
    Conversion(Type<'db>),
    /// A function or method the language provides, by name: `len`, `print`, `range`, `Array`
    /// (from a list), `Array.zeros`, `Fixed.zeros` (on an alias such as `Vec3`), or a method
    /// of a built-in type written as the type's name and the method's: `list.append`,
    /// `Array.sum`, `Fixed.dot`, `str.copy`, or `struct.copy` for the `copy` every struct has.
    /// For a method the receiver is the first argument.
    Builtin(String),
    /// A call of a local variable or parameter holding a `Callable`.
    Value,
}

/// What a unit of measure adds to the compiled program at one expression (decision 0078,
/// point 5): which expression's value to read, and the conversion it goes through.
///
/// - `q.value` and `q.to(u.km)` with `q` already in kilometres: `inner` is `q`, no conversion.
/// - `q.to(u.m)` with `q` in kilometres: `inner` is `q`, and the conversion multiplies by
///   `1000.0`.
/// - The `b` of `a + b` with `a` in metres and `b` in kilometres: no `inner`, so the
///   expression itself is read, and multiplied by `1000.0`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, salsa::SalsaValue)]
pub struct UnitStep {
    /// The expression whose value is read in place of this one's own; `None` reads this one.
    pub inner: Option<Key>,
    /// What the value goes through; `None` leaves it as it is.
    pub conversion: Option<Conversion>,
}
