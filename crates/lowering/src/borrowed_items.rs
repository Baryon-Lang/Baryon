//! Elements a struct's `__getitem__` hands out in place, `-> Borrow[T]` (decision 0101, point 8).
//!
//! No reference is returned. The compiled method gives back *where* the element is: the indices
//! in `return self.children[i]`, checked, as one `int`, a tuple of them, or `None` when the part
//! has none. The caller knows the method's fields and goes from its own `x` to the element:
//!
//! ```text
//! position = __getitem__(Borrow x, i)      ; `x[i]`
//! x.0[position]                            ; the place `x[i]` names
//! ```
//!
//! From there on the element is a place as a list's element is: read, borrowed, changed in place
//! and indexed again, and nothing after lowering knows of it. The fields come from the method's
//! first `return`; the checker made every other one name the same part. An entry of a `dict` is a
//! position too, and stays one, since nothing can add to or remove from the `dict` in between. A method
//! that hands out what the class of a field does, `return self.rows[i]`, gives the position in `rows`
//! after any of its own, and the caller follows the fields of both.

use crate::builder::Builder;
use crate::evaluation_order::Evaluated;
use database::Definition;
use mir::{Local, Operand, Place, Projection, Rvalue};
use syntax::{NodeId, Role, SyntaxKind, SyntaxTree};
use types::{Callee, Declaration, Integer, Item, Primitive, Signature, Type, TypeDb, TypeKind};

/// One step from a struct to the element its `__getitem__` hands out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// Into the field, or the tuple's item, at this position.
    Field(u32),
    /// Into the element at this many indices.
    Index(usize),
    /// Into the value of a `T | None`, which the method found present.
    Value,
}

/// How a caller reaches the element that a `__getitem__` hands out.
#[derive(Clone, Debug)]
pub(crate) struct Handed(Vec<Step>);

impl<'db> Builder<'db> {
    /// Whether `node` is `x[i]` on a struct whose `__getitem__` hands out the element itself.
    pub(crate) fn is_class_element(&self, node: NodeId) -> bool {
        self.tree.kind(node) == SyntaxKind::Subscript
            && matches!(self.typed.call(node).map(|call| &call.callee),
                Some(&Callee::Method(item)) if hands_out(self.db, item))
    }

    /// The element `x[i]`, the subscript `node`, names: a place in `x`, found by a call of its
    /// `__getitem__`.
    pub(crate) fn class_element(&mut self, node: NodeId) -> Option<Place> {
        let Some(&Callee::Method(item)) = self.typed.call(node).map(|call| &call.callee) else {
            return None;
        };
        let handed = self.handed(item)?;
        let receiver = self.tree.child(node, Role::Value)?;
        let holder = self.borrow(receiver);
        // The call reads `x` from the place found here, so `x` is computed once.
        let computed = Evaluated::Place(holder.clone());
        let earlier = self.evaluated.insert(receiver, computed);
        let position = self.temporary(self.position_type(&handed), node);
        self.call(Place::from(position), node);
        match earlier {
            Some(earlier) => self.evaluated.insert(receiver, earlier),
            None => self.evaluated.remove(&receiver),
        };
        Some(self.handed_place(holder, &handed, position, node))
    }

    /// The place `handed` names in the struct at `holder`, at the position its `__getitem__`
    /// gave, in the local `position`.
    pub(crate) fn handed_place(
        &mut self,
        holder: Place,
        handed: &Handed,
        position: Local,
        node: NodeId,
    ) -> Place {
        let int = self.int_type();
        let single = handed.indices() == 1;
        let mut place = holder;
        let mut next = 0u32;
        for step in &handed.0 {
            place = match *step {
                Step::Field(field) => place.project(Projection::Field(field)),
                Step::Value => place.project(Projection::Value),
                Step::Index(_) if single => place.project(Projection::Index(vec![position])),
                Step::Index(count) => {
                    let mut locals = Vec::with_capacity(count);
                    for _ in 0..count {
                        let local = self.temporary(int, node);
                        let from = Place::from(position).project(Projection::Field(next));
                        self.assign(Place::from(local), Rvalue::Use(Operand::Copy(from)), node);
                        locals.push(local);
                        next += 1;
                    }
                    place.project(Projection::Index(locals))
                }
            };
        }
        place
    }

    /// How a caller reaches what `item`, a `__getitem__` that returns `Borrow[T]`, hands out,
    /// read from its first `return`, or `None` when the method has an error, which the checker
    /// reports.
    pub(crate) fn handed(&self, item: Item<'db>) -> Option<Handed> {
        handed(self.db, item, &[])
    }

    /// Adds to `steps` the steps from `self` to the part of it `node` names. `within` holds the
    /// methods whose steps are being read, as for [`handed`].
    fn steps(&mut self, node: NodeId, steps: &mut Vec<Step>, within: &[Item<'db>]) -> Option<()> {
        if self.tree.kind(node) == SyntaxKind::Name {
            // `self`, or the capture of an optional field that is present.
            let binding = |name| match self.definition(name) {
                Some(&Definition::Local(binding)) => Some(binding),
                _ => None,
            };
            let named = binding(node);
            let subject = self
                .tree
                .captured_whole(node, |other| named.is_some() && binding(other) == named);
            if let Some(subject) = subject {
                self.steps(subject, steps, within)?;
                steps.push(Step::Value);
            }
            return Some(());
        }
        let value = self.tree.child(node, Role::Value)?;
        self.steps(value, steps, within)?;
        if self.tree.kind(node) == SyntaxKind::Attribute {
            steps.extend(self.field(value, node)?.into_iter().map(Step::Field));
            return Some(());
        }
        let index = self.tree.child(node, Role::Index)?;
        match self.ty(value).kind(self.db) {
            // An entry of a `dict` is its key, then its value.
            TypeKind::Dict { .. } => steps.extend([Step::Index(1), Step::Field(1)]),
            TypeKind::Tuple(items) => {
                let position = self.constant_integer(index)?;
                let length = i128::try_from(items.len()).ok()?;
                let field = position + if position < 0 { length } else { 0 };
                steps.push(Step::Field(u32::try_from(field).ok()?));
            }
            TypeKind::Array { rank, .. } => steps.push(Step::Index(*rank as usize)),
            TypeKind::Fixed { shape, .. } => steps.push(Step::Index(shape.rank())),
            // What the class of `value` hands out, reached from there by its own method's steps.
            TypeKind::Struct(_) => {
                let Callee::Method(item) = self.typed.call(node)?.callee else {
                    return None;
                };
                steps.extend(handed(self.db, item, within)?.0);
            }
            _ => steps.push(Step::Index(1)),
        }
        Some(())
    }

    /// `return value` in a `__getitem__` that returns `Borrow[T]`: finds the element, which
    /// checks each index, and returns its position.
    pub(crate) fn return_position(&mut self, value: NodeId) {
        let reported = self.reported();
        let Some(place) = self.place(value) else {
            if self.reported() == reported {
                self.unsupported(value, "handing out this part of `self`");
            }
            return;
        };
        let indices: Vec<Operand<'db>> = place
            .projections
            .iter()
            .filter_map(|projection| match projection {
                Projection::Index(locals) => Some(locals),
                _ => None,
            })
            .flatten()
            .map(|&local| Operand::Copy(Place::from(local)))
            .collect();
        let returned = Place::from(Local::RETURN);
        match indices.as_slice() {
            [] => self.return_none(value),
            [only] => self.assign(returned, Rvalue::Use(only.clone()), value),
            _ => {
                let ty = self.local_type(Local::RETURN);
                self.assign(returned, Rvalue::Aggregate(ty, indices), value);
            }
        }
    }

    /// The type of the position `handed` is reached by: `None`, an `int`, or a tuple of them.
    pub(crate) fn position_type(&self, handed: &Handed) -> Type<'db> {
        position_type(self.db, handed)
    }
}

impl Handed {
    /// How many indices the position holds.
    fn indices(&self) -> usize {
        self.0
            .iter()
            .map(|step| match step {
                Step::Field(_) | Step::Value => 0,
                Step::Index(count) => *count,
            })
            .sum()
    }
}

/// How a caller reaches what the `__getitem__` `item` hands out: see [`Builder::handed`]. `within`
/// holds the methods that hand out what `item` does, outermost first. One that comes back to
/// itself names no element, and gives `None`: running it would never end.
fn handed<'db>(db: &'db dyn TypeDb, item: Item<'db>, within: &[Item<'db>]) -> Option<Handed> {
    if within.contains(&item) {
        return None;
    }
    let within = [within, &[item]].concat();
    let tree = db.parse(item.file(db)).tree();
    let (function, class) = definition(tree, item.name(db))?;
    let typed = db.body(item);
    if !typed.diagnostics.is_empty() {
        return None;
    }
    let value = first_return(tree, function)?;
    let nothing = Type::new(db, TypeKind::None);
    let mut method = Builder::for_default(db, item, nothing, typed, function, Some(class));
    let mut steps = Vec::new();
    method.steps(value, &mut steps, &within)?;
    Some(Handed(steps))
}

/// The type of the position `handed` is reached by: see [`Builder::position_type`].
fn position_type<'db>(db: &'db dyn TypeDb, handed: &Handed) -> Type<'db> {
    let int = Type::new(db, TypeKind::Primitive(Primitive::Integer(Integer::I64)));
    match handed.indices() {
        0 => Type::new(db, TypeKind::None),
        1 => int,
        count => Type::new(db, TypeKind::Tuple(vec![int; count])),
    }
}

/// What the function `item`, with `signature`, returns once compiled when it hands out an
/// element: its position. `None` for any other function.
pub(crate) fn compiled_return<'db>(
    db: &'db dyn TypeDb,
    item: Item<'db>,
    signature: &Signature<'db>,
) -> Option<Type<'db>> {
    let handed = signature.borrows.then(|| handed(db, item, &[])).flatten()?;
    Some(position_type(db, &handed))
}

/// Whether `item` is a `__getitem__` that returns `Borrow[T]`.
pub(crate) fn hands_out<'db>(db: &'db dyn TypeDb, item: Item<'db>) -> bool {
    matches!(&db.declaration(item).declaration,
        Declaration::Function(signature) if signature.borrows)
}

/// The definition of the method whose `Name` node is `name`, and its class.
fn definition(tree: &SyntaxTree, name: NodeId) -> Option<(NodeId, NodeId)> {
    tree.children_with(tree.root(), Role::Body)
        .filter(|&class| tree.kind(class) == SyntaxKind::ClassDefinition)
        .find_map(|class| {
            tree.children_with(class, Role::Body)
                .find(|&function| tree.child(function, Role::Name) == Some(name))
                .map(|function| (function, class))
        })
}

/// The value of the first `return` inside `node`, in source order.
fn first_return(tree: &SyntaxTree, node: NodeId) -> Option<NodeId> {
    if tree.kind(node) == SyntaxKind::Return {
        return tree.child(node, Role::Value);
    }
    tree.children(node)
        .find_map(|child| first_return(tree, child))
}
